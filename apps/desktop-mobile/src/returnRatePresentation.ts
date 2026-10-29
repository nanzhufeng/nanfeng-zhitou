type Rate={status:string;rate?:string;interval?:{lower:string;upper:string};root?:{lower:string;upper:string}};
// Move the decimal point exactly; never round a frozen result through Number.
export function exactPercent(value:string):string|null{
 if(value.length>256||! /^-?(?:0|[1-9]\d*)(?:\.\d+)?$/.test(value))return null;
 const negative=value.startsWith('-'),[whole,fraction='']=(negative?value.slice(1):value).split('.');
 const digits=whole+fraction.padEnd(2,'0'),point=whole.length+2;
 const integer=digits.slice(0,point).replace(/^0+(?=\d)/,''),tail=digits.slice(point).replace(/0+$/,'');
 const result=integer+(tail?'.'+tail:'');
 return (negative&&result!=='0'?'-':'')+result+'%';
}
export function returnRatePresentation(rate:Rate):string{
 const bounds=rate.status==='certified'?rate.interval:rate.status==='unique'?rate.root:undefined;
 if(bounds){const lo=exactPercent(bounds.lower),hi=exactPercent(bounds.upper);return lo&&hi?(lo===hi?lo:`${lo} 至 ${hi}`):'数值待核对';}
 if(rate.status==='unique'&&typeof rate.rate==='string'){const value=exactPercent(rate.rate);return value?`近似 ${value}`:'数值待核对';}
 return ({certified:'已核定，详见计算口径',multiple_roots:'存在多个结果',not_available:'暂不可用',no_root_in_range:'指定范围内无解',undefined:'现金流无法定义收益率',numerically_uncertain:'数值不确定',limits_exceeded:'超过计算范围',unknown:'资料不足'} as Record<string,string>)[rate.status]??'状态待核对';
}
