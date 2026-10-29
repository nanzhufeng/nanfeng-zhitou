import {createRoot} from 'react-dom/client';
import {StagedPurchaseView,type StagedPurchaseRule,type PurchaseTrancheBudget} from '../src/StagedPurchase';
import {PreviewShell} from './PreviewShell';
import '../src/WorkspaceResearchDetail.css';
const fixture=(window as unknown as {__stagedReadFixture?:{rule:StagedPurchaseRule;rows:PurchaseTrancheBudget[]}}).__stagedReadFixture;
if(import.meta.env.DEV&&fixture)createRoot(document.getElementById('root')!).render(<PreviewShell page="research"><div className="workspace-research-detail ledger-shell"><StagedPurchaseView rule={fixture.rule} rows={fixture.rows} currency="USD"/></div></PreviewShell>);
