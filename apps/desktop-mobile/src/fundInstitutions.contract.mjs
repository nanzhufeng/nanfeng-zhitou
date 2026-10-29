import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {fundInstitutionRecord,fundInstitutionOptions,fundChannelName}=await server.ssrLoadModule('/src/fundInstitutions.ts');
after(()=>server.close());
const owner='1'.repeat(32),id='2'.repeat(32),platform=`institution_${id}`;
const institution={version:1,id,owner,label:'支付宝',kind:'sales_channel',recorded_ms:100};
test('purchase-channel labels require the exact owner and canonical registered identity',()=>{
 assert.equal(fundChannelName(platform,owner,[institution]),'支付宝');
 assert.equal(fundChannelName(platform,'3'.repeat(32),[institution]),'购买渠道待核对');
 assert.equal(fundChannelName('alipay',owner,[institution]),'购买渠道待核对');
 assert.equal(fundChannelName('__proto__',owner,[institution]),'购买渠道待核对');
 for(const changed of [{owner:'3'.repeat(32)},{id:'4'.repeat(32)},{label:' 支付宝'},{kind:'fund_manager'},{recorded_ms:0}])assert.equal(fundInstitutionRecord(platform,owner,[{...institution,...changed}]),null);
 assert.equal(fundInstitutionRecord(platform,owner,[institution,institution]),null);
});
test('same names do not merge channel IDs, accounts or display choices',()=>{
 const second={...institution,id:'3'.repeat(32)},other=`institution_${second.id}`;
 const choices=fundInstitutionOptions({institutions:[institution,second],accounts:[{account:{platform,owner}},{account:{platform:other,owner}}]});
 assert.deepEqual(Object.keys(choices),[platform,other]);assert.notEqual(choices[platform],choices[other]);
 assert.deepEqual(fundInstitutionOptions({institutions:[institution],accounts:[{account:{platform,owner:'9'.repeat(32)}}]}),{});
});
test('the eight confirmed reference channels remain independent of fund managers',()=>{
 const platforms=['ccb','southern','southern','huaan','huaan',platform,platform,platform];
 assert.deepEqual(platforms.map(p=>fundChannelName(p,owner,[institution])),['建信直销','南方直销','南方直销','华安直销','华安直销','支付宝','支付宝','支付宝']);
 assert.equal(institution.kind,'sales_channel');assert.equal('manager' in institution,false);
});
