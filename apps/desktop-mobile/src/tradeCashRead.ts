function singleLine(value:string,message:string){const text=value.trim();if(!text||text.includes("\n")||text.includes("\r"))throw new Error(message);return text;}
export function makeTradeCashPairDraft(tradeEvent:string,cashRoot:string,evidenceText:string){if(!tradeEvent||!cashRoot)throw new Error("请选择已交收成交和现有现金事实");return{trade_event:tradeEvent,cash_root:cashRoot,evidence:singleLine(evidenceText,"请填写单行成交现金配对依据")};}
export function makeTradeCashFxPairDraft(tradeEvent:string,cashRoot:string,maxAgeSeconds:string,pathText:string,evidenceText:string){
 const base=makeTradeCashPairDraft(tradeEvent,cashRoot,evidenceText),seconds=Number(maxAgeSeconds),currency_path=pathText.split(",").map(value=>value.trim().toUpperCase()).filter(Boolean);
 if(!Number.isSafeInteger(seconds)||seconds<0||seconds>86400)throw new Error("FX 时效须为 0–86400 整秒");
 if(currency_path.length<2||currency_path.length>4||new Set(currency_path).size!==currency_path.length||currency_path.some(value=>!/^[A-Z]{3}$/.test(value)))throw new Error("FX 路径须为 2–4 个不重复的三字母币种，以逗号分隔");
 return{...base,max_age_ms:seconds*1000,currency_path};
}
export function makeTradeCashRevokeDraft(target:string,reasonText:string){if(!target)throw new Error("没有可撤回的成交现金配对");return{target,reason:singleLine(reasonText,"请填写单行成交现金配对撤回理由")};}
