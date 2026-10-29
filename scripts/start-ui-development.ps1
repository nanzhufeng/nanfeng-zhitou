$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$projectRoot = Split-Path -Parent $PSScriptRoot
$appRoot = Join-Path $projectRoot 'apps\desktop-mobile'
$runtimeNode = Join-Path $env:USERPROFILE '.cache\codex-runtimes\codex-primary-runtime\dependencies\node\bin\node.exe'
$viteScript = Join-Path $appRoot 'node_modules\vite\bin\vite.js'
$serverProcess = $null
try {
    if (!(Test-Path -LiteralPath $runtimeNode) -or !(Test-Path -LiteralPath $viteScript)) {
        throw '未找到本机已有 Node 或项目依赖。请先核对开发环境；此入口不会自动安装依赖。'
    }
    if (Get-NetTCPConnection -State Listen -LocalPort 1420 -ErrorAction SilentlyContinue) {
        throw '本机 1420 端口已被占用。请关闭对应开发服务后重试；不会复用未知服务。'
    }
    $runtimeDirectory = Join-Path $projectRoot '.runtime'
    [IO.Directory]::CreateDirectory($runtimeDirectory) | Out-Null
    $serverProcess = Start-Process -FilePath $runtimeNode -ArgumentList @('--max-old-space-size=2048', ('"{0}"' -f $viteScript), '--host', '127.0.0.1', '--port', '1420', '--strictPort') -WorkingDirectory $appRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $runtimeDirectory 'source-ui.stdout.log') -RedirectStandardError (Join-Path $runtimeDirectory 'source-ui.stderr.log')
    $url = 'http://127.0.0.1:1420'
    $ready = $false
    for ($attempt = 0; $attempt -lt 20; $attempt++) {
        if ($serverProcess.HasExited) { throw '源码界面服务启动失败，请查看 .runtime\source-ui.stderr.log。' }
        try {
            $response = Invoke-WebRequest -UseBasicParsing -Uri $url -TimeoutSec 1
            if ($response.StatusCode -eq 200) { $ready = $true; break }
        } catch { Start-Sleep -Milliseconds 300 }
    }
    if (!$ready) { throw '源码界面尚未就绪，请查看 .runtime 中的 source-ui 日志。' }
    Write-Host '已打开当前源码的浏览器界面。原生存储和私人资产访问需在原生应用中另行验证。'
    Write-Host '此入口不安装软件、不连接身份服务。关闭本窗口或按 Ctrl+C 可结束开发服务。'
    Start-Process $url
    Wait-Process -Id $serverProcess.Id
} catch {
    Write-Host $_.Exception.Message -ForegroundColor Red
    Read-Host '按回车关闭'
    exit 1
} finally {
    if ($serverProcess -and !$serverProcess.HasExited) { Stop-Process -Id $serverProcess.Id }
}
