"""Synthetic SQLite contracts; does not touch real Codex state or tasks."""

import importlib.util
import sqlite3
import tempfile
import unittest
from contextlib import closing
from pathlib import Path


spec = importlib.util.spec_from_file_location(
    "task_model_guard", Path(__file__).with_name("check-codex-task-model.py")
)
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)


class ModelInheritanceTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.database = Path(self.directory.name) / "state.sqlite"
        with closing(sqlite3.connect(self.database)) as connection, connection:
            connection.execute("CREATE TABLE threads (id TEXT PRIMARY KEY, model TEXT, reasoning_effort TEXT, approval_mode TEXT DEFAULT 'never', sandbox_policy TEXT DEFAULT '{\"type\":\"disabled\"}')")
            connection.executemany("INSERT INTO threads (id,model,reasoning_effort) VALUES (?, ?, ?)", [
                ("main", "gpt-6.1-sol", "high"),
                ("same", "gpt-6.1-sol", "high"),
                ("light", "gpt-6-luna", "high"),
                ("low", "gpt-6.1-sol", "low"),
                ("unknown", None, "high"),
                ("blank", "gpt-6.1-sol", " "),
            ])
            connection.execute("INSERT INTO threads VALUES (?, ?, ?, ?, ?)",
                               ("restricted", "gpt-6.1-sol", "high", "on-request", '{"type":"managed","network":"restricted"}'))

    def test_before_dispatch_requires_explicit_pair_not_target_success(self):
        result = guard.inspect(self.database, "main")
        self.assertEqual(result["dispatchArguments"], {"model": "gpt-6.1-sol", "thinking": "high"})
        self.assertFalse(result["targetVerified"])

    def test_equal_pair_verifies_without_writing(self):
        before = self.database.read_bytes()
        self.assertTrue(guard.inspect(self.database, "main", "same")["targetVerified"])
        self.assertEqual(self.database.read_bytes(), before)

    def test_same_model_but_different_permissions_is_rejected(self):
        before = self.database.read_bytes()
        result = guard.inspect(self.database, "main", "restricted", verify_permissions=True)
        self.assertFalse(result["ok"])
        self.assertFalse(result["targetVerified"])
        self.assertFalse(result["permissionsMatched"])
        self.assertEqual(self.database.read_bytes(), before)

    def test_matching_permissions_are_verified_without_writing(self):
        before = self.database.read_bytes()
        result = guard.inspect(self.database, "main", "same", verify_permissions=True)
        self.assertTrue(result["targetVerified"])
        self.assertTrue(result["permissionsMatched"])
        self.assertEqual(result["main"]["approvalPolicy"], "never")
        self.assertEqual(self.database.read_bytes(), before)

    def test_light_model_is_rejected(self):
        self.assertFalse(guard.inspect(self.database, "main", "light")["ok"])

    def test_lower_reasoning_is_rejected(self):
        self.assertFalse(guard.inspect(self.database, "main", "low")["ok"])

    def test_missing_and_incomplete_settings_fail_closed(self):
        for thread in ("absent", "unknown", "blank"):
            with self.subTest(thread=thread), self.assertRaises(guard.PolicyError):
                guard.inspect(self.database, "main", thread)
        with self.assertRaises(guard.PolicyError):
            guard.inspect(self.database, "absent")

    def test_live_main_change_is_not_replaced_by_cached_defaults(self):
        with closing(sqlite3.connect(self.database)) as connection, connection:
            connection.execute("UPDATE threads SET model = ?, reasoning_effort = ? WHERE id = ?",
                               ("gpt-6-astra", "xhigh", "main"))
        result = guard.inspect(self.database, "main", "same")
        self.assertFalse(result["ok"])
        self.assertEqual(result["dispatchArguments"], {"model": "gpt-6-astra", "thinking": "xhigh"})

    def test_missing_database_is_never_created(self):
        absent = self.database.with_name("absent.sqlite")
        with self.assertRaises(sqlite3.Error):
            guard.inspect(absent, "main")
        self.assertFalse(absent.exists())


if __name__ == "__main__":
    unittest.main()
