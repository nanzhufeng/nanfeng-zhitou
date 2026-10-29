import {sameFundDraft} from "./fundDraftReceipt";
import type {MarketQuoteSnapshot} from "./MarketQuotePanel";
import type {Security} from "./Ledger";
import type {LiabilityEvent,LiabilityHistoryEvent} from "./LiabilityPanel";

export type FoundationQuery={kind:"quote";id:string}|{kind:"security";token:string;listing:string;revision:number;proof:string}|{kind:"liability";id:string;account:string;history:boolean};
export type FoundationRecord={kind:"quote";snapshot:MarketQuoteSnapshot}|{kind:"security";security:Security;publication_fingerprint:string}|{kind:"liability";event:LiabilityEvent}|{kind:"liability_history";event:LiabilityHistoryEvent};
export type FoundationReceipt={query:FoundationQuery;owner:string;terminal:boolean;record:FoundationRecord|null};
export function foundationRecord(response:unknown,query:FoundationQuery,owner:string):FoundationRecord|null {
 const receipt=(response as {foundation_receipt?:FoundationReceipt}|null|undefined)?.foundation_receipt;
 if(!owner||!receipt||receipt.owner!==owner||receipt.terminal!==true||!sameFundDraft(receipt.query,query)||!(receipt.record===null||receipt.record&&typeof receipt.record==="object"))throw Error("恢复回执缺失、身份不一致或原请求尚未终结；继续锁定原草稿");
 return receipt.record;
}
