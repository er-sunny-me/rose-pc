"""Restart/update must not silently drop a running task (15 Dec 2026).

Live failure: Rose updated + restarted mid-task and never replied —
the running task was marked interrupted and forgotten. Fix: the full
prompt + provider are saved with the task, and on startup recent
unfinished tasks are claimed for resume (bounded), the rest are
reported to the user instead of vanishing.
"""

import os
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from src.memory.memory_store import MemoryVectorStore


class TestRestartTaskResume(unittest.TestCase):
    def _store(self, tmp):
        return MemoryVectorStore(os.path.join(tmp, "db"))

    def test_prompt_and_provider_survive_reopen(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = self._store(tmp)
            tid = store.create_task(
                "browser test karo", prompt="browser test karo pura",
                provider="gemini_live",
            )
            store.update_task(tid, "running")
            reopened = self._store(tmp)
            row = reopened.list_tasks()[0]
            self.assertEqual(row["prompt"], "browser test karo pura")
            self.assertEqual(row["provider"], "gemini_live")
            self.assertEqual(row["resume_count"], 0)

    def test_claim_returns_recent_unfinished_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = self._store(tmp)
            tid = store.create_task("kaam", prompt="kaam karo", provider="mercury")
            store.update_task(tid, "running")
            store.add_task_step(tid, "browser_open", "returned")
            done = store.create_task("purana", prompt="x", provider="mercury")
            store.update_task(done, "answered", "ho gaya")
            claimed, dropped = store.claim_unfinished_tasks()
            self.assertEqual([c["id"] for c in claimed], [tid])
            self.assertEqual(claimed[0]["prompt"], "kaam karo")
            self.assertEqual(claimed[0]["steps"][0]["tool"], "browser_open")
            self.assertEqual(dropped, [])
            # Second claim (another restart) must not re-claim it.
            claimed2, dropped2 = store.claim_unfinished_tasks()
            self.assertEqual((claimed2, dropped2), ([], []))
            self.assertEqual(store.list_tasks()[1]["state"], "interrupted")

    def test_old_or_over_resumed_tasks_are_dropped_not_resumed(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = self._store(tmp)
            old = store.create_task("purana kaam", prompt="purana", provider="mercury")
            store.update_task(old, "running")
            with store._lock, store._connect() as conn:
                conn.execute(
                    "UPDATE task_runs SET started_at=? WHERE id=?",
                    (int((time.time() - 24 * 3600) * 1000), old),
                )
            looped = store.create_task(
                "loop kaam", prompt="loop", provider="mercury", resume_count=2
            )
            store.update_task(looped, "running")
            claimed, dropped = store.claim_unfinished_tasks()
            self.assertEqual(claimed, [])
            self.assertEqual({d["id"] for d in dropped}, {old, looped})

    def test_legacy_task_without_prompt_uses_title(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = self._store(tmp)
            tid = store.create_task("sirf title wala kaam")
            store.update_task(tid, "queued")
            claimed, _ = store.claim_unfinished_tasks()
            self.assertEqual(claimed[0]["prompt"], "sirf title wala kaam")


class TestResumeWiringSource(unittest.TestCase):
    """src.app is heavy to boot in unit tests; assert the wiring exists."""

    def test_startup_resumes_and_chat_paths_save_prompt(self):
        source = (Path(__file__).resolve().parents[1] / "src" / "app.py").read_text(
            encoding="utf-8"
        )
        self.assertIn("_resume_interrupted_tasks", source)
        self.assertIn("claim_unfinished_tasks", source)
        # Live-voice dashboard text also records a resumable task.
        self.assertIn('provider="gemini_live"', source)


if __name__ == "__main__":
    unittest.main()
