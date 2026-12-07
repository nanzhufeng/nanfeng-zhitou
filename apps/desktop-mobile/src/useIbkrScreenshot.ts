import {writeAssetDisplay} from './assetDisplayUpdates';
import {useContext,useEffect,useRef,useState} from 'react';
import {AssetDisplaySession} from './AssetDisplaySession';
import type {LedgerResponse} from './Ledger';
import {sameIbkr,validateIbkrScreenshot,prepareIbkrImport,type IbkrRecord,type IbkrScreenshot} from './ibkrScreenshot';
import {chooseIbkrFile,ibkrFileReady,takeIbkrFile} from './ibkrFileSelection';
type Read=(operation:Record<string,unknown>)=>Promise<LedgerResponse>;
export function useIbkrScreenshot(scope:string,owner:string,account:string,request?:Read){
 const cache=useContext(AssetDisplaySession),key=`ibkr-screenshot:${scope}:${account}`;
 const [record,setRecord]=useState<{key:string;value:IbkrRecord}|null>(()=>cache?.get(key) as {key:string;value:IbkrRecord}??null);
 const [draft,setDraft]=useState<{key:string;value:IbkrScreenshot}|null>(null),[error,setError]=useState(''),[busy,setBusy]=useState(false),[revision,setRevision]=useState(0);const epoch=useRef(0),ref=useRef(request);ref.current=request;
 useEffect(()=>{const ticket=++epoch.current;setRecord(cache?.get(key) as {key:string;value:IbkrRecord}??null);setDraft(null);setError('');setBusy(false);
  if(request&&account)void request({action:'ibkr_screenshot_read',account}).then(r=>{if(ticket!==epoch.current)return;if(r.ibkr_screenshot){validateIbkrScreenshot(r.ibkr_screenshot.snapshot,account);const next={key,value:r.ibkr_screenshot};writeAssetDisplay(cache,key,next);setRecord(next)}}).catch(()=>{if(ticket===epoch.current)setError('持仓资料更新失败，已保留上次内容。')});return()=>{epoch.current++};
 },[key,!!request,revision,cache]);
 useEffect(()=>{const consume=async()=>{if(!owner||!account||!request)return;const file=takeIbkrFile(owner);if(!file)return;const ticket=epoch.current;try{if(file.size>131072)throw Error('资产资料文件过大');const json=JSON.parse(await file.text());const previous=json.format==='ibkr-account-summary-v1'||json.principal===undefined?(await request({action:'ibkr_screenshot_read',account})).ibkr_screenshot?.snapshot:undefined;const value=prepareIbkrImport(json,account,previous);if(ticket===epoch.current){setDraft({key,value});setError('')}}catch(e){if(ticket===epoch.current)setError(e instanceof Error?e.message:'资料读取失败')}};void consume();window.addEventListener(ibkrFileReady,consume);return()=>window.removeEventListener(ibkrFileReady,consume)},[key,owner,!!request]);
 const candidate=draft?.key===key?draft.value:null;
 async function save(){if(!candidate||!ref.current||busy)return;const ticket=++epoch.current,transport=ref.current;setBusy(true);setError('');try{await transport({action:'ibkr_screenshot_save',snapshot:candidate,confirmed:true});if(ticket!==epoch.current)return;const reply=await transport({action:'ibkr_screenshot_read',account});const result=reply.ibkr_screenshot;if(!result||!sameIbkr(validateIbkrScreenshot(result.snapshot,account),candidate))throw Error('保存结果尚未核对，请重新读取。');if(ticket===epoch.current){const next={key,value:result};writeAssetDisplay(cache,key,next);setRecord(next);setDraft(null)}}catch(e){if(ticket===epoch.current)setError(e instanceof Error?e.message:'保存结果待核对')}finally{if(ticket===epoch.current)setBusy(false)}}
 const current=request&&record?.key===key?record.value:null;
 return {snapshot:current?.snapshot??null,snapshotId:current?.id,candidate,error,busy,save,cancel:()=>setDraft(null),refresh:()=>setRevision(v=>v+1),choose:()=>{try{chooseIbkrFile(owner)}catch(e){setError(String(e))}}};
}
