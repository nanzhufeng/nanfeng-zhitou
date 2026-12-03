import {useEffect,useState} from 'react';
import {alibabaQuarterSource,readAlibabaQuarter} from './alibabaQuarterDisclosure';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
export function ResearchAlibabaQuarter({fact}:{fact:Record<string,unknown>}){
 const [state,setState]=useState<{fact:Record<string,unknown>;pages?:{number:number;text:string}[];error?:string}|null>(null);
 useEffect(()=>{let active=true;void readAlibabaQuarter(Uint8Array.from(fact.document as number[])).then(r=>{if(active)setState({fact,pages:r.pages})},e=>{if(active)setState({fact,error:String(e)})});return()=>{active=false}},[fact]);
 if(state?.fact!==fact)return null;if(state.error)return <p role="alert">{state.error}</p>;
 return <section aria-label="阿里季度PDF归档摘录"><h4>阿里2026年6月季度报告</h4>
  <WorkspaceRecordFields rows={[["官方原件",alibabaQuarterSource.url],["发布日期","2026-08-20 · 香港，未披露时刻"],["可用时间边界","香港次日零时；不代表精确发布时刻"],["完整PDF校验值",alibabaQuarterSource.sha256]]}/>
  <p>以下为此份完整PDF对应的已核对逐页文字摘录，页号沿原件；图表排版以原PDF为准。第14页完整资本支出与第25页调整后自由现金流口径不同。</p>
  {state.pages?.map(p=><details key={p.number}><summary>PDF第{p.number}页</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{p.text}</pre></details>)}
 </section>;
}
