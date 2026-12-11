"""Lifecycle regression tests run with nothing connected to ADB."""
import argparse
import unittest
from unittest.mock import Mock, patch

import android_qa_session as qa


class SessionTest(unittest.TestCase):
    def test_cleanup_runs_and_preserves_failed_test_status(self):
        self.check_cleanup_after_test(7)

    def test_cleanup_runs_after_success(self):
        self.check_cleanup_after_test(0)

    def check_cleanup_after_test(self, result):
        args = argparse.Namespace(avd="IsolatedQA", port=5600, boot_timeout=60,
                                  command=["qa-command"])
        emulator = Mock()
        with (
            patch.object(qa, "check_ports"),
            patch.object(qa, "launch_emulator", return_value=emulator),
            patch.object(qa, "wait_until_ready"),
            patch.object(qa, "run_test", return_value=result) as test,
            patch.object(qa, "close_emulator") as close,
        ):
            self.assertEqual(qa.run_session(args, "adb", "emulator", lambda: False), result)
        self.assertEqual(test.call_args.args[1], "emulator-5600")
        self.assertIs(close.call_args.args[0], emulator)

    def test_cancelled_during_boot_closes_without_running_test(self):
        args = argparse.Namespace(avd="IsolatedQA", port=5600, boot_timeout=60,
                                  command=["qa-command"])
        cancelled = Mock(side_effect=[False, True])
        with (
            patch.object(qa, "check_ports"),
            patch.object(qa, "launch_emulator", return_value=Mock()),
            patch.object(qa, "wait_until_ready"),
            patch.object(qa, "run_test") as test,
            patch.object(qa, "close_emulator") as close,
        ):
            self.assertEqual(qa.run_session(args, "adb", "emulator", cancelled), 130)
        test.assert_not_called()
        close.assert_called_once()

    def test_boot_failure_also_closes_owned_emulator(self):
        args = argparse.Namespace(avd="IsolatedQA", port=5600, boot_timeout=60,
                                  command=["qa-command"])
        with (
            patch.object(qa, "check_ports"),
            patch.object(qa, "launch_emulator", return_value=Mock()),
            patch.object(qa, "wait_until_ready", side_effect=RuntimeError("boot failed")),
            patch.object(qa, "run_test") as test,
            patch.object(qa, "close_emulator") as close,
        ):
            with self.assertRaisesRegex(RuntimeError, "boot failed"):
                qa.run_session(args, "adb", "emulator", lambda: False)
        test.assert_not_called()
        close.assert_called_once()

    def test_foreign_port_owner_never_gets_a_console_shutdown(self):
        emulator = Mock()
        emulator.poll.return_value = None
        with (
            patch.object(qa, "owns_console", return_value=False),
            patch.object(qa, "adb_read") as adb,
        ):
            qa.close_emulator(emulator, "adb", "emulator-5600", 5600, "IsolatedQA")
        adb.assert_not_called()
        emulator.terminate.assert_called_once()

    def test_shutdown_uses_confirmed_console_and_waits_for_exit(self):
        emulator = Mock()
        emulator.poll.return_value = None
        with (
            patch.object(qa, "owns_console", return_value=True),
            patch.object(qa, "adb_read", side_effect=["IsolatedQA\nOK", "OK"]) as adb,
        ):
            qa.close_emulator(emulator, "adb", "emulator-5600", 5600, "IsolatedQA")
        self.assertEqual(adb.call_args.args, ("adb", "emulator-5600", "emu", "kill"))
        emulator.wait.assert_called_once()
        emulator.terminate.assert_not_called()


if __name__ == "__main__":
    unittest.main()
