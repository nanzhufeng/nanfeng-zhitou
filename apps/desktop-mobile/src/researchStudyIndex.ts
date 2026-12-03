export type ResearchIndexFact={kind:string;fact:Record<string,any>};
export type ResearchStudy={thesisId:string;branch:string;title:string;modifiedMs:number;sourceKeys:string[];evidenceIds:string[]};
export type ResearchSourceChoice={key:string;label:string};

function sourceChoice(value:unknown):ResearchSourceChoice|null{
 if(!value||typeof value!=='object')return null;
 const source=value as Record<string,unknown>;
 if(typeof source.url==='string'&&source.url.trim())return {key:`url:${source.url}`,label:source.url};
 if(typeof source.archive==='string'&&source.archive.trim())return {key:`archive:${source.archive}`,label:`本地档案：${source.archive}`};
 return null;
}

export function buildResearchStudyIndex(facts:ResearchIndexFact[]):{studies:ResearchStudy[];sources:ResearchSourceChoice[]}{
 const evidenceSources=new Map<string,ResearchSourceChoice>();
 const evidenceIds=new Set<string>();
 for(const entry of facts){
 if(entry.kind!=='evidence'||typeof entry.fact.id!=='string')continue;
  evidenceIds.add(entry.fact.id);
  const source=sourceChoice(entry.fact.source);
  if(source)evidenceSources.set(entry.fact.id,source);
 }
 const studies=new Map<string,ResearchStudy>();
 const publishedStudies=new Map<string,number>();
 const sources=new Map<string,ResearchSourceChoice>();
 for(const entry of facts){
  const candidate=entry.kind==='publication'?entry.fact.frozen_candidate:entry.kind==='candidate'?entry.fact:null;
  if(!candidate||typeof candidate.thesis_id!=='string'||!/^[0-9a-f]{32}$/.test(candidate.thesis_id)||typeof candidate.branch!=='string'||!candidate.branch.trim())continue;
  const key=`${candidate.thesis_id}:${candidate.branch}`;
  const published=entry.kind==='publication';
  const version=published&&Number.isSafeInteger(entry.fact.version)&&entry.fact.version>0?entry.fact.version:0;
  const modifiedMs=Number(entry.kind==='publication'?entry.fact.confirmed_ms:candidate.created_ms)||0;
  const previous=studies.get(key);
  if(!previous){studies.set(key,{thesisId:candidate.thesis_id,branch:candidate.branch,title:String(candidate.title||'未命名研究'),modifiedMs,sourceKeys:[],evidenceIds:[]});if(published)publishedStudies.set(key,version);}
  // The shared directory/selector title represents the latest formal version.
  // A pending candidate can name a new branch, but cannot rename a published one.
  else if((published&&!publishedStudies.has(key))||(published===publishedStudies.has(key)&&(published
   ?version>publishedStudies.get(key)!||version===publishedStudies.get(key)&&modifiedMs>=previous.modifiedMs
   :modifiedMs>=previous.modifiedMs))){
   previous.title=String(candidate.title||'未命名研究');previous.modifiedMs=modifiedMs;
   if(published)publishedStudies.set(key,version);
  }
  const study=studies.get(key)!;
  if(!Array.isArray(candidate.evidence))continue;
  for(const link of candidate.evidence){
   const evidenceId=link?.anchor?.evidence_id;
   if(typeof evidenceId!=="string"||!evidenceIds.has(evidenceId))continue;
   if(!study.evidenceIds.includes(evidenceId))study.evidenceIds.push(evidenceId);
   const source=evidenceSources.get(evidenceId);
   if(!source)continue;
   sources.set(source.key,source);
   if(!study.sourceKeys.includes(source.key))study.sourceKeys.push(source.key);
  }
 }
 const rows=[...studies.values()].map(row=>({...row,sourceKeys:row.sourceKeys.sort(),evidenceIds:row.evidenceIds.sort()})).sort((a,b)=>b.modifiedMs-a.modifiedMs||a.thesisId.localeCompare(b.thesisId));
 return {studies:rows,sources:[...sources.values()].sort((a,b)=>a.key.localeCompare(b.key))};
}

export function filterResearchStudies(studies:ResearchStudy[],query:string,sourceKey:string):ResearchStudy[]{
 const normalized=query.trim().toLocaleLowerCase();
 return studies.filter(item=>(!sourceKey||item.sourceKeys.includes(sourceKey))&&`${item.title} ${item.branch} ${item.thesisId}`.toLocaleLowerCase().includes(normalized));
}
