param(
 [switch]$Offline,
 [string]$ConfigFile=(Join-Path ([Environment]::GetFolderPath('UserProfile')) '.gradle/gradle.properties'),
 [string]$ReceiptPath
)
$ErrorActionPreference='Stop'
$settings=@{}
if(Test-Path -LiteralPath $ConfigFile){
 foreach($line in [IO.File]::ReadAllLines($ConfigFile)){
  if($line -match '^\s*nanfengZhitouCloud\.([A-Z_]+)\s*=\s*(.*?)\s*$'){$settings[$Matches[1]]=$Matches[2]}
 }
}
$values=@{}
foreach($name in @('SUPABASE_URL','SUPABASE_PUBLISHABLE_KEY','GOOGLE_WEB_CLIENT_ID')){
 $value=[Environment]::GetEnvironmentVariable('NANFENG_ZHITOU_'+$name,'Process')
 if($null -eq $value){$value=$settings[$name]}
 if([string]::IsNullOrWhiteSpace($value)){throw ('智投云端配置缺失：'+$name+'；请配置本应用专属环境变量或用户级 Gradle 属性。')}
 $values[$name]=$value.Trim()
}
$uri=$null
if(-not [Uri]::TryCreate($values.SUPABASE_URL,[UriKind]::Absolute,[ref]$uri) -or
 $uri.Scheme -ne 'https' -or -not $uri.Host -or $uri.UserInfo -or $uri.Query -or $uri.Fragment -or
 $uri.AbsolutePath -ne '/' -or -not $uri.IsDefaultPort){throw '智投云端 URL 必须是无路径、无凭据的 HTTPS 服务地址。'}
if($values.GOOGLE_WEB_CLIENT_ID -notmatch '^\d+-[a-z0-9]+\.apps\.googleusercontent\.com$'){throw '智投 Google Web 客户端 ID 无效。'}
$key=$values.SUPABASE_PUBLISHABLE_KEY
$public=$key -match '^sb_publishable_[A-Za-z0-9_-]+$'
if(-not $public){
 try{
  $parts=$key.Split('.')
  if($parts.Length -ne 3){throw 'invalid'}
  $payload=$parts[1].Replace('-','+').Replace('_','/')
  $payload=$payload.PadRight($payload.Length+((4-$payload.Length%4)%4),'=')
  $claims=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($payload)) | ConvertFrom-Json
  $public=$claims.role -ceq 'anon'
 }catch{$public=$false}
}
if(-not $public){throw '客户端只接受 Supabase publishable 或 anon 公钥，拒绝服务端密钥。'}
$receipt=[ordered]@{configured=$true;googleEnabled=$null;anonymousPrivateReadDenied=$null;checkedUtc=[DateTime]::UtcNow.ToString('o');onlineChecked=(-not $Offline);privateDataRead=$false}
if(-not $Offline){
 $handler=[Net.Http.HttpClientHandler]::new()
 $handler.AllowAutoRedirect=$false
 $handler.UseCookies=$false
 $client=[Net.Http.HttpClient]::new($handler)
 $client.Timeout=[TimeSpan]::FromSeconds(15)
 $client.DefaultRequestHeaders.Add('apikey',$key)
 try{
  $response=$client.GetAsync($uri.AbsoluteUri.TrimEnd('/')+'/auth/v1/settings',[Net.Http.HttpCompletionOption]::ResponseHeadersRead).GetAwaiter().GetResult()
  try{
   if(-not $response.IsSuccessStatusCode){throw ('南枫云认证配置读取失败，HTTP '+[int]$response.StatusCode)}
   if($response.Content.Headers.ContentLength -gt 65536){throw '南枫云认证响应超出限制。'}
   $stream=$response.Content.ReadAsStreamAsync().GetAwaiter().GetResult()
   $buffer=[byte[]]::new(65537)
   $count=0
   while($count -lt $buffer.Length){$n=$stream.Read($buffer,$count,$buffer.Length-$count); if($n -eq 0){break}; $count+=$n}
   if($count -gt 65536){throw '南枫云认证响应超出限制。'}
   $json=[Text.Encoding]::UTF8.GetString($buffer,0,$count)
   $auth=$json | ConvertFrom-Json
   if($auth.external.google -ne $true){throw '南枫云尚未启用 Google 登录。'}
   $receipt.googleEnabled=$true
  }finally{$response.Dispose()}
  $checks=@()
  foreach($table in @('nanfeng_account_keys','nanfeng_sync_documents')){
   # HEAD + limit=0 checks permissions without retrieving any account keys or documents.
   $request=[Net.Http.HttpRequestMessage]::new([Net.Http.HttpMethod]::Head,$uri.AbsoluteUri.TrimEnd('/')+'/rest/v1/'+$table+'?select=user_id&limit=0')
   try{
    $response=$client.SendAsync($request).GetAwaiter().GetResult()
    try{
     $status=[int]$response.StatusCode
     if($status -notin @(401,403)){throw ('南枫云私人资源匿名拒绝检查未通过：'+$table+'，HTTP '+$status)}
     $checks+=@{table=$table;status=$status}
    }finally{$response.Dispose()}
   }finally{$request.Dispose()}
  }
  $receipt.anonymousPrivateReadDenied=$true
  $receipt.permissionChecks=$checks
 }finally{$client.Dispose()}
}
if($ReceiptPath){
 $parent=Split-Path -Parent ([IO.Path]::GetFullPath($ReceiptPath))
 [IO.Directory]::CreateDirectory($parent) | Out-Null
 $receipt | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $ReceiptPath -Encoding utf8
}
$receipt | ConvertTo-Json -Depth 4
