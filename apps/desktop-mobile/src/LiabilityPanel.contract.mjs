import assert from "node:assert/strict";
import {test,after} from "node:test";
import {createServer} from "vite";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
let LiabilityPanel;
try{({LiabilityPanel}=await server.ssrLoadModule("/src/LiabilityPanel.tsx"));}catch(error){await server.close();throw error;}
after(async()=>server.close());
test("liability panel is folded and provides persistent history plus liability previews",()=>{
 const html=renderToStaticMarkup(createElement(LiabilityPanel,{account:{id:"a".repeat(32),label:"融资账户",currency:"USD",opening:"0",opening_ms:0,evidence:"fixture"},readonly:false,request(){throw Error("server render must not request")}}));
 for(const text of ["负债事实与只读计算","负债现金影响与账本现金分开显示","读取负债事实","保存零负债历史起点","此声明会作为负债计算前提保存","生成历史声明预览"])assert.match(html,new RegExp(text));
 for(const text of ["追加负债事实","先保存零负债历史","生成负债重放预览","这里只写负债事实，不自动写现金事件","冲销负债事实","旧事实不删除","生成冲销重放预览"])assert.match(html,new RegExp(text));
 assert.doesNotMatch(html,/自动并入|直接写入/);
});

test("recovery read-only rendering omits every liability writer control",()=>{
 const html=renderToStaticMarkup(createElement(LiabilityPanel,{account:{id:"a".repeat(32),label:"恢复账户",currency:"USD",opening:"0",opening_ms:0,evidence:"fixture"},readonly:true,request(){throw Error("server render must not request")}}));
 assert.match(html,/读取负债事实/);
 assert.doesNotMatch(html,/保存零负债历史起点|生成历史声明预览|生成历史撤回预览|追加负债事实|生成负债重放预览|冲销负债事实|生成冲销重放预览|确认写入负债记录/);
});
