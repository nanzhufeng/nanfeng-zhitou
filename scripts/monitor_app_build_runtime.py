"""App build lifecycle using the one canonical instance-ownership algorithm."""
import ast
from pathlib import Path
from monitor_process_ownership import Ownership, WindowsBackend, stop_created_root, source_hashes
from windows_job_launcher import WindowsJobProcess,JobLaunchFailure

RESOURCE_SOURCE=Path('.runtime/android-identity-qa/m3-so-01a1296a-monitor.py')

def load_resource_api(path=RESOURCE_SOURCE):
    """Select known declarations by names, never line offsets or entry code."""
    tree=ast.parse(Path(path).read_text(encoding='utf-8'))
    names={'Memory','ProcessEntry','Counters','Performance','utc','free','processes','global_commit'}
    def root_name(target):
        while isinstance(target,ast.Attribute):target=target.value
        return target.id if isinstance(target,ast.Name) else None
    nodes=[]
    for node in tree.body:
        if isinstance(node,ast.Import):nodes.append(node)
        elif isinstance(node,ast.ImportFrom) and node.module=='datetime':nodes.append(node)
        elif isinstance(node,(ast.ClassDef,ast.FunctionDef)) and node.name in names:nodes.append(node)
        elif isinstance(node,ast.Assign) and all(root_name(t) in {'kernel','psapi'} for t in node.targets):nodes.append(node)
    api={}
    exec(compile(ast.Module(body=nodes,type_ignores=[]),str(path),'exec'),api)
    if not names.union({'kernel','psapi'}).issubset(api):raise RuntimeError('resource declarations missing')
    return api

def dependency_hashes(paths):
    result={}
    for path in [*paths,Path(__file__),Path(__file__).with_name('windows_job_launcher.py'),RESOURCE_SOURCE]:result.update(source_hashes(path))
    return result

class StartupFailure(RuntimeError):
    def __init__(self,cleanup):
        super().__init__('root-creation-unavailable');self.cleanup=cleanup

def start_created_monitor(proc,api,backend=None):
    try:
        backend=backend or WindowsBackend(api['kernel'],api['psapi'],api['Counters'],api['processes'])
        return AppBuildMonitor(proc,api,backend)
    except Exception:
        # Original Popen only; never enumerate or act on an unproved subtree.
        cleanup=stop_created_root(proc)
        cleanup['win32Failures']=list(getattr(backend,'errors',{}).values())
        if hasattr(proc,'close'):
            try:proc.close()
            except Exception as error:cleanup['cleanupErrors'].append({'phase':'close','errorType':type(error).__name__})
        raise StartupFailure(cleanup)

class AppBuildMonitor:
    def __init__(self,proc,api,backend=None):
        self.proc,self.api=proc,api
        backend=backend or WindowsBackend(api['kernel'],api['psapi'],api['Counters'],api['processes'])
        self.ownership=Ownership(backend,proc.pid,proc._handle,job_handle=getattr(proc,'job_handle',None))
        self.peaks={};self.samples=[]

    def sample(self):
        live=self.ownership.observe(self.ownership.backend.table())
        total=0;instances=[]
        for item in live.values():
            value=self.ownership.sample(item)
            if value is None:
                if not self.ownership.normally_exited(item):self.ownership.uncertain=True
                continue
            total+=value['private'];key=str(item.pid)+':'+str(item.birth)
            self.peaks[key]={'pid':item.pid,'creationTicks':item.birth,'name':item.name,'privatePeakBytes':max(self.peaks.get(key,{}).get('privatePeakBytes',0),value['private']),'observedPeakCommitBytes':max(self.peaks.get(key,{}).get('observedPeakCommitBytes',0),value['peakCommit'])}
            instances.append({'pid':item.pid,'creationTicks':item.birth,'parentInstance':item.parent,'privateBytes':value['private'],'observedPeakCommitBytes':value['peakCommit']})
        row={'utc':self.api['utc'](),'ownedPrivateBytes':total,'instances':instances,'global':self.api['global_commit']()}
        self.samples.append(row);return row

    def finish(self,stop=False):
        errors=[];cleaned=[];code=None
        try:
            live=self.ownership.observe(self.ownership.backend.table())
            for item in sorted(live.values(),key=lambda x:x.birth,reverse=True):
                if stop or item.key!=self.ownership.root.key and item.name.lower()=='vctip.exe':
                    if self.ownership.terminate(item):
                        terminal=self.ownership.wait_terminal(item,3)
                        cleaned.append({'pid':item.pid,'creationTicks':item.birth,'waitedOriginalHandle':True,'terminal':terminal})
                        if not terminal:errors.append('instance-terminal-unconfirmed')
                    else:errors.append('instance-not-safely-stopped')
            try:code=self.proc.wait(timeout=3)
            except Exception as error:errors.append(type(error).__name__)
            remaining=self.ownership.observe(self.ownership.backend.table())
            return {'exitCode':code,'ownershipInstanceBound':True,'ownershipAuthority':self.ownership.authority,'rootInstance':{'pid':self.ownership.root.pid,'creationTicks':self.ownership.root.birth},'ownershipUncertain':self.ownership.uncertain,'ownResidualPids':[x.pid for x in remaining.values()],'ownResidualInstances':[{'pid':x.pid,'creationTicks':x.birth} for x in remaining.values()],'excludedInstances':list(self.ownership.excluded.values()),'win32Failures':list(getattr(self.ownership.backend,'errors',{}).values()),'cleanedInstances':cleaned,'cleanupErrors':errors,'complete':not errors and not remaining and not self.ownership.uncertain}
        finally:
            self.ownership.close()
            if hasattr(self.proc,'close'):self.proc.close()
