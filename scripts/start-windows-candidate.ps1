param(
    [Parameter(Mandatory)][string]$CandidateRoot,
    [Parameter(Mandatory)][ValidateRange(1024,65535)][int]$CandidatePort,
    [switch]$PlanOnly
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1')
$receipt = Get-Content -LiteralPath (Join-Path $projectRoot '.runtime/windows-release-build.json') -Raw -Encoding utf8 | ConvertFrom-Json
$cache = Get-Content -LiteralPath (Join-Path $projectRoot '.runtime/build-cache.json') -Raw -Encoding utf8 | ConvertFrom-Json
$expectedExe = Join-Path ([IO.Path]::GetFullPath($cache.target_dir)) 'release/nanfeng-zhitou-app.exe'
$expectedResources = Join-Path ([IO.Path]::GetFullPath($cache.target_dir)) 'release/runtime-resources'
if ($receipt.schema -ne 2 -or $receipt.kind -ne 'ordinary-windows-release' -or
    -not [string]::Equals($receipt.executable,$expectedExe,[StringComparison]::OrdinalIgnoreCase) -or
    -not [string]::Equals($receipt.resources,$expectedResources,[StringComparison]::OrdinalIgnoreCase) -or
    (Get-FileHash -LiteralPath $expectedExe -Algorithm SHA256).Hash -ne $receipt.sha256 -or
    (Get-ReleaseResourceFingerprint $expectedResources) -ne $receipt.resources_sha256) { throw 'Latest ordinary Release receipt or resources do not match.' }
if (-not [IO.Path]::IsPathFullyQualified($CandidateRoot) -or $CandidateRoot.Contains('"') -or $CandidatePort -eq 17365) {
    throw 'Candidate startup requires an explicit absolute root and independent port.'
}
$plan = [ordered]@{ executable = $expectedExe; sha256 = $receipt.sha256; resources_sha256 = $receipt.resources_sha256;
    candidate_root = [IO.Path]::GetFullPath($CandidateRoot); candidate_port = $CandidatePort; profile = 'ordinary-release'; probe = $false }
if ($PlanOnly) { $plan | ConvertTo-Json -Compress; return }
# Native validates ownership, overlap, reparse points and port before any data access.
$process = Start-Process -FilePath $expectedExe -WorkingDirectory (Split-Path -Parent $expectedExe) -WindowStyle Hidden -PassThru -ArgumentList @('--candidate-root',('"' + $plan.candidate_root + '"'),'--candidate-port',"$CandidatePort")
$plan['pid'] = $process.Id
$plan | ConvertTo-Json -Compress
