import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createServer} from 'vite';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
let ResearchEvidenceForm;
try{({ResearchEvidenceForm}=await server.ssrLoadModule('/src/ResearchEvidenceForm.tsx'));}catch(error){await server.close();throw error;}
after(async()=>{await server.close();});
test('manual form has explicit empty selection, UTC and prepare-only boundaries',()=>{
 const html=renderToStaticMarkup(createElement(ResearchEvidenceForm,{scope:{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},facts:[],disabled:true,onPrepared(){throw Error('render must not prepare');},onEdit(){throw Error('render must not edit');}}));
 assert.match(html,/请选择原报告/);
 assert.match(html,/请先归档原报告/);
 assert.match(html,/不调用模型/);
 assert.match(html,/开始默认原报告发布时间/);
 assert.match(html,/<fieldset disabled=""/);
 assert.match(html,/disabled="">生成证据待核对内容/);
 assert.doesNotMatch(html,/<a\b|<script\b/);
});
