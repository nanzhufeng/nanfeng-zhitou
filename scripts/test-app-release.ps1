$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$cargoScript = Join-Path $PSScriptRoot 'cargo.ps1'
$appScript = Join-Path $PSScriptRoot 'app.ps1'

function cargo { throw 'MOCK_CARGO_INVOKED' }
try {
    & $cargoScript build --release -p nanfeng-zhitou
    throw 'Direct Cargo app build unexpectedly succeeded.'
} catch {
    if ($_.Exception.Message -notmatch 'scripts/app.ps1 -Mode release') { throw }
}
try {
    & $cargoScript build --workspace --release
    throw 'Workspace Cargo build unexpectedly succeeded.'
} catch {
    if ($_.Exception.Message -notmatch 'scripts/app.ps1 -Mode release') { throw }
}
try {
    & $cargoScript build --release -p nanfeng-core
    throw 'Library build did not reach the mocked Cargo command.'
} catch {
    if ($_.Exception.Message -ne 'MOCK_CARGO_INVOKED') { throw }
}

$plan = (& $appScript -Mode release -PlanOnly | ConvertFrom-Json)
$configured = (Get-Content -LiteralPath (Join-Path $projectRoot '.runtime/build-cache.json') -Raw -Encoding UTF8 | ConvertFrom-Json).target_dir
$expectedTarget = [IO.Path]::GetFullPath($configured).TrimEnd('\')
if ($plan.target_dir -ne $expectedTarget) { throw 'Release plan does not use the fixed project cache.' }
if ($plan.working_directory -ne (Join-Path $projectRoot 'apps/desktop-mobile')) { throw 'Release plan has the wrong Tauri working directory.' }
if ($plan.identity_stage -ne $true -or $plan.frontend_build -ne $true) { throw 'Release plan omits identity staging or frontend build.' }
if ($plan.command -ne 'tauri build --no-bundle --no-sign --ci') { throw 'Release plan does not use the ordinary Tauri build.' }
if ($plan.executable -ne (Join-Path $expectedTarget 'release/nanfeng-zhitou-app.exe') -or
    $plan.resources -ne (Join-Path $expectedTarget 'release/runtime-resources')) { throw 'Release plan does not isolate the protected legacy output.' }
$previousTarget = $env:CARGO_TARGET_DIR
try {
    $env:CARGO_TARGET_DIR = Join-Path $projectRoot 'target'
    try {
        & $appScript -Mode release -PlanOnly | Out-Null
        throw 'A second build cache was accepted.'
    } catch {
        if ($_.Exception.Message -notmatch 'differs from the fixed project cache') { throw }
    }
} finally { $env:CARGO_TARGET_DIR = $previousTarget }
Write-Output 'G06 official release entry contract passed.'
