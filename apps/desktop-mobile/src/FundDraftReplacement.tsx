import {useState} from "react";

export function useFundReplacement(dirty:boolean,uncertain=false){
 const [pending,setPending]=useState<(()=>void)|null>(null);
 function replace(action:()=>void){if(uncertain)return;if(dirty)setPending(()=>action);else action()}
 const notice=pending?<section role="alert" aria-label="基金草稿替换确认"><p>更换来源会丢弃本表单未保存输入；已归档资料与确认记录保留。</p><button type="button" onClick={()=>setPending(null)}>继续编辑当前基金草稿</button><button type="button" onClick={()=>{pending();setPending(null)}}>丢弃本表单草稿并更换来源</button></section>:null;
 return {replace,notice};
}
