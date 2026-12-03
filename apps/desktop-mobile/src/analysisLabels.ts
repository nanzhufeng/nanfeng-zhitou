const currencies: Record<string, string> = {CNY:'元',USD:'美元',HKD:'港元',EUR:'欧元',JPY:'日元',GBP:'英镑',SGD:'新加坡元',AUD:'澳元',CAD:'加元',CHF:'瑞士法郎'};
const categories: Record<string, string> = {SECURITY:'证券',FUND:'基金',STK:'股票',ADR:'存托凭证',ETF:'交易型基金',BOND:'债券',OPT:'期权',FUT:'期货',CASH:'现金',CASHFX:'外汇',FOP:'期货期权',WAR:'权证',BILL:'短期债券'};
export const analysisCurrency = (currency: string) => currencies[currency] ?? currency;
export const analysisCategory = (category: string) => categories[category] ?? category;
/** Codes remain available, but never repeat the name as a second line. */
export function analysisIdentityDetail(name: string, symbol: string, channel?: string, status?: string) {
 return [...new Set([symbol.trim()===name.trim()?'':symbol,channel,status].filter(Boolean))].join(' · ');
}
