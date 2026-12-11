package com.nanzhufeng.zhitou.poc

import app.tauri.annotation.InvokeArg
import app.tauri.plugin.JSObject
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Dns
import okhttp3.CookieJar
import java.net.InetAddress
import java.net.Inet4Address
import java.util.concurrent.TimeUnit
import java.net.URI
import java.io.ByteArrayOutputStream

@InvokeArg class PublicMarketArgs { var url: String = "" }
/** Public GET only. No cookies, account headers, configurable host or redirects. */
object PublicMarketHttp {
 private const val alibabaInlineUrl="https://data.alibabagroup.com/ir_filings/SEC/BABA/000119312526231755/baba-20260331.htm"
 private val overnightQuotePath=Regex("/quote/[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*/")
 fun errorCode(error: Exception): String = when(error) {
  is java.net.UnknownHostException -> "MARKET_DNS_UNAVAILABLE"
  is javax.net.ssl.SSLException -> "MARKET_TLS_UNAVAILABLE"
  is java.io.InterruptedIOException -> "MARKET_REQUEST_TIMEOUT"
  is IllegalArgumentException -> "MARKET_INVALID_RESPONSE"
  is java.io.IOException -> "MARKET_NETWORK_UNAVAILABLE"
  else -> "MARKET_TRANSPORT_UNAVAILABLE"
 }
 // Use the existing OkHttp dependency. Some mobile networks advertise IPv6
 // without a working route. Retain both families, with IPv4 attempted first;
 // hostname, SNI and the platform certificate verifier remain unchanged.
 private val client = OkHttpClient.Builder()
  .dns(object: Dns { override fun lookup(hostname: String): List<InetAddress> = Dns.SYSTEM.lookup(hostname).sortedBy { if(it is Inet4Address) 0 else 1 } })
  .cookieJar(CookieJar.NO_COOKIES)
  .followRedirects(false).followSslRedirects(false)
  .connectTimeout(5, TimeUnit.SECONDS).readTimeout(10, TimeUnit.SECONDS)
  .callTimeout(15, TimeUnit.SECONDS).build()

