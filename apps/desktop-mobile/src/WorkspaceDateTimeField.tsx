import type {ComponentPropsWithRef} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-date-time-field.css';

/** Presentation only: preserve native type, exact value, validity, refs and change events. */
export function WorkspaceDateTimeField({value,type='datetime-local',emptyLabel,...props}:ComponentPropsWithRef<'input'> & {emptyLabel?:string}){
 if(type!=='date'&&type!=='datetime-local')return <input {...props} type={type} value={value}/>;
 const raw=String(value??''),match=(type==='date'?/^(\d{4})-(\d{2})-(\d{2})$/:/^(\d{4})-(\d{2})-(\d{2})[T ](\d{2}):(\d{2})(?::(\d{2})(\.\d+)?)?$/).exec(raw);
 const year=Number(match?.[1]),month=Number(match?.[2]),day=Number(match?.[3]),leap=year%400===0||year%4===0&&year%100!==0;
 const valid=!!match&&year>0&&month>=1&&month<=12&&day>=1&&day<=[31,leap?29:28,31,30,31,30,31,31,30,31,30,31][month-1]&&(type==='date'||Number(match[4])<24&&Number(match[5])<60&&Number(match[6]??0)<60),parts=valid?match:null;
 const date=parts?`${parts[1]}年${parts[2]}月${parts[3]}日`:'',time=parts?.[4]?`${parts[4]}:${parts[5]}${parts[6]?':'+parts[6]+(parts[7]??''):''}`:'';
 const display=parts?date+(time?' '+time:''):raw?'日期待核对':emptyLabel??(type==='date'?'选择日期':'选择日期时间');
 const fine=type==='datetime-local'&&(props.step==='any'||Number(props.step)>0&&Number(props.step)<1);
 return <span className={`workspace-date-time-field${props.disabled?' is-disabled':''}${fine?' is-fine-time':''}`}>
  <span className="workspace-date-time-value" aria-hidden="true" data-date-display={display} title={display}>{fine&&parts?<><span data-date-part={date}/><span data-date-part={time}/></>:<span data-date-part={display}/>}</span>
  <WorkspaceIcon name="clock"/><input {...props} type={type} value={value}/>
 </span>;
}
