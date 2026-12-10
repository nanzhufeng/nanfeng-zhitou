import type {ServiceSettings} from './AiServiceConfiguration';
import {createContext,useContext,useState,type ReactNode} from 'react';
import {WorkspaceMenuAction} from './WorkspaceEntryMenu';
import {AssetSourceContext} from './AssetSourceContext';
import {createPortal} from 'react-dom';
/** Presentation only: preserve the same Ledger/FileFlow owners when reading an archived file. */
export const SourceFileReadingContext=createContext(false);
export const SettingsSourceReturnContext=createContext(false);
/** UI placement and permission read projection only. Ledger retains readers and authorization. */
export type AiSettingsSnapshot = {
 epoch:string;
 current:{scope:string;settings:ServiceSettings}|null;
};
export const SettingsSourceHostContext=createContext<{target:HTMLElement|null;dataTarget?:HTMLElement|null;brokerTarget?:HTMLElement|null;sessionTarget?:HTMLElement|null;aiSnapshot?:AiSettingsSnapshot;onBrokerSettings?:(trigger:HTMLButtonElement)=>void;onNotificationPermission?:(permission:string)=>void}|null>(null);
export function SettingsSourcePortal({children,enabled=true}:{children:ReactNode;enabled?:boolean}){
 const host=useContext(SettingsSourceHostContext);
 return !enabled||!host?children:host.target?createPortal(children,host.target):null;
}

/** The ledger owns these components; settings owns their persistent DOM destination. */
export function SettingsDataPortal({children,enabled=true}:{children:ReactNode;enabled?:boolean}){
 const host=useContext(SettingsSourceHostContext);
 return !enabled||!host?children:host.dataTarget?createPortal(children,host.dataTarget):null;
}

export function SettingsBrokerPortal({children}:{children:ReactNode}){
 const host=useContext(SettingsSourceHostContext);
 return !host?children:host.brokerTarget?createPortal(children,host.brokerTarget):null;
}

export function SettingsSessionPortal({children}:{children:ReactNode}){
 const host=useContext(SettingsSourceHostContext);
 return !host?children:host.sessionTarget?createPortal(children,host.sessionTarget):null;
}

/** Existing protected connection configuration, entered from its asset business. */
export function BrokerConnectionEntry(){const host=useContext(SettingsSourceHostContext),source=useContext(AssetSourceContext);return source==='ibkr'&&host?.onBrokerSettings?<WorkspaceMenuAction label="连接设置" icon="shield" order={55} onOpen={host.onBrokerSettings}/>:null;}
