import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {webcrypto} from 'node:crypto';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFileSync} from 'node:fs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundOriginalArchive}=await server.ssrLoadModule('/src/FundOriginalArchive.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const choices=[{account_reference:'account',account_label:'本地合成账户',account_legacy_unverified:false,receipt:{},file:{id:'source',name:'synthetic.json',parsed:{fund_code:'SYNTHETIC'}}}];
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){await act(async()=>{const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);e.click()})}
async function prepare(c){await click(c,'读取当前账户原件归属');await change(c,'原件归属基金','source');await change(c,'原报告来源','本人合成基金原件.txt');await change(c,'原报告UTC发布时间','2020-01-01T00:00');await change(c,'原报告正文','synthetic uploaded fund original');await click(c,'生成原报告待核对内容');await act(async()=>c.querySelector('[aria-label="确认基金原件本地授权"]').click())}
function fixture(request){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let locked=false;const props={profileId:'profile',accountReference:'account',disabled:false,request,onDirtyChange:()=>{},onLockedChange:v=>{locked=v}};return {c,root,props,get locked(){return locked},async close(){await act(async()=>root.unmount());c.remove()}}}
test('a genuinely fresh account prepares its first document without reading any confirmed fund and recovers an uncertain save',async()=>{
 const accountScope={owner:'1'.repeat(32),platform:'southern',account_reference:'4'.repeat(32),profile_id:'5'.repeat(32)};
 let saved,uploads=0;const actions=[];
 const f=fixture(async o=>{actions.push(o.action);if(o.action==='fund_account_original_scope')return {fund_account_original_scope:accountScope};if(o.action==='fund_account_original_archive'){saved=o.original;uploads++;throw Error('lost account receipt')};if(o.action==='fund_originals')return {fund_originals:{rows:[{id:saved.id}],next_offset:null}};if(o.action==='fund_original_candidate')return {fund_account_original:saved};throw Error(o.action)});
 try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await click(f.c,'准备当前账户首份原件');assert.ok(f.c.querySelector('[aria-label="图像OCR语言"]'));await change(f.c,'原报告来源','fresh-account.txt');await change(f.c,'原报告UTC发布时间','2020-01-01T00:00');await change(f.c,'原报告正文','first synthetic account original');await click(f.c,'生成原报告待核对内容');await act(async()=>f.c.querySelector('[aria-label="确认基金原件本地授权"]').click());await click(f.c,'保存基金加密原件');assert.equal(f.locked,true);await click(f.c,'核对本次基金原件保存');assert.equal(f.locked,false);assert.equal(uploads,1);assert.deepEqual(saved.scope,accountScope);assert.equal(Buffer.from(saved.document).toString(),'first synthetic account original');assert.equal(actions.some(a=>a==='fund_view'||a==='fund_original_scope'||a==='fund_original_archive'),false);await act(async()=>{const detail=f.c.querySelector(`[aria-label="研究正文 ${saved.id}"]`);detail.open=true;detail.dispatchEvent(new window.Event('toggle'))});assert.match(f.c.textContent,/first synthetic account original/)}finally{await f.close()}
});
test('fund upload uses normal form, locks an uncertain save and recovers exact persisted original without resending',async()=>{
 let saved,uploads=0,readFail=true;
 const f=fixture(async o=>{if(o.action==='fund_view')return {fund_view:{files:choices}};if(o.action==='fund_original_scope')return {fund_original_scope:scope};if(o.action==='fund_original_archive'){saved=o.original;uploads++;throw Error('lost response after commit')};if(o.action==='fund_originals')return {fund_originals:{rows:[{id:saved.id}],next_offset:null}};if(o.action==='fund_original_candidate'){if(readFail)throw Error('offline');return {fund_original:saved}};throw Error(o.action)});
 try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f.c);await click(f.c,'保存基金加密原件');assert.equal(uploads,1);assert.equal(f.locked,true);assert.match(f.c.textContent,/结果未确定/);await click(f.c,'核对本次基金原件保存');assert.equal(f.locked,true);readFail=false;await click(f.c,'核对本次基金原件保存');assert.equal(uploads,1);assert.equal(f.locked,false);assert.match(f.c.textContent,/已精确重读/);assert.deepEqual(saved.scope,scope);assert.equal(Buffer.from(saved.document).toString(),'synthetic uploaded fund original');assert.equal(saved.document_sha256,Buffer.from(await webcrypto.subtle.digest('SHA-256',Uint8Array.from(saved.document))).toString('hex'))}finally{await f.close()}
});
test('complete paginated absence releases uncertain lock, preserves input and requires renewed authorization',async()=>{
 let uploads=0;const offsets=[];
 const f=fixture(async o=>{if(o.action==='fund_view')return {fund_view:{files:choices}};if(o.action==='fund_original_scope')return {fund_original_scope:scope};if(o.action==='fund_original_archive'){uploads++;throw Error('rejected before commit')};if(o.action==='fund_originals'){offsets.push(o.offset);return {fund_originals:{rows:[],next_offset:o.offset===0?50:null}}};throw Error(o.action)});
 try{await act(async()=>f.root.render(h(FundOriginalArchive,f.props)));await prepare(f.c);await click(f.c,'保存基金加密原件');await click(f.c,'核对本次基金原件保存');assert.deepEqual(offsets,[0,50]);assert.equal(f.locked,false);assert.equal(uploads,1);assert.equal(f.c.querySelector('[aria-label="确认基金原件本地授权"]').checked,false);assert.equal(f.c.querySelector('[aria-label="原报告正文"]').value,'synthetic uploaded fund original');await change(f.c,'原报告来源','corrected.txt');assert.equal(f.c.querySelector('[aria-label="确认基金原件本地授权"]'),null)}finally{await f.close()}
});
test('scope response after leaving account cannot repopulate the next account',async()=>{
 let resolve;const f=fixture(async o=>o.action==='fund_view'?{fund_view:{files:choices}}:new Promise(r=>resolve=r));
 try{await act(async()=>f.root.render(h(FundOriginalArchive,{...f.props,key:'A'})));await click(f.c,'读取当前账户原件归属');await change(f.c,'原件归属基金','source');await act(async()=>f.root.render(h(FundOriginalArchive,{...f.props,key:'B',profileId:'B',accountReference:'B'})));await act(async()=>resolve({fund_original_scope:scope}));assert.equal(f.c.querySelector('[aria-label="本人原报告录入"]'),null)}finally{await f.close()}
});
test('parent fund panel blocks statement confirmation, cancellation and other history previews during original uncertainty',async()=>{
 const {FundPanel}=await server.ssrLoadModule('/src/FundPanel.tsx');
 const profile={id:'profile',account_reference:'account',capabilities:['manual_confirmation'],enabled:true};
 const baseFile={id:'source',profile_id:'profile',name:'synthetic.json',raw:[],raw_sha256:'x',issues:[],parsed:{fund_code:'SYNTHETIC',currency:'CNY',shares:'10',nav:'2'}};
 const row={...choices[0],file:baseFile,receipt:{report:{result:{unknown:{reason:'projection_not_ready'}}}}};
 const unconfirmed={...row,file:{...baseFile,id:'unconfirmed',name:'unconfirmed.json'},receipt:null};
 const view={accounts:[{account:{id:'account',platform:'southern',label:'本地合成账户'},profile}],platforms:[],files:[row,unconfirmed]};
 let saved,confirmCalls=0;
 const request=async o=>{if(o.action==='fund_view')return {fund_view:view};if(o.action==='fund_cancel')return {};if(o.action==='fund_prepare')return {fund_preview:{token:'old-token',file:unconfirmed.file}};if(o.action==='fund_original_scope')return {fund_original_scope:scope};if(o.action==='fund_original_archive'){saved=o.original;throw Error('lost response')};if(o.action==='fund_originals')return {fund_originals:{rows:[{id:saved.id}],next_offset:null}};if(o.action==='fund_original_candidate')return {fund_original:saved};if(o.action==='fund_confirm'){confirmCalls++;throw Error('must be blocked')};throw Error(o.action)};
 const f=fixture(request);
 const button=text=>[...f.c.querySelectorAll('button')].find(e=>e.textContent===text);
 try{await act(async()=>f.root.render(h(FundPanel,{readonly:false,request})));await change(f.c,'本地基金账户','account');await click(f.c,'预览此基金声明');await act(async()=>f.c.querySelector('[aria-label="基金声明确认预览"] input[type="checkbox"]').click());assert.equal(button('明确确认基金声明').disabled,false);await prepare(f.c);await click(f.c,'保存基金加密原件');for(const label of ['明确确认基金声明','取消基金声明预览','预览此基金声明'])assert.equal(button(label).disabled,true,label);assert.equal(confirmCalls,0);await click(f.c,'核对本次基金原件保存');for(const label of ['明确确认基金声明','取消基金声明预览','预览此基金声明'])assert.equal(button(label).disabled,false,label)}finally{await f.close()}
});
if(process.env.NANFENG_FUND_UPLOAD_SNAPSHOT){const native=JSON.parse(readFileSync(process.env.NANFENG_FUND_UPLOAD_SNAPSHOT,'utf8'));
 test('authenticated Native original is readable from the normal fund component',async()=>{const {ResearchDocumentPreview}=await server.ssrLoadModule('/src/ResearchDocumentPreview.tsx');const f=fixture(async()=>({}));try{await act(async()=>f.root.render(h(ResearchDocumentPreview,{kind:'original',fact:native.original})));await act(async()=>{const d=f.c.querySelector(`[aria-label="研究正文 ${native.original.id}"]`);assert.ok(d);d.open=true;d.dispatchEvent(new window.Event('toggle'))});assert.match(f.c.textContent,/synthetic uploaded original; no official claim/);assert.equal(native.original.scope.owner.length,32)}finally{await f.close()}})
}
if(process.env.NANFENG_FUND_ACCOUNT_ORIGINAL_SNAPSHOT){const native=JSON.parse(readFileSync(process.env.NANFENG_FUND_ACCOUNT_ORIGINAL_SNAPSHOT,'utf8'));
 test('fresh account authenticated Native snapshot is read by normal FundPanel transcription and document body',async()=>{
  const {FundPanel}=await server.ssrLoadModule('/src/FundPanel.tsx');const calls=[];
  const f=fixture(async o=>{calls.push(o.action);if(o.action==='fund_view'||o.action==='fund_cancel')return {fund_view:native.fund_view};if(o.action==='fund_originals')return {fund_originals:native.page};if(o.action==='fund_original_candidate')return {fund_account_original:native.original};throw Error(o.action)});
  try{assert.equal(native.fund_view.files.length,0);assert.equal(native.original.scope.owner,native.fund_view.accounts[0].account.owner);assert.equal(native.original.scope.account_reference,native.fund_view.accounts[0].account.id);await act(async()=>f.root.render(h(FundPanel,{readonly:false,request:f.props.request})));await change(f.c,'本地基金账户',native.original.scope.account_reference);await act(async()=>f.c.querySelector('[aria-label="关联已归档基金原件"]').click());await click(f.c,'读取本人已归档原件');await change(f.c,'抄录已归档原件',native.original.id);await act(async()=>{const d=f.c.querySelector(`[aria-label="研究正文 ${native.original.id}"]`);assert.ok(d);d.open=true;d.dispatchEvent(new window.Event('toggle'))});assert.match(f.c.textContent,/first original from a genuinely new synthetic account/);assert.equal(native.page.rows[0].sha256,native.original.document_sha256);assert.deepEqual(calls,['fund_view','fund_cancel','fund_originals','fund_original_candidate'])}finally{await f.close()}
 });
}
