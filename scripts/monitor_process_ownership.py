"""Instance-bound Windows monitor ownership. Import has no process side effects."""
from dataclasses import dataclass

def stop_created_root(proc, timeout=3):
    """Only the Popen we just created: terminate/wait use its original handle.

    This narrow startup-failure authority does not prove process-tree ownership.
    Never opens a PID, enumerates descendants, or validates a run as complete.
    """
    result = {'cleanupAttempted': True, 'rootTerminationAttempted': False,
              'rootWaitCompleted': False, 'rootStopped': False, 'exitCode': None,
              'unprovenSubtreeState': 'unknown-not-enumerated', 'cleanupErrors': []}
    try:
        if proc.poll() is None:
            result['rootTerminationAttempted'] = True
            proc.terminate()
    except Exception as error:
        result['cleanupErrors'].append({'phase': 'terminate', 'errorType': type(error).__name__})
    finally:
        try:
            result['exitCode'] = proc.wait(timeout=timeout)
            result['rootWaitCompleted'] = True
            result['rootStopped'] = result['exitCode'] is not None
        except Exception as error:
            result['cleanupErrors'].append({'phase': 'wait', 'errorType': type(error).__name__})
    return result

def source_hashes(entry):
    """Bind the actual literal wrapper loading chain and this canonical module."""
    from pathlib import Path
    import hashlib, re
    pending = [Path(entry).resolve(), Path(__file__).resolve()]
    result = {}
    while pending:
        path = pending.pop()
        if str(path) in result:
            continue
        raw = path.read_bytes()
        result[str(path)] = hashlib.sha256(raw).hexdigest()
        for name in re.findall(r"Path\('([^']+\.py)'\)\.read_text", raw.decode('utf-8')):
            pending.append(Path(name).resolve())
    return result

@dataclass(frozen=True)
class Instance:
    pid: int
    birth: int
    parent: tuple | None
    name: str
    handle: object

    @property
    def key(self):
        return self.pid, self.birth

