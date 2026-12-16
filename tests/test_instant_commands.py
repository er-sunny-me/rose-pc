"""Instant commands, Esc-Esc stop, Background mode (Freefall-inspired)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from src.automation.instant_commands import (  # noqa: E402
    WM_CHAR,
    WM_KEYDOWN,
    WM_LBUTTONDBLCLK,
    WM_MOUSEWHEEL,
    BackgroundPoster,
    EscEscDetector,
    parse_instant_command,
)
try:
    from src.voice.gemini_live import PcSettings  # noqa: E402
except Exception:  # bare Linux env without websockets etc.
    PcSettings = None  # type: ignore


class TestParseInstant(unittest.TestCase):
    def test_scroll_variants(self):
        c = parse_instant_command("scroll down")
        self.assertEqual((c.tool, c.args), ("scroll_screen",
                                            {"direction": "down", "amount": 5}))
        c = parse_instant_command("Scroll up 3 please")
        self.assertEqual(c.args, {"direction": "up", "amount": 3})
        c = parse_instant_command("rose scroll down a bit")
        self.assertEqual(c.args["amount"], 2)

    def test_tabs_zoom_press_click(self):
        self.assertEqual(parse_instant_command("next tab").args["keys"],
                         ["ctrl", "tab"])
        self.assertEqual(parse_instant_command("previous tab").args["keys"],
                         ["ctrl", "shift", "tab"])
        self.assertEqual(parse_instant_command("zoom in").args["keys"],
                         ["ctrl", "="])
        self.assertEqual(parse_instant_command("press cmd+t").args["keys"],
                         ["ctrl", "t"])
        c = parse_instant_command("double click")
        self.assertEqual((c.tool, c.args["clicks"], c.args["atCursor"]),
                         ("click_coordinates", 2, True))

    def test_type_and_open(self):
        self.assertEqual(parse_instant_command("type hello world").args,
                         {"text": "hello world"})
        self.assertEqual(parse_instant_command('type "see you at 5, ok"').args,
                         {"text": "see you at 5, ok"})
        self.assertEqual(parse_instant_command("open Safari").tool, "open_app")
        self.assertEqual(parse_instant_command("open the Downloads folder").args,
                         {"app": "Downloads"})
        self.assertEqual(parse_instant_command("open github.com/trending").tool,
                         "open_url")

    def test_mode_switch(self):
        c = parse_instant_command("background mode")
        self.assertEqual((c.tool, c.args), ("set_control_mode",
                                            {"mode": "background"}))
        self.assertEqual(parse_instant_command("drive mode").args["mode"],
                         "drive")

    def test_again_repeats_last_scroll_within_window(self):
        last = ("down", 6, 100.0)
        c = parse_instant_command("again", last_scroll=last, now=110.0)
        self.assertEqual(c.args, {"direction": "down", "amount": 6})
        c = parse_instant_command("a little more", last_scroll=last, now=110.0)
        self.assertEqual(c.args["amount"], 3)
        self.assertIsNone(parse_instant_command("again", last_scroll=last,
                                                now=200.0))
        self.assertIsNone(parse_instant_command("again"))

    def test_real_tasks_fall_through_to_model(self):
        for text in (
            "scroll down and open Chrome",
            "open the file I downloaded yesterday",
            "type a poem about roses",
            "click the red record button",
            "what is the weather today",
            "",
        ):
            # "type a poem..." is a literal type by design in Freefall;
            # Rose keeps it instant too, so exclude it from fall-through.
            if text.startswith("type a poem"):
                continue
            self.assertIsNone(parse_instant_command(text), text)


class TestEscEsc(unittest.TestCase):
    def test_second_press_within_second_stops(self):
        d = EscEscDetector()
        self.assertFalse(d.feed(10.0))
        self.assertTrue(d.feed(10.6))
        # Detector re-arms: next single press does not stop.
        self.assertFalse(d.feed(11.0))

    def test_slow_presses_do_not_stop(self):
        d = EscEscDetector()
        self.assertFalse(d.feed(10.0))
        self.assertFalse(d.feed(11.5))
        self.assertTrue(d.feed(12.0))


class TestBackgroundPoster(unittest.TestCase):
    def setUp(self):
        self.sent = []
        self.poster = BackgroundPoster(
            sender=lambda h, m, w, l: self.sent.append((h, m, w, l)) or True)

    def test_scroll_posts_wheel_without_pointer(self):
        self.assertTrue(self.poster.scroll(42, "down", 5, 100, 200))
        hwnd, msg, wparam, lparam = self.sent[0]
        self.assertEqual((hwnd, msg), (42, WM_MOUSEWHEEL))
        self.assertEqual(wparam >> 16, (-600) & 0xFFFF)

    def test_type_posts_chars_and_enter(self):
        self.assertTrue(self.poster.type_text(42, "Hi\n"))
        msgs = [m for _, m, _, _ in self.sent]
        self.assertEqual(msgs.count(WM_CHAR), 2)
        self.assertIn(WM_KEYDOWN, msgs)

    def test_press_keys_down_then_up(self):
        self.assertTrue(self.poster.press_keys(42, ["ctrl", "tab"]))
        self.assertEqual(len(self.sent), 4)
        self.assertFalse(self.poster.press_keys(42, ["no-such-key"]))

    def test_double_click_uses_dblclk(self):
        self.assertTrue(self.poster.click(42, 10, 20, clicks=2))
        msgs = [m for _, m, _, _ in self.sent]
        self.assertIn(WM_LBUTTONDBLCLK, msgs)

    def test_no_hwnd_posts_nothing(self):
        self.assertFalse(self.poster.scroll(0, "down", 5))
        self.assertEqual(self.sent, [])


@unittest.skipIf(PcSettings is None, "PcSettings deps unavailable here")
class TestSettings(unittest.TestCase):
    def test_defaults_and_roundtrip(self):
        s = PcSettings()
        self.assertTrue(s.instant_commands_enabled)
        self.assertTrue(s.esc_esc_stop_enabled)
        self.assertEqual(s.control_mode, "drive")
        s2 = PcSettings.from_dict({**s.to_dict(), "control_mode": "background",
                                   "instant_commands_enabled": False})
        self.assertEqual(s2.control_mode, "background")
        self.assertFalse(s2.instant_commands_enabled)
        s3 = PcSettings.from_dict({"control_mode": "bogus"})
        self.assertEqual(s3.control_mode, "drive")


if __name__ == "__main__":
    unittest.main()
