/** API IDs verified against provider documentation on 2026-10-26.
 * These preserve MC-17's identities; availability still requires an explicit test.
 */
export const aiRoles=[
 {role:'background_evidence',name:'资料处理',model:'DeepSeek V4 Flash',purpose:'分类、提取与证据摘要',slug:'deepseek/deepseek-v4-flash',deepseek:'deepseek-flash'},
 {role:'preliminary',name:'初步分析',model:'DeepSeek V4 Pro',purpose:'公司跟踪、财报解读与风险梳理',slug:'deepseek/deepseek-v4-pro',deepseek:'deepseek-v4-pro'},
 {role:'core_judgment',name:'核心判断',model:'GPT-5.6 Sol',purpose:'估值假设、仓位与失效条件',slug:'openai/gpt-5.6-sol'},
 {role:'independent_review',name:'独立复核',model:'Claude Opus 5',purpose:'核对事实、争议与遗漏风险',slug:'anthropic/claude-opus-5'},
 {role:'extreme_review',name:'极致审查',model:'Claude Fable 5',purpose:'仅手动极致模式使用',slug:'anthropic/claude-fable-5'},
 {role:'evidence_only',name:'实时证据',model:'Grok 4.1 Fast',purpose:'舆情与突发信息，不作投资结论',slug:'x-ai/grok-4.1-fast'},
] as const;
export const aiPlatforms=[
 {id:'OpenRouter',name:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',brand:'openrouter'},
 {id:'DeepSeek',name:'DeepSeek',endpoint:'https://api.deepseek.com/chat/completions',brand:'deepseek'},
 {id:'custom',name:'自定义',endpoint:'',brand:''},
] as const;
export function platformOf(provider:string,endpoint:string){
 return aiPlatforms.find(p=>p.id!=='custom'&&p.id===provider&&p.endpoint===endpoint)?.id??'custom';
}
export function validAiEndpoint(value:string){
 try{const url=new URL(value);return value.length<=2048&&!/[\s\\]/.test(value)&&url.protocol==='https:'&&!!url.hostname&&!url.username&&!url.password&&!url.search&&!url.hash&&url.pathname.endsWith('/chat/completions')}catch{return false}
}
