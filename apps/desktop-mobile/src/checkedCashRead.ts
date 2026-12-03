import {checkedEpsHistory,type EpsHistory} from './epsHistoryRead';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import {checkedCashOutcome,checkedCashHistory,type CashQuery,type CashView,type CashHistory} from './cashQualityRead';
import {checkedCashGrowth,type CashGrowth} from './cashGrowthRead';

/** Shared receipt validation for both the cash page and aligned financial metrics. */
export function checkedCashRead(reply:unknown,query:CashQuery,view:CashView,data?:OrdinaryOverviewData){
 const outcome=checkedCashOutcome(reply,query,view);
 let history:CashHistory|null=null,historyError='';
 try{history=checkedCashHistory(reply,query,view)}catch{historyError='历史财报口径未能核对，当前期间结果保留。'}
 let growth:CashGrowth|null=null,growthError='';
 try{growth=checkedCashGrowth(reply,query,view,outcome)}catch{growthError='增长口径未能核对，当前期间及历史结果保留。'}
 let epsHistory:EpsHistory|null=null,epsHistoryError='';
 if(history&&data)try{epsHistory=checkedEpsHistory(reply,query,history,data)}catch{epsHistoryError='披露每股盈利历史未能核对，现金历史保留。'}
 return {outcome,history,historyError,growth,growthError,epsHistory,epsHistoryError};
}
