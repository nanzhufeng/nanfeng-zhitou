import {findCompanyLogo} from './CompanyLogo';
// Display aliases only; exchange-qualified symbols remain the identity and data keys.
const chinese:Record<string,string>={servicenow:'现在服务',meta:'脸书',palantir:'帕兰提尔','palo-alto':'帕洛阿尔托',crowdstrike:'众击',snowflake:'雪花',shopify:'秀铺',spotify:'声田',paypal:'贝宝',ibm:'国际商业机器'};
export function brokerChineseName(row:{name:string;symbol:string;venue?:string}){
 const asset=findCompanyLogo(row.symbol,row.venue);
 if(asset?.kind==='etf')return row.name.trim()||row.symbol;
 if(asset&&row.symbol.toUpperCase()==='GOOGL')return '谷歌A';
 if(asset)return chinese[asset.id]??asset.name;
 // Unknown instruments retain their real identifier; never guess a company from a substring.
 return /[\u3400-\u9fff]/.test(row.name)?row.name:row.symbol;
}
