$CargoArgs = $args
if ($CargoArgs.Count -eq 0) { $CargoArgs = @('test', '--workspace') }
# Integration targets can implicitly rebuild many process-probe binaries after a
# storage change. Serial compilation avoids the verified Windows commit-charge
# exhaustion; an explicit per-task -j/--jobs remains authoritative.
$hasExplicitJobs = @($CargoArgs | Where-Object { $_ -match '^(?:-j(?:\d+)?|--jobs(?:=.*)?)$' }).Count -gt 0
if (-not $hasExplicitJobs -and $CargoArgs[0] -in @('build', 'check', 'test', 'bench', 'run', 'rustc', 'doc')) {
    $CargoArgs = @($CargoArgs[0], '--jobs', '1') + @($CargoArgs | Select-Object -Skip 1)
}
$ErrorActionPreference = 'Stop'
if ($CargoArgs[0] -eq 'build') {
    $packageSelected = $false
    $applicationSelected = $false
    $workspaceSelected = $false
    for ($i = 1; $i -lt $CargoArgs.Count; $i++) {
        $argument = [string]$CargoArgs[$i]
        if ($argument -eq '--workspace') { $workspaceSelected = $true }
        if ($argument -eq '-p' -or $argument -eq '--package') {
            if ($i + 1 -ge $CargoArgs.Count) { throw 'Cargo package argument is missing a value.' }
            $packageSelected = $true
            if ([string]$CargoArgs[$i + 1] -eq 'nanfeng-zhitou') { $applicationSelected = $true }
            $i++
        } elseif ($argument -match '^(?:--package=|-p)nanfeng-zhitou$') {
            $packageSelected = $true
            $applicationSelected = $true
        } elseif ($argument -match '^(?:--package=|-p).+') { $packageSelected = $true }
    }
    if ($applicationSelected -or $workspaceSelected -or -not $packageSelected) {
        throw 'Direct Cargo app build skips Tauri frontend and identity staging. Use scripts/app.ps1 -Mode release for an ordinary Windows Release.'
    }
}
$projectRoot = Split-Path -Parent $PSScriptRoot
$previousPerl = $env:OPENSSL_SRC_PERL
$previousTarget = $env:CARGO_TARGET_DIR
$cacheEnvironment = @{ CARGO_INCREMENTAL='0'; CARGO_PROFILE_DEV_DEBUG='0'; CARGO_PROFILE_TEST_DEBUG='0'; CARGO_PROFILE_DEV_INCREMENTAL='false'; CARGO_PROFILE_TEST_INCREMENTAL='false' }
$previousCacheEnvironment = @{}
foreach ($name in $cacheEnvironment.Keys) { $previousCacheEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }

Push-Location -LiteralPath $projectRoot
try {
    $localCacheConfig = Join-Path $projectRoot '.runtime/build-cache.json'
    if (-not $env:CARGO_TARGET_DIR -and (Test-Path -LiteralPath $localCacheConfig)) {
        $cacheConfig = Get-Content -LiteralPath $localCacheConfig -Raw -Encoding UTF8 | ConvertFrom-Json
        if (-not [System.IO.Path]::IsPathFullyQualified($cacheConfig.target_dir)) {
            throw 'The local build cache path must be absolute.'
        }
        $env:CARGO_TARGET_DIR = $cacheConfig.target_dir
    }
    if ($IsWindows -or $env:OS -eq 'Windows_NT') {
        $localPerl = Join-Path $projectRoot '.tools/perl/perl/bin/perl.exe'
        if (-not $env:OPENSSL_SRC_PERL -and (Test-Path -LiteralPath $localPerl)) {
            $env:OPENSSL_SRC_PERL = $localPerl
        }
    }
    $isCacheProducingCommand = $CargoArgs[0] -in @('build', 'check', 'test', 'bench', 'run', 'rustc', 'doc')
    $cachePolicy = Join-Path $env:USERPROFILE '.codex/tools/build-cache-policy/guard.py'
    $cachePolicyPython = Join-Path $env:LOCALAPPDATA 'Programs/Python/Python313/python.exe'
    if ($isCacheProducingCommand -and (Test-Path -LiteralPath $cachePolicy)) {
        & $cachePolicyPython $cachePolicy preflight --project $projectRoot
        if ($LASTEXITCODE -ne 0) { throw '编译缓存超出预算或检查失败，已停止新构建。请查看 ~/.codex/tools/build-cache-policy/latest-report.json。' }
    }
    foreach ($name in $cacheEnvironment.Keys) { [Environment]::SetEnvironmentVariable($name, $cacheEnvironment[$name], 'Process') }
    & cargo @CargoArgs
    $result = $LASTEXITCODE
    if ($isCacheProducingCommand -and (Test-Path -LiteralPath $cachePolicy)) {
        & $cachePolicyPython $cachePolicy post
        if ($LASTEXITCODE -ne 0) { Write-Warning '构建已结束，但编译缓存暂未回收到预算内；正在使用的缓存已保留，请查看缓存策略报告。' }
    }
} finally {
    $env:OPENSSL_SRC_PERL = $previousPerl
    $env:CARGO_TARGET_DIR = $previousTarget
    foreach ($name in $previousCacheEnvironment.Keys) {
        if ([string]::IsNullOrEmpty($previousCacheEnvironment[$name])) { Remove-Item -LiteralPath "Env:$name" -ErrorAction SilentlyContinue }
        else { [Environment]::SetEnvironmentVariable($name, $previousCacheEnvironment[$name], 'Process') }
    }
    Pop-Location
}
exit $result