class Ownership:
    def __init__(self, backend, root_pid, root_handle, job_handle=None):
        self.backend = backend
        self.job_handle = job_handle
        self.authority = 'kernel-job' if job_handle is not None else 'parent-instance'
        self.job_denied = set()
        self.closed = False
        if job_handle is not None and (not job_handle or backend.in_job(root_handle, job_handle) is not True):
            raise RuntimeError('specific root Job membership unavailable')
        birth = backend.birth(root_handle)
        if birth is None:
            raise RuntimeError('root creation time unavailable')
        self.root = Instance(root_pid, birth, None, 'root', root_handle)
        self.known = {self.root.key: self.root}
        self.excluded = {}
        self.uncertain = False

    def reject(self, pid, birth, reason):
        self.excluded[(pid, birth, reason)] = {'pid': pid, 'creationTicks': birth, 'reason': reason}
        if reason in ('creation-unavailable', 'handle-unavailable'):
            self.uncertain = True

    def observe(self, table):
        if self.job_handle is not None:
            return self._observe_job(table)
        backend = self.backend
        current = {}
        # ParentPID is only a candidate filter; all existing instance checks
        # below remain authoritative. Include known parents/orphans as seeds.
        candidates = {item.pid for item in self.known.values()}
        changed = True
        while changed:
            next_ids = {pid for pid, (parent, _) in table.items() if parent in candidates}
            changed = not next_ids.issubset(candidates)
            candidates.update(next_ids)
        for pid in candidates.intersection(table):
            parent, name = table[pid]
            handle = backend.open(pid)
            if handle is None:
                current[pid] = (parent, name, None, None)
            else:
                current[pid] = (parent, name, backend.birth(handle), handle)
        try:
            live = {}
            # Proved orphans can survive an exited parent; an observed replacement
            # of that parent is never interpreted as the original parent instance.
            def proved(item, visiting):
                row = current.get(item.pid)
                if row and row[2] is None:
                    self.reject(item.pid, None, 'creation-unavailable')
                if not row or row[2] != item.birth:
                    return False
                checked_birth = backend.birth(item.handle)
                if checked_birth is None:
                    self.reject(item.pid, None, 'creation-unavailable')
                if checked_birth != item.birth or not backend.alive(item.handle):
                    return False
                if item.parent is None:
                    return item.key == self.root.key
                if row[0] != item.parent[0] or item.key in visiting:
                    return False
                parent_row = current.get(item.parent[0])
                if parent_row and parent_row[2] != item.parent[1]:
                    self.reject(item.pid, item.birth, 'parent-instance-changed')
                    return False
                parent = self.known[item.parent]
                return parent_row is None or (backend.birth(parent.handle) == parent.birth and not backend.alive(parent.handle)) or proved(parent, visiting | {item.key})
            for key, item in self.known.items():
                if proved(item, set()):
                    live[key] = item
                elif item.pid in current:
                    self.reject(item.pid, current[item.pid][2], 'known-instance-not-proved')
            changed = True
            while changed:
                changed = False
                parents = {item.pid: item for item in live.values()}
                for pid, (ppid, name, birth, handle) in current.items():
                    if any(key[0] == pid for key in live):
                        continue
                    parent = parents.get(ppid)
                    if parent is None:
                        continue
                    if birth is None or handle is None:
                        self.reject(pid, birth, 'creation-unavailable' if handle else 'handle-unavailable')
                        continue
                    if birth < parent.birth:
                        self.reject(pid, birth, 'child-predates-parent')
                        continue
                    if backend.birth(handle) != birth or not backend.alive(handle):
                        self.reject(pid, birth, 'child-instance-not-live')
                        continue
                    if any(key[0] == pid for key in self.known):
                        self.reject(pid, birth, 'pid-reused')
                        continue
                    # Revalidate the actual parent handle, not a PID/name pair.
                    if backend.birth(parent.handle) != parent.birth or not backend.alive(parent.handle):
                        self.reject(pid, birth, 'parent-not-live')
                        continue
                    item = Instance(pid, birth, parent.key, name, handle)
                    self.known[item.key] = live[item.key] = item
                    current[pid] = (ppid, name, birth, None)  # transfer handle
                    changed = True
            # First-seen orphan with a formerly proved parent cannot establish a
            # birth relationship retrospectively. Record and do not operate it.
            known_pids = {key[0] for key in self.known}
            for pid, (parent, name, birth, handle) in current.items():
                if parent in known_pids and not any(key[0] == pid for key in live) and not any(key[0] == pid for key in self.known):
                    self.reject(pid, birth, 'unproved-child-or-orphan')
                    if not any(entry['pid'] == pid and entry['reason'] == 'child-predates-parent' for entry in self.excluded.values()):
                        self.uncertain = True
            rejected_pids = {entry['pid'] for entry in self.excluded.values()}
            for _ in range(len(current)):
                children = {pid for pid, row in current.items() if row[0] in rejected_pids and pid not in rejected_pids and not any(key[0] == pid for key in live)}
                if not children:
                    break
                for pid in children:
                    self.reject(pid, current[pid][2], 'unowned-parent')
                rejected_pids |= children
            return live
        finally:
            for parent, name, birth, handle in current.values():
                if handle is not None:
                    backend.close(handle)

    def _job_proved(self, item, previously_proved=False):
        if item.key in self.job_denied:
            return False
        birth = self.backend.birth(item.handle)
        alive = self._job_alive(item.handle) if birth == item.birth else None
        # Only a proof on this very same retained Instance/HANDLE can distinguish
        # exact normal termination from an unproved or failed candidate check.
        # A first candidate still needs both admission checks; this returns false
        # and never admits, samples, or acts on the terminated candidate.
        if (birth == item.birth and alive is False
                and (previously_proved or self.known.get(item.key) is item)):
            return False
        if (birth != item.birth or alive is not True
                or self.backend.in_job(item.handle, self.job_handle) is not True):
            self.job_denied.add(item.key)
            self.reject(item.pid, item.birth, 'job-instance-not-proved')
            self.uncertain = True
            return False
        return True

    def _job_alive(self, handle):
        # Legacy backends retain their old bool interface. Native Job mode uses
        # a tri-state: WAIT_FAILED must never be interpreted as a normal exit.
        query = getattr(self.backend, 'alive_state', self.backend.alive)
        return query(handle)

    def _observe_job(self, table):
        backend = self.backend
        candidates = backend.job_pids(self.job_handle)
        if candidates is None:
            self.uncertain = True
            self.job_denied.update(self.known)
            return {}
        live = {}
        for item in self.known.values():
            # A normally exited instance is not a live candidate; membership or
            # identity loss on a still-live original handle is a sticky denial.
            if backend.birth(item.handle) == item.birth and self._job_alive(item.handle) is False:
                continue
            if self._job_proved(item):live[item.key] = item
        known_pids = {item.pid for item in self.known.values()}
        denied_pids = {entry['pid'] for entry in self.excluded.values()}
        for pid in set(candidates):
            if pid in known_pids:
                # Retained instance handle pins identity; never replace it.
                continue
            if pid in denied_pids:
                self.uncertain = True
                continue
            handle = backend.open(pid)
            try:
                birth = backend.birth(handle) if handle is not None else None
                name = table.get(pid, (None, 'job-member'))[1]
                item = Instance(pid, birth, None, name, handle)
                if handle is None or birth is None:
                    self.reject(pid, birth, 'creation-unavailable' if handle else 'handle-unavailable')
                    self.uncertain = True
                    continue
                if not self._job_proved(item):continue
                # Recheck the very same original query handle at admission.
                if not self._job_proved(item, previously_proved=True):continue
                self.known[item.key] = live[item.key] = item
                handle = None
            finally:
                if handle is not None:backend.close(handle)
        return live

    def sample(self, item):
        if self.job_handle is not None and (self.known.get(item.key) is not item or not self._job_proved(item)):
            return None
        if self.job_handle is None and (self.backend.birth(item.handle) != item.birth or not self.backend.alive(item.handle)):
            return None
        value = self.backend.counter(item.handle)
        if self.job_handle is not None and value is None and not self.normally_exited(item):
            self.job_denied.add(item.key);self.uncertain = True
        return value

    def normally_exited(self, item):
        """Exact normal terminal state of an admitted original HANDLE only."""
        return (self.job_handle is not None and self.known.get(item.key) is item
                and item.key not in self.job_denied
                and self.backend.birth(item.handle) == item.birth
                and self._job_alive(item.handle) is False
                and self.backend.birth(item.handle) == item.birth)

    def terminate(self, item):
        if self.known.get(item.key) is not item:
            return False
        if item.key not in self.observe(self.backend.table()):
            return False
        if self.job_handle is not None and not self._job_proved(item):
            return False
        if self.job_handle is None and (self.backend.birth(item.handle) != item.birth or not self.backend.alive(item.handle)):
            return False
        # Popen's retained root handle already carries action authority. Child
        # candidates retain query-only handles; elevate only a proved instance,
        # then compare birth and act on that exact action handle, never /PID /T.
        action = item.handle if item.key == self.root.key else self.backend.open_action(item.pid)
        if action is None:
            if self.job_handle is not None:self.job_denied.add(item.key);self.uncertain = True
            return False
        try:
            alive = self._job_alive(action) if self.job_handle is not None else self.backend.alive(action)
            if self.backend.birth(action) != item.birth or alive is not True:
                if self.job_handle is not None:self.job_denied.add(item.key);self.uncertain = True
                return False
            if self.job_handle is not None and (not self._job_proved(item)
                    or self.backend.in_job(action, self.job_handle) is not True):
                self.job_denied.add(item.key)
                self.uncertain = True
                return False
            if self.job_handle is not None and (self.backend.birth(action) != item.birth
                    or self._job_alive(action) is not True
                    or self.backend.in_job(action, self.job_handle) is not True):
                self.job_denied.add(item.key);self.uncertain = True
                return False
            return self.backend.terminate(action)
        finally:
            if action is not item.handle:
                self.backend.close(action)

    def wait_terminal(self, item, timeout=3):
        """Wait only the retained, admitted instance HANDLE; no PID reopen."""
        if self.known.get(item.key) is not item or self.backend.birth(item.handle) != item.birth:
            self.uncertain = True
            return False
        waiter = getattr(self.backend, 'wait', None)
        result = waiter(item.handle, timeout) if waiter else self.backend.alive(item.handle) is False
        state = self._job_alive(item.handle) if self.job_handle is not None else self.backend.alive(item.handle)
        if result is not True or state is not False or self.backend.birth(item.handle) != item.birth:
            self.uncertain = True
            if self.job_handle is not None:self.job_denied.add(item.key)
            return False
        return True

    def close(self):
        if self.closed:return
        self.closed = True
        for item in self.known.values():
            if item.key != self.root.key:
                self.backend.close(item.handle)

