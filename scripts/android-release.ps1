param([ValidateSet('CreateIdentity','Build','Inspect')][string]$Mode='Build',[switch]$Offline)
$ErrorActionPreference='Stop'
$projectRoot=Split-Path -Parent $PSScriptRoot
$identityRoot=Join-Path ([Environment]::GetFolderPath('UserProfile')) '.nanfeng/signing/nanfeng-zhitou-android'
$identityFile=Join-Path $identityRoot 'identity.json'
$secretFile=Join-Path $identityRoot 'store-password.dpapi'
$keyFile=Join-Path $identityRoot 'nanfeng-zhitou-release.p12'
$javaRoot='C:/Program Files/Android/Android Studio/jbr'
$keytool=Join-Path $javaRoot 'bin/keytool.exe'
if($Mode -eq 'CreateIdentity'){
 if((Test-Path -LiteralPath $identityFile) -or (Test-Path -LiteralPath $keyFile) -or (Test-Path -LiteralPath $secretFile)){throw '发行签名材料已存在，拒绝覆盖；请核对现有身份。'}
 [IO.Directory]::CreateDirectory($identityRoot)|Out-Null
 $account=[Security.Principal.WindowsIdentity]::GetCurrent().Name
 & icacls.exe $identityRoot '/inheritance:r' '/grant:r' "${account}:(OI)(CI)F" 'SYSTEM:(OI)(CI)F' | Out-Null
 if($LASTEXITCODE -ne 0){throw '无法收紧发行签名目录权限。'}
 $password=[Convert]::ToBase64String([Security.Cryptography.RandomNumberGenerator]::GetBytes(48))
 ConvertTo-SecureString $password -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -LiteralPath $secretFile -Encoding utf8
 $savedPassword=$env:NANFENG_ZHITOU_ANDROID_STORE_PASSWORD
 try{
  $env:NANFENG_ZHITOU_ANDROID_STORE_PASSWORD=$password
  $output=& $keytool -genkeypair -keystore $keyFile -storetype PKCS12 -alias 'nanfeng-zhitou-release' -keyalg RSA -keysize 4096 -sigalg SHA256withRSA -validity 10000 -dname 'CN=Nanfeng Zhitou Android Release, OU=Android, O=Nanzhufeng' -storepass:env NANFENG_ZHITOU_ANDROID_STORE_PASSWORD -keypass:env NANFENG_ZHITOU_ANDROID_STORE_PASSWORD -noprompt 2>&1
  if($LASTEXITCODE -ne 0){throw '正式发行密钥生成失败；保留受保护现场，不自动重建。'}
  $certificate=& $keytool -list -v -keystore $keyFile -storepass:env NANFENG_ZHITOU_ANDROID_STORE_PASSWORD -alias 'nanfeng-zhitou-release' 2>&1
  if($LASTEXITCODE -ne 0){throw '发行证书读取失败。'}
  $match=[regex]::Match(($certificate -join "`n"),'SHA256:\s*([A-Fa-f0-9:]{64,})')
  if(-not $match.Success){throw '无法核对发行证书指纹。'}
  $identity=@{packageId='com.nanzhufeng.zhitou.poc';alias='nanfeng-zhitou-release';storeType='PKCS12';certificateSha256=$match.Groups[1].Value.Replace(':','').ToLowerInvariant();subject='CN=Nanfeng Zhitou Android Release, OU=Android, O=Nanzhufeng';createdUtc=[DateTime]::UtcNow.ToString('o')}
  $identity|ConvertTo-Json|Set-Content -LiteralPath $identityFile -Encoding utf8
 }finally{$env:NANFENG_ZHITOU_ANDROID_STORE_PASSWORD=$savedPassword;$password=$null;$certificate=$null;$output=$null}
 Write-Output ('已建立本项目专用发行身份，SHA256='+$identity.certificateSha256)
 exit 0
}
if(-not(Test-Path -LiteralPath $identityFile)){throw '尚未建立本项目发行身份。'}
$identity=Get-Content -LiteralPath $identityFile -Raw -Encoding utf8|ConvertFrom-Json
if($Mode -eq 'Inspect'){
 @{identityRoot=$identityRoot;packageId=$identity.packageId;certificateSha256=$identity.certificateSha256;keystorePresent=(Test-Path -LiteralPath $keyFile);protectedPasswordPresent=(Test-Path -LiteralPath $secretFile)}|ConvertTo-Json
 exit 0
}
& (Join-Path $PSScriptRoot 'check-cloud-configuration.ps1') -Offline | Out-Null
$names=@('STORE_FILE','STORE_PASSWORD','KEY_ALIAS','KEY_PASSWORD')|ForEach-Object {'NANFENG_ZHITOU_ANDROID_'+$_}
$savedJavaHome=$env:JAVA_HOME
$saved=@{};foreach($n in $names){$saved[$n]=[Environment]::GetEnvironmentVariable($n,'Process')}
try{
 $present=@($names|Where-Object { -not [string]::IsNullOrWhiteSpace($saved[$_]) }).Count
 if($present -gt 0 -and $present -ne 4){throw '发行签名环境变量只配置了部分，拒绝混用备用材料。'}
 if($present -eq 0){
  $secure=(Get-Content -LiteralPath $secretFile -Raw -Encoding utf8).Trim()|ConvertTo-SecureString
  $password=[Net.NetworkCredential]::new('', $secure).Password
  $env:NANFENG_ZHITOU_ANDROID_STORE_FILE=$keyFile
  $env:NANFENG_ZHITOU_ANDROID_STORE_PASSWORD=$password
  $env:NANFENG_ZHITOU_ANDROID_KEY_ALIAS=$identity.alias
  $env:NANFENG_ZHITOU_ANDROID_KEY_PASSWORD=$password
 }
 $releaseBuildArguments=@{BuildTarget='aarch64';Release=$true};if($Offline){$releaseBuildArguments.Offline=$true}
 & (Join-Path $PSScriptRoot 'android-build.ps1') @releaseBuildArguments
 if($LASTEXITCODE -ne 0){throw '正式 ARM64 Release 构建失败，未安装设备。'}
 $generated=Join-Path $projectRoot 'apps/desktop-mobile/src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release.apk'
 if(-not(Test-Path -LiteralPath $generated)){throw '正式 ARM64 APK 缺失。'}
 $buildTools='C:/Users/Administrator/AppData/Local/Android/Sdk/build-tools/36.0.0'
 $env:JAVA_HOME=$javaRoot
 $signature=& (Join-Path $buildTools 'apksigner.bat') verify --verbose --print-certs $generated 2>&1
 if($LASTEXITCODE -ne 0){throw '正式 APK 验签失败。'}
 $text=$signature -join "`n"
 if($text -match 'Android Debug' -or $text -notmatch [regex]::Escape($identity.certificateSha256)){throw 'APK 不属于本项目发行签名身份。'}
 $badging=& (Join-Path $buildTools 'aapt2.exe') dump badging $generated 2>&1
 if($LASTEXITCODE -ne 0){throw 'APK 元数据核对失败。'}
 $badgingText=$badging -join "`n"
 if($badgingText -notmatch "package: name='com.nanzhufeng.zhitou.poc'" -or $badgingText -match 'application-debuggable' -or $badgingText -notmatch "native-code: 'arm64-v8a'"){throw 'APK 包名、不可调试或 ARM64 门禁失败。'}
 $destinationDirectory=Join-Path $projectRoot 'artifacts/android'
 [IO.Directory]::CreateDirectory($destinationDirectory)|Out-Null
 $sha=(Get-FileHash -LiteralPath $generated -Algorithm SHA256).Hash.ToLowerInvariant()
 $destination=Join-Path $destinationDirectory ('南枫智投-Android-arm64-v8a-'+$sha.Substring(0,12)+'.apk')
 if(Test-Path -LiteralPath $destination){if((Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash.ToLowerInvariant() -ne $sha){throw '现有安装包内容不一致，拒绝覆盖。'}}else{Copy-Item -LiteralPath $generated -Destination $destination}
 $receipt=@{apk=$destination;sha256=$sha;certificateSha256=$identity.certificateSha256;packageId=$identity.packageId;abi='arm64-v8a';debuggable=$false;foundationProbe=$false;variant='Release';signatureVerified=$true;buildUtc=[DateTime]::UtcNow.ToString('o')}
 $receipt|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $projectRoot '.runtime/android-release-build.json') -Encoding utf8
 Write-Output ('正式 ARM64 包已验签：'+$destination)
}finally{foreach($n in $names){[Environment]::SetEnvironmentVariable($n,$saved[$n],'Process')};$password=$null;$secure=$null;$env:JAVA_HOME=$savedJavaHome}
