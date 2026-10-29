import {createContext,useContext,useEffect,useId} from "react";

export type JournalDraftState={dirty:boolean;uncertain:boolean;label?:string;page?:"funds"|"portfolio"|"holdings"|"journal"|"market"|"alerts"|"tasks"|"settings"};
export const JournalDraftContext=createContext<((id:string,state:JournalDraftState|null)=>void)|null>(null);
// A read projection of the existing Ledger registry, never a second registry.
export const JournalDraftSnapshotContext=createContext<Readonly<Record<string,JournalDraftState>>>({});

// Registration follows the mounted form, including forms hidden by WorkspacePanel.
export function useJournalDraft(dirty:boolean,uncertain=false,label?:string,page?:JournalDraftState["page"]){
 const register=useContext(JournalDraftContext),id=useId();
 useEffect(()=>{register?.(id,{dirty,uncertain,...(label?{label,page}:{})})},[register,id,dirty,uncertain,label,page]);
 useEffect(()=>()=>register?.(id,null),[register,id]);
 return id;
}
