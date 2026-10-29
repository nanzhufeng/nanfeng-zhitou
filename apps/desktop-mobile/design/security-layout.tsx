import {createRoot} from 'react-dom/client';
import {PreviewShell} from './PreviewShell';
import {SecurityOverview} from '../src/SecurityOverview';
const entry={id:'US:LAYOUTONLY:USD:stock',symbol:'LAYOUTONLY',name:'布局核对公司',venue:'US',currency:'USD',kind:'stock' as const,changed_ms:1};
if(import.meta.env.DEV)createRoot(document.getElementById('root')!).render(<PreviewShell page="watchlist"><div className="ordinary-watchlist stock-layout-preview-frame"><SecurityOverview namespace="layout-only" entry={entry} onBack={()=>undefined} onResearch={()=>undefined}/></div></PreviewShell>);
