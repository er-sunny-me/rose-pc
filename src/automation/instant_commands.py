"""Instant commands, Esc-Esc stop and Background mode for Rose-PC.

The *ideas* here — model-free instant commands ("scroll down", "next
tab"), pressing Esc twice to stop everything, and a Background mode
that acts inside a target window while the user's pointer stays put —
are adapted from Freefall (https://github.com/walidboulanouar/freefall),
Copyright (c) 2026 Freefall contributors, MIT License. This is an
original Windows implementation written for Rose; no Freefall code is
copied. The MIT notice is reproduced in NOTICE.md at the repo root.

Everything in this module is pure or injectable so it can be unit
tested on any OS: the parser never touches the desktop, the Esc-Esc
detector takes timestamps, and BackgroundPoster takes a ``sender``
callable (the real one posts Win32 messages; tests record them).
"""

from __future__ import annotations

import ctypes
import re
import threading
import time
from dataclasses import dataclass, field
from typing import Any, Callable, Dict, List, Optional, Tuple

# ---------------------------------------------------------------------------
# Instant commands: exact, model-free matches only.
#
# A request either matches one of these shapes completely or it is not
# an instant command and goes to the model as before. Partial matches
# ("scroll down and open Chrome") deliberately fall through, so an
# instant command can never swallow half of a real task.
# ---------------------------------------------------------------------------


@dataclass
class InstantCommand:
    tool: str
    args: Dict[str, Any] = field(default_factory=dict)
    label: str = ""


_SCROLL_RE = re.compile(
    r"^scroll\s+(up|down)(?:\s+(\d{1,2}))?(?:\s+(a\s+bit|a\s+little|thoda))?$"
)
_PRESS_RE = re.compile(r"^press\s+([a-z0-9+_\- ]+)$")
_TYPE_RE = re.compile(r"^type\s+(.+)$", re.DOTALL)
_OPEN_RE = re.compile(r"^open\s+(.+)$")
_CLICK_WORDS = {
    "click": (1, "left"),
    "double click": (2, "left"),
    "right click": (1, "right"),
    "middle click": (1, "middle"),
}
_MODE_WORDS = {
    "background mode": "background",
    "drive mode": "drive",
}
# Words that make an "open X" request a task for the model, not an app
# launch ("open the file I downloaded yesterday" must not launch an app
# literally named that).
_OPEN_TASK_WORDS = (
    " and ", " then ", " yesterday", " downloaded", " file i", " my ",
    "the file", "the folder i", "settings page for",
)


def _clean(text: str) -> str:
    t = (text or "").strip()
    # One trailing full stop / bang is punctuation, not content — but
    # "type hello." must keep its dot, so only strip for matching the
    # fixed shapes below via a separate probe string.
    return t


