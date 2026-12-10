/** API IDs verified against provider documentation on 2026-12-10.
 * These preserve MC-17's identities; availability still requires an explicit test.
 */
export const aiRoles=[
 {role:'background_evidence',name:'资料处理',model:'DeepSeek V4.1 Flash 1017',purpose:'分类、提取与证据摘要',slug:'deepseek/deepseek-v4.1-flash-1017',legacy:['deepseek/deepseek-v4-flash'],deepseek:'deepseek-flash'},
 {role:'preliminary',name:'初步分析',model:'DeepSeek V4 Pro 0813',purpose:'公司跟踪、财报解读与风险梳理',slug:'deepseek/deepseek-v4-pro-0813',legacy:['deepseek/deepseek-v4-pro'],deepseek:'deepseek-v4-pro'},
 {role:'core_judgment',name:'核心判断',model:'GPT-6.2 Sol',purpose:'估值假设、仓位与失效条件',slug:'openai/gpt-6.2-sol',legacy:['openai/gpt-6.1-sol','openai/gpt-5.6-sol','openai/gpt-6-sol']},
 {role:'independent_review',name:'独立复核',model:'Claude Opus 5.5',purpose:'核对事实、争议与遗漏风险',slug:'anthropic/claude-opus-5.5',legacy:['anthropic/claude-opus-5']},
 {role:'extreme_review',name:'极致审查',model:'Claude Fable 5.2',purpose:'仅手动极致模式使用',slug:'anthropic/claude-fable-5.2',legacy:['anthropic/claude-fable-5.1','anthropic/claude-fable-5']},
] as const;
export const aiPlatforms=[
 {id:'OpenRouter',name:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',brand:'openrouter'},
 {id:'DeepSeek',name:'DeepSeek',endpoint:'https://api.deepseek.com/chat/completions',brand:'deepseek'},
] as const;
export type AiPlatformId=(typeof aiPlatforms)[number]['id'];
export function platformOf(provider:string,endpoint:string){
 const providerId=provider.toLowerCase();
 return aiPlatforms.find(p=>p.id.toLowerCase()===providerId&&(
  p.endpoint===endpoint || p.id==='DeepSeek'&&endpoint==='https://api.deepseek.com/v1/chat/completions'
 ))?.id;
}
export function supportsPreset(role:string,provider:string,endpoint:string){
 const info=aiRoles.find(info=>info.role===role);
 const platform=platformOf(provider,endpoint);
 return !!info&&(platform==='OpenRouter'||platform==='DeepSeek'&&'deepseek' in info);
}
export function validAiEndpoint(value:string){
 try{const url=new URL(value);return value.length<=2048&&!/[\s\\]/.test(value)&&url.protocol==='https:'&&!!url.hostname&&!url.username&&!url.password&&!url.search&&!url.hash&&url.pathname.endsWith('/chat/completions')}catch{return false}
}

/** Prefer an exact identity; older saved/custom bindings remain untouched until explicit save. */
export function serviceForStage<T extends {role:string;display_model:string}>(services:T[],stage:{role:string;display_model:string}){
 return services.find(s=>s.role===stage.role&&s.display_model===stage.display_model)??services.find(s=>s.role===stage.role);
}
