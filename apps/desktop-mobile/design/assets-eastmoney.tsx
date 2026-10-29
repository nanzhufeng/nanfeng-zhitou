import {useRef} from 'react';
import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {BrokerAssetWorkspace} from '../src/BrokerAssetWorkspace';
import {AssetSourceNavigationContext} from '../src/AssetSourceContext';
function Preview(){const more=useRef<HTMLDetailsElement>(null);const previewOnly=()=>undefined;return <PreviewShell page="portfolio" assetSource="eastmoney"><div className="confirmed-broker-preview"><AssetSourceNavigationContext.Provider value={previewOnly}><BrokerAssetWorkspace source="eastmoney" assets={null} more={more} onAnalysis={previewOnly}/></AssetSourceNavigationContext.Provider></div></PreviewShell>}
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<Preview/>);
