param([ValidateSet('dev', 'build', 'release')][string]$Mode = 'dev', [switch]$PlanOnly, [switch]$FoundationProbe)
$ErrorActionPreference = 'Stop'
if ($FoundationProbe -and $Mode -ne 'build') { throw '-FoundationProbe is allowed only for an isolated Debug build.' }
$projectRoot = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1')
$desktopRoot = Join-Path $projectRoot 'apps/desktop-mobile'
$tauri = Join-Path $desktopRoot 'node_modules/.bin/tauri.cmd'
$cacheConfigPath = Join-Path $projectRoot '.runtime/build-cache.json'
$windowsConfigPath = Join-Path $desktopRoot 'src-tauri/tauri.windows.conf.json'
$previousPerl = $env:OPENSSL_SRC_PERL
$previousTarget = $env:CARGO_TARGET_DIR
if (-not (Test-Path -LiteralPath $tauri -PathType Leaf)) {
    throw "Local Tauri CLI is missing: $tauri. Install project dependencies before building."
}
if (-not (Test-Path -LiteralPath $cacheConfigPath -PathType Leaf)) { throw "Project build cache config is missing: $cacheConfigPath" }
$configuredTarget = (Get-Content -LiteralPath $cacheConfigPath -Raw -Encoding UTF8 | ConvertFrom-Json).target_dir
if (-not $configuredTarget -or -not [IO.Path]::IsPathFullyQualified($configuredTarget)) { throw 'Project build cache path must be absolute.' }
$targetDir = [IO.Path]::GetFullPath($configuredTarget).TrimEnd([IO.Path]::DirectorySeparatorChar)
if ($previousTarget -and -not [string]::Equals([IO.Path]::GetFullPath($previousTarget).TrimEnd([IO.Path]::DirectorySeparatorChar), $targetDir, [StringComparison]::OrdinalIgnoreCase)) {
    throw "CARGO_TARGET_DIR differs from the fixed project cache: $targetDir"
}
if ($Mode -eq 'release') {
    if (-not ($IsWindows -or $env:OS -eq 'Windows_NT')) { throw 'Ordinary Windows Release requires Windows.' }
    $windowsConfig = Get-Content -LiteralPath $windowsConfigPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $beforeBuild = [string]$windowsConfig.build.beforeBuildCommand
    if ($beforeBuild -notmatch 'identity-service/scripts/stage-windows\.mjs' -or $beforeBuild -notmatch 'pdf-parser/scripts/stage-windows\.mjs' -or $beforeBuild -notmatch 'typescript/bin/tsc' -or $beforeBuild -notmatch 'vite/bin/vite\.js build' -or
        $windowsConfig.bundle.resources.'../../../target/identity-service-package/' -ne 'runtime-resources/identity-service/' -or $windowsConfig.bundle.resources.'../../../target/pdf-parser-package/' -ne 'runtime-resources/pdf-parser/') {
        throw 'Windows Tauri build config must stage identity and PDF resources and build the frontend before compiling.'
    }
    $exe = Join-Path $targetDir 'release/nanfeng-zhitou-app.exe'
    $resourceRoot = Join-Path $targetDir 'release/runtime-resources'
    $plan = [ordered]@{ command = 'tauri build --no-bundle --no-sign --ci'; working_directory = $desktopRoot; target_dir = $targetDir;
        executable = $exe; resources = $resourceRoot; identity_stage = $true; frontend_build = $true; config = $windowsConfigPath }
    if ($PlanOnly) { $plan | ConvertTo-Json -Compress; return }
    $drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($targetDir))
    if ($drive.AvailableFreeSpace -lt 10GB) { throw "Fixed build cache drive has under 10 GiB free: $($drive.Name)" }
    $processes = @(Get-CimInstance Win32_Process)
    if (@($processes | Where-Object { $_.Name -like 'nanfeng-zhitou*' -and -not $_.ExecutablePath }).Count) { throw 'Cannot determine a running product EXE path; preserving the current GUI.' }
    $running = @($processes | Where-Object { $_.ExecutablePath -and (
        [string]::Equals($_.ExecutablePath, $exe, [StringComparison]::OrdinalIgnoreCase) -or
        $_.ExecutablePath.StartsWith($resourceRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) })
    if ($running.Count) { throw "Ordinary Release output or resources are running (PID $(@($running.ProcessId) -join ', ')); no file was overwritten." }
} elseif ($PlanOnly) { throw '-PlanOnly is available for the ordinary Windows Release entry only.' }

