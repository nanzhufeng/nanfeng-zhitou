import {WorkspaceRecordFields} from './WorkspaceRecordFields';
type Counts={exact:number;unpaired:number;review_required:number};
/** Presentation of the saved report only; no money or status calculation. */
export function CashPairingSummary({report}:{report:Counts}){
 return <WorkspaceRecordFields metrics rows={[["精确配对",report.exact],["未配对",report.unpaired],["需复核",report.review_required]]}/>;
}
export function CashPairingComparison({before,after}:{before:Counts;after:Counts}){
 return <div className="cash-pairing-comparison"><div><h4>写入前</h4><CashPairingSummary report={before}/></div><div><h4>写入后</h4><CashPairingSummary report={after}/></div></div>;
}
