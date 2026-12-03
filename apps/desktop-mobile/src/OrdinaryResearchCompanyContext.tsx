import {createContext,useCallback,useContext,useMemo,useRef,useState,type ReactNode} from 'react';
import type {Security} from './Ledger';

type CompanyTarget=Pick<Security,'catalog'|'instrument'|'name'>&{revision:number;origin:'directory'};
type CompanySelection={scope:string;target:CompanyTarget|null;publish:(security:Security)=>void};
const OrdinaryResearchCompanyContext=createContext<CompanySelection|null>(null);

/** Navigation context only. The ordinary Store remains the owner of every saved record. */
export function OrdinaryResearchCompanyProvider({scope,children}:{scope:string;children:ReactNode}){
 const currentScope=useRef(scope);currentScope.current=scope;
 const [selection,setSelection]=useState<{scope:string;target:CompanyTarget}|null>(null);
 const publish=useCallback((security:Security)=>{
  if(currentScope.current!==scope)return;
  setSelection(previous=>previous?.scope===scope&&previous.target.catalog===security.catalog&&previous.target.instrument===security.instrument?previous:{scope,target:{catalog:security.catalog,instrument:security.instrument,name:security.name,origin:'directory',revision:Math.max(Date.now(),(previous?.target.revision??0)+1)}});
 },[scope]);
 const target=selection?.scope===scope?selection.target:null;
 const value=useMemo(()=>({scope,target,publish}),[scope,target,publish]);
 return <OrdinaryResearchCompanyContext.Provider value={value}>{children}</OrdinaryResearchCompanyContext.Provider>;
}
export function useOrdinaryResearchCompany(){return useContext(OrdinaryResearchCompanyContext)}
