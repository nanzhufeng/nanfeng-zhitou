import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Browser} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Browser();const window=browser.newPage().mainFrame.window;
for(const k of ['window','document','navigator','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])Object.defineProperty(globalThis,k,{value:window[k],configurable:true});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true},appType:'custom'});
const {AccountRiskPanel}=await server.ssrLoadModule('/src/AccountRiskPanel.tsx');
after(async()=>{await server.close();await browser.close()});
const risk={samples:20,from_ms:1790812800000,to_ms:1792454400000,interval_ms:null,annualized:false,mean_return:null,volatility:null,sharpe:null,beta:[],reference:null,issues:['风险统计需要连续、等长且收益已核对的来源区间'],reported_daily:{source_sha256:'a'.repeat(64),origin_date:'2026-10-01',source_dates:[1790812800000,1792454400000],samples:20,annualized:false,mean_return:{lower:'0.1',upper:'0.1'},volatility:{lower:'0.102597835208',upper:'0.102597835209'},issues:[]}};
test('reported daily volatility is visible and distinct from software certification; masking removes values',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 try{
  await act(async()=>root.render(h(AccountRiskPanel,{value:risk,masked:false,onReference:()=>{}})));
  assert.match(node.textContent,/原报每日收益波动/);assert.match(node.textContent,/10.26/);assert.match(node.textContent,/不年化/);
  assert.doesNotMatch(node.querySelector('.analysis-empty-copy')?.textContent??'',/风险统计需要连续/);
  assert.match(node.textContent,/券商.*时间加权/);assert.match(node.textContent,/未作本软件.*认证/);
  await act(async()=>root.render(h(AccountRiskPanel,{value:risk,masked:true,onReference:()=>{}})));
  assert.doesNotMatch(node.textContent,/10.26|10%|aaaaaaaa/);assert.match(node.textContent,/••••/);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('asset share preserves source risk meaning and hides its original fingerprint when masked',async()=>{
 const {accountAnalysisShare}=await server.ssrLoadModule('/src/accountAnalysisShare.ts');
 const value={version:'broker-account-analysis-v1',account:'SYNTHETIC',selected_raw_id:'x',periods:[],rows:[],from_date:null,to_date:null,issues:[],snapshot:null,risk};
 const options={value,rows:[],masked:false,accountLabel:'合成账户',tab:'资产情况',method:'twr',metric:'rate',benchmarks:[]};
 const text=accountAnalysisShare(options);assert.match(text,/原报每日收益波动 10.26/);assert.match(text,/软件核对风险/);assert.match(text,/aaaaaaaa/);
 const masked=accountAnalysisShare({...options,masked:true});assert.doesNotMatch(masked,/10.26|10%|aaaaaaaa/);assert.match(masked,/••••/);
});
