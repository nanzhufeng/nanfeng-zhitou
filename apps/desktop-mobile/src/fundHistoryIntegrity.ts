import type {FundView} from './FundPanel';

function record(value:unknown):value is Record<string,unknown>{return typeof value==='object'&&value!==null&&!Array.isArray(value)}
function report(value:unknown):boolean{
 if(!record(value)||typeof value.input_fingerprint!=='string'||!value.input_fingerprint.trim())return false;
 const result=value.result;
 if(result==='matched')return true;
 if(!record(result)||Object.keys(result).length!==1)return false;
 if(record(result.unknown))return typeof result.unknown.reason==='string'&&!!result.unknown.reason.trim();
 const difference=result.difference;
 return record(difference)&&['shares','nav','nav_date'].every(key=>typeof difference[key]==='boolean');
}
// Read replies are untrusted until their explicit receipt is bound to this exact file.
// Reject the whole read so a failed reread cannot erase previously valid evidence.
export function checkedFundHistory(view:FundView):FundView{
 if(!view||!Array.isArray(view.accounts)||!Array.isArray(view.platforms)||!Array.isArray(view.files))throw Error('基金资料视图未完整返回');
 const ids=new Set<string>();
 for(const row of view.files){
  if(!row?.file||typeof row.file.id!=='string'||!row.file.id||ids.has(row.file.id))throw Error('基金资料记录标识缺失或重复');
  ids.add(row.file.id);
  if(row.receipt===null)continue;
  const receipt=row.receipt;
  if(!receipt||receipt.file_id!==row.file.id||!Number.isSafeInteger(receipt.confirmed_ms)||receipt.confirmed_ms<=0||!report(receipt.report))throw Error('基金确认回执缺失、无效或不属于本份资料');
  if(row.current!=null&&!report(row.current))throw Error('基金当前对账结果无效');
 }
 return view;
}
