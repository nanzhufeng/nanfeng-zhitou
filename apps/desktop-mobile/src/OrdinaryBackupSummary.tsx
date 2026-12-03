import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
const count=(value:unknown,missingZero=false)=>value===undefined&&missingZero?'0':typeof value==='number'&&Number.isSafeInteger(value)&&value>=0?String(value):'未提供';
export function OrdinaryBackupSummary({summary,label}:{summary:Record<string,unknown>|undefined;label:string}){
 const main=[['watchlist_entries','自选'],['research_facts','研究记录'],['valuation_facts','估值记录'],['decisions','正式决定']] as const;
 const tables=summary?.table_rows,rows=tables&&typeof tables==='object'&&!Array.isArray(tables)?tables as Record<string,unknown>:undefined;
 const other:[string,string][]=[['证券',count(summary?.securities)],['研究问题',count(summary?.questions)],['财报快照',count(rows?.ordinary_cash_snapshots)],['补充财报及更正',count(rows?.ordinary_financial_supplements)],['盈利预期快照',count(rows?.ordinary_estimate_snapshots)],['跟踪记录',count(summary?.watch_facts)],['提醒处理',count(summary?.handling)]];
 if(summary?.market_included===true)other.push(['产业观察',count(summary.market_insights,true)],['观察修订',count(summary.market_reviews,true)],['原文关联',count(summary.market_original_links,true)]);
 if(summary?.monitoring_included===true)other.push(['指标规则版本',count(summary.monitoring_versions,true)]);
 return <div className="ordinary-backup-summary" role="group" aria-label={label}><h4>{label}</h4><WorkspaceRecordFields rows={main.map(([key,title])=>[title,count(summary?.[key])] as const)}/>{summary?.market_included!==true&&<p>产业观察：未包含（旧备份）</p>}{summary?.monitoring_included!==true&&<p>指标规则：未包含（旧备份）</p>}<details><WorkspaceDisclosureSummary>其他内容统计</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={other}/></details></div>;
}
