const accountingNames:Record<string,string>={'GAAP diluted':'通用会计准则 · 摊薄','GAAP basic':'通用会计准则 · 基本','IFRS diluted':'国际财务报告准则 · 摊薄','IFRS basic':'国际财务报告准则 · 基本'};
export const earningsAccountingLabel=(value:string)=>accountingNames[value]??'已提供，展开核对原文';
export const earningsUnitLabel=(value:string)=>value.replace('/share','/股');
export const earningsFiscalLabel=(value:string)=>/^FY\d{4}$/.test(value)?`${value.slice(2)} 财年`:value;
