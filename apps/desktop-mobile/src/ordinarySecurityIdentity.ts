import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import type {Security} from './Ledger';

// Use the existing declaration and Native mapping, never derive Native IDs in UI.
export function ordinarySecurityDeclaration(entry:OrdinarySecurity){
 const {id,symbol,name,venue,currency,kind}=entry;return {id,symbol,name,venue,currency,kind};
}
export function sameOrdinaryDeclaration(a:OrdinarySecurity,b:OrdinarySecurity){
 return JSON.stringify(ordinarySecurityDeclaration(a))===JSON.stringify(ordinarySecurityDeclaration(b));
}
export function checkedOrdinarySecurity(entry:OrdinarySecurity,securities:Security[]|undefined){
 const security=securities?.length===1?securities[0]:undefined;
 if(!security||!security.catalog||!security.instrument||security.symbol!==entry.symbol||security.currency!==entry.currency||security.venue!==entry.venue||security.kind!==entry.kind||security.name!==entry.name)throw Error('普通研究证券回执范围无法核实。');
 return security;
}