def parse_instant_command(
    text: str,
    last_scroll: Optional[Tuple[str, int, float]] = None,
    now: Optional[float] = None,
) -> Optional[InstantCommand]:
    """Return an InstantCommand for an exact instant request, else None.

    ``last_scroll`` is (direction, amount, monotonic_ts) of the most
    recent scroll, used by "again" / "a little more" within 15s.
    """
    raw = _clean(text)
    if not raw:
        return None
    probe = raw.rstrip(".!").strip()
    low = probe.lower()
    # Hinglish wrappers people actually say; strip one polite shell.
    for prefix in ("rose ", "please ", "zara ", "bhai "):
        if low.startswith(prefix):
            low = low[len(prefix):].strip()
            probe = probe[len(prefix):].strip()
            break
    for suffix in (" please", " karo", " kar do", " kardo"):
        if low.endswith(suffix) and not low.startswith("type "):
            low = low[: -len(suffix)].strip()
            probe = probe[: -len(suffix)].strip()
            break

    if low in _MODE_WORDS:
        mode = _MODE_WORDS[low]
        return InstantCommand(
            "set_control_mode", {"mode": mode},
            f"{mode.capitalize()} mode on",
        )

    if low in ("again", "a little more", "thoda aur", "phir se"):
        if last_scroll is None:
            return None
        direction, amount, ts = last_scroll
        if (now if now is not None else time.monotonic()) - ts > 15.0:
            return None
        if low in ("a little more", "thoda aur"):
            amount = max(1, amount // 2)
        return InstantCommand(
            "scroll_screen", {"direction": direction, "amount": amount},
            f"Scroll {direction} again",
        )

    m = _SCROLL_RE.match(low)
    if m:
        direction = m.group(1)
        amount = int(m.group(2)) if m.group(2) else (2 if m.group(3) else 5)
        return InstantCommand(
            "scroll_screen",
            {"direction": direction, "amount": max(1, min(50, amount))},
            f"Scroll {direction}",
        )
    if low in ("next tab", "agla tab"):
        return InstantCommand(
            "press_hotkey", {"keys": ["ctrl", "tab"]}, "Next tab")
    if low in ("previous tab", "prev tab", "pichla tab"):
        return InstantCommand(
            "press_hotkey", {"keys": ["ctrl", "shift", "tab"]},
            "Previous tab")
    if low in ("zoom in",):
        return InstantCommand(
            "press_hotkey", {"keys": ["ctrl", "="]}, "Zoom in")
    if low in ("zoom out",):
        return InstantCommand(
            "press_hotkey", {"keys": ["ctrl", "-"]}, "Zoom out")

    if low in _CLICK_WORDS:
        clicks, button = _CLICK_WORDS[low]
        return InstantCommand(
            "click_coordinates",
            {"atCursor": True, "clicks": clicks, "button": button},
            low.capitalize(),
        )

    m = _PRESS_RE.match(low)
    if m:
        keys = [k for k in re.split(r"[+\s]+", m.group(1).strip()) if k]
        # Map Mac-style names people copy from videos to Windows keys.
        keys = [{"cmd": "ctrl", "command": "ctrl", "return": "enter",
                 "esc": "esc", "option": "alt"}.get(k, k) for k in keys]
        if 1 <= len(keys) <= 4 and all(len(k) <= 12 for k in keys):
            return InstantCommand(
                "press_hotkey", {"keys": keys},
                "Press " + "+".join(keys))

    m = _TYPE_RE.match(probe)
    if m and low.startswith("type "):
        typed = m.group(1).strip()
        if len(typed) >= 2 and typed[0] == typed[-1] and typed[0] in "\"'":
            typed = typed[1:-1]
        if typed and len(typed) <= 500:
            return InstantCommand(
                "type_text", {"text": typed}, f"Type: {typed[:40]}")

    m = _OPEN_RE.match(probe)
    if m and low.startswith("open "):
        target = m.group(1).strip()
        tlow = target.lower()
        if tlow.startswith("the "):
            target = target[4:].strip()
            tlow = target.lower()
        if tlow.endswith(" folder"):
            target = target[: -len(" folder")].strip()
            tlow = target.lower()
        if (
            target and len(target) <= 60 and len(target.split()) <= 4
            and not any(w in f" {tlow} " for w in _OPEN_TASK_WORDS)
        ):
            if re.match(r"^(https?://|www\.)", tlow) or re.match(
                r"^[a-z0-9\-]+\.[a-z]{2,}(/\S*)?$", tlow
            ):
                return InstantCommand(
                    "open_url", {"url": target}, f"Open {target}")
            return InstantCommand(
                "open_app", {"app": target}, f"Open {target}")
    return None


# ---------------------------------------------------------------------------
# Esc-Esc: two Esc presses within one second stop everything.
# ---------------------------------------------------------------------------


class EscEscDetector:
    """Feed Esc press timestamps; True exactly on the second press."""

    def __init__(self, window_seconds: float = 1.0):
        self.window = float(window_seconds)
        self._last: Optional[float] = None
        self._lock = threading.Lock()

    def feed(self, ts: Optional[float] = None) -> bool:
        now = time.monotonic() if ts is None else float(ts)
        with self._lock:
            if self._last is not None and now - self._last <= self.window:
                self._last = None
                return True
            self._last = now
            return False

    def reset(self) -> None:
        with self._lock:
            self._last = None


VK_ESCAPE = 0x1B


class EscEscWatcher:
    """Poll GetAsyncKeyState for Esc edges on Windows; no-op elsewhere.

    Polling (30ms) instead of a keyboard hook: no extra dependency, no
    hook chain to break, and it only ever *reads* one key's state.
    """

    def __init__(self, on_stop: Callable[[], None],
                 poll_seconds: float = 0.03):
        self.on_stop = on_stop
        self.poll_seconds = poll_seconds
        self.detector = EscEscDetector()
        self._stop = threading.Event()
        self._thread: Optional[threading.Thread] = None

    @staticmethod
    def available() -> bool:
        return hasattr(ctypes, "windll")

    def start(self) -> bool:
        if not self.available() or self._thread is not None:
            return False
        self._stop.clear()
        self._thread = threading.Thread(
            target=self._run, daemon=True, name="RoseEscEscWatcher")
        self._thread.start()
        return True

    def stop(self, timeout: float = 1.0) -> None:
        self._stop.set()
        t = self._thread
        self._thread = None
        if t is not None and t.is_alive() and t is not threading.current_thread():
            t.join(timeout=timeout)

    def _run(self) -> None:
        user32 = ctypes.windll.user32  # type: ignore[attr-defined]
        was_down = False
        while not self._stop.is_set():
            try:
                down = bool(user32.GetAsyncKeyState(VK_ESCAPE) & 0x8000)
            except Exception:
                return
            if down and not was_down and self.detector.feed():
                try:
                    self.on_stop()
                except Exception:
                    pass
            was_down = down
            self._stop.wait(self.poll_seconds)


# ---------------------------------------------------------------------------
# Background mode: post Win32 messages to a target window so the user's
# pointer and foreground app stay untouched.
#
# Honest limits: posted messages are a request, not synthetic hardware
# input. Classic Win32 controls honour them; some Electron/Chromium
# surfaces and games ignore them. Callers must report verified=False
# and never claim the action landed without separate evidence.
# ---------------------------------------------------------------------------

WM_KEYDOWN = 0x0100
WM_KEYUP = 0x0101
WM_CHAR = 0x0102
WM_MOUSEWHEEL = 0x020A
WM_LBUTTONDOWN, WM_LBUTTONUP, WM_LBUTTONDBLCLK = 0x0201, 0x0202, 0x0203
WM_RBUTTONDOWN, WM_RBUTTONUP = 0x0204, 0x0205
WM_MBUTTONDOWN, WM_MBUTTONUP = 0x0207, 0x0208
MK_LBUTTON, MK_RBUTTON, MK_MBUTTON = 0x0001, 0x0002, 0x0010

VK_CODES: Dict[str, int] = {
    "esc": 0x1B, "escape": 0x1B, "enter": 0x0D, "tab": 0x09,
    "space": 0x20, "backspace": 0x08, "delete": 0x2E, "insert": 0x2D,
    "home": 0x24, "end": 0x23, "pageup": 0x21, "pagedown": 0x22,
    "left": 0x25, "up": 0x26, "right": 0x27, "down": 0x28,
    "ctrl": 0x11, "control": 0x11, "alt": 0x12, "shift": 0x10,
    "win": 0x5B, "=": 0xBB, "-": 0xBD, "+": 0xBB,
    **{f"f{i}": 0x70 + i - 1 for i in range(1, 13)},
    **{c: ord(c.upper()) for c in "abcdefghijklmnopqrstuvwxyz0123456789"},
}

Sender = Callable[[int, int, int, int], bool]


def _default_sender(hwnd: int, msg: int, wparam: int, lparam: int) -> bool:
    if not hasattr(ctypes, "windll"):
        return False
    return bool(ctypes.windll.user32.PostMessageW(  # type: ignore[attr-defined]
        hwnd, msg, wparam, lparam))


def _pack_xy(x: int, y: int) -> int:
    return (int(y) & 0xFFFF) << 16 | (int(x) & 0xFFFF)


class BackgroundPoster:
    """Send input to one window without moving the real pointer."""

    def __init__(self, sender: Optional[Sender] = None):
        self._sender = sender or _default_sender

    @staticmethod
    def available() -> bool:
        return hasattr(ctypes, "windll")

    def _post(self, hwnd: int, msg: int, wparam: int, lparam: int) -> bool:
        if not hwnd:
            return False
        try:
            return bool(self._sender(int(hwnd), msg, wparam, lparam))
        except Exception:
            return False

    def scroll(self, hwnd: int, direction: str, amount: int,
               screen_x: int = 0, screen_y: int = 0) -> bool:
        delta = int(amount) * 120
        if str(direction).lower() != "up":
            delta = -delta
        wparam = (delta & 0xFFFF) << 16
        return self._post(hwnd, WM_MOUSEWHEEL, wparam,
                          _pack_xy(screen_x, screen_y))

    def type_text(self, hwnd: int, text: str) -> bool:
        ok = bool(hwnd)
        for ch in text or "":
            if ch == "\n":
                ok = self.press_keys(hwnd, ["enter"]) and ok
            else:
                ok = self._post(hwnd, WM_CHAR, ord(ch), 1) and ok
        return ok

    def press_keys(self, hwnd: int, keys: List[str]) -> bool:
        codes = [VK_CODES.get(str(k).lower()) for k in keys or []]
        if not codes or any(c is None for c in codes):
            return False
        ok = True
        for code in codes:
            ok = self._post(hwnd, WM_KEYDOWN, int(code), 1) and ok
        for code in reversed(codes):
            ok = self._post(
                hwnd, WM_KEYUP, int(code), 1 | (0xC000 << 16)) and ok
        return ok

    def click(self, hwnd: int, client_x: int, client_y: int,
              button: str = "left", clicks: int = 1) -> bool:
        table = {
            "left": (WM_LBUTTONDOWN, WM_LBUTTONUP, MK_LBUTTON),
            "right": (WM_RBUTTONDOWN, WM_RBUTTONUP, MK_RBUTTON),
            "middle": (WM_MBUTTONDOWN, WM_MBUTTONUP, MK_MBUTTON),
        }
        down, up, mk = table.get(str(button).lower(), table["left"])
        lparam = _pack_xy(client_x, client_y)
        ok = True
        for i in range(max(1, int(clicks))):
            msg = WM_LBUTTONDBLCLK if (i == 1 and button == "left") else down
            ok = self._post(hwnd, msg, mk, lparam) and ok
            ok = self._post(hwnd, up, 0, lparam) and ok
        return ok
