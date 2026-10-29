import assert from "node:assert/strict";
import {after,test} from "node:test";
import {createServer} from "vite";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
let LiabilityCashPanel;
try{({LiabilityCashPanel}=await server.ssrLoadModule("/src/LiabilityCashPanel.tsx"));}catch(error){await server.close();throw error;}
after(async()=>server.close());

const account={id:"a".repeat(32),label:"融资账户",currency:"USD",opening:"0",opening_ms:0,evidence:"fixture"};

test("liability cash pairing is folded, explicit, and never claims to write cash",()=>{
 const html=renderToStaticMarkup(createElement(LiabilityCashPanel,{account,readonly:false,request(){throw Error("server render must not request")}}));
 for(const text of ["负债现金配对","已经存在的现金事实人工关联","不创建、修改或冲正现金","读取负债现金配对"])assert.match(html,new RegExp(text));
 assert.doesNotMatch(html,/自动创建现金|自动修正现金|自动冲正现金/);
});

test("recovery read-only initial rendering exposes no pairing writer",()=>{
 const html=renderToStaticMarkup(createElement(LiabilityCashPanel,{account:{...account,label:"恢复账户"},readonly:true,request(){throw Error("server render must not request")}}));
 assert.match(html,/读取负债现金配对/);
 assert.doesNotMatch(html,/配对现有现金事实|生成现金配对预览|生成配对撤回预览|确认写入现金配对/);
});
