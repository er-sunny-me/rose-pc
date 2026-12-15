"""Advanced browser_click resilience: heavy-page timeout + stale ref.

Regression for 15 Dec live test: Wikipedia click timed out at 14s, retry
hit a stale @ref. Fix: fast collect, readiness wait, fresh re-resolve,
pointer/native/dispatch fallbacks with attempt log, bridge timeout
verification instead of blind fail/retry.
"""
import json
import shutil
import subprocess
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]


class TestResilienceHarness(unittest.TestCase):
    def test_harness_all_pass(self):
        node = shutil.which("node")
        if not node:
            self.skipTest("node not available")
        proc = subprocess.run(
            [node, str(ROOT / "tests" / "fixtures" / "click_resilience_harness.js")],
            capture_output=True, text=True, timeout=60,
        )
        self.assertEqual(proc.returncode, 0, proc.stderr + proc.stdout)
        report = json.loads(proc.stdout.strip().splitlines()[-1])
        self.assertGreaterEqual(report["total"], 12)
        self.assertEqual(report["passed"], report["total"], report["failures"])


class TestBridgeTimeoutRecovery(unittest.TestCase):
    def _bridge(self):
        from src.automation.extension_bridge import ChromeExtensionBridge
        bridge = ChromeExtensionBridge()
        bridge._last_page = {"url": "https://en.wikipedia.org/wiki/Special:Search",
                             "title": "Search"}
        return bridge

    def test_timeout_but_page_changed_recovers(self):
        bridge = self._bridge()
        with patch.object(bridge, "call", return_value={
                "ok": False, "timedOut": True, "error": "timed out"}), \
             patch.object(bridge, "snapshot", return_value={
                "ok": True, "url": "https://en.wikipedia.org/wiki/Deep_learning",
                "title": "Deep learning", "snapshot": "[@e1] x", "refs": {},
                "tabId": 7}):
            res = bridge.click("@e21")
        self.assertTrue(res["ok"])
        self.assertTrue(res["verified"])
        self.assertTrue(res["recoveredFromTimeout"])
        self.assertTrue(any(a.get("step") == "timeout-verify" for a in res["attempts"]))

    def test_timeout_and_no_change_honest_fail(self):
        bridge = self._bridge()
        with patch.object(bridge, "call", return_value={
                "ok": False, "timedOut": True, "error": "timed out"}), \
             patch.object(bridge, "snapshot", return_value={
                "ok": True, "url": "https://en.wikipedia.org/wiki/Special:Search",
                "title": "Search", "snapshot": "", "refs": {}, "tabId": 7}):
            res = bridge.click("@e21")
        self.assertFalse(res["ok"])
        self.assertTrue(res["doNotClaimDone"])
        self.assertIn("did not change", res["error"])

    def test_normal_click_untouched(self):
        bridge = self._bridge()
        with patch.object(bridge, "call", return_value={
                "ok": True, "verified": True, "attempts": [{"step": "click"}]}):
            res = bridge.click("@e1")
        self.assertTrue(res["ok"])
        self.assertTrue(any(a.get("step") == "bridge" for a in res["attempts"]))


class TestWiring(unittest.TestCase):
    def test_advanced_tokens_present(self):
        bg = (ROOT / "chrome-extension" / "background.js").read_text(encoding="utf-8")
        for token in ("reresolveStale", "waitForReady", "clickWithFallbacks",
                      "attempts", "snapshotTimedOut"):
            self.assertIn(token, bg)
        tg = (ROOT / "chrome-extension" / "targeting.js").read_text(encoding="utf-8")
        for token in ("planClickAttempts", "reresolveStale", "waitForReady",
                      "clickWithFallbacks", "covered"):
            self.assertIn(token, tg)


if __name__ == "__main__":
    unittest.main()
