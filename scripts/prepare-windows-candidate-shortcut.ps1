param([ValidateRange(1024,65535)][int]$CandidatePort = 14585)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$delivery = Join-Path $projectRoot '.runtime/g06-release-delivery'
$root = Join-Path $delivery 'data'
$plan = (& (Join-Path $PSScriptRoot 'start-windows-candidate.ps1') -CandidateRoot $root -CandidatePort $CandidatePort -PlanOnly | ConvertFrom-Json)
New-Item -ItemType Directory -Path $delivery -Force | Out-Null
$path = Join-Path $delivery '南枫智投-普通候选.lnk'
$shell = New-Object -ComObject WScript.Shell
try {
    $shortcut = $shell.CreateShortcut($path)
    $shortcut.TargetPath = $plan.executable
    $shortcut.Arguments = '--candidate-root "' + $root + '" --candidate-port ' + $CandidatePort
    $shortcut.WorkingDirectory = Split-Path -Parent $plan.executable
    $shortcut.Description = '南枫智投最新普通 Release；仅使用独立候选资料，登录在设置。'
    $shortcut.IconLocation = $plan.executable + ',0'
    $shortcut.Save()
} finally { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) }
[ordered]@{ shortcut = $path; executable = $plan.executable; sha256 = $plan.sha256; resources_sha256 = $plan.resources_sha256;
    candidate_root = $root; candidate_port = $CandidatePort; profile = 'ordinary-release'; probe = $false } |
    ConvertTo-Json | Set-Content -LiteralPath (Join-Path $delivery 'launch-receipt.json') -Encoding utf8
Write-Output $path
