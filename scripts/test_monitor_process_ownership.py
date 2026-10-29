"""Deterministic ownership regression; never starts or terminates a process."""
import unittest
from monitor_process_ownership import Ownership, source_hashes, Instance, WindowsBackend, stop_created_root

class Backend:
    def __init__(self, rows):
        self.rows = rows
        self.handles = {}
        self.killed = []
        self.actions = []
        self.last_checked = None
    def table(self):
        return {pid: (row[0], row[2]) for pid, row in self.rows.items()}
    def open(self, pid):
        if pid not in self.rows: return None
        handle = object(); self.handles[handle] = [pid, self.rows[pid][1], True]
        return handle
    def open_action(self, pid):
        handle = self.open(pid); self.actions.append(handle); return handle
    def birth(self, handle):
        self.last_checked = handle; return self.handles[handle][1]
    def alive(self, handle): return self.handles[handle][2]
    def close(self, handle): pass
    def counter(self, handle): return {'private': 10, 'peakCommit': 10, 'rss': 5}
    def terminate(self, handle):
        assert self.last_checked is handle
        self.killed.append(handle); self.handles[handle][2] = False; return True

def setup(rows=None):
    backend = Backend(rows or {1: (0, 100, 'root'), 2: (1, 110, 'child'), 3: (2, 120, 'vctip.exe')})
    handle = backend.open(next(iter(backend.rows)))
    return backend, Ownership(backend, next(iter(backend.rows)), handle)

