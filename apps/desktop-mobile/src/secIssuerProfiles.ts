import type {OrdinarySecurity} from './ordinaryWatchlistStore';
export const secAnnualConcepts={operating:'NetCashProvidedByUsedInOperatingActivities',cash_capex:'PaymentsToAcquirePropertyPlantAndEquipment',diluted_shares:'WeightedAverageNumberOfDilutedSharesOutstanding',net_income:'NetIncomeLoss',revenue:'RevenueFromContractWithCustomerExcludingAssessedTax',share_compensation:'ShareBasedCompensation',operating_income:'OperatingIncomeLoss'} as const;
export const secSupplementConcepts={total_assets:'Assets',total_liabilities:'Liabilities',total_equity:'StockholdersEquity',basic_eps:'EarningsPerShareBasic',diluted_eps:'EarningsPerShareDiluted'} as const;
export type SecIssuerProfile={cik:string;ticker:string;annualForm:'10-K'|'20-F';currency:string;annualConcepts:Record<keyof typeof secAnnualConcepts,string|null>;shareBasis:string;fiscalDefinition:string;incomeComparable:boolean;cashDefault:{nearZero:string;applicability:'applicable'}|null;listingBinding?:{symbol:string;exchange_code:string;venue:string;trading_currency:string;reporting_currency:string;per_share_basis:string;ads_ordinary_ratio:number;conversion_performed:false;source_url:string;source_sha256:string}};
const microsoft:SecIssuerProfile={cik:'0000789019',ticker:'MSFT',annualForm:'10-K',currency:'USD',annualConcepts:secAnnualConcepts,shareBasis:'reported diluted weighted-average shares; no ADR conversion',fiscalDefinition:'reported annual interval; June year end',incomeComparable:true,cashDefault:{nearZero:'0.000001',applicability:'applicable'}};
// Official investor FAQ, verified 2026-11-02. SEC standard per-share facts are
// ordinary shares; the US ADS listing is deliberately not an enabled profile.
const alibaba:SecIssuerProfile={cik:'0001577552',ticker:'BABA',annualForm:'20-F',currency:'CNY',annualConcepts:{...secAnnualConcepts,cash_capex:null,revenue:'Revenues',share_compensation:null},shareBasis:'reported diluted weighted-average ordinary shares; HK09988 ordinary listing; no ADS or FX conversion',fiscalDefinition:'reported annual interval; March year end',incomeComparable:false,cashDefault:null,listingBinding:{symbol:'9988.HK',exchange_code:'09988',venue:'HK',trading_currency:'HKD',reporting_currency:'CNY',per_share_basis:'ordinary share',ads_ordinary_ratio:8,conversion_performed:false,source_url:'https://www.alibabagroup.com/en-US/faqs-investor-information',source_sha256:'fbf78c9cfae55b49330a774409229aa83bf56f1fdf868555919c3d9b12b40765'}};
export function secIssuerProfile(entry:Pick<OrdinarySecurity,'symbol'|'venue'|'currency'|'kind'>):SecIssuerProfile|null{
 if(entry.kind!=='stock')return null;
 if(entry.symbol==='MSFT'&&entry.venue==='US'&&entry.currency==='USD')return microsoft;
 if(entry.symbol==='9988.HK'&&entry.venue==='HK'&&entry.currency==='HKD')return alibaba;
 return null;
}
export const secProviderName=(profile:SecIssuerProfile)=>`SEC EDGAR · CIK${profile.cik}`;
