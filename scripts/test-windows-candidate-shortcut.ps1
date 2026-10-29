$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'windows-release-artifacts.ps1')
$launch = Get-Content -LiteralPath (Join-Path $projectRoot '.runtime/g06-release-delivery/launch-receipt.json') -Raw -Encoding utf8 | ConvertFrom-Json
$legacy = Get-Content -LiteralPath (Join-Path $projectRoot '.runtime/g06-release-protected-baseline.json') -Raw -Encoding utf8 | ConvertFrom-Json
$existing = @(Get-CimInstance Win32_Process -Filter "Name='nanfeng-zhitou-app.exe'" | Where-Object { $_.ExecutablePath -eq $launch.executable })
if ($existing.Count) { throw 'Candidate shortcut test requires no current new Release process.' }
$process = $null
$child = $null
$previousNode = $env:NODE_OPTIONS
$previousWebview = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
try {
    $env:NODE_OPTIONS = '--max-old-space-size=2048'
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=14586'
    # ShellExecute of the actual .lnk exercises the double-click entry without a console helper.
    Start-Process -FilePath $launch.shortcut
    for ($attempt=0; $attempt -lt 100; $attempt++) {
        $owned = @(Get-CimInstance Win32_Process -Filter "Name='nanfeng-zhitou-app.exe'" | Where-Object { $_.ExecutablePath -eq $launch.executable })
        if ($owned.Count -eq 1) {
            $process = Get-Process -Id $owned[0].ProcessId
            if ($process.MainWindowTitle -eq '南枫智投 · 普通候选' -and $process.Responding) { break }
        }
        Start-Sleep -Milliseconds 100
    }
    if (-not $process -or $process.MainWindowTitle -ne '南枫智投 · 普通候选' -or -not $process.Responding) { throw 'Shortcut did not open the new candidate GUI.' }
    $page = (& (Join-Path $projectRoot 'target/identity-service-package/node.exe') --max-old-space-size=2048 (Join-Path $PSScriptRoot 'check-native-candidate-window.mjs') 14586 | ConvertFrom-Json)
    if ($LASTEXITCODE -ne 0 -or -not $page.guest) { throw 'Shortcut candidate normal WebView failed.' }
    $listener = Get-NetTCPConnection -LocalPort $launch.candidate_port -State Listen
    $child = Get-CimInstance Win32_Process -Filter "ProcessId=$($listener.OwningProcess)"
    $node = Get-Process -Id $child.ProcessId
    if ($child.ParentProcessId -ne $process.Id -or $node.MainWindowHandle -ne 0 -or
        $node.Path -ne (Join-Path (Split-Path -Parent $launch.executable) 'runtime-resources/identity-service/node.exe')) { throw 'Shortcut service ownership or resource path is incorrect.' }
    try { & (Join-Path $PSScriptRoot 'app.ps1') -Mode release; throw 'Running new Release output was accepted for overwrite.' }
    catch { if ($_.Exception.Message -notmatch 'output or resources are running') { throw } }
    if ((Get-FileHash -LiteralPath $launch.executable).Hash -ne $launch.sha256) { throw 'New Release hash changed.' }
    $result = [ordered]@{ shortcut=$launch.shortcut; executable=$launch.executable; sha256=$launch.sha256;
        pid=$process.Id; title=$process.MainWindowTitle; responding=$process.Responding; node_pid=$node.Id; node_window=$node.MainWindowHandle.ToInt64();
        node_path=$node.Path; root=$launch.candidate_root; port=$launch.candidate_port; running_build_rejected=$true; page=$page }
    if (-not $process.CloseMainWindow()) { throw 'Shortcut candidate normal close failed.' }
    $process.WaitForExit(10000) | Out-Null
    if (-not $process.HasExited) { throw 'Shortcut candidate did not exit.' }
    for ($attempt=0; $attempt -lt 50; $attempt++) {
        if (-not (Get-Process -Id $node.Id -ErrorAction SilentlyContinue)) { break }
        Start-Sleep -Milliseconds 100
    }
    if (Get-Process -Id $node.Id -ErrorAction SilentlyContinue) { throw 'Shortcut candidate child did not stop.' }
    if ((Get-FileHash 'D:/CodexBuildCache/nanfeng-zhitou-target/release/nanfeng-zhitou.exe').Hash -ne $legacy.exe -or
        (Get-ReleaseResourceFingerprint 'D:/CodexBuildCache/nanfeng-zhitou-target/release/identity-service') -ne $legacy.identity -or
        (Get-NetTCPConnection -LocalPort 17365 -State Listen).OwningProcess -ne $legacy.listener -or
        -not (Get-Process -Id $legacy.pid).Responding) { throw 'Protected legacy Release changed.' }
    $result['normal_close'] = $true
    $result['owned_service_stopped'] = $true
    $result['protected_legacy_unchanged'] = $true
    $result | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $projectRoot '.runtime/g06-shortcut-native-receipt.json') -Encoding utf8
    Write-Output 'G06 new ordinary Release double-click shortcut and running-output protection passed.'
} finally {
    $env:NODE_OPTIONS = $previousNode
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $previousWebview
    if ($process -and -not $process.HasExited) { [void]$process.CloseMainWindow(); [void]$process.WaitForExit(10000) }
}
