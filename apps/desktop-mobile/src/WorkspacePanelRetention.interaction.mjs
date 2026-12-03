import assert from 'node:assert/strict';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid'});for(const key of ['window','document','HTMLElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
try{const {WorkspacePanel}=await server.ssrLoadModule('/src/WorkspacePanel.tsx');let active=true,text='owner one',epoch='one',renders=0,local='';
function Editor({label}){renders++;const [draft,setDraft]=(React=>React.useState(''))(react);return h('section',null,h('p',null,label),h('button',{onClick:()=>{setDraft('unsaved');local='unsaved'}},'edit'),h('output',null,draft))};const react=await import('react');
async function render(){await act(async()=>root.render(h(WorkspacePanel,{active,retainWhileHidden:true,refreshToken:epoch},h(Editor,{label:text}))))}
await render();await act(async()=>host.querySelector('button').click());active=false;await render();const count=renders;text='unrelated parent update';await render();assert.equal(renders,count);assert.equal(host.querySelector('output').textContent,'unsaved');assert.equal(host.querySelector('[hidden]')!==null,true);
epoch='privacy changed';text='private data removed';await render();assert.equal(host.querySelector('p').textContent,'private data removed','authorization/source epochs update hidden content immediately');assert.ok(renders>count);
active=true;await render();assert.equal(host.querySelector('output').textContent,'unsaved','return retains the local draft');assert.equal(host.querySelector('[hidden]'),null);assert.equal(local,'unsaved');console.log('PASS retained module: no unrelated hidden reconciliation, security refresh immediate, visible content fresh, draft retained');
}finally{await act(async()=>root.unmount());await server.close();await window.happyDOM.close()}
