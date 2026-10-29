param([string]$Node = '')
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
if (-not $Node) { $Node = Join-Path $projectRoot 'target/identity-service-package/node.exe' }
if (-not (Test-Path -LiteralPath $Node -PathType Leaf)) { throw 'PDF PoC requires the staged Node executable or an explicit -Node path.' }
$version = & $Node --version
if ($LASTEXITCODE -ne 0 -or $version -notmatch '^v24\.15\.') { throw 'PDF PoC requires the same Node 24.15.x runtime as Windows packaging.' }
foreach ($asset in @('.runtime/pdfjs-poc/package/legacy/build/pdf.mjs', '.runtime/pdf-general-fixtures/expected.json', '.runtime/pdf-general-fixtures/expansion-bomb.pdf')) {
    if (-not (Test-Path -LiteralPath (Join-Path $projectRoot $asset) -PathType Leaf)) { throw "PDF PoC assets missing: $asset. See ADR_G11_ISOLATED_GENERAL_PDF_20261001.md; never report a skipped test as passed." }
}
$prior = @{}
foreach ($name in @('NANFENG_PDF_TEST_NODE', 'RUST_MIN_STACK', 'TEMP', 'TMP')) { $prior[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }
Push-Location -LiteralPath $projectRoot
try {
    $env:NANFENG_PDF_TEST_NODE = (Resolve-Path -LiteralPath $Node).Path
    $env:RUST_MIN_STACK = '8388608'
    $env:TEMP = 'D:/CodexBuildCache/nanfeng-zhitou-tmp'; $env:TMP = $env:TEMP
    if (-not (Test-Path -LiteralPath $env:TEMP -PathType Container)) { throw 'Reuse the configured D drive temporary directory; do not create another cache.' }
    $cargoArguments = @('test', '-p', 'nanfeng-zhitou', '--lib', 'pdf_process::tests', '--', '--ignored', '--nocapture', '--test-threads=1')
    & (Join-Path $PSScriptRoot 'cargo.ps1') @cargoArguments
    if ($LASTEXITCODE -ne 0) { throw "PDF isolated PoC failed with exit $LASTEXITCODE" }
} finally {
    foreach ($name in $prior.Keys) { [Environment]::SetEnvironmentVariable($name, $prior[$name], 'Process') }
    Pop-Location
}
