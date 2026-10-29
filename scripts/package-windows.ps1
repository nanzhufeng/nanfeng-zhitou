param([switch]$PlanOnly)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1')
$desktopRoot = Join-Path $projectRoot 'apps/desktop-mobile'
$tauri = Join-Path $desktopRoot 'node_modules/.bin/tauri.cmd'
$cacheConfigPath = Join-Path $projectRoot '.runtime/build-cache.json'
$releaseReceiptPath = Join-Path $projectRoot '.runtime/windows-release-build.json'
$identityRoot = Join-Path $projectRoot 'target/identity-service-package'
$packageConfig = Join-Path $desktopRoot 'src-tauri/tauri.package.conf.json'
foreach ($required in @($cacheConfigPath, $tauri, $packageConfig, (Join-Path $identityRoot 'node.exe'), (Join-Path $identityRoot 'src/server.mjs'))) {
    if (-not (Test-Path -LiteralPath $required -PathType Leaf)) { throw "Packaging prerequisite missing: $required" }
}
if (-not (Test-Path -LiteralPath $releaseReceiptPath -PathType Leaf)) { throw "Ordinary Release receipt missing: $releaseReceiptPath" }
$configuredTarget = (Get-Content -LiteralPath $cacheConfigPath -Raw -Encoding UTF8 | ConvertFrom-Json).target_dir
if (-not $configuredTarget -or -not [IO.Path]::IsPathFullyQualified($configuredTarget)) { throw 'Project build cache path must be absolute.' }
$targetDir = [IO.Path]::GetFullPath($configuredTarget).TrimEnd([IO.Path]::DirectorySeparatorChar)
if ($env:CARGO_TARGET_DIR -and -not [string]::Equals(
    [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR).TrimEnd([IO.Path]::DirectorySeparatorChar),
    $targetDir, [StringComparison]::OrdinalIgnoreCase)) { throw "CARGO_TARGET_DIR differs from the fixed project cache: $targetDir" }
