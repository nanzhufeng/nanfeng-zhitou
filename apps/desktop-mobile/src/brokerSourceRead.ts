import {statementArchives} from './brokerStatement';
import type {MonthRaw,MonthView} from './BrokerMonthSettings';
/** One retry after an explicit source change; pin the exact archived input. */
export async function readCurrentBrokerSource<T>(operation:Record<string,unknown>,read:(op:Record<string,unknown>)=>Promise<T>,refresh:()=>Promise<MonthView>,expected:Pick<MonthRaw,'id'|'sha256'|'account'>,isCurrent:()=>boolean):Promise<T>{
 try{return await read(operation)}catch(error){
  if(operation.action!=='broker_account_analysis'||!/BROKER_MONTH_SOURCE_MISMATCH/.test(String(error)))throw error;
  const view=await refresh();
  if(!isCurrent())throw Error('BROKER_SOURCE_SCOPE_CHANGED');
  if(!statementArchives(view).some(r=>r.id===expected.id&&r.sha256===expected.sha256&&r.account===expected.account))throw Error('BROKER_SOURCE_REMOVED');
  return read({...operation,source:view.source});
 }
}
