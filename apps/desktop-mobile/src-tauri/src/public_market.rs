//! Public, display-only market transport. Fixed origins; no account or ledger access.
use serde::Deserialize;
use serde_json::{Value,json};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {pub action:String,#[serde(default)]pub query:String,#[serde(default)]pub symbols:Vec<String>,#[serde(default)]pub symbol:String,#[serde(default)]pub range:String}
pub fn endpoint(r:&Request)->Result<String,String>{
 let encode=|s:&str|s.as_bytes().iter().map(|b|format!("%{b:02X}")).collect::<String>();
 match r.action.as_str(){
  "fundNav" if r.symbol.len()==6&&r.symbol.bytes().all(|b|b.is_ascii_digit())=>Ok(format!("https://fund.eastmoney.com/pingzhongdata/{}.js",r.symbol)),
  "creditSpread"=>Ok("https://fred.stlouisfed.org/graph/fredgraph.csv?id=BAMLH0A0HYM2".into()),
  "putCall"=>Ok("https://www.cboe.com/markets/us/options/market-statistics/daily".into()),
  "treasuryFed"=>Ok("https://fred.stlouisfed.org/graph/fredgraph.csv?id=DGS2,DGS10".into()),
  "treasury" if r.range.len()==4&&r.range.bytes().all(|b|b.is_ascii_digit())&&r.range.parse::<u16>().is_ok_and(|y|(1990..=2100).contains(&y))=>Ok(format!("https://home.treasury.gov/resource-center/data-chart-center/interest-rates/daily-treasury-rates.csv/{}/all?type=daily_treasury_yield_curve&field_tdr_date_value={}&page&_format=csv",r.range,r.range)),
  "rankings"=>{
   match r.symbol.as_str(){
    "CN"=>Ok("https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData?page=1&num=10&sort=changepercent&asc=0&node=hs_a&symbol=".into()),
    "HK"=>Ok("https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHKStockData?page=1&num=10&sort=changepercent&asc=0&node=qbgg_hk".into()),
    "US"=>Ok("https://stock.finance.sina.com.cn/usstock/api/jsonp.php/var%20rank=/US_CategoryService.getList?page=1&num=10&sort=chg&asc=0&market=&id=".into()),
    "SECTORS_CN"=>Ok("https://vip.stock.finance.sina.com.cn/q/view/newSinaHy.php".into()),
    _=>Err("市场排行范围无效。".into())
   }
  },
  "search" if !r.query.trim().is_empty()&&r.query.chars().count()<=80&&!r.query.chars().any(char::is_control)=>Ok(format!("https://searchapi.eastmoney.com/api/suggest/get?input={}&type=14&count=12",encode(r.query.trim()))),
  "quotes" if !r.symbols.is_empty()&&r.symbols.len()<=50&&r.symbols.iter().all(|s|{let prefix=["us","hk","sh","sz","bj"].iter().any(|p|s.starts_with(p));prefix&&s.len()>=3&&s.len()<=30&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.'||b==b'_')})=>Ok(format!("https://qt.gtimg.cn/q={}",r.symbols.join(","))),
  "tencentChart" if r.symbol.len()<=36&&r.symbol.len()>=3&&["us","hk","sh","sz","bj"].iter().any(|p|r.symbol.starts_with(p))&&r.symbol.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.')=>{
   if ["m5","m15","m30","m60"].contains(&r.range.as_str()) {if !["sh","sz","bj"].iter().any(|p|r.symbol.starts_with(p)){return Err("此市场尚未提供分钟K线。".into())}return Ok(format!("https://ifzq.gtimg.cn/appstock/app/kline/mkline?param={},{},,320",r.symbol,r.range));}
   let (period,count)=match r.range.as_str(){"1d"=>("minute",0),"1mo"=>("day",32),"3mo"=>("day",96),"6mo"=>("day",192),"1y"=>("day",320),"5y"=>("week",320),"kday"=>("day",320),"kweek"=>("week",320),"kmonth"=>("month",320),_=>return Err("行情期间无效。".into())};
   if period=="minute" {let method=if r.symbol.starts_with("us"){"UsMinute"}else{"minute"};Ok(format!("https://web.ifzq.gtimg.cn/appstock/app/{method}/query?code={}",r.symbol))}
   else {let method=if r.symbol.starts_with("us"){"usfqkline"}else{"fqkline"};Ok(format!("https://web.ifzq.gtimg.cn/appstock/app/{method}/get?param={},{period},,,{count},qfq",r.symbol))}
  },
  "chart" if !r.symbol.is_empty()&&r.symbol.len()<=32&&r.symbol.bytes().all(|b|b.is_ascii_alphanumeric()||b".^=_-".contains(&b))=>{
   if ["^VIX","^VXN"].contains(&r.symbol.as_str()) {if !["1mo","3mo","6mo","1y","5y"].contains(&r.range.as_str()){return Err("此来源提供日收盘行情，请选择历史期间。".into())}return Ok(format!("https://cdn-api.cboe.com/api/global/us_indices/daily_prices/{}_History.csv",&r.symbol[1..]));}
   let interval=match r.range.as_str(){"1d"=>"5m","1mo"|"3mo"|"6mo"|"1y"=>"1d","5y"=>"1wk",_=>return Err("行情期间无效。".into())};
   Ok(format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range={}&interval={interval}",encode(&r.symbol),r.range))
  },_=>Err("行情请求无效。".into())
 }
}
#[cfg(target_os="windows")]
fn fetch(url:&str)->Result<String,String>{
 use std::{io::Read,time::Duration};
 let c=reqwest::blocking::Client::builder().https_only(true).redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(15)).connect_timeout(Duration::from_secs(5)).user_agent("Mozilla/5.0 NanfengZhitou/0.1").build().map_err(|_|"无法建立行情连接。")?;
 let mut request=c.get(url);
 if !url.starts_with("https://fred.stlouisfed.org/"){request=request.header("Accept-Encoding","identity");}
 if url.contains(".sina.com.cn/"){request=request.header("Referer","https://finance.sina.com.cn/");}
 // Use explicit content acceptance and the application identity for the FRED CSV service.
 if url.starts_with("https://fred.stlouisfed.org/"){request=request.header("User-Agent","NanfengZhitou/0.1").header("Accept","*/*");}
 let r=request.send().map_err(|_|"行情连接失败，请检查网络后重试。")?;
 if r.status().as_u16()!=200{return Err(format!("行情服务暂不可用（HTTP {}）。",r.status().as_u16()))}
 let charset=r.headers().get("content-type").and_then(|v|v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
 let mut b=Vec::new();r.take(1_048_577).read_to_end(&mut b).map_err(|_|"行情读取失败。")?;
 if b.is_empty()||b.len()>1_048_576{return Err("行情响应为空或过大。".into())}
 // Numeric quote fields are ASCII; GB18030 names are supplied by the UTF-8 search catalogue.
 if charset.contains("gbk")||charset.contains("gb2312"){return Ok(encoding_rs::GBK.decode(&b).0.into_owned())}
 Ok(String::from_utf8_lossy(&b).into_owned())
}
#[tauri::command]
pub async fn public_market_request(app:tauri::AppHandle,request:Request)->Result<Value,String>{
 let url=endpoint(&request)?;
 let body=tauri::async_runtime::spawn_blocking(move||{
  #[cfg(target_os="android")]
  {crate::android_identity::public_market_get(&app,&url)}
  #[cfg(target_os="windows")]
  {let _=app;fetch(&url)}
 }).await.map_err(|_|"行情连接中断，请重试。")??;
 let ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"设备时间无效。")?.as_millis();
 Ok(json!({"body":body,"fetchedMs":ms as u64}))
}
#[cfg(test)]mod tests{
 use super::*;
 fn r(action:&str)->Request{Request{action:action.into(),query:String::new(),symbols:vec![],symbol:String::new(),range:String::new()}}
 #[test]fn fund_nav_route_accepts_only_six_digit_public_codes(){let mut q=r("fundNav");q.symbol="040046".into();assert_eq!(endpoint(&q).unwrap(),"https://fund.eastmoney.com/pingzhongdata/040046.js");for bad in ["40046","040046.js","040046?token=x","../040046","040046/","https://x","１２３４５６"]{q.symbol=bad.into();assert!(endpoint(&q).is_err());}}
 #[test]fn tencent_market_routes_are_fixed_and_bounded(){let mut c=r("tencentChart");c.symbol="usMSFT.OQ".into();c.range="1mo".into();assert_eq!(endpoint(&c).unwrap(),"https://web.ifzq.gtimg.cn/appstock/app/usfqkline/get?param=usMSFT.OQ,day,,,32,qfq");c.range="1d".into();c.symbol="usMSFT".into();assert!(endpoint(&c).unwrap().contains("/UsMinute/query?code=usMSFT"));c.symbol="hk00700".into();assert!(endpoint(&c).unwrap().contains("/minute/query?code=hk00700"));c.symbol="usMSFT&redirect=x".into();assert!(endpoint(&c).is_err());c.symbol="sh600519".into();c.range="all".into();assert!(endpoint(&c).is_err());}
 #[test]fn treasury_is_fixed_and_year_bounded(){assert_eq!(endpoint(&r("treasuryFed")).unwrap(),"https://fred.stlouisfed.org/graph/fredgraph.csv?id=DGS2,DGS10");let mut q=r("treasury");q.range="2026".into();assert!(endpoint(&q).unwrap().starts_with("https://home.treasury.gov/resource-center/data-chart-center/interest-rates/daily-treasury-rates.csv/2026/all?"));for bad in ["2026/evil","1989","2101","abcd"]{q.range=bad.into();assert!(endpoint(&q).is_err())}}
 #[test]fn ranking_sources_are_fixed_and_include_hong_kong(){for (scope,expected) in [("CN","Market_Center.getHQNodeData"),("HK","Market_Center.getHKStockData"),("US","US_CategoryService.getList"),("SECTORS_CN","/q/view/newSinaHy.php")]{let mut q=r("rankings");q.symbol=scope.into();let url=endpoint(&q).unwrap();assert!(url.starts_with("https://"));assert!(url.contains(expected));assert!(!url.contains("push2.eastmoney.com"));}let mut q=r("rankings");q.symbol="HK&redirect=evil".into();assert!(endpoint(&q).is_err());}
 #[test]fn fixed_public_origins_and_bounded_inputs(){let mut s=r("search");s.query="腾讯".into();assert_eq!(endpoint(&s).unwrap(),"https://searchapi.eastmoney.com/api/suggest/get?input=%E8%85%BE%E8%AE%AF&type=14&count=12");s.query="a\nb".into();assert!(endpoint(&s).is_err());let mut q=r("quotes");q.symbols=vec!["hk00700".into(),"usMSFT".into()];assert_eq!(endpoint(&q).unwrap(),"https://qt.gtimg.cn/q=hk00700,usMSFT");q.symbols=vec!["https://x".into()];assert!(endpoint(&q).is_err());let mut c=r("chart");c.symbol="^VIX".into();c.range="1mo".into();assert_eq!(endpoint(&c).unwrap(),"https://cdn-api.cboe.com/api/global/us_indices/daily_prices/VIX_History.csv");c.range="../../x".into();assert!(endpoint(&c).is_err());}
}
#[cfg(all(test,target_os="windows"))]
#[path="public_market_live.rs"]
mod live;
