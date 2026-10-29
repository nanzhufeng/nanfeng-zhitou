export type DocumentRead={available:false;reason:string}|{available:true;text:string;selection?:{before:string;excerpt:string;after:string;start:number;end:number;label:string}};
export function readResearchDocument(raw:unknown,locator?:unknown):DocumentRead{
 if(!Array.isArray(raw)||raw.length===0||raw.length>1_048_576||!raw.every(b=>Number.isInteger(b)&&b>=0&&b<=255))return {available:false,reason:"正文不是有效的受支持字节数组；原始记录保留。"};
 const bytes=Uint8Array.from(raw);
 const decode=(part:Uint8Array)=>new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(part);
 let text:string;
 try{text=decode(bytes);}catch{return {available:false,reason:"正文不是有效UTF-8文本，可能为二进制资料；请核对原始记录。"};}
 if(locator===undefined)return {available:true,text};
 if(!locator||typeof locator!=="object")return {available:false,reason:"证据缺少有效字节定位；原始记录保留。"};
 const position=locator as Record<string,unknown>;
 const start=position.byte_start,end=position.byte_end;
 if(typeof start!=="number"||typeof end!=="number"||!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||start<0||end<=start||end>bytes.length||typeof position.label!=="string")return {available:false,reason:"证据字节定位越界或格式无效；未自动修正位置。"};
 try{return {available:true,text,selection:{before:decode(bytes.slice(0,start)),excerpt:decode(bytes.slice(start,end)),after:decode(bytes.slice(end)),start,end,label:position.label}};}
 catch{return {available:false,reason:"字节定位切断UTF-8字符；未用替换字符伪造原文片段。"};}
}
