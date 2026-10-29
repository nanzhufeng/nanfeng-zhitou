import {createRoot} from 'react-dom/client';
import {JournalPageWorkspace} from '../src/JournalPageWorkspace';
import {ResearchPageHeading} from '../src/ResearchPageLayout';
import {PreviewShell} from './PreviewShell';
import {sameJournalValue} from '../src/journalSaveReceipt';
import type {LedgerResponse,Security} from '../src/Ledger';
const state=window as unknown as {__journalPreviewFixture?:{boot:{securities:Security[]};references:LedgerResponse;preview:LedgerResponse};__journalPreviewCalls?:string[]};
if(import.meta.env.DEV&&state.__journalPreviewFixture){
 const fixture=state.__journalPreviewFixture,prepared=fixture.preview.typed_decision_preview!;state.__journalPreviewCalls=[];
 const request=async(op:Record<string,unknown>):Promise<LedgerResponse>=>{state.__journalPreviewCalls!.push(String(op.action));if(op.action==='typed_decision_view')return {typed_decision_view:{decisions:[],links:[],summaries:[],coverage:[]}} as unknown as LedgerResponse;if(op.action==='valuation_view')return structuredClone(fixture.references);if(op.action==='typed_decision_prepare'){if(!sameJournalValue(op.draft,prepared.draft))throw Error('归档预览只接受原范围和原输入');return structuredClone(fixture.preview)}if(op.action==='typed_decision_finish'&&op.publish===false&&op.token===prepared.token)return {typed_decision_cancelled_token:prepared.token} as unknown as LedgerResponse;throw Error('此隔离检查不提供保存');};
 const d=prepared.draft;
 createRoot(document.getElementById('root')!).render(<PreviewShell page="research"><JournalPageWorkspace active heading={<ResearchPageHeading active="journal" onNavigate={()=>{}}/>} readonly={false} securities={fixture.boot.securities} request={request} seed={{kind:'opportunity',catalog:d.catalog,instrument:d.instrument,publicationId:d.valuation_ids[0],observationId:d.opportunity_id!}} onStartReview={()=>{}} onChooseSecurity={()=>{}}/></PreviewShell>);
}
