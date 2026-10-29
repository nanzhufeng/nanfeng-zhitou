import {useEffect,useState} from 'react';
import {brokerAutoStatus} from './brokerAutoStatus';
import type {BrokerAutoSettings,MonthView} from './BrokerMonthSettings';
export function BrokerAutoStatus({settings,view}:{settings:BrokerAutoSettings;view:MonthView|null}){
 const [now,setNow]=useState(Date.now);
 useEffect(()=>{const timer=setInterval(()=>setNow(Date.now()),60000);return()=>clearInterval(timer)},[]);
 return <p role="status" aria-label="自动月报执行状态">{brokerAutoStatus(settings,view,now)}</p>;
}
