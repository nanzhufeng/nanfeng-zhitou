param([switch]$PlanOnly)
$ErrorActionPreference='Stop'
$taskProjectRoot=Split-Path -Parent $PSScriptRoot
try {
    . (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1')
    $taskReceipt=Get-Content -LiteralPath (Join-Path $taskProjectRoot '.runtime/windows-release-build.json') -Raw -Encoding utf8 | ConvertFrom-Json
    $taskCache=Get-Content -LiteralPath (Join-Path $taskProjectRoot '.runtime/build-cache.json') -Raw -Encoding utf8 | ConvertFrom-Json
    $taskExpected=Join-Path ([IO.Path]::GetFullPath($taskCache.target_dir)) 'release/nanfeng-zhitou-app.exe'
    $taskResources=Join-Path ([IO.Path]::GetFullPath($taskCache.target_dir)) 'release/runtime-resources'
    if($taskReceipt.schema -ne 2 -or $taskReceipt.kind -ne 'ordinary-windows-release' -or
       -not [string]::Equals($taskReceipt.executable,$taskExpected,[StringComparison]::OrdinalIgnoreCase) -or
       -not [string]::Equals($taskReceipt.resources,$taskResources,[StringComparison]::OrdinalIgnoreCase) -or
       (Get-FileHash -LiteralPath $taskExpected -Algorithm SHA256).Hash -ne $taskReceipt.sha256 -or
       (Get-ReleaseResourceFingerprint $taskResources) -ne $taskReceipt.resources_sha256) {
        throw '当前版本或运行资源与构建收据不一致，请重新构建 Windows 当前版。'
    }
    if($PlanOnly){[ordered]@{executable=$taskExpected;sha256=$taskReceipt.sha256;resources=$taskResources;signature=(Get-AuthenticodeSignature -LiteralPath $taskExpected).Status.ToString()} | ConvertTo-Json;return}
    Start-Process -FilePath $taskExpected -WorkingDirectory (Split-Path -Parent $taskExpected)
}catch{
    if($PlanOnly){throw}
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show($_.Exception.Message,'南枫智投启动失败',[System.Windows.Forms.MessageBoxButtons]::OK,[System.Windows.Forms.MessageBoxIcon]::Error) | Out-Null
    exit 1
}
