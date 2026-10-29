"""Pure launcher lifecycle contracts, no native calls or process starts."""
import unittest
from windows_job_launcher import WindowsJobProcess,JobLaunchFailure

class Api:
    def __init__(self,fail=None):self.calls=[];self.closed=[];self.code=None;self.fail=fail
    def step(self,s):
        self.calls.append(s)
        if self.fail==s:
            e=OSError(5,'fixture');e.stage=s;e.winerror=5;raise e
    def create_job(self):self.step('job');return 10
    def create_suspended(self,*args):self.step('create-suspended');self.arguments=args;return 11,12,100
    def assign(self,*a):self.step('assign')
    def member(self,*a):self.step('member');return True
    def resume(self,*a):self.step('resume')
    def close(self,h):self.closed.append(h)
    def poll(self,h):return self.code
    def wait(self,h,timeout,args):self.step('wait');self.code=0;return 0
    def terminate(self,h):self.step('terminate');self.code=1

class Launcher(unittest.TestCase):
    def test_suspended_assign_query_resume_and_single_owner_close(self):
        a=Api();env={'ONE':'fixture'};cmd=['exact','arg with spaces']
        p=WindowsJobProcess(cmd,cwd='original',env=env,stdout='out',stderr='err',api=a)
        self.assertEqual(a.calls,['job','create-suspended','assign','member','resume'])
        self.assertEqual(a.arguments[:3],(cmd,'original',env));self.assertEqual(a.arguments[4:6],('out','err'))
        p.wait(1);p.close();p.close();self.assertEqual(a.closed,[12,11,10])
        self.assertEqual(p.poll(),0)

    def test_every_startup_failure_reaps_only_original_root_and_closes_once(self):
        for stage in ['job','create-suspended','assign','member','resume']:
            with self.subTest(stage=stage):
                a=Api(stage)
                with self.assertRaises(JobLaunchFailure) as caught:WindowsJobProcess(['root'],api=a)
                self.assertEqual(caught.exception.win_error,5);self.assertTrue(caught.exception.cleanup['rootStopped'])
                self.assertEqual(caught.exception.cleanup['cleanupErrors'],[])
                self.assertEqual(len(a.closed),len(set(a.closed)))
                if stage in ['assign','member','resume']:self.assertIn('terminate',a.calls);self.assertIn('wait',a.calls)
                if stage!='resume':self.assertNotIn('resume',a.calls)

    def test_live_root_cannot_be_closed_without_reap(self):
        a=Api();p=WindowsJobProcess(['root'],api=a)
        with self.assertRaises(RuntimeError):p.close()
        p.terminate();p.wait(1);p.close();self.assertEqual(a.closed,[12,11,10])

if __name__=='__main__':unittest.main()
