import {useEffect,useMemo,useState} from 'react';
import type {StatementPosition,StatementNav} from './brokerStatement';
import {statementQuoteSecurity,estimateStatement} from './brokerQuoteValuation';
import {usePublicQuotes} from './usePublicMarket';
import {startMarketPolling} from './marketRefresh';

export function useBrokerQuoteValuation(positions:StatementPosition[],nav:StatementNav|null|undefined,active:boolean,unsupported=0){
 const entries=useMemo(()=>positions.flatMap(p=>{const security=statementQuoteSecurity(p);return security?[security]:[]}),[positions]);
 const feed=usePublicQuotes(entries,active),[now,setNow]=useState(Date.now);
 useEffect(()=>{if(active)return startMarketPolling(async()=>{setNow(Date.now());return true},15_000)},[active]);
 const estimate=useMemo(()=>active&&nav?estimateStatement(positions,nav,feed.quotes,now,unsupported):null,[positions,nav,active,feed.quotes,now,unsupported]);
 return {...feed,estimate};
}
