import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://research-text.invalid'});
for(const key of ['window','document','HTMLElement','Event','Node'])globalThis[key]=key==='window'?browser:browser[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
browser.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchDocumentBody}=await server.ssrLoadModule('/src/ResearchDocumentPreview.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const fact=(id,text,locator)=>({id,document:[...new TextEncoder().encode(text)],canonical_source:{url:'https://www.sec.gov/'},locator});
async function mounted(run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await run({host,render:(kind,f)=>act(async()=>root.render(h(ResearchDocumentBody,{kind,fact:f,reading:true})))})}finally{await act(async()=>root.unmount());host.remove()}}
const button=(host,label)=>[...host.querySelectorAll('button')].find(e=>e.textContent===label);
test('long original pages reconstruct every Unicode byte in order without mounting the full document',async()=>{
 const text='A'.repeat(7999)+'🌿中文\n'.repeat(43000)+'最后一行';
 const raw=fact('original-A',text),saved=structuredClone(raw);
 await mounted(async({host,render})=>{await render('original',raw);let reconstructed='',pages=0;
  assert.equal(button(host,'上一段').disabled,true);
  do{const shown=host.querySelector('pre').textContent;assert.ok(shown.length<=8000);assert.equal(shown.includes('�'),false);reconstructed+=shown;pages++;const next=button(host,'下一段');if(next.disabled)break;await act(async()=>next.click())}while(pages<100);
  assert.equal(reconstructed,text);assert.ok(pages>20);assert.deepEqual(raw,saved,'reader cannot mutate archive or locator');
  await act(async()=>button(host,'上一段').click());assert.equal(button(host,'下一段').disabled,false);
  await render('original',fact('other-company','另一家公司'));assert.equal(host.querySelector('pre').textContent,'另一家公司');assert.equal(button(host,'下一段'),undefined);
 });
});
test('evidence opens at its exact multibyte locator, including a highlight spanning segment boundaries',async()=>{
 const before='前'.repeat(10000),excerpt='证据🌿'.repeat(2000),after='后'.repeat(10000),text=before+excerpt+after;
 const start=new TextEncoder().encode(before).length,end=start+new TextEncoder().encode(excerpt).length;
 await mounted(async({host,render})=>{await render('evidence',fact('evidence-A',text,{byte_start:start,byte_end:end,label:'实际字节定位'}));
  assert.match(host.textContent,/第 2 \/ /);let highlighted=host.querySelector('mark').textContent;
  while(!button(host,'下一段').disabled){await act(async()=>button(host,'下一段').click());highlighted+=host.querySelector('mark')?.textContent??'';}
  assert.equal(highlighted,excerpt);
  await render('evidence',fact('evidence-invalid',text,{byte_start:1,byte_end:end,label:'无效定位'}));assert.equal(host.querySelector('pre'),null);assert.match(host.textContent,/切断UTF-8/);
 });
});