 fun get(args: PublicMarketArgs, register: ((okhttp3.Call) -> Unit)? = null): JSObject {
  val uri=URI(args.url)
  require(uri.scheme=="https" && uri.userInfo==null && uri.fragment==null && uri.port==-1)
  val overnight=uri.host=="finance.yahoo.com" && uri.rawQuery==null &&
   uri.rawPath.length<="/quote/".length+24+1 && overnightQuotePath.matches(uri.rawPath)
  require(when(uri.host){
   "data.alibabagroup.com" -> args.url==alibabaInlineUrl
   "api.nasdaq.com" -> uri.path=="/api/analyst/MSFT/earnings-forecast" && uri.rawQuery==null
   "data.sec.gov" -> uri.rawQuery==null && (uri.path=="/submissions/CIK0001577552.json" || setOf("NetCashProvidedByUsedInOperatingActivities","WeightedAverageNumberOfDilutedSharesOutstanding","NetIncomeLoss","Revenues","OperatingIncomeLoss","Assets","Liabilities","StockholdersEquity","EarningsPerShareBasic","EarningsPerShareDiluted").any { uri.path=="/api/xbrl/companyconcept/CIK0001577552/us-gaap/$it.json" } || uri.path=="/submissions/CIK0000789019.json" || setOf("NetCashProvidedByUsedInOperatingActivities","PaymentsToAcquirePropertyPlantAndEquipment","WeightedAverageNumberOfDilutedSharesOutstanding","NetIncomeLoss","RevenueFromContractWithCustomerExcludingAssessedTax","ShareBasedCompensation","OperatingIncomeLoss","Assets","Liabilities","StockholdersEquity","EarningsPerShareBasic","EarningsPerShareDiluted").any { uri.path=="/api/xbrl/companyconcept/CIK0000789019/us-gaap/$it.json" })
   "fred.stlouisfed.org" -> uri.path=="/graph/fredgraph.csv" && uri.rawQuery in setOf("id=DGS2,DGS10","id=BAMLH0A0HYM2")
   "www.federalreserve.gov" -> uri.path=="/feeds/press_monetary.xml" && uri.rawQuery==null
   "news.rthk.hk" -> when(uri.rawPath){
    "/rthk/ch/news-archive.htm" -> Regex("archive_year=[0-9]{4}&archive_month=[0-9]{2}&archive_day=[0-9]{2}&archive_cat=5").matches(uri.rawQuery.orEmpty())
    else -> uri.rawQuery==null && Regex("/rthk/ch/component/k2/[0-9]{7}-[0-9]{8}\\.htm").matches(uri.rawPath)
   }
   "www.cboe.com" -> uri.path=="/markets/us/options/market-statistics/daily" && uri.rawQuery==null
   "home.treasury.gov" -> Regex("/resource-center/data-chart-center/interest-rates/daily-treasury-rates\\.csv/(199[0-9]|20[0-9]{2}|2100)/all").matches(uri.path)
   "fund.eastmoney.com" -> Regex("/pingzhongdata/[0-9]{6}\\.js").matches(uri.path) && uri.rawQuery==null
   "searchapi.eastmoney.com" -> uri.path=="/api/suggest/get"
   "push2his.eastmoney.com" -> uri.path=="/api/qt/stock/kline/get"
   "push2.eastmoney.com" -> uri.path=="/api/qt/clist/get"
   "vip.stock.finance.sina.com.cn" -> uri.path in setOf("/quotes_service/api/json_v2.php/Market_Center.getHQNodeData","/quotes_service/api/json_v2.php/Market_Center.getHKStockData","/q/view/newSinaHy.php")
   "stock.finance.sina.com.cn" -> uri.rawPath=="/usstock/api/jsonp.php/var%20rank=/US_CategoryService.getList"
   "qt.gtimg.cn" -> uri.path=="/q=" || uri.path.startsWith("/q=")
   "finance.yahoo.com" -> overnight
   "query1.finance.yahoo.com" -> uri.path.startsWith("/v8/finance/chart/")
   "ifzq.gtimg.cn" -> uri.path=="/appstock/app/kline/mkline"
   "web.ifzq.gtimg.cn" -> uri.path in setOf("/appstock/app/fqkline/get","/appstock/app/usfqkline/get","/appstock/app/hkfqkline/get","/appstock/app/minute/query","/appstock/app/UsMinute/query","/appstock/app/day/query")
   "cdn-api.cboe.com" -> uri.path in setOf("/api/global/us_indices/daily_prices/VIX_History.csv","/api/global/us_indices/daily_prices/VXN_History.csv")
   else -> false
  })
  val request=Request.Builder().url(args.url)
   .header("User-Agent",if(uri.host=="fred.stlouisfed.org") "NanfengZhitou/0.1" else "Mozilla/5.0 NanfengZhitou/0.1")
  if(overnight)request.header("Accept","text/html")
  else if(uri.host=="fred.stlouisfed.org")request.header("Accept","*/*")
  else request.header("Accept-Encoding","identity")
  if(uri.host.endsWith(".sina.com.cn"))request.header("Referer","https://finance.sina.com.cn/")
  val call=client.newCall(request.build())
  register?.invoke(call)
  call.execute().use{response ->
   if(response.code!=200)return JSObject().apply{put("status",response.code);put("body","")}
   val body=requireNotNull(response.body)
   val maxBytes=when {
    overnight -> 2*1024*1024
    args.url==alibabaInlineUrl -> 16*1024*1024
    else -> 1048576
   }
   val bytes=ByteArrayOutputStream();val buffer=ByteArray(8192)
   body.byteStream().use{stream->while(true){val n=stream.read(buffer);if(n<0)break;require(bytes.size()+n<=maxBytes);bytes.write(buffer,0,n)}}
   require(bytes.size()>0)
   if(args.url==alibabaInlineUrl){
    val original=bytes.toByteArray()
    val sha=java.security.MessageDigest.getInstance("SHA-256").digest(original).joinToString(""){"%02x".format(it)}
    val compressed=ByteArrayOutputStream()
    java.util.zip.GZIPOutputStream(compressed).use{it.write(original)}
    val encoded=android.util.Base64.encodeToString(compressed.toByteArray(),android.util.Base64.NO_WRAP)
    val result=JSObject().apply{put("format","sec-issuer-inline-gzip-v1");put("url",args.url);put("original_bytes",original.size);put("sha256",sha);put("gzip_base64",encoded)}.toString()
    require(result.toByteArray(Charsets.UTF_8).size<=1048576)
    return JSObject().apply{put("status",200);put("body",result)}
   }
   val contentType=response.header("Content-Type").orEmpty().lowercase()
   val charset=if(uri.host=="qt.gtimg.cn"||contentType.contains("charset=gbk")||contentType.contains("charset=gb2312"))charset("GB18030") else Charsets.UTF_8
   return JSObject().apply{put("status",200);put("body",String(bytes.toByteArray(),charset))}
  }
 }
}
