import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(()=>server.close());
const list=await server.ssrLoadModule('/src/ordinaryWatchlistStore.ts'),management=await server.ssrLoadModule('/src/watchlistManagementStore.ts');
const securities=['MSFT','GOOG','NVDA'].map(symbol=>({id:`US:${symbol}:USD:stock`,symbol,name:symbol,venue:'US',currency:'USD',kind:'stock'}));
function fixture(){const data=new Map([['saved-research','keep research bytes']]);const storage={getItem:k=>data.get(k)??null,setItem:(k,v)=>data.set(k,v)};securities.forEach((e,i)=>list.writeOrdinaryWatchlist(storage,'account:test',i,e,true,100+i));const read=()=>list.readOrdinaryWatchlist(storage,'account:test'),layout=()=>management.readWatchlistManagement(storage,'account:test');return {data,storage,read,layout,save:action=>management.writeWatchlistManagement(storage,'account:test',read().revision,layout().revision,action)};}
test('pin, manual order, multiple groups and rename survive reload; group removal preserves securities',()=>{
 const f=fixture(),original=f.storage.getItem(list.ordinaryWatchlistKey('account:test'));
 f.save({type:'pin',id:securities[2].id});assert.equal(management.orderedWatchlist(f.read(),f.layout())[0].symbol,'NVDA');
 f.save({type:'move',id:securities[1].id,target:securities[0].id});assert.deepEqual(management.orderedWatchlist(f.read(),f.layout()).map(e=>e.symbol),['NVDA','GOOG','MSFT']);
 for(const [id,name] of [['g1','科技'],['g2','观察']])f.save({type:'group-create',id,name});
 f.save({type:'assign',ids:securities.slice(0,2).map(e=>e.id),groups:['g1','g2']});
 f.save({type:'group-rename',id:'g1',name:'核心'});assert.equal(f.layout().groups[0].name,'核心');assert.equal(management.orderedWatchlist(f.read(),f.layout(),'g1').length,2);
 f.save({type:'group-delete',id:'g1'});assert.equal(f.read().entries.length,3);assert.deepEqual(f.layout().members[securities[0].id],['g2']);
 assert.equal(f.storage.getItem(list.ordinaryWatchlistKey('account:test')),original);assert.equal(f.data.get('saved-research'),'keep research bytes');
 assert.equal(management.readWatchlistManagement(f.storage,'account:other').groups.length,0);
});
test('batch removal is one version write; re-adding does not resurrect removed pins or membership',()=>{
 const f=fixture();f.save({type:'pin',id:securities[0].id});f.save({type:'group-create',id:'g',name:'科技'});f.save({type:'assign',ids:[securities[0].id],groups:['g']});
 const previous=f.read().revision;list.removeOrdinaryWatchlistEntries(f.storage,'account:test',previous,securities.slice(0,2).map(e=>e.id));assert.equal(f.read().revision,previous+1);assert.equal(f.read().entries.length,1);
 list.writeOrdinaryWatchlist(f.storage,'account:test',f.read().revision,securities[0],true,200);
 const current=management.currentWatchlistManagement(f.layout(),f.read());assert.equal(current.pinned.includes(securities[0].id),false);assert.equal(current.members[securities[0].id],undefined);assert.equal(f.data.get('saved-research'),'keep research bytes');
});
test('stale versions, duplicate group names, corrupt data and failed storage never reset original records',()=>{
 const f=fixture();f.save({type:'group-create',id:'g',name:'科技'});let before=[...f.data];assert.throws(()=>f.save({type:'group-create',id:'other',name:'科技'}),/已存在/);assert.deepEqual([...f.data],before);
 assert.throws(()=>management.writeWatchlistManagement(f.storage,'account:test',0,1,{type:'pin',id:securities[0].id}),/其他窗口/);assert.deepEqual([...f.data],before);
 assert.throws(()=>list.removeOrdinaryWatchlistEntries(f.storage,'account:test',0,[securities[0].id]));assert.deepEqual([...f.data],before);
 f.storage.setItem(management.watchlistManagementKey('account:test'),'{bad');before=[...f.data];assert.throws(()=>f.save({type:'pin',id:securities[0].id}));assert.deepEqual([...f.data],before);
 const g=fixture();before=[...g.data];assert.throws(()=>management.writeWatchlistManagement({getItem:g.storage.getItem,setItem:()=>{throw Error('quota')}},'account:test',3,0,{type:'pin',id:securities[0].id}),/quota/);assert.deepEqual([...g.data],before);
});
test('quick edit atomically saves pin and groups through the existing owner and revision boundary',()=>{
 const f=fixture();f.save({type:'group-create',id:'g1',name:'长期'});const before=f.layout().revision,source=f.storage.getItem(list.ordinaryWatchlistKey('account:test'));
 f.save({type:'quick-edit',id:securities[0].id,pinned:true,groups:['g1']});assert.equal(f.layout().revision,before+1);assert.deepEqual(f.layout().pinned,[securities[0].id]);assert.deepEqual(f.layout().members[securities[0].id],['g1']);assert.equal(f.storage.getItem(list.ordinaryWatchlistKey('account:test')),source,'presentation edits retain sourced security declarations');
 const saved=f.storage.getItem(management.watchlistManagementKey('account:test'));assert.throws(()=>f.save({type:'quick-edit',id:securities[0].id,pinned:false,groups:['missing']}),/分组/);assert.equal(f.storage.getItem(management.watchlistManagementKey('account:test')),saved,'invalid group must not partially unpin');
 assert.throws(()=>management.writeWatchlistManagement(f.storage,'account:test',f.read().revision,before,{type:'quick-edit',id:securities[0].id,pinned:false,groups:[]}),/其他窗口/);assert.equal(f.storage.getItem(management.watchlistManagementKey('account:test')),saved);
 f.save({type:'quick-edit',id:securities[0].id,pinned:false,groups:[]});assert.deepEqual(f.layout().pinned,[]);assert.deepEqual(f.layout().members[securities[0].id],[]);
});

test('remarks extend existing management data without changing the watchlist and stay bound to its active entry',()=>{
 const f=fixture(),id=securities[0].id,scope='account:test';
 const original=f.storage.getItem(list.ordinaryWatchlistKey(scope));
 assert.equal(f.layout().notes,undefined);
 f.save({type:'note',id,text:'  关注财报\r\n核对估算  '});
 assert.deepEqual(f.layout().notes,{[id]:'关注财报\n核对估算'});
 assert.equal(f.storage.getItem(list.ordinaryWatchlistKey(scope)),original);
 assert.equal(management.readWatchlistManagement(f.storage,'account:other').notes,undefined);
 f.save({type:'note',id,text:'   '});
 assert.deepEqual(f.layout().notes,{});
 f.save({type:'note',id,text:'原自选备注'});
 list.writeOrdinaryWatchlist(f.storage,scope,f.read().revision,securities[0],false,900);
 assert.deepEqual(management.currentWatchlistManagement(f.layout(),f.read()).notes,{});
 list.writeOrdinaryWatchlist(f.storage,scope,f.read().revision,securities[0],true,901);
 assert.deepEqual(management.currentWatchlistManagement(f.layout(),f.read()).notes,{});
 assert.throws(()=>f.save({type:'note',id,text:'长'.repeat(management.watchlistNoteLimit+1)}),/备注格式/);
});