$env:CARGO_TARGET_DIR = $targetDir
Push-Location -LiteralPath $desktopRoot
try {
    $localPerl = Join-Path $projectRoot '.tools/perl/perl/bin/perl.exe'
    if (Test-Path -LiteralPath $localPerl) { $env:OPENSSL_SRC_PERL = $localPerl }
    if ($Mode -eq 'release') {
        & $tauri build --no-bundle --no-sign --ci
    } elseif ($Mode -eq 'build') {
        if ($FoundationProbe) { & $tauri build --debug --no-bundle --no-sign --features foundation-probe }
        else { & $tauri build --debug --no-bundle --no-sign }
    } else { & $tauri dev }
    $result = $LASTEXITCODE
} finally {
    $env:OPENSSL_SRC_PERL = $previousPerl
    $env:CARGO_TARGET_DIR = $previousTarget
    Pop-Location
}
if ($result -ne 0) { throw "Tauri $Mode failed with exit code $result" }
if ($Mode -eq 'release') {
    foreach ($required in @($exe, (Join-Path $resourceRoot 'identity-service/node.exe'),
        (Join-Path $resourceRoot 'identity-service/src/server.mjs'),
        (Join-Path $projectRoot 'target/identity-service-package/nanfeng-identity-bundle.json'),
        (Join-Path $resourceRoot 'pdf-parser/src/worker.mjs'),
        (Join-Path $resourceRoot 'pdf-parser/library/cmaps/LICENSE'),
        (Join-Path $resourceRoot 'pdf-parser/nanfeng-pdf-bundle.json'))) {
        if (-not (Test-Path -LiteralPath $required -PathType Leaf)) { throw "Release output is incomplete: $required" }
    }
    $bytes = [IO.File]::ReadAllBytes($exe)
    if ($bytes.Length -lt 512 -or $bytes[0] -ne 77 -or $bytes[1] -ne 90) { throw 'Release output is not a Windows executable.' }
    $peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
    if ($peOffset -lt 0 -or $peOffset + 4 + 20 + 70 -gt $bytes.Length -or [BitConverter]::ToUInt32($bytes, $peOffset) -ne 0x00004550 -or
        [BitConverter]::ToUInt16($bytes, $peOffset + 4 + 20 + 68) -ne 2) { throw 'Release output is not a Windows GUI executable.' }
    $item = Get-Item -LiteralPath $exe
    $receipt = [ordered]@{ schema = 2; kind = 'ordinary-windows-release'; command = $plan.command; executable = $exe;
        sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash; bytes = $item.Length; modified_utc = $item.LastWriteTimeUtc.ToString('o');
        target_dir = $targetDir; resources = $resourceRoot; resources_sha256 = (Get-ReleaseResourceFingerprint $resourceRoot); identity_service = 'staged'; pe_subsystem = 2 }
    $receiptPath = Join-Path $projectRoot '.runtime/windows-release-build.json'
    $temporaryReceipt = "$receiptPath.tmp-$PID"
    $receipt | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $temporaryReceipt -Encoding utf8
    Move-Item -LiteralPath $temporaryReceipt -Destination $receiptPath -Force
    Write-Output ("Ordinary Windows Release: {0} SHA-256 {1}" -f $exe, $receipt.sha256)
    Write-Output "Build receipt: $receiptPath"
}
exit $result
