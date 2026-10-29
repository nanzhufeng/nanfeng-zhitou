"""Narrow identity-query regressions; every backend/API is synthetic."""
import unittest
from monitor_process_ownership import Ownership,WindowsBackend
from test_monitor_process_ownership import Backend

class IdentityQuery(unittest.TestCase):
    def test_unrelated_rows_are_not_opened(self):
        class Recording(Backend):
            def __init__(self,rows):super().__init__(rows);self.opened=[]
            def open(self,pid):self.opened.append(pid);return super().open(pid)
        backend=Recording({1:(0,100,'root'),2:(1,110,'child'),900:(0,10,'unrelated'),901:(900,20,'unrelated-child')})
        handle=backend.open(1);owner=Ownership(backend,1,handle);backend.opened=[]
        self.assertEqual(set(owner.observe(backend.table())),{(1,100),(2,110)})
        self.assertEqual(set(backend.opened),{1,2},'unrelated queries widen snapshot-to-open race window')

    def test_identity_query_does_not_require_vm_read(self):
        class Call:
            def __init__(self,fn):self.fn=fn;self.calls=[]
            def __call__(self,*args):self.calls.append(args);return self.fn(*args)
        class Kernel:pass
        kernel=Kernel();kernel.WaitForSingleObject=Call(lambda *a:258);kernel.TerminateProcess=Call(lambda *a:True)
        kernel.OpenProcess=Call(lambda access,*a:None if access&0x10 else 123)
        backend=WindowsBackend(kernel,None,None,lambda:{})
        self.assertEqual(backend.open(7),123,'identity must remain queryable when VM_READ is denied')
        mask=kernel.OpenProcess.calls[-1][0]
        self.assertEqual(mask,0x101000);self.assertEqual(mask&1,0)

    def test_failed_identity_query_records_real_return_stage_and_mask(self):
        import ctypes
        class Call:
            def __call__(self,*args):ctypes.set_last_error(5);return None
        class Kernel:pass
        kernel=Kernel();kernel.OpenProcess=Call();kernel.WaitForSingleObject=Call();kernel.TerminateProcess=Call()
        backend=WindowsBackend(kernel,None,None,lambda:{})
        self.assertIsNone(backend.open(7))
        self.assertEqual(list(backend.errors.values()),[{'stage':'OpenProcess.identity','pid':7,'accessMask':0x101000,'winError':5,'count':1}])
        self.assertEqual(kernel.OpenProcess.__class__,Call)

    def job_backend(self,fill):
        import ctypes
        class Call:
            def __init__(self,fn):self.fn=fn
            def __call__(self,*args):return self.fn(*args)
        class Kernel:pass
        kernel=Kernel();kernel.WaitForSingleObject=Call(lambda *a:0xffffffff)
        kernel.TerminateProcess=Call(lambda *a:True);kernel.IsProcessInJob=Call(lambda *a:True)
        kernel.QueryInformationJobObject=Call(fill)
        return WindowsBackend(kernel,None,None,lambda:{})

    def test_job_list_partial_count_is_not_complete_candidate_snapshot(self):
        import ctypes
        def partial(job,kind,ptr,size,out):
            counts=ctypes.cast(ptr,ctypes.POINTER(ctypes.c_ulong));counts[0]=2;counts[1]=1;return True
        b=self.job_backend(partial)
        self.assertIsNone(b.job_pids(99));self.assertIn('QueryInformationJobObject.incomplete',[x['stage'] for x in b.errors.values()])

    def test_wait_failed_native_state_is_unknown_not_terminal(self):
        b=self.job_backend(lambda *a:False)
        self.assertIsNone(b.alive_state(42));self.assertFalse(b.alive(42))
        self.assertIn('WaitForSingleObject',[x['stage'] for x in b.errors.values()])

if __name__=='__main__':unittest.main()
