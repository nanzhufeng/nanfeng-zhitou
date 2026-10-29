import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(()=>server.close());
const {securityNameTargets,searchSecuritiesByName}=await server.ssrLoadModule('/src/securityNameSearch.ts');
const {companyLogoCatalog}=await server.ssrLoadModule('/src/companyLogoCatalog.ts');
const security=(symbol,name=symbol,venue='US')=>({id:`${venue}:${symbol}:${venue==='HK'?'HKD':'USD'}:stock`,symbol,name,venue,currency:venue==='HK'?'HKD':'USD',kind:'stock'});
test('all catalog stock English names resolve; mainstream names, abbreviations and case variants work',()=>{
 let count=0;for(const asset of companyLogoCatalog.filter(a=>a.kind==='stock')){assert.ok(securityNameTargets(asset.id).some(t=>asset.symbols.includes(t.symbol)),asset.id);count++;}
 for(const [query,symbol] of [['visa','V'],['Visa','V'],['VISA Inc.','V'],[' microsoft ','MSFT'],['Google','GOOGL'],['Facebook','META'],['Amazon.com','AMZN'],['NVIDIA Corporation','NVDA'],['Bank of America','BAC'],['J.P. Morgan','JPM'],['Taiwan Semiconductor Manufacturing Co Ltd','TSM'],['Berkshire Hathaway','BRK-B'],['Coca Cola','KO'],['Tencent Holdings','0700.HK'],['Advanced Micro Devices','AMD']])assert.ok(securityNameTargets(query).some(t=>t.symbol===symbol),query);
 assert.equal(securityNameTargets('微软').length,0);assert.equal(securityNameTargets('???').length,0);console.log(`Covered ${count} company English-name mappings`);
});
test('provider must verify ticker and market; alias rows rank first and deduplicate',async()=>{
 const visa=security('V','维萨'),other=security('0303.HK','VTECH','HK');const calls=[];
 assert.deepEqual(await searchSecuritiesByName('visa',false,async q=>{calls.push(q);return q==='V'?[visa,other]:[]}),[visa]);assert.deepEqual(calls,['visa','V']);
 assert.deepEqual(await searchSecuritiesByName('visa',false,async()=>[visa]),[visa]);
 assert.deepEqual(await searchSecuritiesByName('visa',false,async q=>q==='V'?[other]:[]),[],'never invent a match from the logo list');
 assert.deepEqual(await searchSecuritiesByName('visa',false,async q=>{if(q==='visa')throw Error('primary unavailable');return [visa]}),[visa]);
 await assert.rejects(searchSecuritiesByName('unknown',false,async()=>{throw Error('offline')}),/offline/);
 await assert.rejects(searchSecuritiesByName('visa',false,async q=>{if(q==='V')throw Error('lookup failed');return []}),/lookup failed/);
});
