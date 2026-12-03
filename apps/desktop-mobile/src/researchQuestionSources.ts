import type {ResearchView} from './ResearchPanel';
import type {ResearchQuestion} from './ResearchQuestions';

type SourceView=Pick<ResearchView,'scope'|'facts'>;
type Scope=ResearchView['scope'];
const sameScope=(a:Scope|undefined,b:Scope|undefined)=>
 (['owner','catalog','entity'] as const).every(key=>typeof a?.[key]==='string'&&a[key].length>0&&a[key]===b?.[key]);

/** Questions may reference only original/evidence facts from their exact scope. */
export function researchQuestionSources(view:SourceView){
 return view.facts.filter(row=>(row.kind==='original'||row.kind==='evidence')&&sameScope(row.fact.scope,view.scope));
}
export function researchQuestionSource(question:ResearchQuestion,view:SourceView){
 if(!question.source_fact_id||!sameScope(question.scope,view.scope))return undefined;
 return researchQuestionSources(view).find(row=>row.fact.id===question.source_fact_id);
}
