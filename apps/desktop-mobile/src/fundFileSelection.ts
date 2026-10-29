// The system picker pauses Android and unmounts the private workspace. Keep only
// its user-selected File in memory, bound to the same account, until access returns.
export const fundFileReady='nanfeng-fund-file-ready';
type Selection={owner:string;kind:'json'|'image';channel:string;file:File;expires:number};
let owner='',generation=0,input:HTMLInputElement|null=null,pending:Selection|null=null,timer:number|undefined;
export function bindFundFileOwner(next:string){if(next===owner)return;owner=next;generation++;pending=null;input?.remove();input=null;window.clearTimeout(timer)}
export function hasFundFile(account:string){if(pending&&pending.expires<Date.now())pending=null;return !!account&&pending?.owner===account&&owner===account}
export function takeFundFile(account:string){if(!hasFundFile(account))return null;const result=pending;pending=null;window.clearTimeout(timer);return result}
export function chooseFundFile(account:string,kind:'json'|'image',channel=''){
 if(!account||account!==owner)throw Error('请返回当前账户的基金页后重新选择文件');
 generation++;const ticket=generation;pending=null;input?.remove();window.clearTimeout(timer);
 const node=document.createElement('input');input=node;node.type='file';node.accept=kind==='json'?'.json':'image/png,image/jpeg';node.hidden=true;node.dataset.fundFilePicker='true';document.body.append(node);
 const remove=()=>{node.remove();if(input===node)input=null};
 node.addEventListener('cancel',remove,{once:true});
 node.addEventListener('change',()=>{const file=node.files?.[0];remove();if(ticket!==generation||account!==owner||!file)return;pending={owner:account,kind,channel,file,expires:Date.now()+600000};window.dispatchEvent(new Event(fundFileReady))},{once:true});
 timer=window.setTimeout(()=>{if(ticket===generation){generation++;pending=null;remove()}},600000);
 node.click();
}
