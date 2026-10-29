import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const source=readFileSync(new URL('../apps/desktop-mobile/src-tauri/src/lib.rs',import.meta.url),'utf8');
const handlers=[...source.matchAll(/generate_handler!\[([\s\S]*?)\]/g)]
 .map(m=>new Set([...m[1].matchAll(/(?:\w+::)*(\w+)/g)].map(x=>x[1])))
 .filter(commands=>commands.has('ordinary_market_action'));
assert.equal(handlers.length,4,'Windows/Android, production/probe handlers must all be checked');
for(const [index,commands] of handlers.entries()){
 for(const required of ['public_market_request','monitoring_rules_action','ordinary_security_overview'])
  assert.ok(commands.has(required),`handler ${index+1} missing ${required}; public UI cannot invoke it`);
}
console.log('PASS: all four application handlers expose market, monitoring and security commands');

const android=handlers.filter(c=>c.has('identity_broker_month'));
assert.equal(android.length,2,'Android probe and production must expose monthly broker API');
for(const commands of android)assert.ok(commands.has('identity_broker_credentials'));
console.log('PASS: both Android configurations expose broker credentials and month commands');
