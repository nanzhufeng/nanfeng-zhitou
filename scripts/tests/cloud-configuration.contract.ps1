$ErrorActionPreference='Stop'
$projectRoot=Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$checker=Join-Path $projectRoot 'scripts/check-cloud-configuration.ps1'
$root=Join-Path $projectRoot '.runtime/nanfengji-cloud-reference/config-contract'
[IO.Directory]::CreateDirectory($root) | Out-Null
$names=@('SUPABASE_URL','SUPABASE_PUBLISHABLE_KEY','GOOGLE_WEB_CLIENT_ID')
$saved=@{}
foreach($name in $names){$key='NANFENG_ZHITOU_'+$name;$saved[$key]=[Environment]::GetEnvironmentVariable($key,'Process');Remove-Item -LiteralPath ('Env:'+$key) -ErrorAction SilentlyContinue}
try{
 $valid=@{SUPABASE_URL='https://example.supabase.co';SUPABASE_PUBLISHABLE_KEY='sb_publishable_fixture';GOOGLE_WEB_CLIENT_ID='123456-fixture.apps.googleusercontent.com'}
 $cases=@(
  @{name='complete public configuration';change=@{};accept=$true},
  @{name='missing URL';change=@{SUPABASE_URL=''};accept=$false},
  @{name='missing public key';change=@{SUPABASE_PUBLISHABLE_KEY=''};accept=$false},
  @{name='server secret rejected';change=@{SUPABASE_PUBLISHABLE_KEY='sb_secret_fixture_never_echo'};accept=$false},
  @{name='HTTP rejected';change=@{SUPABASE_URL='http://example.supabase.co'};accept=$false},
  @{name='credential URL rejected';change=@{SUPABASE_URL='https://user:password@example.supabase.co'};accept=$false},
  @{name='path rejected';change=@{SUPABASE_URL='https://example.supabase.co/other'};accept=$false},
  @{name='client ID rejected';change=@{GOOGLE_WEB_CLIENT_ID='not-a-client'};accept=$false}
 )
 foreach($case in $cases){
  $config=$valid.Clone()
  foreach($key in $case.change.Keys){$config[$key]=$case.change[$key]}
  $file=Join-Path $root 'fixture.properties'
  ($names|ForEach-Object {'nanfengZhitouCloud.'+$_+'='+$config[$_]}) | Set-Content -LiteralPath $file -Encoding utf8
  $ok=$false;$message=''
  try{$result=& $checker -Offline -ConfigFile $file; $ok=($result -join "`n"|ConvertFrom-Json).configured -eq $true}
  catch{$message=$_.Exception.Message}
  if($ok -ne $case.accept){throw ('Unexpected configuration verdict: '+$case.name+'; '+$message)}
  if($message.Contains('fixture_never_echo') -or $message.Contains('user:password')){throw 'Rejected value leaked into error'}
 }
 # Invalid process configuration must not silently fall back to a valid file.
 [Environment]::SetEnvironmentVariable('NANFENG_ZHITOU_GOOGLE_WEB_CLIENT_ID','invalid-from-process','Process')
 ($names|ForEach-Object {'nanfengZhitouCloud.'+$_+'='+$valid[$_]}) | Set-Content -LiteralPath $file -Encoding utf8
 $rejected=$false
 try{& $checker -Offline -ConfigFile $file | Out-Null}catch{$rejected=$true}
 if(-not $rejected){throw 'Invalid process configuration silently fell back to the file'}
 Write-Output 'PASS: 9 cloud configuration boundary cases; no credentials or account data used.'
}finally{
 foreach($key in $saved.Keys){if($null -eq $saved[$key]){Remove-Item -LiteralPath ('Env:'+$key) -ErrorAction SilentlyContinue}else{[Environment]::SetEnvironmentVariable($key,$saved[$key],'Process')}}
}
