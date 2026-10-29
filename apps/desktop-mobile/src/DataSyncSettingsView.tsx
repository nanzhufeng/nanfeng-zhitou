import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import './data-sync-confirmed.css';
export function DataSyncSettingsView({onResearch,onArchives,onFunds,onSourceDetails,onBackup,onBroker,sourceNote='核对账户、文件与导入回执',syncState}:{onResearch:()=>void;onArchives:()=>void;onFunds:()=>void;onSourceDetails:(trigger:HTMLButtonElement)=>void;onBackup:(trigger:HTMLButtonElement)=>void;onBroker?:(trigger:HTMLButtonElement)=>void;sourceNote?:string;syncState?:string}){
 const row=(label:string,note:string,icon:Parameters<typeof WorkspaceIcon>[0]['name'],action:(trigger:HTMLButtonElement)=>void)=><button className="data-source-entry" type="button" onClick={event=>action(event.currentTarget)}><WorkspaceIcon name={icon}/><span><strong>{label}</strong><small>{note}</small></span><WorkspaceIcon name="arrow"/></button>;
 return <div className="data-sync-settings-view workspace-form-layout"><section className="data-sync-surface"><WorkspaceContentHeading icon="file" title="研究资料"/>{row('资料与引用','查看公司研究中已归档的资料与来源','book',onResearch)}</section>
  <section className="data-sync-surface"><WorkspaceContentHeading icon="building" title="资产与文件"/>{onBroker&&row('盈透连接','管理访问令牌与保存状态','shield',onBroker)}{row('券商原件与交易归档','盈透 Flex 原件、结单及交易记录','file',onArchives)}{row('基金平台、原件与对账','查看平台记录和交易确认来源','coins',onFunds)}{row('已归档来源',sourceNote,'check',onSourceDetails)}</section>
  <section className="data-sync-surface"><WorkspaceContentHeading icon="sync" title="同步与备份"/>{syncState&&<dl className="data-sync-state"><dt>同步状态</dt><dd>{syncState}</dd></dl>}{row('数据与备份','管理本机资料备份与恢复','backup',onBackup)}</section>
  <p className="data-sync-footer">导入文件不会自动建立实时连接。</p></div>;
}
