import {readOrdinaryWatchlist,type OrdinaryWatchlist} from './ordinaryWatchlistStore';
export const watchlistNoteLimit=200;
export type WatchlistManagement={version:1;revision:number;order:string[];pinned:string[];groups:{id:string;name:string}[];members:Record<string,string[]>;anchors:Record<string,number>;notes?:Record<string,string>};
export type WatchlistManagementAction={type:'quick-edit';id:string;pinned:boolean;groups:string[]}|{type:'pin';id:string}|{type:'note';id:string;text:string}|{type:'move';id:string;target:string}|{type:'group-create';id:string;name:string}|{type:'group-rename';id:string;name:string}|{type:'group-delete';id:string}|{type:'group-move';id:string;target:string}|{type:'assign';ids:string[];groups:string[]};
export const watchlistManagementKey=(scope:string)=>`nanfeng.watchlist-management.v1:${encodeURIComponent(scope)}`;
const empty=():WatchlistManagement=>({version:1,revision:0,order:[],pinned:[],groups:[],members:{},anchors:{}});
const unique=(v:unknown,max=500):v is string[]=>Array.isArray(v)&&v.length<=max&&v.every(x=>typeof x==='string'&&x.length>0&&x.length<=128)&&new Set(v).size===v.length;
function validate(v:WatchlistManagement):WatchlistManagement{
 if(!v||Object.keys(v).filter(key=>key!=='notes').sort().join(',')!=='anchors,groups,members,order,pinned,revision,version'||v.version!==1||!Number.isSafeInteger(v.revision)||v.revision<0||!unique(v.order)||!unique(v.pinned)||!Array.isArray(v.groups)||v.groups.length>50||!v.members||Array.isArray(v.members)||typeof v.members!=='object'||!v.anchors||Array.isArray(v.anchors)||typeof v.anchors!=='object')throw Error('自选管理资料无法读取，请重试。');
 if(v.groups.some(g=>!g||Object.keys(g).sort().join(',')!=='id,name'||!/^[a-zA-Z0-9_-]{1,64}$/.test(g.id)||typeof g.name!=='string'||!g.name.trim()||g.name!==g.name.trim()||g.name.length>24||/[\u0000-\u001f]/.test(g.name))||new Set(v.groups.map(g=>g.id)).size!==v.groups.length||new Set(v.groups.map(g=>g.name)).size!==v.groups.length)throw Error('自选分组无法读取，请重试。');
 if(Object.keys(v.anchors).length>500||Object.entries(v.anchors).some(([id,at])=>!id||id.length>128||!Number.isSafeInteger(at)||at<=0)||v.order.some(id=>!Object.hasOwn(v.anchors,id))||v.pinned.some(id=>!v.order.includes(id))||Object.entries(v.members).some(([id,groups])=>!v.order.includes(id)||!unique(groups,50)||groups.some(group=>!v.groups.some(g=>g.id===group))))throw Error('自选管理资料无法读取，请重试。');
 if(v.notes!==undefined&&(!v.notes||Array.isArray(v.notes)||typeof v.notes!=='object'||Object.entries(v.notes).some(([id,note])=>!v.order.includes(id)||typeof note!=='string'||!note||note.trim()!==note||note.length>watchlistNoteLimit||/[\u0000-\u0008\u000b-\u001f]/.test(note))))throw Error('自选备注无法读取，请重试。');
 return v;
}
export function readWatchlistManagement(storage:Pick<Storage,'getItem'>,scope:string){const raw=storage.getItem(watchlistManagementKey(scope));if(raw===null)return empty();if(raw.length>200000)throw Error('自选管理资料无法读取，请重试。');return validate(JSON.parse(raw));}
export function currentWatchlistManagement(layout:WatchlistManagement,view:OrdinaryWatchlist):WatchlistManagement{
 const valid=new Set(view.entries.filter(e=>layout.anchors[e.id]===e.changed_ms).map(e=>e.id));
 const order=[...layout.order.filter(id=>valid.has(id)),...view.entries.filter(e=>!valid.has(e.id)||!layout.order.includes(e.id)).map(e=>e.id)];
 return {...layout,order,pinned:layout.pinned.filter(id=>valid.has(id)),members:Object.fromEntries(Object.entries(layout.members).filter(([id])=>valid.has(id))),anchors:Object.fromEntries(view.entries.map(e=>[e.id,e.changed_ms])),
  ...(layout.notes?{notes:Object.fromEntries(Object.entries(layout.notes).filter(([id])=>valid.has(id)))}:{})};
}
export function orderedWatchlist(view:OrdinaryWatchlist,layout:WatchlistManagement,group=''){
 const effective=currentWatchlistManagement(layout,view),byId=new Map(view.entries.map(e=>[e.id,e]));
 return [...effective.order.filter(id=>effective.pinned.includes(id)),...effective.order.filter(id=>!effective.pinned.includes(id))].filter(id=>!group||(effective.members[id]??[]).includes(group)).map(id=>byId.get(id)!);
}
export function writeWatchlistManagement(storage:Pick<Storage,'getItem'|'setItem'>,scope:string,listRevision:number,revision:number,action:WatchlistManagementAction){
 const view=readOrdinaryWatchlist(storage,scope),saved=readWatchlistManagement(storage,scope);
 if(view.revision!==listRevision||saved.revision!==revision)throw Error('自选已在其他窗口变化，请刷新后重试。');
 if((action.type==='group-create'||action.type==='group-rename')&&saved.groups.some(g=>g.name===action.name.trim()&&g.id!==action.id))throw Error('分组名称已存在。');
 const next=currentWatchlistManagement(saved,view),has=(id:string)=>next.order.includes(id),group=(id:string)=>next.groups.some(g=>g.id===id);
 const move=(items:string[],id:string,target:string)=>{if(!items.includes(id)||!items.includes(target))throw Error('排序对象已变化。');const from=items.indexOf(id),to=items.indexOf(target);items.splice(from,1);items.splice(to,0,id);};
 if(action.type==='pin'){if(!has(action.id))throw Error('证券已移出自选。');const wasPinned=next.pinned.includes(action.id);next.pinned=wasPinned?next.pinned.filter(id=>id!==action.id):[action.id,...next.pinned];if(!wasPinned)next.order=[action.id,...next.order.filter(id=>id!==action.id)];}
 else if(action.type==='quick-edit'){
  if(!has(action.id))throw Error('证券已移出自选。');
  if(typeof action.pinned!=='boolean'||!unique(action.groups,50)||action.groups.some(id=>!group(id)))throw Error('分组已变化，请重新核对。');
  const wasPinned=next.pinned.includes(action.id);next.pinned=action.pinned?wasPinned?next.pinned:[action.id,...next.pinned]:next.pinned.filter(id=>id!==action.id);
  if(action.pinned&&!wasPinned)next.order=[action.id,...next.order.filter(id=>id!==action.id)];next.members[action.id]=[...action.groups];
 }
 else if(action.type==='note'){
  if(!has(action.id))throw Error('证券已移出自选。');
  const text=action.text.replace(/\r\n?/g,'\n').trim();
  if(text.length>watchlistNoteLimit||/[\u0000-\u0008\u000b-\u001f]/.test(text))throw Error('备注格式无效，请检查后重试。');
  next.notes={...next.notes};
  if(text)next.notes[action.id]=text;
  else delete next.notes[action.id];
 }
 else if(action.type==='move'){if(next.pinned.includes(action.id)!==next.pinned.includes(action.target))throw Error('请先统一置顶状态再排序。');move(next.order,action.id,action.target);}
 else if(action.type==='assign'){if(!unique(action.ids)||!action.ids.length||action.ids.some(id=>!has(id))||!unique(action.groups,50)||action.groups.some(id=>!group(id)))throw Error('分组或证券已变化。');for(const id of action.ids)next.members[id]=[...action.groups];}
 else if(action.type==='group-create')next.groups=[...next.groups,{id:action.id,name:action.name.trim()}];
 else if(action.type==='group-rename'){if(!group(action.id))throw Error('分组已删除。');next.groups=next.groups.map(g=>g.id===action.id?{...g,name:action.name.trim()}:g);}
 else if(action.type==='group-delete'){if(!group(action.id))throw Error('分组已删除。');next.groups=next.groups.filter(g=>g.id!==action.id);next.members=Object.fromEntries(Object.entries(next.members).map(([id,groups])=>[id,groups.filter(g=>g!==action.id)]));}
 else if(action.type==='group-move'){const order=next.groups.map(g=>g.id);move(order,action.id,action.target);next.groups=order.map(id=>next.groups.find(g=>g.id===id)!);}
 next.revision++;validate(next);const raw=JSON.stringify(next);
 if(raw.length>200000)throw Error('自选管理资料已达到容量上限。');
 storage.setItem(watchlistManagementKey(scope),raw);if(storage.getItem(watchlistManagementKey(scope))!==raw)throw Error('保存结果未核实，请刷新自选。');return next;
}