$releaseExe = Join-Path $targetDir 'release/nanfeng-zhitou-app.exe'
$resourceRoot = Join-Path $targetDir 'release/runtime-resources'
$releaseReceipt = Get-Content -LiteralPath $releaseReceiptPath -Raw -Encoding UTF8 | ConvertFrom-Json
if ($releaseReceipt.schema -ne 2 -or $releaseReceipt.kind -ne 'ordinary-windows-release' -or
    -not [string]::Equals([string]$releaseReceipt.target_dir, $targetDir, [StringComparison]::OrdinalIgnoreCase) -or
    -not [string]::Equals([string]$releaseReceipt.executable, $releaseExe, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Ordinary Release receipt does not match the fixed build cache and executable.'
}
if (-not [string]::Equals([string]$releaseReceipt.resources, $resourceRoot, [StringComparison]::OrdinalIgnoreCase) -or
    $releaseReceipt.resources_sha256 -ne (Get-ReleaseResourceFingerprint $resourceRoot)) { throw 'Release resources do not match the build receipt.' }
if (-not (Test-Path -LiteralPath $releaseExe -PathType Leaf)) { throw "Ordinary Release executable missing: $releaseExe" }
$releaseHash = (Get-FileHash -LiteralPath $releaseExe -Algorithm SHA256).Hash
if (-not [string]::Equals([string]$releaseReceipt.sha256, $releaseHash, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Ordinary Release receipt hash does not match the executable; rebuild through scripts/app.ps1 -Mode release.'
}
foreach ($relative in @('node.exe', 'src/server.mjs', 'nanfeng-identity-bundle.json')) {
    $source = Join-Path $identityRoot $relative
    $built = Join-Path (Join-Path $resourceRoot 'identity-service') $relative
    if (-not (Test-Path -LiteralPath $source -PathType Leaf) -or -not (Test-Path -LiteralPath $built -PathType Leaf) -or
        (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $built -Algorithm SHA256).Hash) {
        throw "Identity packaging resource differs from the built Release: $relative"
    }
}
foreach ($resource in @('identity-service', 'pdf-parser')) {
    if ((Get-ReleaseResourceFingerprint (Join-Path $projectRoot "target/$resource-package")) -ne
        (Get-ReleaseResourceFingerprint (Join-Path $resourceRoot $resource))) { throw "Packaging resource tree differs from the built Release: $resource" }
}
$stage = Join-Path $targetDir ('package-staging-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + $PID)
$plan = [ordered]@{ release_executable = $releaseExe; release_sha256 = $releaseHash; target_dir = $targetDir;
    stage_directory = $stage; command = 'tauri bundle --config src-tauri/tauri.package.conf.json --bundles nsis --no-sign --ci' }
if ($PlanOnly) { $plan | ConvertTo-Json -Compress; return }
$drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($targetDir))
if ($drive.AvailableFreeSpace -lt 10GB) { throw "Fixed build cache drive has under 10 GiB free: $($drive.Name)" }
$stageRelease = Join-Path $stage 'release'
New-Item -ItemType Directory -Path $stageRelease -ErrorAction Stop | Out-Null
Copy-Item -LiteralPath $releaseExe -Destination (Join-Path $stageRelease 'nanfeng-zhitou-app.exe') -ErrorAction Stop
Copy-Item -LiteralPath $resourceRoot -Destination (Join-Path $stageRelease 'runtime-resources') -Recurse -ErrorAction Stop
if ((Get-FileHash -LiteralPath (Join-Path $stageRelease 'nanfeng-zhitou-app.exe') -Algorithm SHA256).Hash -ne $releaseHash -or
    (Get-ReleaseResourceFingerprint (Join-Path $stageRelease 'runtime-resources')) -ne $releaseReceipt.resources_sha256) {
    throw 'Staged executable hash differs from the ordinary Release receipt.'
}
$previousTarget = $env:CARGO_TARGET_DIR
Push-Location -LiteralPath $desktopRoot
try {
    $env:CARGO_TARGET_DIR = $stage
    & $tauri bundle --config 'src-tauri/tauri.package.conf.json' --bundles nsis --no-sign --ci
    if ($LASTEXITCODE -ne 0) { throw "Tauri NSIS bundling failed with exit code $LASTEXITCODE" }
} finally {
    $env:CARGO_TARGET_DIR = $previousTarget
    Pop-Location
}
$installers = @(Get-ChildItem -LiteralPath (Join-Path $stageRelease 'bundle/nsis') -Filter '*-setup.exe' -File)
if ($installers.Count -ne 1) { throw "Expected one NSIS installer under $stageRelease; found $($installers.Count)" }
$installer = $installers[0]
if ((Get-ReleaseResourceFingerprint (Join-Path $stageRelease 'runtime-resources')) -ne $releaseReceipt.resources_sha256) {
    throw 'Bundled stage resources changed during packaging.'
}
$packageReceipt = [ordered]@{ schema = 1; kind = 'unsigned-local-windows-nsis'; installer = $installer.FullName;
    sha256 = (Get-FileHash -LiteralPath $installer.FullName -Algorithm SHA256).Hash; bytes = $installer.Length;
    source_executable = $releaseExe; source_sha256 = $releaseHash; resources_sha256 = $releaseReceipt.resources_sha256;
    staged_executable = (Join-Path $stageRelease 'nanfeng-zhitou-app.exe');
    staged_sha256 = (Get-FileHash -LiteralPath (Join-Path $stageRelease 'nanfeng-zhitou-app.exe') -Algorithm SHA256).Hash; target_dir = $targetDir }
$packageReceiptPath = Join-Path $projectRoot '.runtime/windows-package-build.json'
$temporaryReceipt = "$packageReceiptPath.tmp-$PID"
$packageReceipt | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $temporaryReceipt -Encoding utf8
Move-Item -LiteralPath $temporaryReceipt -Destination $packageReceiptPath -Force
try {
    $processes = @(Get-CimInstance Win32_Process)
    if (@($processes | Where-Object {
        $_.Name -like 'nanfeng-zhitou*' -and -not $_.ExecutablePath
    }).Count -gt 0) { throw 'ExecutablePath unavailable for nanfeng-zhitou process' }
    $runningPaths = @($processes | Where-Object { $_.ExecutablePath } |
        ForEach-Object { $_.ExecutablePath })
    $targetRoot = $targetDir
    $removed = 0
    foreach ($old in @(Get-ChildItem -LiteralPath $targetRoot -Directory | Where-Object {
        $_.Name -match '^package-staging-\d{8}-\d{6}-\d+$' -and $_.FullName -ne $stage
    })) {
        if (($old.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
            @($runningPaths | Where-Object { $_.StartsWith($old.FullName + [IO.Path]::DirectorySeparatorChar,
                [StringComparison]::OrdinalIgnoreCase) }).Count -gt 0) { continue }
        try { [IO.Directory]::Delete($old.FullName, $true); $removed++ }
        catch { Write-Warning "旧打包暂存目录仍被占用：$($old.FullName)" }
    }
    Write-Output "Reclaimed old package staging directories: $removed"
} catch {
    Write-Warning 'Process inspection failed; old package staging directories were retained.'
}
Write-Output "Unsigned local installer: $($installer.FullName) SHA-256 $($packageReceipt.sha256)"
Write-Output "Package receipt: $packageReceiptPath"
