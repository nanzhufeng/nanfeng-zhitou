import {createRoot} from 'react-dom/client';
import {ValuationPanel} from '../src/ValuationPanel';
import {ResearchPageHeading} from '../src/ResearchPageLayout';
import {PreviewShell} from './PreviewShell';
import type {LedgerResponse,Security} from '../src/Ledger';
// DEV only. The test injects an isolated archived contract before this module loads.
const state=window as unknown as {__valuationFixture?:{boot:{securities:Security[]};reopened:LedgerResponse};__valuationCalls?:Record<string,unknown>[]};
if(import.meta.env.DEV&&state.__valuationFixture){
 const fixture=state.__valuationFixture;state.__valuationCalls=[];
 const request=async(operation:Record<string,unknown>)=>{state.__valuationCalls!.push(operation);if(operation.action!=='valuation_view')throw Error('此阅读检查不提供写入');return structuredClone(fixture.reopened)};
 createRoot(document.getElementById('root')!).render(<PreviewShell page="research"><ValuationPanel confirmedLayout confirmedHeading={<ResearchPageHeading active="valuation" onNavigate={()=>{}}/>} readonly={false} securities={fixture.boot.securities} request={request} storageKind="ordinary"/></PreviewShell>);
}
