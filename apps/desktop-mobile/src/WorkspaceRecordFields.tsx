import type {ReactNode} from 'react';
import './workspace-record.css';
export function WorkspaceRecordFields({rows,metrics=false,className=''}:{rows:readonly (readonly [string,ReactNode])[];metrics?:boolean;className?:string}){return <dl className={`workspace-record-fields ${metrics?'is-metrics':''} ${className}`}>{rows.map(([label,value])=><div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}</dl>}
