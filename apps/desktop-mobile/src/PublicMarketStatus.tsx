import './security-search.css';
export function PublicMarketStatus({loading,error,time,source='行情自动更新',timeZone,compact=false}:{loading:boolean;error?:string;time?:number;source?:string;onRefresh:()=>void;timeZone?:string;compact?:boolean}){
 const stamp=time?(source.includes('日收盘')?` · 收盘日期 ${new Date(time*1000).toLocaleDateString('zh-CN',{timeZone:'America/New_York'})}`:` · 报价 ${new Date(time*1000).toLocaleString('zh-CN',timeZone?{timeZone}:undefined)}`):'';
 if(compact)return <span className="public-market-caption">{source}{stamp}{error?' · 更新失败，自动重试':loading&&!time&&!source?' · 更新中':''}</span>;
 return <div className="public-market-status"><span>{loading?'正在连接行情…':error?(time?`部分行情刷新失败，已取得的报价保留。${error}`:error):source}{stamp}</span></div>;
}
