import React from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from '../design/PreviewShell';
import {FundAssetWorkspace} from '../src/FundAssetWorkspace';
import {FundOrderPanel} from '../src/FundOrderPanel';
import {FundPanel} from '../src/FundPanel';
import {FundOverlapPanel} from '../src/FundOverlapPanel';
import {AssetSourceNavigationContext} from '../src/AssetSourceContext';
// Browser-only, empty local read responses. No financial data or write implementation.
window.fundWorkspaceCalls=[];
async function request(operation){
 window.fundWorkspaceCalls.push(operation.action);
 if(operation.action==='fund_view')return {fund_view:{accounts:[],platforms:[],files:[]}};
 if(operation.action==='fund_orders_view')return {fund_orders_view:{at_ms:1,holdings:[],candidates:[],orders:[],confirmations:[],terminations:[]}};
 if(operation.action==='fund_overlap_view')return {fund_overlap_view:{disclosures:[],directs:[],reports:[],summaries:[],funds:[]}};
 throw Error('This read-only browser fixture does not implement '+operation.action);
}
createRoot(document.getElementById('root')).render(<PreviewShell page="funds"><AssetSourceNavigationContext.Provider value={()=>{}}><div className="ledger-shell workspace-ledger"><FundAssetWorkspace active
 holdings={<p>尚未选择已确认统计范围。</p>}
 confirmation={<FundOrderPanel readonly={false} request={request}/>}
 reconciliation={<FundPanel readonly={false} request={request}/>}
 exposure={<FundOverlapPanel readonly={false} accounts={[]} securities={[]} request={request}/>}
/></div></AssetSourceNavigationContext.Provider></PreviewShell>);
