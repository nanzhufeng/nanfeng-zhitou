import {marketTimezoneOptions} from './marketTimezoneOptions';
export function MarketTimezoneSelect({value,onChange,disabled=false}:{value:string;onChange:(value:string)=>void;disabled?:boolean}){
 return <label>交易时区<select aria-label="交易时区" value={value} disabled={disabled} onChange={event=>onChange(event.target.value)}><option value="">请按来源确认</option>{marketTimezoneOptions.map(item=><option key={item.zone} value={item.zone}>{item.label} · {item.zone}</option>)}</select></label>;
}
