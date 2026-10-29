import type {LedgerResponse} from './Ledger';
export function fundOriginalResult(response:LedgerResponse):Record<string,unknown>|null {
 const result=response as LedgerResponse&{fund_account_original?:Record<string,unknown>|null};
 if(result.fund_original&&result.fund_account_original)throw Error('原件返回含冲突归属');
 return result.fund_original??result.fund_account_original??null;
}
