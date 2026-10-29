"""Pure regression at the original App wrapper seam; no process actions."""
import ast
from pathlib import Path
import unittest
from test_monitor_process_ownership import Backend
from monitor_process_ownership import Ownership
from monitor_app_build_runtime import AppBuildMonitor,start_created_monitor,StartupFailure,load_resource_api,dependency_hashes

WRAPPER=Path('.runtime/android-identity-qa/m3-current-app-build-01a12996.py')

class WrapperOwnership(unittest.TestCase):
    def test_actual_old_pid_metadata_not_in_app_sample(self):
        # Independent original PID metadata: both old descendants predate root.
        rows={90172:(0,200,'pwsh'),156104:(90172,100,'VBCSCompiler'),126104:(156104,110,'conhost')}
        backend=Backend(rows);handle=backend.open(90172)
        ownership=Ownership(backend,90172,handle)
        class Monitor:
            def sample(self):
                live=ownership.observe(backend.table())
                return {'utc':'fixed','ownedPrivateBytes':sum(ownership.sample(x)['private'] for x in live.values()),'global':{}}
        samples=[]
        scope={'metrics_api':{'processes':backend.table,'counter':lambda pid:{'private':10},'utc':lambda:'fixed','global_commit':lambda:{}},'samples':samples,'peaks':{},'active_monitor':Monitor()}
        tree=ast.parse(WRAPPER.read_text(encoding='utf-8'))
        node=next(n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='sample_owned')
        exec(compile(ast.Module(body=[node],type_ignores=[]),str(WRAPPER),'exec'),scope)
        scope['sample_owned'](90172)
        self.assertEqual(samples[-1]['ownedPrivateBytes'],10,'old instances must not be charged to new App build')
        self.assertEqual(backend.actions,[])

    def test_legal_tree_sample_uses_canonical_handles(self):
        backend=Backend({1:(0,100,'root'),2:(1,110,'child'),3:(2,120,'compiler')})
        proc=type('Process',(),{'pid':1,'_handle':backend.open(1)})()
        monitor=AppBuildMonitor(proc,{'utc':lambda:'fixed','global_commit':lambda:{}},backend)
        row=monitor.sample()
        self.assertEqual(row['ownedPrivateBytes'],30)
        self.assertEqual({(x['pid'],x['creationTicks']) for x in row['instances']},{(1,100),(2,110),(3,120)})
        self.assertEqual(backend.actions,[])

    def test_pid_reuse_not_sampled(self):
        backend=Backend({1:(0,100,'root'),2:(1,110,'child')})
        proc=type('Process',(),{'pid':1,'_handle':backend.open(1)})()
        monitor=AppBuildMonitor(proc,{'utc':lambda:'fixed','global_commit':lambda:{}},backend)
        monitor.sample();backend.rows[2]=(1,200,'replacement')
        self.assertEqual(monitor.sample()['ownedPrivateBytes'],10)
        self.assertEqual(backend.actions,[])

    def test_cleanup_action_handle_race_is_denied(self):
        class Race(Backend):
            def open_action(self,pid):
                handle=super().open_action(pid);self.handles[handle][1]+=999;return handle
        backend=Race({1:(0,100,'root'),2:(1,110,'vctip.exe')})
        class Process:
            pid=1
            _handle=backend.open(1)
            def wait(self,timeout):return 0
        monitor=AppBuildMonitor(Process(),{'utc':lambda:'fixed','global_commit':lambda:{}},backend)
        monitor.sample();result=monitor.finish(False)
        self.assertFalse(result['complete']);self.assertEqual(backend.killed,[])
        self.assertIn('instance-not-safely-stopped',result['cleanupErrors'])

    def test_creation_failure_uses_only_original_popen(self):
        class Unknown(Backend):
            def birth(self,handle):return None
        backend=Unknown({1:(0,100,'root')})
        class Process:
            pid=1
            _handle=backend.open(1)
            def __init__(self):self.stopped=False;self.waited=False
            def poll(self):return 1 if self.stopped else None
            def terminate(self):self.stopped=True
            def wait(self,timeout):self.waited=True;return self.poll()
        proc=Process()
        with self.assertRaises(StartupFailure) as caught:start_created_monitor(proc,{},backend)
        self.assertTrue(proc.stopped and proc.waited)
        self.assertTrue(caught.exception.cleanup['rootStopped'])
        self.assertEqual(backend.actions,[]);self.assertEqual(backend.killed,[])

    def test_named_resource_loader_ignores_line_offsets_and_monitor_entry(self):
        # Loading definitions must not execute any native monitor target entry.
        api=load_resource_api()
        self.assertTrue(all(k in api for k in ['free','kernel','psapi','Counters','processes']))
        self.assertNotIn('receipt',api);self.assertNotIn('tag',api)

    def test_build_cleanup_has_no_pid_tree_action(self):
        base=Path('.runtime/android-identity-qa/m3-bound-qa-build.py').read_text(encoding='utf-8')
        self.assertNotIn('taskkill',base)
        self.assertNotIn('range(17,24)',WRAPPER.read_text(encoding='utf-8'))
        hashes=dependency_hashes([WRAPPER,Path('.runtime/android-identity-qa/m3-bound-qa-build.py')])
        self.assertIn(str(Path('scripts/monitor_process_ownership.py').resolve()),hashes)
        self.assertIn(str(Path('scripts/monitor_app_build_runtime.py').resolve()),hashes)

    def test_finish_waits_each_original_query_handle_before_close(self):
        class Async(Backend):
            def __init__(self,rows):super().__init__(rows);self.waited=[];self.pending=set()
            def terminate(self,handle):self.pending.add(self.handles[handle][0]);return True
            def wait(self,handle,timeout):
                pid=self.handles[handle][0];self.waited.append(pid)
                if pid in self.pending:
                    for h,row in self.handles.items():
                        if row[0]==pid:row[2]=False
                return not self.alive(handle)
        b=Async({1:(0,100,'root'),2:(1,110,'vctip.exe')})
        class Process:
            pid=1
            _handle=b.open(1)
            def wait(self,timeout):b.wait(self._handle,timeout);return 0
            def close(self):self.closed_after_child_wait=2 in b.waited
        p=Process();m=AppBuildMonitor(p,{'utc':lambda:'fixed','global_commit':lambda:{}},b)
        m.sample();result=m.finish(True)
        self.assertTrue(result['complete'],'accepted termination must wait for each exact retained process HANDLE to reach terminal')
        self.assertTrue(p.closed_after_child_wait)
        self.assertEqual(result['ownResidualPids'],[])

class JobNormalExitSample(unittest.TestCase):
    def test_proved_handle_normal_exit_between_observe_and_resource_sample(self):
        from test_monitor_job_ownership import JobBackend
        class ExitAtResource(JobBackend):
            def counter(self,h):
                if self.handles[h][0]==2:
                    self.handles[h][2]=False;return None
                return super().counter(h)
        b=ExitAtResource({1:(0,100,'root'),2:(1,110,'short-child')})
        class Process:
            pid=1;job_handle=99;_handle=b.open(1)
        monitor=AppBuildMonitor(Process(),{'utc':lambda:'fixed','global_commit':lambda:{}},b)
        row=monitor.sample()
        self.assertEqual([i['pid'] for i in row['instances']],[1])
        self.assertFalse(monitor.ownership.uncertain)
        self.assertEqual(b.actions,[])

if __name__=='__main__':unittest.main()
