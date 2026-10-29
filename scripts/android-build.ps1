param(
    [ValidateSet('x86_64', 'aarch64')][string]$BuildTarget = 'x86_64',
    [switch]$Offline,
    [switch]$Release,
    [ValidatePattern('^[D-Zd-z]$')][string]$AliasDrive = 'N',
    [string]$AndroidSdkRoot,
    [string]$GradleCacheRoot,
    [switch]$CheckOnly
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
if ($projectRoot -match '[^\x00-\x7F]') {
    Import-Module (Join-Path $PSScriptRoot 'android-build-alias.psm1') -Force
    $childPowerShell = Join-Path $PSHOME 'pwsh.exe'
    if (-not (Test-Path -LiteralPath $childPowerShell)) { throw 'Android 构建入口需要 PowerShell 7。' }
    $buildAction = {
        param($aliasRoot)
        $arguments = @('-NoProfile', '-File', ($aliasRoot + 'scripts/android-build.ps1'), '-BuildTarget', $BuildTarget)
        if ($Offline) { $arguments += '-Offline' }
        if ($Release) { $arguments += '-Release' }
        if ($AndroidSdkRoot) { $arguments += @('-AndroidSdkRoot', $AndroidSdkRoot) }
        if ($GradleCacheRoot) { $arguments += @('-GradleCacheRoot', $GradleCacheRoot) }
        if ($CheckOnly) { $arguments += '-CheckOnly' }
        & $childPowerShell @arguments
        if ($LASTEXITCODE -ne 0) { throw "Android 子构建失败，退出码 $LASTEXITCODE。" }
    }.GetNewClosure()
    Invoke-AndroidBuildAlias -ProjectRoot $projectRoot -DriveLetter $AliasDrive -BuildAction $buildAction
    exit 0
}
Import-Module (Join-Path $PSScriptRoot 'android-build-environment.psm1') -Force
$buildEnvironment = Resolve-AndroidBuildEnvironment -ProjectRoot $projectRoot -AndroidSdkRoot $AndroidSdkRoot -GradleCacheRoot $GradleCacheRoot -ConfiguredTarget $env:CARGO_TARGET_DIR
$sdkRoot = $buildEnvironment.SdkRoot
$ndkRoot = $buildEnvironment.NdkRoot
$javaRoot = if ($env:JAVA_HOME) { $env:JAVA_HOME } else { 'C:/Program Files/Android/Android Studio/jbr' }
$gitRoot = Split-Path -Parent (Split-Path -Parent (Get-Command git -ErrorAction Stop).Source)
$unixBin = Join-Path $gitRoot 'usr/bin'
$unixPerl = Join-Path $unixBin 'perl.exe'
$perlLibrary = Join-Path $projectRoot '.tools/perl-unix-lib'
$strawberryLibrary = Join-Path $projectRoot '.tools/perl/perl/lib'
foreach ($required in @((Join-Path $javaRoot 'bin/java.exe'), $unixPerl, (Join-Path $sdkRoot 'platforms/android-36/android.jar'), (Join-Path $sdkRoot 'build-tools/36.0.0/aapt2.exe'), (Join-Path $ndkRoot 'source.properties'), (Join-Path $strawberryLibrary 'Locale/Maketext/Simple.pm'))) {
    if (-not (Test-Path -LiteralPath $required)) { throw "缺少 Android 工具依赖：$required；请按 docs/DEVELOPMENT.md 准备。" }
}
# Git's Unix Perl omits these pure-script modules. Reuse the verified portable
# distribution, not its Windows-specific Config or XS binaries.
New-Item -ItemType Directory -Path (Join-Path $perlLibrary 'Locale/Maketext') -Force | Out-Null
foreach ($module in @('ExtUtils', 'Pod', 'Locale/Maketext/Simple.pm')) {
    $destination = Join-Path $perlLibrary $module
    if (-not (Test-Path -LiteralPath $destination)) {
        Copy-Item -LiteralPath (Join-Path $strawberryLibrary $module) -Destination $destination -Recurse
    }
}
$rustProfile = if ($Release) { 'release' } else { 'debug' }
$androidBuildType = if ($Release) { 'Release' } else { 'Debug' }
$triple = if ($BuildTarget -eq 'aarch64') { 'aarch64-linux-android' } else { 'x86_64-linux-android' }
$names = @('JAVA_HOME', 'ANDROID_HOME', 'ANDROID_SDK_ROOT', 'NDK_HOME', 'ANDROID_NDK_ROOT', 'OPENSSL_SRC_PERL', 'PERL5LIB', 'MSYS2_ENV_CONV_EXCL', 'GRADLE_USER_HOME', 'CARGO_TARGET_DIR', 'PATH', "CC_$triple", "AR_$triple", "RANLIB_$triple", 'CARGO_ENCODED_RUSTFLAGS', 'NANFENG_ANDROID_ALIAS', 'JAVA_TOOL_OPTIONS', 'CARGO_NET_OFFLINE', 'CARGO_BUILD_JOBS')
$saved = @{}
foreach ($name in $names) { $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }
if ($saved['JAVA_TOOL_OPTIONS']) { throw '已有 JAVA_TOOL_OPTIONS，需核对用途，不能静默覆盖。' }
$offlineInitFile = $null
$offlineInitHash = $null
Push-Location -LiteralPath $projectRoot
try {
    $env:JAVA_HOME = $javaRoot
    $env:ANDROID_HOME = $sdkRoot
    $env:ANDROID_SDK_ROOT = $sdkRoot
    $env:NDK_HOME = $ndkRoot
    $env:ANDROID_NDK_ROOT = $ndkRoot
    $env:OPENSSL_SRC_PERL = $unixPerl
    $env:PERL5LIB = & (Join-Path $unixBin 'cygpath.exe') -u $perlLibrary
    if ($LASTEXITCODE -ne 0) { throw '无法转换 Unix Perl 模块路径。' }
    $env:MSYS2_ENV_CONV_EXCL = (@($saved['MSYS2_ENV_CONV_EXCL'], 'PERL5LIB') | Where-Object { $_ }) -join ';'
    $env:GRADLE_USER_HOME = $buildEnvironment.GradleRoot
    if ($Offline -and -not $CheckOnly) {
        $env:CARGO_NET_OFFLINE = 'true'
        # Tauri launches Gradle internally. A temporary init script in this
        # project's Gradle home covers both Tauri and the fallback packaging.
        $initDirectory = Join-Path $env:GRADLE_USER_HOME 'init.d'
        New-Item -ItemType Directory -Path $initDirectory -Force | Out-Null
        $offlineInitFile = Join-Path $initDirectory ('nanfeng-offline-' + [guid]::NewGuid().ToString('N') + '.gradle')
        $initContent = "gradle.startParameter.offline = true`nprintln('NANFENG_GRADLE_OFFLINE=' + gradle.startParameter.offline)`n"
        $stream = [IO.File]::Open($offlineInitFile, [IO.FileMode]::CreateNew)
        try {
            $bytes = [Text.Encoding]::UTF8.GetBytes($initContent)
            $stream.Write($bytes, 0, $bytes.Length)
        } finally { $stream.Dispose() }
        $offlineInitHash = (Get-FileHash -LiteralPath $offlineInitFile -Algorithm SHA256).Hash
        Write-Output '本次构建使用 Cargo/Gradle 离线依赖解析。'
    }
    $env:CARGO_TARGET_DIR = $buildEnvironment.TargetRoot
    $env:CARGO_BUILD_JOBS = '1'
    $targetDrive = [IO.Path]::GetPathRoot($env:CARGO_TARGET_DIR).TrimEnd('\').TrimEnd(':')
    $disk = Get-PSDrive -Name $targetDrive -ErrorAction Stop
    if ($disk.Free -lt 10GB) { throw '固定编译缓存目标盘少于10GB可用空间；停止大型Android构建。' }
    Write-Output "Android 固定编译缓存：$env:CARGO_TARGET_DIR；目标盘可用GiB=$([Math]::Round($disk.Free / 1GB, 1))"
    $socketDirectory = (Join-Path $projectRoot '.runtime/pipe').Replace('\', '/')
    $logDirectory = Join-Path $projectRoot '.runtime/logs'
    New-Item -ItemType Directory -Path $socketDirectory,$logDirectory -Force | Out-Null
    # This property must exist at JVM startup, before Gradle daemon handshakes.
    $androidJavaOptions = @("-Djdk.net.unixdomain.tmpdir=$socketDirectory")
    if (-not $Offline -and $env:HTTPS_PROXY) {
        $androidBuildProxy = [Uri]$env:HTTPS_PROXY
        if ($androidBuildProxy.Scheme -ne 'http' -or $androidBuildProxy.UserInfo -or -not $androidBuildProxy.Host) {
            throw '当前 HTTPS_PROXY 不能安全转为 Java 构建代理；未修改全局网络设置。'
        }
        $androidJavaOptions += @("-Dhttps.proxyHost=$($androidBuildProxy.Host)", "-Dhttps.proxyPort=$($androidBuildProxy.Port)",
            "-Dhttp.proxyHost=$($androidBuildProxy.Host)", "-Dhttp.proxyPort=$($androidBuildProxy.Port)",
            '-Dhttp.nonProxyHosts=localhost|127.*|[::1]', '-Dorg.gradle.internal.http.connectionTimeout=20000',
            '-Dorg.gradle.internal.http.socketTimeout=20000')
        Write-Output '本轮 Java 构建复用无凭据的 HTTPS_PROXY；进程结束后恢复原环境。'
    }
    $env:JAVA_TOOL_OPTIONS = $androidJavaOptions -join ' '
    $llvmBin = (Join-Path $ndkRoot 'toolchains/llvm/prebuilt/windows-x86_64/bin').Replace('\', '/')
    [Environment]::SetEnvironmentVariable("CC_$triple", "$llvmBin/clang.exe --target=${triple}24", 'Process')
    [Environment]::SetEnvironmentVariable("AR_$triple", "$llvmBin/llvm-ar.exe", 'Process')
    [Environment]::SetEnvironmentVariable("RANLIB_$triple", "$llvmBin/llvm-ranlib.exe", 'Process')
    $linkerSource = Join-Path $PSScriptRoot 'android-linker.rs'
    $linkerExecutable = (Join-Path $projectRoot '.tools/android-linker.exe').Replace('\', '/')
    & rustc --edition 2021 $linkerSource -o $linkerExecutable
    if ($LASTEXITCODE -ne 0) { throw 'Android 链接路径适配器编译失败。' }
    $env:NANFENG_ANDROID_ALIAS = $projectRoot.Replace('\', '/')
    # Tauri 2.11.4 replaces target-specific linker and rustflags variables.
    # Encoded flags take Cargo precedence; retain cargo-mobile2's three libs.
    $linkerFlags = @('-C', "linker=$linkerExecutable", '-C', "link-arg=--target=${triple}24", '-C', 'link-arg=-no-canonical-prefixes', '-Clink-arg=-landroid', '-Clink-arg=-llog', '-Clink-arg=-lOpenSLES') -join [char]31
    $env:CARGO_ENCODED_RUSTFLAGS = (@($saved['CARGO_ENCODED_RUSTFLAGS'], $linkerFlags) | Where-Object { $_ }) -join [char]31
    $env:PATH = "$(Join-Path $ndkRoot 'prebuilt/windows-x86_64/bin');$unixBin;$env:PATH"
    & $unixPerl -MPod::Usage -MIPC::Cmd -MText::ParseWords -e 'die "compiler lookup unavailable\n" unless IPC::Cmd::can_run("git");'
    if ($LASTEXITCODE -ne 0) { throw 'Android Perl 前置验证失败。' }
    # Build only. Never enumerate, install on, or test connected devices here.
    $nativeLog = Join-Path $logDirectory "android-native-$BuildTarget.log"
    if ($CheckOnly) {
        $cargoCheckArguments = @('check', '--locked', '-p', 'nanfeng-zhitou', '--lib', '--target', $triple, '-j', '1')
        if ($Release) { $cargoCheckArguments += '--release' } else { $cargoCheckArguments += @('--features','foundation-probe') }
        if ($Offline) { $cargoCheckArguments += '--offline' }
        & (Join-Path $PSScriptRoot 'cargo.ps1') @cargoCheckArguments *> $nativeLog
    } else {
        $tauriArguments = @('--filter','@nanfeng/desktop-mobile','exec','tauri','android','build','--apk','--target',$BuildTarget,'--ci')
        if (-not $Release) { $tauriArguments += @('--debug','--features','foundation-probe') }
        & pnpm @tauriArguments *> $nativeLog
    }
    $result = $LASTEXITCODE
    if ($result -ne 0) {
        $nativeOutput = Get-Content -LiteralPath $nativeLog -Raw -Encoding UTF8
        if ($CheckOnly -or $nativeOutput -notmatch $(if ($Release) { 'Finished .release. profile' } else { 'Finished .dev. profile' }) -or
            $nativeOutput -notmatch 'Creation symbolic link is not allowed for this system\.' -or
            $nativeOutput -notmatch 'Failed to create a symbolic link from .*libnanfeng_zhitou_app\.so') {
            throw "Android 原生构建失败；完整日志：$nativeLog"
        }
        # Only this known post-compilation staging failure has a copy path.
        # A compile failure or any other CLI error must remain a failed build.
        $abi = if ($BuildTarget -eq 'aarch64') { 'arm64-v8a' } else { 'x86_64' }
        $variant = if ($BuildTarget -eq 'aarch64') { 'Arm64' } else { 'X86_64' }
        $nativeLibrary = Join-Path $buildEnvironment.TargetRoot "$triple/$rustProfile/libnanfeng_zhitou_app.so"
        $androidProject = Join-Path $projectRoot 'apps/desktop-mobile/src-tauri/gen/android'
        $stagedLibrary = Join-Path $androidProject "app/src/main/jniLibs/$abi/libnanfeng_zhitou_app.so"
        $needed = & "$llvmBin/llvm-readelf.exe" --dynamic $nativeLibrary
        if ($LASTEXITCODE -ne 0) { throw '生成的 Android 原生库不是有效 ELF。' }
        $dependencies = @($needed | Select-String 'Shared library: \[([^\]]+)\]' | ForEach-Object { $_.Matches[0].Groups[1].Value })
        $systemLibraries = @('libandroid.so','libdl.so','liblog.so','libm.so','libc.so','libOpenSLES.so')
        if (@($dependencies | Where-Object { $_ -notin $systemLibraries }).Count -gt 0) {
            throw '原生库存在尚未纳入复制合同的动态依赖；停止打包。'
        }
        $nativeHash = (Get-FileHash -LiteralPath $nativeLibrary -Algorithm SHA256).Hash
        New-Item -ItemType Directory -Path (Split-Path -Parent $stagedLibrary) -Force | Out-Null
        Copy-Item -LiteralPath $nativeLibrary -Destination $stagedLibrary
        if ((Get-FileHash -LiteralPath $stagedLibrary -Algorithm SHA256).Hash -ne $nativeHash) { throw '原生库复制校验失败。' }
        Write-Output "原生编译已通过；使用校验后的文件复制打包，SHA256=$nativeHash"
        Push-Location -LiteralPath $androidProject
        try {
            # Rust was compiled above; exclude only its duplicate staging task.
            & ./gradlew.bat --no-daemon --max-workers=1 ":app:assemble${variant}${androidBuildType}" -x ":app:rustBuild${variant}${androidBuildType}" *> (Join-Path $logDirectory "android-package-$BuildTarget.log")
            $result = $LASTEXITCODE
        } finally { Pop-Location }
    }
    Write-Output "Android $BuildTarget build exit=$result；日志目录：$logDirectory"
} finally {
    if ($offlineInitFile -and (Test-Path -LiteralPath $offlineInitFile)) {
        if ((Get-FileHash -LiteralPath $offlineInitFile -Algorithm SHA256).Hash -eq $offlineInitHash) {
            Remove-Item -LiteralPath $offlineInitFile
        } else {
            Write-Warning '本次离线 init 文件已改变，保留现场，不删除。'
        }
    }
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
    Pop-Location
}
exit $result
