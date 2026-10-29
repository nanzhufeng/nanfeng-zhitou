import type {BrokerAutoSettings,MonthView} from './BrokerMonthSettings';

const offset=8*60*60*1000;
const stamp=(year:number,month:number,day:number,hour:number)=>Date.UTC(year,month,day,hour)-offset;
const time=(ms:number)=>new Date(ms).toLocaleString('zh-CN',{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hour12:false});
const terminal=new Set(['authentication','ip_restricted','invalid_query','invalid_reference','credential_echo','invalid_response','too_large','redirect_refused']);
export function brokerAutoStatus(settings:BrokerAutoSettings,view:MonthView|null,now:number):string{
 const c=settings.config;if(!c?.enabled)return '自动下载未启用。';
 const date=new Date(now+offset),year=date.getUTCFullYear(),month=date.getUTCMonth();
 const previous=new Date(Date.UTC(year,month,0));
 const period=`${previous.getUTCFullYear()}-${String(previous.getUTCMonth()+1).padStart(2,'0')}`;
 const nextMonth=stamp(year,month+1,6,10);
 const slots=Array.from({length:10},(_,i)=>stamp(year,month,6+Math.floor(i/2),i%2?22:10));
 if(!view)return '自动下载状态待读取，请读取单月状态。';
 if(view.raw.some(r=>r.account===c.account&&r.query_id===c.query_id&&r.period===period&&r.envelope_accepted))return `${period} 已归档；下次检查 ${time(nextMonth)}（北京时间）。`;
 const jobs=view.jobs.filter(j=>j.request.account===c.account&&j.request.query_id===c.query_id&&j.request.period===period);
 const blocked=jobs.find(j=>['requesting','request_unknown','quarantined','cancelled'].includes(j.state));
 if(blocked)return `${period} ${blocked.state==='cancelled'?'任务已取消':blocked.state==='quarantined'?'原件校验未通过':'请求结果尚未确认'}，自动重发已停止；请核对下方原任务。`;
 const job=jobs[0];
 if(job?.failure&&terminal.has(job.failure))return `${period} 自动下载已停止；请先按下方失败原因处理连接配置。`;
 if(job&&['prepared','generating','get_unknown'].includes(job.state)&&(job.request.credential.id!==c.credential.id||job.request.credential.version!==c.credential.version))return `${period} 原任务使用旧Token，已暂停自动请求；请核对原任务及当前Token。`;
 if(now<slots[0])return `下次检查 ${time(slots[0])}（北京时间），读取 ${period} 月报。`;
 const due=slots.filter(s=>s<=now).at(-1)!;
 if(job?.state==='prepared'||settings.last_slot===null||settings.last_slot<due)return `${period} 月报待执行；已到检查时段，解锁并保持App运行后补检查。`;
 const next=slots.find(s=>s>now);
 if(next)return `${period} 月报${job&&['generating','get_unknown'].includes(job.state)?'待续取':'待再次检查'}；下次 ${time(next)}（北京时间）。`;
 return `${period} 本月自动检查时段已结束，仍未归档；可在下方手动补齐。下次月度检查 ${time(nextMonth)}（北京时间）。`;
}
