$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$fixtureRoot = Join-Path $projectRoot ('.runtime/package-contract-' + $PID)
$runtimeRoot = [IO.Path]::GetFullPath((Join-Path $projectRoot '.runtime'))
$resolvedFixture = [IO.Path]::GetFullPath($fixtureRoot)
if (-not $resolvedFixture.StartsWith($runtimeRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Package test fixture must stay under the project runtime directory.'
}

try {
    $paths = @(
        'scripts', '.runtime', 'apps/desktop-mobile/node_modules/.bin',
        'apps/desktop-mobile/src-tauri', 'target/identity-service-package/src',
        'cache/release/runtime-resources/identity-service/src', 'cache/release/runtime-resources/pdf-parser', 'target/pdf-parser-package'
    )
    foreach ($path in $paths) { New-Item -ItemType Directory -Path (Join-Path $fixtureRoot $path) -Force | Out-Null }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'package-windows.ps1') -Destination (Join-Path $fixtureRoot 'scripts/package-windows.ps1')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1') -Destination (Join-Path $fixtureRoot 'scripts/windows-release-artifacts.ps1')
    . (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1')
    Set-Content -LiteralPath (Join-Path $fixtureRoot 'apps/desktop-mobile/node_modules/.bin/tauri.cmd') -Value '@echo off' -Encoding ascii
    Set-Content -LiteralPath (Join-Path $fixtureRoot 'apps/desktop-mobile/src-tauri/tauri.package.conf.json') -Value '{"bundle":{"active":true,"targets":["nsis"]}}' -Encoding utf8
    Set-Content -LiteralPath (Join-Path $fixtureRoot 'target/identity-service-package/node.exe') -Value 'fixture' -Encoding ascii
    Set-Content -LiteralPath (Join-Path $fixtureRoot 'target/identity-service-package/src/server.mjs') -Value 'fixture' -Encoding ascii
    Set-Content -LiteralPath (Join-Path $fixtureRoot 'target/identity-service-package/nanfeng-identity-bundle.json') -Value '{}' -Encoding ascii
    $targetDir = Join-Path $fixtureRoot 'cache'
    foreach ($relative in @('node.exe', 'src/server.mjs', 'nanfeng-identity-bundle.json')) {
        Copy-Item -LiteralPath (Join-Path $fixtureRoot "target/identity-service-package/$relative") -Destination (Join-Path $targetDir "release/runtime-resources/identity-service/$relative")
    }
    @{ target_dir = $targetDir } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $fixtureRoot '.runtime/build-cache.json') -Encoding utf8
    Set-Content -LiteralPath (Join-Path $fixtureRoot 'target/pdf-parser-package/worker.mjs') -Value 'pdf fixture' -Encoding ascii
    Copy-Item -LiteralPath (Join-Path $fixtureRoot 'target/pdf-parser-package/worker.mjs') -Destination (Join-Path $targetDir 'release/runtime-resources/pdf-parser/worker.mjs')
    $exe = Join-Path $targetDir 'release/nanfeng-zhitou-app.exe'
    Set-Content -LiteralPath $exe -Value 'fixture-release-exe' -Encoding ascii
    $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
    $resources = Join-Path $targetDir 'release/runtime-resources'
    @{ schema = 2; kind = 'ordinary-windows-release'; target_dir = $targetDir; executable = $exe; sha256 = $hash; resources = $resources; resources_sha256 = (Get-ReleaseResourceFingerprint $resources) } |
        ConvertTo-Json | Set-Content -LiteralPath (Join-Path $fixtureRoot '.runtime/windows-release-build.json') -Encoding utf8
    $script = Join-Path $fixtureRoot 'scripts/package-windows.ps1'
    $plan = (& $script -PlanOnly | ConvertFrom-Json)
    if ($plan.release_executable -ne $exe -or $plan.release_sha256 -ne $hash -or $plan.target_dir -ne $targetDir -or
        -not $plan.stage_directory.StartsWith($targetDir + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Packaging plan did not bind the receipt to the fixed build cache.'
    }
    if (Test-Path -LiteralPath $plan.stage_directory) { throw 'PlanOnly created a packaging stage.' }

    $resource = Join-Path $fixtureRoot 'target/identity-service-package/src/server.mjs'
    Set-Content -LiteralPath $resource -Value 'different identity service' -Encoding ascii
    try { & $script -PlanOnly | Out-Null; throw 'Mismatched identity resource was accepted.' }
    catch { if ($_.Exception.Message -notmatch 'Identity packaging resource differs') { throw } }
    Copy-Item -LiteralPath (Join-Path $targetDir 'release/runtime-resources/identity-service/src/server.mjs') -Destination $resource -Force

    $pdfResource = Join-Path $fixtureRoot 'target/pdf-parser-package/worker.mjs'
    Set-Content -LiteralPath $pdfResource -Value 'wrong pdf' -Encoding ascii
    try { & $script -PlanOnly | Out-Null; throw 'Mismatched PDF tree was accepted.' }
    catch { if ($_.Exception.Message -notmatch 'Packaging resource tree differs') { throw } }
    Copy-Item -LiteralPath (Join-Path $targetDir 'release/runtime-resources/pdf-parser/worker.mjs') -Destination $pdfResource -Force

    $builtResource = Join-Path $targetDir 'release/runtime-resources/pdf-parser/worker.mjs'
    Set-Content -LiteralPath $builtResource -Value 'corrupt built pdf' -Encoding ascii
    try { & $script -PlanOnly | Out-Null; throw 'Corrupt built resource was accepted.' }
    catch { if ($_.Exception.Message -notmatch 'resources do not match') { throw } }
    Copy-Item -LiteralPath $pdfResource -Destination $builtResource -Force

    $receiptPath = Join-Path $fixtureRoot '.runtime/windows-release-build.json'
    $receipt = Get-Content -LiteralPath $receiptPath -Raw -Encoding utf8 | ConvertFrom-Json
    $receipt.sha256 = '0' * 64
    $receipt | ConvertTo-Json | Set-Content -LiteralPath $receiptPath -Encoding utf8
    try { & $script -PlanOnly | Out-Null; throw 'Mismatched release receipt was accepted.' }
    catch { if ($_.Exception.Message -notmatch 'hash') { throw } }

    Remove-Item -LiteralPath $receiptPath
    try { & $script -PlanOnly | Out-Null; throw 'Missing release receipt was accepted.' }
    catch { if ($_.Exception.Message -notmatch 'receipt') { throw } }
    Write-Output 'G06 packaging source contract passed.'
} finally {
    if (Test-Path -LiteralPath $resolvedFixture) { Remove-Item -LiteralPath $resolvedFixture -Recurse -Force }
}