class WindowsBackend:
    def __init__(self, kernel, psapi, counters, table):
        import ctypes
        import ctypes.wintypes as W
        self.ctypes, self.W = ctypes, W
        self.kernel, self.psapi, self.counters, self.table = kernel, psapi, counters, table
        self.errors = {}
        self.handle_pids = {}
        kernel.WaitForSingleObject.argtypes = [W.HANDLE, W.DWORD]
        kernel.WaitForSingleObject.restype = W.DWORD
        kernel.TerminateProcess.argtypes = [W.HANDLE, W.UINT]
        kernel.TerminateProcess.restype = W.BOOL
        if hasattr(kernel, 'IsProcessInJob'):
            kernel.IsProcessInJob.argtypes = [W.HANDLE, W.HANDLE, ctypes.POINTER(W.BOOL)]
            kernel.IsProcessInJob.restype = W.BOOL
            kernel.QueryInformationJobObject.argtypes = [W.HANDLE, W.INT, W.LPVOID, W.DWORD, ctypes.POINTER(W.DWORD)]
            kernel.QueryInformationJobObject.restype = W.BOOL

    def in_job(self, handle, job_handle):
        # NULL queries any Job and never establishes this monitor's authority.
        if not job_handle:return None
        value = self.W.BOOL()
        self.ctypes.set_last_error(0)
        if not self.kernel.IsProcessInJob(handle, job_handle, self.ctypes.byref(value)):
            self._error('IsProcessInJob', self.handle_pids.get(int(handle)))
            return None
        return bool(value.value)

    def job_pids(self, job_handle):
        if not job_handle:return None
        # A bounded active PID list is ONLY a candidate source, never proof.
        for capacity in (256, 4096, 16384):
            class Pids(self.ctypes.Structure):
                _fields_ = [('assigned', self.W.DWORD), ('listed', self.W.DWORD),
                            ('pids', self.ctypes.c_size_t * capacity)]
            value = Pids();size = self.W.DWORD()
            self.ctypes.set_last_error(0)
            ok = self.kernel.QueryInformationJobObject(job_handle, 3, self.ctypes.byref(value), self.ctypes.sizeof(value), self.ctypes.byref(size))
            if ok and value.assigned == value.listed and value.listed <= capacity:
                return list(value.pids[:value.listed])
            if not ok and self.ctypes.get_last_error() not in (122, 234):break
        self._error('QueryInformationJobObject.incomplete')
        return None

    def open(self, pid):
        return self._open(pid, 0x101000, 'OpenProcess.identity')

    def open_action(self, pid):
        return self._open(pid, 0x101001, 'OpenProcess.action')

    def _error(self, stage, pid=None, access=None):
        error = self.ctypes.get_last_error()
        key = (stage, pid, access, error)
        if key not in self.errors and len(self.errors) >= 256:
            return
        value = self.errors.setdefault(key, {'stage':stage,'pid':pid,'accessMask':access,'winError':error,'count':0})
        value['count'] += 1

    def _open(self, pid, access, stage):
        self.ctypes.set_last_error(0)
        handle = self.kernel.OpenProcess(access, False, pid) or None
        if handle is None:self._error(stage, pid, access)
        else:self.handle_pids[int(handle)] = pid
        return handle

    def birth(self, handle):
        values = [self.W.FILETIME() for _ in range(4)]
        self.ctypes.set_last_error(0)
        if not self.kernel.GetProcessTimes(handle, *[self.ctypes.byref(v) for v in values]):
            self._error('GetProcessTimes', self.handle_pids.get(int(handle)))
            return None
        return (values[0].dwHighDateTime << 32) | values[0].dwLowDateTime

    def alive(self, handle):
        return self.alive_state(handle) is True

    def alive_state(self, handle):
        self.ctypes.set_last_error(0)
        result = self.kernel.WaitForSingleObject(handle, 0)
        if result == 258:return True
        if result == 0:return False
        self._error('WaitForSingleObject', self.handle_pids.get(int(handle)))
        return None

    def counter(self, handle):
        value = self.counters(); value.cb = self.ctypes.sizeof(value)
        self.ctypes.set_last_error(0)
        if not self.psapi.GetProcessMemoryInfo(handle, self.ctypes.byref(value), self.ctypes.sizeof(value)):
            self._error('GetProcessMemoryInfo', self.handle_pids.get(int(handle)))
            return None
        return {'private': int(value.private), 'peakCommit': int(value.peakCommit), 'rss': int(value.rss)}

    def wait(self, handle, timeout):
        self.ctypes.set_last_error(0)
        result = self.kernel.WaitForSingleObject(handle, max(0, int(timeout * 1000)))
        if result == 0:return True
        self._error('WaitForSingleObject.terminal', self.handle_pids.get(int(handle)))
        return False

    def terminate(self, handle):
        self.ctypes.set_last_error(0)
        result = bool(self.kernel.TerminateProcess(handle, 1))
        if not result:self._error('TerminateProcess', self.handle_pids.get(int(handle)))
        return result

    def close(self, handle):
        self.kernel.CloseHandle(handle)
        self.handle_pids.pop(int(handle), None)
