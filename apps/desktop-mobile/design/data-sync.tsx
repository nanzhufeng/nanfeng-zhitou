import {useEffect,useState} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SettingsPageLayout} from '../src/SettingsPageLayout';
import {DataSyncSettingsView} from '../src/DataSyncSettingsView';
import {SettingsSourceHostContext,SettingsSourcePortal} from '../src/SettingsSourcePortal';
import {SourceSettingsPanel} from '../src/SourceSettingsPanel';
function Preview(){const [detail,setDetail]=useState(false),[target,setTarget]=useState<HTMLDivElement|null>(null),[owner,setOwner]=useState(true),[calls,setCalls]=useState(0);const previewOnly=()=>undefined;const portal=location.search.includes('portal=1');useEffect(()=>{if(portal)(window as any).__sourcePortalQA={revoke:()=>setOwner(false),calls}},[portal,calls]);return <SettingsSourceHostContext.Provider value={{target}}><PreviewShell page="settings"><SettingsPageLayout title="数据与同步" backLabel={detail?'返回数据与同步':'返回设置'} onBack={()=>setDetail(false)}><div hidden={detail}><DataSyncSettingsView onResearch={previewOnly} onArchives={previewOnly} onFunds={previewOnly} onSourceDetails={()=>setDetail(true)} onBackup={previewOnly}/></div><div hidden={!detail} className="settings-source-detail"><div ref={setTarget}/></div>{portal&&owner&&<div hidden data-source-owner><SettingsSourcePortal><SourceSettingsPanel active unlocked={false} accounts={[]} files={[]} request={async()=>{setCalls(n=>n+1);throw Error('Locked layout fixture must not read')}}/></SettingsSourcePortal></div>}</SettingsPageLayout></PreviewShell></SettingsSourceHostContext.Provider>}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
