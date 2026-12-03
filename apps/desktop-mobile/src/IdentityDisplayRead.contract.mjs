import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{const {isIdentityDisplayRead,retainsDisplaySession}=await server.ssrLoadModule('/src/identityDisplayRead.ts');
const prior={profile:{user_id:'one',authority:'synthetic'},mode:'online',access_id:'grant',error:null,preferences:{revision:1},profiles:[],devices:[],finance:{unlocked:true,readonly:false,location:'one'}};
assert.equal(isIdentityDisplayRead({action:'finance',operation:{action:'fund_view'}}),true);
for(const action of ['fund_account_original_archive','fund_account_configure','open','close','confirm','future_unknown'])assert.equal(isIdentityDisplayRead({action:'finance',operation:{action}}),false);
assert.equal(retainsDisplaySession(prior,structuredClone(prior)),true);
for(const next of [{...prior,error:'DEVICE_REVOKED'},{...prior,profile:null},{...prior,access_id:'other'},{...prior,mode:'verification_pending'},{...prior,preferences:{revision:2}},{...prior,profile:{user_id:'two',authority:'synthetic'}},{...prior,finance:{...prior.finance,readonly:true}},{...prior,finance:{...prior.finance,location:'two'}},{...prior,finance:{...prior.finance,unlocked:false}}])assert.equal(retainsDisplaySession(prior,next),false);
console.log('PASS display read presentation: exact readonly allowlist, grants, owner, privacy revision, recovery and lock remain root-owned');}finally{await server.close()}
