import assert from'node:assert/strict';import{createServer}from'vite';import{createElement}from'react';import{renderToStaticMarkup}from'react-dom/server';
const server=await createServer({server:{watch:null,hmr:false}});
try{await server.listen();const{PublicMarketStatus}=await server.ssrLoadModule('/src/PublicMarketStatus.tsx');const render=props=>renderToStaticMarkup(createElement(PublicMarketStatus,{onRefresh(){},...props}));
assert.equal(render({compact:true,loading:true,error:'isolated transport error'}),'','a normal result caption must not show process text or an empty status element before a receipt');
const result=render({compact:true,loading:true,error:'isolated transport error',time:1793404752,source:'Yahoo Finance · 参考报价',timeZone:'America/New_York'});assert.match(result,/Yahoo Finance/);assert.doesNotMatch(result,/isolated|失败|更新中|正在/,'valid source metadata survives without foreground transport diagnostics');
assert.match(render({loading:false,error:'isolated transport error',time:1793404752,source:'Yahoo Finance'}),/isolated transport error/,'the existing source-diagnostics surface retains request failures');
console.log('PASS normal captions show received metadata only; no empty capsule; source diagnostics retain failures');
}finally{await server.close()}