class OwnershipRegression(unittest.TestCase):
    def test_monitor_startup_birth_failure_cleans_created_root(self):
        import ast, json, sys
        from pathlib import Path
        class Process:
            pid = 17
            def __init__(self): self._handle = object(); self.stopped = False; self.waited = False; self.terminated_handles = []
            def poll(self): return 1 if self.stopped else None
            def terminate(self): self.terminated_handles.append(self._handle); self.stopped = True
            def wait(self, timeout=None): self.waited = True; return self.poll()
        class Receipt:
            def write_text(self, *args, **kwargs): pass
        tree = ast.parse(Path('.runtime/android-identity-qa/m3-so-01a1296a-monitor.py').read_text(encoding='utf-8'))
        handler = next(node for node in ast.walk(tree) if isinstance(node, ast.ExceptHandler) and any(isinstance(value, ast.Constant) and value.value == 'root-creation-unavailable' for value in ast.walk(node)))
        process = Process()
        scope = dict(proc=process, args=[], started='fixed', utc=lambda:'fixed', hashes={}, monitorDependencies={}, receipt=Receipt(), json=json, sys=sys, print=lambda *args:None, stop_created_root=stop_created_root)
        with self.assertRaises(SystemExit):
            exec(compile(ast.Module(body=handler.body, type_ignores=[]), 'startup-handler', 'exec'), scope)
        self.assertTrue(process.stopped, 'newly created root must be stopped through its retained Popen handle')
        self.assertTrue(process.waited)
        self.assertEqual(process.terminated_handles, [process._handle])
        self.assertFalse(scope['failure']['complete']); self.assertTrue(scope['failure']['ownershipUncertain'])
        self.assertTrue(scope['failure']['rootStopped'])
        self.assertEqual(scope['failure']['unprovenSubtreeState'], 'unknown-not-enumerated')

    def test_startup_cleanup_waits_even_when_terminate_fails(self):
        import subprocess
        class Process:
            def __init__(self): self.waited = False
            def poll(self): return None
            def terminate(self): raise PermissionError('fixture')
            def wait(self, timeout): self.waited = True; raise subprocess.TimeoutExpired('fixture', timeout)
        process = Process(); result = stop_created_root(process)
        self.assertTrue(process.waited); self.assertFalse(result['rootStopped'])
        self.assertEqual([error['phase'] for error in result['cleanupErrors']], ['terminate', 'wait'])

    def test_startup_already_exited_root_only_waits(self):
        class Process:
            def poll(self): return 0
            def terminate(self): raise AssertionError('must not terminate exited root')
            def wait(self, timeout): return 0
        result = stop_created_root(Process())
        self.assertTrue(result['rootStopped']); self.assertFalse(result['rootTerminationAttempted'])

    def test_old_children_of_reused_root_are_not_owned(self):
        backend, owner = setup({90172: (42, 134361892980085190, 'pwsh.exe'), 156104: (90172, 134361890014754340, 'VBCSCompiler.exe'), 126104: (156104, 134361890015097250, 'conhost.exe')})
        self.assertEqual(set(owner.observe(backend.table())), {(90172, 134361892980085190)})
        self.assertEqual({entry['pid'] for entry in owner.excluded.values()}, {156104, 126104})
        self.assertFalse(owner.uncertain)

    def test_legal_multilevel_and_same_handle_termination(self):
        backend, owner = setup(); live = owner.observe(backend.table())
        self.assertEqual(set(live), {(1, 100), (2, 110), (3, 120)})
        self.assertTrue(owner.terminate(live[(3, 120)]))
        self.assertEqual(backend.killed, backend.actions)
        self.assertIsNot(backend.killed[0], live[(3, 120)].handle)

    def test_root_pid_reuse(self):
        backend, owner = setup(); owner.observe(backend.table()); backend.rows[1] = (0, 200, 'root')
        self.assertEqual(owner.observe(backend.table()), {})
        self.assertFalse(owner.terminate(owner.root)); self.assertEqual(backend.killed, [])

    def test_child_pid_reuse_and_actual_parent_mismatch(self):
        backend, owner = setup(); live = owner.observe(backend.table()); backend.rows[2] = (1, 150, 'child')
        self.assertEqual(set(owner.observe(backend.table())), {(1, 100)})
        self.assertFalse(owner.terminate(live[(3, 120)])); self.assertEqual(backend.killed, [])

    def test_unknown_birth_and_cleanup_identity_change(self):
        backend, owner = setup({1: (0, 100, 'root'), 2: (1, None, 'child')})
        self.assertEqual(set(owner.observe(backend.table())), {(1, 100)}); self.assertTrue(owner.uncertain)
        backend, owner = setup(); live = owner.observe(backend.table())
        backend.handles[live[(3, 120)].handle][1] = 999
        self.assertFalse(owner.terminate(live[(3, 120)])); self.assertEqual(backend.killed, [])

    def test_proved_orphan_retained_first_seen_orphan_rejected(self):
        backend, owner = setup(); live = owner.observe(backend.table()); del backend.rows[2]
        self.assertIn((3, 120), owner.observe(backend.table()))
        backend.rows[4] = (2, 130, 'new-orphan')
        self.assertNotIn((4, 130), owner.observe(backend.table())); self.assertTrue(owner.uncertain)

    def test_root_birth_unavailable_refuses_monitoring(self):
        with self.assertRaisesRegex(RuntimeError, 'root creation time unavailable'):
            setup({1: (0, None, 'root')})

    def test_unattested_utc_lifetime_window_is_not_orphan_action_authority(self):
        # Independent observations: parent UTC100..120, child UTC110. They fit
        # both a genuine child and an old orphan created before PID reuse plus
        # a clock rollback before monitoring. The retained CURRENT handle does
        # not attest the earlier PID/clock history; no system clock is changed.
        backend, owner = setup({1: (0, 100, 'root'), 2: (1, 110, 'first-seen-orphan')})
        parent_birth, parent_exit, child_birth = 100, 120, 110
        self.assertTrue(parent_birth <= child_birth <= parent_exit)
        backend.handles[owner.root.handle][2] = False
        del backend.rows[1]
        candidate = Instance(2, 110, owner.root.key, 'first-seen-orphan', backend.open(2))
        self.assertNotIn(candidate.key, owner.observe(backend.table()))
        self.assertTrue(owner.uncertain)
        self.assertFalse(owner.terminate(candidate))
        self.assertNotIn(candidate.key, owner.observe(backend.table()), 'reobservation must not wash an unknown instance into ownership')
        self.assertEqual(backend.actions, [])
        self.assertEqual(backend.killed, [])

    def test_sample_uses_retained_verified_handle(self):
        backend, owner = setup(); live = owner.observe(backend.table())
        self.assertEqual(owner.sample(live[(2, 110)])['private'], 10)
        backend.handles[live[(2, 110)].handle][1] = None
        self.assertIsNone(owner.sample(live[(2, 110)]))

    def test_cleanup_target_pid_reused(self):
        backend, owner = setup(); live = owner.observe(backend.table())
        backend.rows[3] = (2, 999, 'vctip.exe')
        self.assertFalse(owner.terminate(live[(3, 120)])); self.assertEqual(backend.killed, [])

    def test_wrapper_binding_detects_loaded_base_change(self):
        import tempfile
        from pathlib import Path
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder, 'base.py'); wrapper = Path(folder, 'wrapper.py')
            base.write_text('pass\n', encoding='utf-8')
            wrapper.write_text("source=Path('" + base.as_posix() + "').read_text(encoding='utf-8')\n", encoding='utf-8')
            before = source_hashes(wrapper)
            self.assertIn(str(base.resolve()), before)
            base.write_text('changed=True\n', encoding='utf-8')
            self.assertNotEqual(before, source_hashes(wrapper))

    def test_same_key_forged_instance_is_not_action_authority(self):
        backend, owner = setup(); live = owner.observe(backend.table()); item = live[(3, 120)]
        forged = Instance(item.pid, item.birth, item.parent, item.name, backend.open(item.pid))
        self.assertFalse(owner.terminate(forged)); self.assertEqual(backend.actions, []); self.assertEqual(backend.killed, [])

    def test_action_handle_rechecks_birth_after_pid_race(self):
        backend, owner = setup(); live = owner.observe(backend.table()); original = backend.open_action
        def changed(pid):
            handle = original(pid); backend.handles[handle][1] = 999; return handle
        backend.open_action = changed
        self.assertFalse(owner.terminate(live[(3, 120)])); self.assertEqual(backend.killed, [])

    def test_windows_candidates_request_no_terminate_right(self):
        class Call:
            def __init__(self, result): self.result = result; self.calls = []
            def __call__(self, *args): self.calls.append(args); return self.result
        class Kernel: pass
        kernel = Kernel(); kernel.OpenProcess = Call(123); kernel.WaitForSingleObject = Call(258); kernel.TerminateProcess = Call(True)
        backend = WindowsBackend(kernel, None, None, lambda: {})
        backend.open(7); backend.open_action(7)
        self.assertEqual(kernel.OpenProcess.calls[0][0] & 1, 0)
        self.assertEqual(kernel.OpenProcess.calls[1][0] & 1, 1)

if __name__ == '__main__':
    unittest.main()
