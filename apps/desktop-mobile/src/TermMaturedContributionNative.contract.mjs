import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const log=readFileSync(new URL('../../../.runtime/g18-complete-native-09.log',import.meta.url),'utf8');
const actual={};
for(const line of log.split(/\r?\n/))if(line.includes('G18_MATURED_WIRE_')){
 const raw=line.split('G18_MATURED_WIRE_')[1],at=raw.indexOf('='),stage=raw.slice(0,at);
 assert.equal(Object.hasOwn(actual,stage),false);actual[stage]=JSON.parse(raw.slice(at+1));
}
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
after(async()=>server.close());
test('strict normal contribution reader accepts exact term-only frozen wire and recovered sources',async()=>{
 const frozen=actual.return_frozen.portfolio_return_frozen;
 assert.equal(frozen.general_factor_version,'frozen-general-mixed-factors-v5-term-only');
 for(const stage of ['return_contribution','reopened_return_contribution','readonly_return_contribution','readonly_reopened_return_contribution']){
  const calls=[];const response=actual[stage];
  const read=await readFrozenContribution(frozen,async operation=>{
   calls.push(operation);assert.deepEqual(operation,{action:'portfolio_return_contribution',id:frozen.id});return response;
  });
  assert.equal(calls.length,1);assert.deepEqual(read,response.portfolio_return_contribution);
  const g=read.general_mixed_factors;
  assert.deepEqual([g.total,g.interest,g.tax,g.fee],['2','3','-1','0']);
  assert.equal(g.funds.version,'frozen-term-only-empty-fund-component-v1');
  assert.equal(g.funds.items.length,0);assert.equal(g.funds.total,'0');
  assert.deepEqual(JSON.parse(g.term_sources[1]).deposits,actual.corrected.term_deposits);
 }
});
