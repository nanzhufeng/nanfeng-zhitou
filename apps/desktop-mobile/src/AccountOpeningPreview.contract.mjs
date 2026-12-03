import assert from 'node:assert/strict';
import {test} from 'node:test';
import {ledgerPreviewAccountError} from './ledgerPreviewAccount.ts';

const input={kind:'account',label:' 合成港币账户 ',opening:'125.00',opening_ms:1767225600000,evidence:'local synthetic opening statement'};
const account={id:'opening-token',label:'合成港币账户',currency:'HKD',opening:'125',opening_ms:input.opening_ms,evidence:input.evidence};
const candidate=(patch={})=>({token:'opening-token',input:{...input},result:{account:{...account,...patch}}});
const check=(value,accounts=[])=>ledgerPreviewAccountError(input,value,accounts,null,[],'HKD');

test('new account preview must retain selected original currency before entering confirmation',()=>{
 assert.equal(check(candidate()),null);
 assert.match(check(candidate({currency:'USD'}))??'',/预览.*不一致/);
});
test('new account preview binds allocation and opening facts to this exact request',()=>{
 for(const patch of [{id:'unrelated-token'},{label:'另一个账户'},{opening:'925'},{opening_ms:1767312000000},{evidence:'another statement'}])
  assert.match(check(candidate(patch))??'',/预览.*不一致/,JSON.stringify(patch));
 assert.match(check(candidate(),[account])??'',/预览.*不一致/,'existing account cannot be presented as newly allocated');
});
test('new account preview requires a structurally valid original account and explicit selected currency',()=>{
 for(const patch of [{id:''},{currency:null},{label:null},{opening:null},{opening:'NaN'},{opening_ms:null},{evidence:null}])
  assert.match(check(candidate(patch))??'',/预览.*不一致/,JSON.stringify(patch));
 assert.match(ledgerPreviewAccountError(input,candidate(),[],null,[])??'',/预览.*不一致/);
});
test('normalized decimal spelling and native-trimmed name preserve a valid opening',()=>{
 assert.equal(check(candidate({opening:'00125.000'})),null);
});
