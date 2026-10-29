import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{watch:null,hmr:false}});
try{const {parseAssetExchangeRate}=await server.ssrLoadModule('/src/useAssetExchangeRates.ts');const {quotient,convertAmount}=await server.ssrLoadModule('/src/brokerDisplayNumbers.ts');const {validateAssetAccessStatus}=await server.ssrLoadModule('/src/useAssetAccess.ts');
 const stamp=Date.now(),response=(currency,price)=>JSON.stringify({chart:{result:[{meta:{symbol:currency+'=X',currency,instrumentType:'CURRENCY',regularMarketPrice:price,regularMarketTime:Math.floor(stamp/1000)}}]}});
 assert.equal(parseAssetExchangeRate(response('HKD',7.8),'HKD',stamp).rate,'7.80000000');
 for(const body of [response('CNY',7),response('HKD',0),response('HKD',-1),response('HKD',1001)])assert.throws(()=>parseAssetExchangeRate(body,'HKD',stamp));
 assert.throws(()=>parseAssetExchangeRate(response('HKD',7.8),'HKD',stamp-600000));
 assert.equal(convertAmount('123.45','7.8'),'962.91');assert.equal(convertAmount('-123.45','7.8'),'-962.91');assert.equal(quotient('7','7.8',false,8),'0.89743590');assert.equal(quotient('21.234567891234','0.123456789123',false),'172.00');assert.equal(quotient('1','0'),undefined);
 const base={supported:true,deviceSecure:true,unlocked:true,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:'authenticated'};
 for(const minutes of [30,60,120,240,480,720,1440])assert.equal(validateAssetAccessStatus({...base,autoLockMinutes:minutes}).autoLockMinutes,minutes);
 assert.throws(()=>validateAssetAccessStatus({...base,autoLockMinutes:1441}));
 console.log('PASS verified FX pairs, conversions, fractional quantities and 24-hour status contract');
}finally{await server.close()}
