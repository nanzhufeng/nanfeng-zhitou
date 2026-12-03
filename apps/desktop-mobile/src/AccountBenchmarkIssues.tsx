import {accountBenchmarks} from './accountAnalysis';
export function AccountBenchmarkIssues({issues={},onRetry}:{issues?:Record<string,string>;onRetry?:()=>void}){
 const entries=Object.entries(issues);
 if(!entries.length)return null;
 return <div className="analysis-benchmark-error" role="status"><div>{entries.map(([id,issue])=><p key={id}>{accountBenchmarks.find(b=>b.id===id)?.name??(id==='fx_usdcny'?'美元兑人民币':id)}：{issue}</p>)}</div>{onRetry&&<button type="button" className="analysis-action" onClick={onRetry}>重试指数</button>}</div>;
}
