import {AppearanceSettingsView} from './AppearanceSettingsView';
import {useState} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import './settings-confirmed.css';
import {appSkin,defaultAppSkin,type AppSkinId} from './appSkins';
export const settingGroups=[
 {name:'账号与显示',items:[['security','账号与安全','shield'],['appearance','外观与显示','palette']]},
 {name:'通知与资料',items:[['notifications','通知与后台','bell'],['data','数据与备份','backup']]},
 {name:'服务与应用',items:[['ai','AI与服务','brain'],['about','关于','info']]},
] as const;
export function settingsTitle(id:string):string {for(const group of settingGroups)for(const item of group.items)if(item[0]===id)return item[1];return ({sources:'数据与备份',privacy:'隐私与授权',monitoring:'监测规则',devices:'登录设备',recovery:'账号恢复',login:'南枫账号',currency:'报表口径',broker:'盈透连接','backup-ordinary':'普通资料','backup-private':'私人资产','backup-configuration':'应用配置'} as Record<string,string>)[id]??'设置';}
export function SettingsIndex({onOpen}:{onOpen:(id:string,trigger?:HTMLButtonElement)=>void}){
 return <div className="settings-index">{settingGroups.map(group=><section key={group.name} className="settings-index-group"><h2>{group.name}</h2><div className="settings-index-items">{group.items.map(([id,label,icon])=><button type="button" key={id} data-settings-entry={id} onClick={event=>onOpen(id,event.currentTarget)}><WorkspaceIcon name={icon}/><span>{label}</span><WorkspaceIcon name="arrow"/></button>)}</div></section>)}</div>;
}
export type DisplayPreferences={theme:string;density:'comfortable'|'compact';up:'red'|'green';skin?:AppSkinId};
export const displayDefaults:DisplayPreferences={theme:'orange',density:'comfortable',up:'red',skin:defaultAppSkin};
export const themeColors:Record<string,string>={orange:'#c6540a',green:'#00786b',purple:'#7952a8',black:'#242424',blue:'#1764a3',pink:'#a73570',yellow:'#826200'};
export function readDisplayPreferences():DisplayPreferences{
 try{const v=JSON.parse(localStorage.getItem('nanfeng.display.v1')??'null');return v&&themeColors[v.theme]&&['comfortable','compact'].includes(v.density)&&['red','green'].includes(v.up)?{theme:v.theme,density:v.density,up:v.up,skin:appSkin(v.skin).id}:displayDefaults}catch{return displayDefaults}
}
export function AppearanceSettings({value,onChange,onReportCurrency}:{value:DisplayPreferences;onChange:(v:DisplayPreferences)=>void;onReportCurrency?:()=>void}){
 const [error,setError]=useState('');
 function save(v:DisplayPreferences){try{localStorage.setItem('nanfeng.display.v1',JSON.stringify(v));onChange(v);setError('')}catch{setError('显示偏好未能保存，请检查本机存储后重试。')}}
 return <AppearanceSettingsView value={value} themes={themeColors} onChange={save} onReset={()=>save(displayDefaults)} error={error} onReportCurrency={onReportCurrency}/>;
}
