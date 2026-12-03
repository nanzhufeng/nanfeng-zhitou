import assert from 'node:assert/strict';import{createServer}from'vite';
const server=await createServer({server:{watch:null,hmr:false}});
try{
const{retainVerifiedAccountAvatar:retain}=await server.ssrLoadModule('/src/identityAvatar.ts');
const image='data:image/png;base64,YQ==';
const previous={google_account:true,google_avatar:image,profile:{authority:'verified-service',user_id:'one'},access_id:'old',finance:{private:'same-owner'}};
const next={google_account:true,google_avatar:null,profile:{authority:'verified-service',user_id:'one'},access_id:'new',finance:null};
const result=retain(next,previous,'check');assert.equal(result.google_avatar,image);assert.equal(result.access_id,'new');assert.equal(result.finance,null,'display retention cannot restore a revoked financial grant or vault');assert.equal(next.google_avatar,null,'receipt remains immutable');
for(const action of ['boot','devices','finance','save_preferences'])assert.equal(retain(next,previous,action).google_avatar,image);
for(const action of ['logout','login','google_login','reset_password'])assert.equal(retain(next,previous,action).google_avatar,null,'explicit identity transitions cannot reuse prior avatar');
for(const receipt of [{...next,profile:null},{...next,google_account:false},{...next,profile:{authority:'other-service',user_id:'one'}},{...next,profile:{authority:'verified-service',user_id:'two'}}])assert.equal(retain(receipt,previous,'check').google_avatar,null);
assert.equal(retain({...next,google_avatar:'data:image/png;base64,Yg=='},previous,'check').google_avatar,'data:image/png;base64,Yg==','new supplied image wins');
assert.equal(retain(next,{...previous,google_avatar:'https://untrusted.invalid/avatar'},'check').google_avatar,null,'only native raster bytes can be retained');
console.log('PASS avatar receipt retention: same verified owner, new grant, immutable receipt, no financial reuse, explicit logout/switch, authority/owner separation');
}finally{await server.close();}
