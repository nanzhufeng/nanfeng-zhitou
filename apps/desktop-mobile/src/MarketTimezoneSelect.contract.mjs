import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createServer} from 'vite';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
let MarketTimezoneSelect;
try{({MarketTimezoneSelect}=await server.ssrLoadModule('/src/MarketTimezoneSelect.tsx'));}catch(error){await server.close();throw error;}
after(async()=>server.close());
test('market timezone select starts unchosen and exposes every explicit IANA option',()=>{
 const html=renderToStaticMarkup(createElement(MarketTimezoneSelect,{value:'',onChange(){throw Error('render does not choose');}}));
 assert.match(html,/value="" selected="">请按来源确认/);
 assert.equal((html.match(/<option/g)??[]).length,20);
 for(const zone of ['America/New_York','America/Mexico_City','Europe/London','Africa/Johannesburg','Asia/Kolkata','Asia/Hong_Kong','Australia/Sydney','Pacific/Auckland'])assert.match(html,new RegExp(zone.replace('/','\\/')));
 assert.doesNotMatch(html,/data-mic|自动推断/);
});
