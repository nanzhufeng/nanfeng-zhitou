/** Public market responses only. Never store identity, account or portfolio data here. */
type Snapshot={body:string;fetchedMs:number};
const storageKey='nanfeng.public-display.v1',limit=1_500_000;
let memory:Record<string,Snapshot>|undefined;
function entries(){
 if(memory)return memory;memory={};
 try{const raw=localStorage.getItem(storageKey);if(raw&&raw.length<=limit){const value=JSON.parse(raw);if(value.version===1&&value.entries&&typeof value.entries==='object')for(const [key,item] of Object.entries(value.entries).slice(-16)){
  const v=item as Snapshot;if(typeof v?.body==='string'&&v.body.length<=500_000&&Number.isSafeInteger(v.fetchedMs)&&v.fetchedMs>0&&v.fetchedMs<=Date.now()+300_000)memory[key]=v;
 }}}catch{/* Unavailable or damaged display cache must not prevent opening a page. */}
 return memory;
}
export function publicSnapshotKey(kind:'quotes'|'chart',symbols:string[],range=''){return JSON.stringify([kind,symbols,range]);}
export function readPublicSnapshot<T>(key:string,parse:(snapshot:Snapshot)=>T):T|undefined{
 const value=entries()[key];if(!value)return;try{return parse(value)}catch{delete entries()[key];return;}
}
/** Called only after the source response has passed its domain parser. */
export function savePublicSnapshot(key:string,value:Snapshot){
 if(value.body.length>500_000)return;const store=entries();delete store[key];store[key]=value;
 let raw=JSON.stringify({version:1,entries:store});
 while(Object.keys(store).length>16||raw.length>limit){delete store[Object.keys(store)[0]];raw=JSON.stringify({version:1,entries:store});}
 try{localStorage.setItem(storageKey,raw)}catch{/* Keep the successful in-memory result if storage is full. */}
}
