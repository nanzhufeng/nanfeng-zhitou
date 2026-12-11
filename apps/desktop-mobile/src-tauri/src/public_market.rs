//! Public, display-only market transport. Fixed origins; no account or ledger access.
use serde::Deserialize;
use serde_json::{Value,json};
use crate::public_overnight::{page_symbol, page_url, parse_page, PAGE_MAX_BYTES};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {pub action:String,#[serde(default)]pub query:String,#[serde(default)]pub symbols:Vec<String>,#[serde(default)]pub symbol:String,#[serde(default)]pub range:String,#[serde(default)]pub adjustment:String}
pub fn endpoint(r:&Request)->Result<String,String>{
 if !r.adjustment.is_empty()&&!["tencentChart","eastmoneyStockChart"].contains(&r.action.as_str()){return Err("此来源未提供所选复权口径。".into())}
 let encode=|s:&str|s.as_bytes().iter().map(|b|format!("%{b:02X}")).collect::<String>();
 match r.action.as_str(){
  "volatilityEvents" if r.symbol.is_empty()&&r.query.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>Ok("https://www.federalreserve.gov/feeds/press_monetary.xml".into()),
  "volatilityNewsIndex" if r.symbol.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>{
   let day=chrono::NaiveDate::parse_from_str(&r.query,"%Y-%m-%d")
    .map_err(|_|"财经新闻日期无效。")?;
   if r.query.len()!=10||day.format("%Y-%m-%d").to_string()!=r.query{return Err("财经新闻日期无效。".into())}
   Ok(format!("https://news.rthk.hk/rthk/ch/news-archive.htm?archive_year={}&archive_month={}&archive_day={}&archive_cat=5",
    day.format("%Y"),day.format("%m"),day.format("%d")))
  },
  "volatilityNewsArticle" if r.symbol.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>{
   let (id,day)=r.query.split_once('-').ok_or("财经原文编号无效。")?;
   if id.len()!=7||day.len()!=8||!id.bytes().all(|b|b.is_ascii_digit())||!day.bytes().all(|b|b.is_ascii_digit())
    ||chrono::NaiveDate::parse_from_str(day,"%Y%m%d").is_err(){
    return Err("财经原文编号无效。".into());
   }
   Ok(format!("https://news.rthk.hk/rthk/ch/component/k2/{}.htm",r.query))
  },
  "volatilityQuote" if ["^VIX","^VXN"].contains(&r.symbol.as_str())&&r.query.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>Ok(format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=1m",encode(&r.symbol))),
  "benchmarkFx" if r.symbol=="USDCNY"&&r.query.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>Ok("https://query1.finance.yahoo.com/v8/finance/chart/CNY=X?range=5y&interval=1d".into()),
  "benchmarkHistory" if r.query.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>match r.symbol.as_str(){
   "csi300"|"sse"=>Ok(format!("https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param={},day,,,2000,qfq",if r.symbol=="csi300"{"sh000300"}else{"sh000001"})),
   "sp500"|"ndx"=>Ok(format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=5y&interval=1d",if r.symbol=="ndx"{"%5ENDX"}else{"%5EGSPC"})),
   _=>Err("基准指数身份无效。".into())
  },
  "earningsForecast" if r.symbol=="MSFT"&&r.query.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>Ok("https://api.nasdaq.com/api/analyst/MSFT/earnings-forecast".into()),
  "secDisclosure" if r.symbol=="MSFT"=>match r.range.as_str(){
   "submissions"=>Ok("https://data.sec.gov/submissions/CIK0000789019.json".into()),
   tag @ ("NetCashProvidedByUsedInOperatingActivities"|"PaymentsToAcquirePropertyPlantAndEquipment"|"WeightedAverageNumberOfDilutedSharesOutstanding"|"NetIncomeLoss"|"RevenueFromContractWithCustomerExcludingAssessedTax"|"ShareBasedCompensation"|"OperatingIncomeLoss"|"Assets"|"Liabilities"|"StockholdersEquity"|"EarningsPerShareBasic"|"EarningsPerShareDiluted")=>Ok(format!("https://data.sec.gov/api/xbrl/companyconcept/CIK0000789019/us-gaap/{tag}.json")),
   _=>Err("SEC披露字段未接通。".into()),
  },
  "secDisclosure" if r.symbol=="BABA"=>match r.range.as_str(){
   "submissions"=>Ok("https://data.sec.gov/submissions/CIK0001577552.json".into()),
   "annual-inline-2026" if r.query.is_empty()&&r.symbols.is_empty()=>Ok(ALIBABA_INLINE_URL.into()),
   tag @ ("NetCashProvidedByUsedInOperatingActivities"|"WeightedAverageNumberOfDilutedSharesOutstanding"|"NetIncomeLoss"|"Revenues"|"OperatingIncomeLoss"|"Assets"|"Liabilities"|"StockholdersEquity"|"EarningsPerShareBasic"|"EarningsPerShareDiluted")=>Ok(format!("https://data.sec.gov/api/xbrl/companyconcept/CIK0001577552/us-gaap/{tag}.json")),
   _=>Err("SEC披露字段未接通。".into()),
  },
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
  "quotes" if !r.symbols.is_empty()&&r.symbols.len()<=50&&r.symbols.iter().all(|s|{let prefix=["us","hk","sh","sz","bj"].iter().any(|p|s.starts_with(p));prefix&&s.len()>=3&&s.len()<=30&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.'||b==b'_')})=>Ok(format!("https://qt.gtimg.cn/q={}",r.symbols.iter().map(|s|if s.starts_with("hk"){format!("r_{s}")}else{s.clone()}).collect::<Vec<_>>().join(","))),
  "overnightQuote" if r.query.is_empty()&&r.symbols.is_empty()&&r.range.is_empty()=>page_url(&r.symbol).ok_or_else(||"夜盘证券代码无效。".into()),
  "intraday" if r.query.is_empty()&&r.symbols.is_empty()&&r.range=="intraday"&&valid_intraday_symbol(&r.symbol)=>{
   Ok(format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=5d&interval=1m&includePrePost=true",encode(&r.symbol)))
  },
  "sessions" if !r.symbol.is_empty()&&r.symbol.len()<=24&&r.symbol.as_bytes()[0].is_ascii_uppercase()&&r.symbol.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'.'||b==b'-')&&["1d","5d"].contains(&r.range.as_str())=>{let (interval,include)=if r.range=="1d"{("1m",true)}else{("5m",false)};Ok(format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range={}&interval={interval}&includePrePost={include}",encode(&r.symbol),r.range))},
  "tencentChart" if r.symbol.len()<=36&&r.symbol.len()>=3&&["us","hk","sh","sz","bj"].iter().any(|p|r.symbol.starts_with(p))&&r.symbol.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.')=>{
   let adjustment=match r.adjustment.as_str(){""|"adjusted"=>"qfq","backward"=>"hfq","raw"=>"",_=>return Err("复权口径无效。".into())};
   if (["1d","5d"].contains(&r.range.as_str())||["m5","m15","m30","m60"].contains(&r.range.as_str()))&&!r.adjustment.is_empty()&&r.adjustment!="raw"{return Err("分时与分钟K线只提供原始价。".into())}
   if ["m5","m15","m30","m60"].contains(&r.range.as_str()) {if !["sh","sz","bj"].iter().any(|p|r.symbol.starts_with(p)){return Err("此市场尚未提供分钟K线。".into())}return Ok(format!("https://ifzq.gtimg.cn/appstock/app/kline/mkline?param={},{},,320",r.symbol,r.range));}
   let (period,count)=match r.range.as_str(){"1d"=>("minute",0),"5d" if !r.symbol.starts_with("us")=>("five-day",0),"1mo"=>("day",32),"3mo"=>("day",96),"6mo"=>("day",192),"1y"=>("day",320),"5y"=>("week",320),"kday"=>("day",320),"kweek"=>("week",320),"kmonth"|"kquarter"|"kyear"=>("month",320),_=>return Err("行情期间无效。".into())};
   if period=="five-day" {return Ok(format!("https://web.ifzq.gtimg.cn/appstock/app/day/query?code={}",r.symbol))}
   if period=="minute" {let method=if r.symbol.starts_with("us"){"UsMinute"}else{"minute"};Ok(format!("https://web.ifzq.gtimg.cn/appstock/app/{method}/query?code={}",r.symbol))}
   else {let method=match (r.symbol.get(..2),adjustment){(Some("us"),"qfq"|"hfq")=>"usfqkline",(Some("hk"),"qfq"|"hfq")=>"hkfqkline",_=>"fqkline"};Ok(format!("https://web.ifzq.gtimg.cn/appstock/app/{method}/get?param={},{period},,,{count},{adjustment}",r.symbol))}
  },
  "eastmoneyStockChart" if r.query.is_empty()&&r.symbols.is_empty()=>{
   let (market,ticker)=r.symbol.split_once('.').ok_or("备用行情证券无效。")?;
   let valid=ticker.len()<=24&&ticker.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
    &&ticker.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'-'||b==b'.');
   if !valid||!["105","106","107"].contains(&market){return Err("备用行情证券无效。".into())}
   let adjustment=match r.adjustment.as_str(){"raw"=>0,"adjusted"=>1,"backward"=>2,_=>return Err("复权口径无效。".into())};
   let (period,days)=match r.range.as_str(){"kday"=>(101,366),"kweek"=>(102,1830),"kmonth"|"kquarter"|"kyear"=>(103,9700),_=>return Err("行情期间无效。".into())};
   let today=chrono::Utc::now().date_naive();
   let begin=today-chrono::Days::new(days);
   let end=today+chrono::Days::new(2);
   Ok(format!("https://push2his.eastmoney.com/api/qt/stock/kline/get?secid={market}.{ticker}&klt={period}&fqt={adjustment}&beg={}&end={}&fields1=f1,f2,f3,f4,f5,f6&fields2=f51,f52,f53,f54,f55,f56",begin.format("%Y%m%d"),end.format("%Y%m%d")))
  },
  "chart" if !r.symbol.is_empty()&&r.symbol.len()<=32&&r.symbol.bytes().all(|b|b.is_ascii_alphanumeric()||b".^=_-".contains(&b))=>{
   if ["^VIX","^VXN"].contains(&r.symbol.as_str()) {if !["1mo","3mo","6mo","1y","5y"].contains(&r.range.as_str()){return Err("此来源提供日收盘行情，请选择历史期间。".into())}return Ok(format!("https://cdn-api.cboe.com/api/global/us_indices/daily_prices/{}_History.csv",&r.symbol[1..]));}
   let interval=match r.range.as_str(){"1d"=>"5m","1mo"|"3mo"|"6mo"|"1y"=>"1d","5y"=>"1wk",_=>return Err("行情期间无效。".into())};
   Ok(format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range={}&interval={interval}",encode(&r.symbol),r.range))
  },_=>Err("行情请求无效。".into())
 }
}
fn valid_intraday_symbol(symbol:&str)->bool{
 if let Some((code,venue))=symbol.rsplit_once('.') {
  if matches!(venue,"HK"|"SS"|"SZ"|"BJ") {
   return code.bytes().all(|b|b.is_ascii_digit())&&if venue=="HK"{matches!(code.len(),4|5)}else{code.len()==6};
  }
 }
 !symbol.is_empty()&&symbol.len()<=24&&symbol.as_bytes()[0].is_ascii_uppercase()&&symbol.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'.'||b==b'-')
}
const ALIBABA_INLINE_URL:&str="https://data.alibabagroup.com/ir_filings/SEC/BABA/000119312526231755/baba-20260331.htm";
#[cfg(target_os="windows")]
fn fetch(url:&str)->Result<String,String>{
 use std::{io::Read,time::Duration};
 let c=reqwest::blocking::Client::builder().https_only(true).redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(15)).connect_timeout(Duration::from_secs(5)).user_agent("Mozilla/5.0 NanfengZhitou/0.1").build().map_err(|_|"无法建立行情连接。")?;
 let mut request=c.get(url);
 let overnight=page_symbol(url).is_some();
 if !url.starts_with("https://fred.stlouisfed.org/"){request=request.header("Accept-Encoding","identity");}
 if overnight{request=request.header("Accept","text/html");}
 if url.contains(".sina.com.cn/"){request=request.header("Referer","https://finance.sina.com.cn/");}
 // Use explicit content acceptance and the application identity for the FRED CSV service.
 if url.starts_with("https://fred.stlouisfed.org/"){request=request.header("User-Agent","NanfengZhitou/0.1").header("Accept","*/*");}
 let r=request.send().map_err(|_|"行情连接失败，请检查网络后重试。")?;
 if r.status().as_u16()!=200{return Err(format!("行情服务暂不可用（HTTP {}）。",r.status().as_u16()))}
 let charset=r.headers().get("content-type").and_then(|v|v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
 let max=if overnight{PAGE_MAX_BYTES}else if url==ALIBABA_INLINE_URL{16*1024*1024}else{1_048_576};
 let mut b=Vec::new();r.take((max+1) as u64).read_to_end(&mut b).map_err(|_|"行情读取失败。")?;
 if b.is_empty()||b.len()>max{return Err("行情响应为空或过大。".into())}
 if url==ALIBABA_INLINE_URL{
  use std::io::Write;use base64::Engine;use sha2::{Digest,Sha256};
  let sha=format!("{:x}",Sha256::digest(&b));
  let mut zipped=flate2::write::GzEncoder::new(Vec::new(),flate2::Compression::default());
  zipped.write_all(&b).map_err(|_|"阿里原件压缩失败。")?;
  let zipped=zipped.finish().map_err(|_|"阿里原件压缩失败。")?;
  let result=json!({"format":"sec-issuer-inline-gzip-v1","url":url,"original_bytes":b.len(),"sha256":sha,"gzip_base64":base64::engine::general_purpose::STANDARD.encode(zipped)}).to_string();
  if result.len()>1_048_576{return Err("阿里原件压缩后超过传输上限。".into())}return Ok(result);
 }
 // Numeric quote fields are ASCII; GB18030 names are supplied by the UTF-8 search catalogue.
 if charset.contains("gbk")||charset.contains("gb2312"){return Ok(encoding_rs::GBK.decode(&b).0.into_owned())}
 Ok(String::from_utf8_lossy(&b).into_owned())
}
#[tauri::command]
pub async fn public_market_background(app:tauri::AppHandle,action:String)->Result<Value,String>{
 if !["state","enable","disable"].contains(&action.as_str()){return Err("后台任务操作无效。".into())}
 #[cfg(target_os="android")]
 {tauri::async_runtime::spawn_blocking(move||crate::android_identity::public_background(&app,&action)).await.map_err(|_|"公开行情后台任务连接中断，请重新读取。")?}
 #[cfg(not(target_os="android"))]
 {let _=app;Err("此平台尚未接通系统后台行情任务。".into())}
}
#[tauri::command]
pub async fn public_market_request(app:tauri::AppHandle,request:Request)->Result<Value,String>{
 let url=endpoint(&request)?;
 let body=tauri::async_runtime::spawn_blocking(move||{
  let symbol=page_symbol(&url);
  #[cfg(target_os="android")]
  let result=crate::android_identity::public_market_get(&app,&url,if symbol.is_some(){PAGE_MAX_BYTES}else{1_048_576});
  #[cfg(target_os="windows")]
  let result={let _=app;fetch(&url).and_then(|body|{let ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"设备时间无效。")?.as_millis();Ok((body,ms as u64))})};
  let (body,fetched_ms)=result?;
  let body=match symbol{Some(symbol)=>parse_page(&body,symbol,fetched_ms)?,None=>body};
  Ok::<_,String>((body,fetched_ms))
 }).await.map_err(|_|"行情连接中断，请重试。")??;
  Ok(json!({"body":body.0,"fetchedMs":body.1}))
}
#[cfg(test)]mod tests{
 use super::*;
 fn r(action:&str)->Request{Request{action:action.into(),query:String::new(),symbols:vec![],symbol:String::new(),range:String::new(),adjustment:String::new()}}
 #[test]
 fn recent_intraday_stays_on_known_market_symbols_and_fixed_range(){
  let mut request=r("intraday");
  request.range="intraday".into();
  for symbol in ["NVDA","BRK-B","0700.HK","600000.SS","000001.SZ"]{
   request.symbol=symbol.into();
   assert!(endpoint(&request).unwrap().ends_with("?range=5d&interval=1m&includePrePost=true"));
  }
  for symbol in ["NVDA?range=1y","../NVDA","ABC.HK","123.SS","^GSPC","NVDA/POST"]{
   request.symbol=symbol.into();
   assert!(endpoint(&request).is_err());
  }
  request.symbol="NVDA".into();
  request.range="1mo".into();
  assert!(endpoint(&request).is_err());
 }
 #[test]fn kline_adjustment_and_five_day_routes_keep_the_selected_basis(){
  let mut q=r("tencentChart");
  q.symbol="sh600519".into();q.range="kquarter".into();q.adjustment="backward".into();
  assert!(endpoint(&q).unwrap().ends_with("sh600519,month,,,320,hfq"));
  q.symbol="usMSFT.OQ".into();q.range="kyear".into();q.adjustment="raw".into();
  assert_eq!(endpoint(&q).unwrap(),"https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param=usMSFT.OQ,month,,,320,");
  q.range="1d".into();q.adjustment="adjusted".into();assert!(endpoint(&q).is_err());
  q.symbol="hk00700".into();q.range="5d".into();q.adjustment.clear();
  assert_eq!(endpoint(&q).unwrap(),"https://web.ifzq.gtimg.cn/appstock/app/day/query?code=hk00700");
  q.action="sessions".into();q.symbol="MSFT".into();
  assert!(endpoint(&q).unwrap().ends_with("range=5d&interval=5m&includePrePost=false"));
  q.adjustment="raw".into();assert!(endpoint(&q).is_err());
 }
 #[test]fn overnight_quote_route_accepts_only_one_fixed_public_ticker(){
  let mut q=r("overnightQuote");
  q.symbol="BRK-B".into();assert_eq!(endpoint(&q).unwrap(),"https://finance.yahoo.com/quote/BRK-B/");
  q.symbols.push("AAPL".into());assert!(endpoint(&q).is_err());
  q.symbols.clear();q.query="enable=true".into();assert!(endpoint(&q).is_err());
  q.query.clear();q.symbol="MSFT?query".into();assert!(endpoint(&q).is_err());
 }
 #[test]fn free_forecast_is_one_exact_public_endpoint_without_query_or_symbol_expansion(){let mut q=r("earningsForecast");q.symbol="MSFT".into();assert_eq!(endpoint(&q).unwrap(),"https://api.nasdaq.com/api/analyst/MSFT/earnings-forecast");for bad in ["AAPL","BABA","msft","MSFT?token=x","../MSFT","https://x"]{q.symbol=bad.into();assert!(endpoint(&q).is_err())}q.symbol="MSFT".into();q.query="key=x".into();assert!(endpoint(&q).is_err());q.query.clear();q.range="2027".into();assert!(endpoint(&q).is_err());q.range.clear();q.symbols.push("MSFT".into());assert!(endpoint(&q).is_err());}
 #[test]fn verified_foreign_issuer_routes_never_expand_to_ads_conversion_or_unknown_concepts(){let mut q=r("secDisclosure");q.symbol="BABA".into();q.range="submissions".into();assert_eq!(endpoint(&q).unwrap(),"https://data.sec.gov/submissions/CIK0001577552.json");q.range="Revenues".into();assert_eq!(endpoint(&q).unwrap(),"https://data.sec.gov/api/xbrl/companyconcept/CIK0001577552/us-gaap/Revenues.json");for bad in ["PaymentsToAcquirePropertyPlantAndEquipment","ShareBasedCompensation","AllocatedShareBasedCompensationExpense","companyfacts","../Revenues"]{q.range=bad.into();assert!(endpoint(&q).is_err())}q.range="Revenues".into();for bad in ["09988","BABAF","BABA?x","https://x"]{q.symbol=bad.into();assert!(endpoint(&q).is_err())}q.symbol="MSFT".into();assert!(endpoint(&q).is_err());q.range="RevenueFromContractWithCustomerExcludingAssessedTax".into();assert!(endpoint(&q).unwrap().contains("CIK0000789019"));}
 #[test]fn fund_nav_route_accepts_only_six_digit_public_codes(){let mut q=r("fundNav");q.symbol="040046".into();assert_eq!(endpoint(&q).unwrap(),"https://fund.eastmoney.com/pingzhongdata/040046.js");for bad in ["40046","040046.js","040046?token=x","../040046","040046/","https://x","１２３４５６"]{q.symbol=bad.into();assert!(endpoint(&q).is_err());}}
 #[test]fn extended_quote_fallback_is_fixed_us_only_and_includes_real_extended_bars(){let mut q=r("sessions");q.symbol="NVDA".into();q.range="1d".into();assert_eq!(endpoint(&q).unwrap(),"https://query1.finance.yahoo.com/v8/finance/chart/%4E%56%44%41?range=1d&interval=1m&includePrePost=true");for bad in ["../NVDA","NVDA?token=x","^GSPC","0700.HK","usNVDA","https://x"]{q.symbol=bad.into();assert!(endpoint(&q).is_err());}q.symbol="NVDA".into();q.range="5y".into();assert!(endpoint(&q).is_err());}
 #[test]fn tencent_market_routes_are_fixed_and_bounded(){let mut c=r("tencentChart");c.symbol="usMSFT.OQ".into();c.range="1mo".into();assert_eq!(endpoint(&c).unwrap(),"https://web.ifzq.gtimg.cn/appstock/app/usfqkline/get?param=usMSFT.OQ,day,,,32,qfq");c.range="1d".into();c.symbol="usMSFT".into();assert!(endpoint(&c).unwrap().contains("/UsMinute/query?code=usMSFT"));c.symbol="hk00700".into();assert!(endpoint(&c).unwrap().contains("/minute/query?code=hk00700"));c.symbol="usMSFT&redirect=x".into();assert!(endpoint(&c).is_err());c.symbol="sh600519".into();c.range="all".into();assert!(endpoint(&c).is_err());}
 #[test]
 fn stock_history_uses_explicit_venue_period_and_adjustment(){
  let mut hk=r("tencentChart");
  hk.symbol="hk00700".into();hk.range="kweek".into();hk.adjustment="backward".into();
  assert_eq!(endpoint(&hk).unwrap(),"https://web.ifzq.gtimg.cn/appstock/app/hkfqkline/get?param=hk00700,week,,,320,hfq");
  hk.adjustment="raw".into();
  assert!(endpoint(&hk).unwrap().contains("/fqkline/get?"));
  let mut alternate=r("eastmoneyStockChart");
  alternate.symbol="105.CSIQ".into();alternate.range="kquarter".into();alternate.adjustment="adjusted".into();
  assert!(endpoint(&alternate).unwrap().starts_with("https://push2his.eastmoney.com/api/qt/stock/kline/get?secid=105.CSIQ&klt=103&fqt=1&beg="));
  alternate.range="1d".into();assert!(endpoint(&alternate).is_err());
  alternate.range="kday".into();alternate.symbol="116.00700".into();assert!(endpoint(&alternate).is_err());
 }
 #[test]fn treasury_is_fixed_and_year_bounded(){assert_eq!(endpoint(&r("treasuryFed")).unwrap(),"https://fred.stlouisfed.org/graph/fredgraph.csv?id=DGS2,DGS10");let mut q=r("treasury");q.range="2026".into();assert!(endpoint(&q).unwrap().starts_with("https://home.treasury.gov/resource-center/data-chart-center/interest-rates/daily-treasury-rates.csv/2026/all?"));for bad in ["2026/evil","1989","2101","abcd"]{q.range=bad.into();assert!(endpoint(&q).is_err())}}
 #[test]fn ranking_sources_are_fixed_and_include_hong_kong(){for (scope,expected) in [("CN","Market_Center.getHQNodeData"),("HK","Market_Center.getHKStockData"),("US","US_CategoryService.getList"),("SECTORS_CN","/q/view/newSinaHy.php")]{let mut q=r("rankings");q.symbol=scope.into();let url=endpoint(&q).unwrap();assert!(url.starts_with("https://"));assert!(url.contains(expected));assert!(!url.contains("push2.eastmoney.com"));}let mut q=r("rankings");q.symbol="HK&redirect=evil".into();assert!(endpoint(&q).is_err());}
 #[test]fn volatility_event_feed_has_a_fixed_origin_and_no_parameters(){
  let mut request=r("volatilityEvents");
  assert_eq!(endpoint(&request).unwrap(),"https://www.federalreserve.gov/feeds/press_monetary.xml");
  request.query="next=elsewhere".into();assert!(endpoint(&request).is_err());
  request.query.clear();request.range="5y".into();assert!(endpoint(&request).is_err());
  request.range.clear();request.symbol="^VIX".into();assert!(endpoint(&request).is_err());
  request.symbol.clear();request.symbols.push("^VXN".into());assert!(endpoint(&request).is_err());
 }
 #[test]fn volatility_news_reads_only_a_fixed_archive_day_and_article_path(){
  let mut request=r("volatilityNewsIndex");
  request.query="2026-11-21".into();
  assert_eq!(endpoint(&request).unwrap(),"https://news.rthk.hk/rthk/ch/news-archive.htm?archive_year=2026&archive_month=11&archive_day=21&archive_cat=5");
  for bad in ["2026-02-30","2026-1-01","2026-11-21&foo=1","https://x"]{
   request.query=bad.into();assert!(endpoint(&request).is_err());
  }
  request.action="volatilityNewsArticle".into();
  request.query="1878662-20261121".into();
  assert_eq!(endpoint(&request).unwrap(),"https://news.rthk.hk/rthk/ch/component/k2/1878662-20261121.htm");
  for bad in ["1878662-20261121.htm","1878662-20261121?x=1","1878662-20261131","../1878662-20261121"]{
   request.query=bad.into();assert!(endpoint(&request).is_err());
  }
 }
 #[test]fn volatility_quote_is_separate_from_daily_history_and_fixed_to_two_indices(){
  let mut q=r("volatilityQuote");
  for symbol in ["^VIX","^VXN"]{q.symbol=symbol.into();assert!(endpoint(&q).unwrap().ends_with("?range=1d&interval=1m"));}
  for symbol in ["VIX","^VIX?token=x","^GSPC","https://x"]{q.symbol=symbol.into();assert!(endpoint(&q).is_err());}
  q.symbol="^VIX".into();q.range="5y".into();assert!(endpoint(&q).is_err());q.range.clear();q.query="x".into();assert!(endpoint(&q).is_err());
 }
 #[test]fn fixed_public_origins_and_bounded_inputs(){let mut s=r("search");s.query="腾讯".into();assert_eq!(endpoint(&s).unwrap(),"https://searchapi.eastmoney.com/api/suggest/get?input=%E8%85%BE%E8%AE%AF&type=14&count=12");s.query="a\nb".into();assert!(endpoint(&s).is_err());let mut q=r("quotes");q.symbols=vec!["hk00700".into(),"usMSFT".into()];assert_eq!(endpoint(&q).unwrap(),"https://qt.gtimg.cn/q=r_hk00700,usMSFT");q.symbols=vec!["https://x".into()];assert!(endpoint(&q).is_err());let mut c=r("chart");c.symbol="^VIX".into();c.range="1mo".into();assert_eq!(endpoint(&c).unwrap(),"https://cdn-api.cboe.com/api/global/us_indices/daily_prices/VIX_History.csv");c.range="../../x".into();assert!(endpoint(&c).is_err());}
}
#[cfg(all(test,target_os="windows"))]
#[path="public_market_live.rs"]
mod live;
