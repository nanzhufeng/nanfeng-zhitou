import {BrokerQuickActions} from '../src/BrokerQuickActions';
import {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {BrokerAssetPageView} from '../src/BrokerAssetPageView';
import {WorkspaceSectionHeading} from '../src/WorkspaceSectionHeading';
import '../src/asset-more-page.css';
import {WorkspaceIcon} from '../src/WorkspaceIcon';
const approvedNames=[['微软','MSFT'],['英伟达','NVDA'],['纳斯达克100指数ETF','QQQM'],['台积电','TSM'],['谷歌A','GOOGL'],['特许通讯','CHTR']];
function Preview(){
 const [masked,setMasked]=useState(true),[more,setMore]=useState(false);const previewOnly=()=>undefined;
 return <PreviewShell page="portfolio"><div className="confirmed-broker-preview"><section hidden={!more} className="asset-more-page"><WorkspaceSectionHeading title="更多" onBack={()=>setMore(false)} backLabel="返回资产"/><nav aria-label="资产更多">{['收益分析','配置分析','风险分析','账户与口径'].map(label=><button type="button" key={label} onClick={previewOnly}>{label}</button>)}</nav></section><div hidden={more}><BrokerAssetPageView name="盈透" currency="USD" currencyLabel="美元 USD" cashLabel="可用现金" totalLabel="总资产" totalCurrency="CNY" scopeLabel="合计" masked={masked} onMask={()=>setMasked(value=>!value)} sourceNavigation={null} actions={<BrokerQuickActions onAnalysis={previewOnly} onChanges={previewOnly} onTrade={previewOnly} onRefresh={previewOnly} onMore={()=>setMore(true)}/>} rows={approvedNames.map(([name,symbol])=>({id:symbol,name,symbol,quantity:'—',marketValue:'—',price:'—',cost:'—',profit:'—',today:'—',weight:'—',onOpen:previewOnly}))}/></div></div></PreviewShell>;
}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
