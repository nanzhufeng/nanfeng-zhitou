import {useContext} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {FundSummaryView,FundHoldingsView} from '../src/FundAssetPageView';
import {FundAssetWorkspace,FundWorkspaceContext} from '../src/FundAssetWorkspace';
import {AssetSourceTabs} from '../src/AssetSourceTabs';
const rows=[{"id": "0", "name": "建信纳斯达克100指数（QDII）C 人民币", "channel": "建信直销"}, {"id": "1", "name": "南方纳斯达克100指数发起（QDII）I", "channel": "南方直销"}, {"id": "2", "name": "南方纳斯达克100指数发起（QDII）A", "channel": "南方直销"}, {"id": "3", "name": "华安纳斯达克100ETF联接A", "channel": "华安直销"}, {"id": "4", "name": "华安纳斯达克100ETF联接C", "channel": "华安直销"}, {"id": "5", "name": "建信纳斯达克100指数（QDII）A", "channel": "支付宝"}, {"id": "6", "name": "景顺长城纳斯达克科技市值加权ETF联接（QDII）E", "channel": "支付宝"}, {"id": "7", "name": "景顺长城纳斯达克科技市值加权ETF联接（QDII）A", "channel": "支付宝"}];
const previewOnly=()=>undefined;
function Summary(){const w=useContext(FundWorkspaceContext)!;return <FundSummaryView masked totalLabel="总资产" currency="CNY" currencyLabel="人民币 CNY" scopeLabel="合计" onMask={w.onMask} sourceNavigation={null}/>}
function Preview(){return <PreviewShell page="funds"><div className="confirmed-fund-preview"><FundAssetWorkspace active onAnalysis={previewOnly} summary={()=><Summary/>} holdings={<FundHoldingsView masked currencyLabel="人民币 CNY" platform="" onPlatform={previewOnly} platforms={[]} onManage={previewOnly} rows={rows.map(row=>({...row,onOpen:previewOnly}))}/>} confirmation={null} reconciliation={null} exposure={null}/></div></PreviewShell>}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
