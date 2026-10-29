import {rememberBrokerTotal} from './assetDisplayUpdates';
import {validateIbkrScreenshot,type IbkrRecord} from './ibkrScreenshot';
import {validateSnapshot,type FundNavHistory} from './fundSnapshot';
import {readPublicFundNav} from './publicFundNavCache';
import type {SavedFundSnapshot} from './fundSnapshotStore';
import {validateEastmoney,type EastmoneyRecord} from './eastmoneySnapshot';
import {validateStatement,type StatementDisplay} from './brokerStatement';
import type {MonthRaw} from './BrokerMonthSettings';
import {createContext,useMemo,type ReactNode} from 'react';
// Identity owns the private in-memory display for one native identity grant.
// A transient page unmount must not discard it; owner/grant changes replace it.
// Never use browser persistence for account balances, holdings or report bodies.
export const AssetDisplayScope=createContext<{scope:string;brokerScope?:string}|null>(null);
export const AssetDisplaySession=createContext<Map<string,unknown>|null>(null);
export function AssetDisplaySessionProvider({scope,active,children,broker,brokerScope,displayCache,funds,eastmoney,ibkrScreenshot}:{ibkrScreenshot?:IbkrRecord;funds?:SavedFundSnapshot[];eastmoney?:EastmoneyRecord;displayCache?:Map<string,unknown>;scope:string;active:boolean;children:ReactNode;broker?:{raw:MonthRaw;data:StatementDisplay};brokerScope?:string}){
 const cache=useMemo(()=>{if(!active)return null;const map=displayCache??new Map<string,unknown>();if(broker&&brokerScope&&!map.has('ibkr:'+brokerScope)){try{validateStatement(broker.data,broker.raw);map.set('ibkr:'+brokerScope,{scope:brokerScope,...broker})}catch{/* A damaged snapshot never becomes displayed financial data. */}}if(funds&&!map.has('funds:'+scope)){try{const histories:Record<string,FundNavHistory>={};for(const row of funds){validateSnapshot(row.snapshot);for(const fund of row.snapshot.rows){const nav=readPublicFundNav(fund.code);if(nav)histories[fund.code]=nav}}map.set('funds:'+scope,{scope,all:funds,histories,loaded:true})}catch{/* Fall back to the verified source reader. */}}
 if(eastmoney&&!map.has('eastmoney:'+scope)){try{validateEastmoney(eastmoney.snapshot);map.set('eastmoney:'+scope,{scope,record:eastmoney})}catch{/* Invalid private data is never shown. */}}
 if(ibkrScreenshot&&brokerScope){try{validateIbkrScreenshot(ibkrScreenshot.snapshot);const key=`ibkr-screenshot:${brokerScope}:${ibkrScreenshot.snapshot.account}`;if(!map.has(key))map.set(key,{key,value:ibkrScreenshot})}catch{/* Use the protected reader on invalid bootstrap. */}}
 if(brokerScope){const prior=map.get("ibkr:"+brokerScope);if(prior)rememberBrokerTotal(map,"ibkr:"+brokerScope,prior);}
 return map},[scope,active,displayCache]);
 return <AssetDisplayScope.Provider value={active?{scope,brokerScope}:null}><AssetDisplaySession.Provider value={cache}>{children}</AssetDisplaySession.Provider></AssetDisplayScope.Provider>;
}
