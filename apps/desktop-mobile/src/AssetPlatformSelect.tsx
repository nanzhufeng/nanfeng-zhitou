import {WorkspaceCloseButton} from './WorkspaceCloseButton';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useState} from 'react';
import {useAssetPlatformRange} from './AssetPlatformRangeContext';
import {assetPlatforms,platformNames,visiblePlatformSelection,type AssetPlatform} from './assetPlatformRange';
import {ResearchSelect} from './ResearchSelect';
import {AssetOptionIcon} from './AssetOptionIcon';
import {DropdownChevron} from './DropdownChevron';
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import {useMobileBack} from './mobileBack';
import './asset-platform-select.css';
export function AssetPlatformSelect({source,onSource}:{source:AssetPlatform;onSource?:(source:AssetPlatform)=>void}){
 const range=useAssetPlatformRange(),[manage,setManage]=useState(false),[error,setError]=useState('');
 const selected=visiblePlatformSelection(source,range.visible);
 useMobileBack(manage,()=>setManage(false),1200);
 return <><ResearchSelect popupOnly popupAction={{position:"start",label:"平台管理",icon:<WorkspaceIcon name="settings"/>,onClick:()=>{setError('');setManage(true)}}} label="资产平台" value={selected??''} onValueChange={value=>{if(assetPlatforms.includes(value as AssetPlatform))onSource?.(value as AssetPlatform)}} triggerContent={<span className="asset-platform-title">{selected?platformNames[selected]:'资产平台'}<DropdownChevron/></span>}>
 {range.visible.map(id=><option key={id} value={id}><span className="asset-option-label"><AssetOptionIcon kind={id}/>{platformNames[id]}</span></option>)}
 </ResearchSelect>{manage&&<WorkspaceConfirmDialog label="平台管理" title="平台管理" onCancel={()=>setManage(false)} headerAction={<WorkspaceCloseButton label="关闭平台管理" onClose={()=>setManage(false)}/>}>
 <div className="asset-platform-management">
 {assetPlatforms.map(id=><label key={id}><span className="asset-option-label"><AssetOptionIcon kind={id}/>{platformNames[id]}</span><input type="checkbox" aria-label={`显示${platformNames[id]}`} checked={range.visible.includes(id)} onChange={event=>{const next=event.target.checked?[...range.visible,id]:range.visible.filter(p=>p!==id);const result=range.setVisible(next);setError(result.error??'')}}/></label>)}
 {(error||range.error)&&<p role="alert">{error||range.error}</p>}
 {!range.visible.length&&<p role="status">尚未显示任何平台，总资产暂不统计。</p>}</div>
 </WorkspaceConfirmDialog>}</>;
}
