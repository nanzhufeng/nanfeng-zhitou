# One explicit current-user registration for the engineering notification PoC.
# Does not change notification permission, system policy, startup, or other apps.
param([switch]$InspectOnly)
$ErrorActionPreference = 'Stop'
$probeExe = Join-Path (Split-Path -Parent $PSScriptRoot) 'target/debug/nanfeng-zhitou.exe'
if (-not (Test-Path -LiteralPath $probeExe -PathType Leaf)) {
    throw '请先构建本项目的 foundation-probe 工程程序。'
}
$probeIdentity = 'com.nanzhufeng.zhitou.poc.notifications'
$registryPath = "HKCU:\Software\Classes\AppUserModelId\$probeIdentity"
$displayName = '南枫智投 · 工程验证'
function Invoke-NotificationProbeJson {
    param([string]$Argument)
    $start = [System.Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $probeExe
    $null = $start.ArgumentList.Add($Argument)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $process = [System.Diagnostics.Process]::Start($start)
    $stdout = $process.StandardOutput.ReadToEnd()
    $stderr = $process.StandardError.ReadToEnd()
    $process.WaitForExit()
    if ($process.ExitCode -ne 0 -or [string]::IsNullOrWhiteSpace($stdout)) {
        throw "自有快捷方式预检失败；未进行注册。exit=$($process.ExitCode) stderr=$($stderr.Trim())"
    }
    return $stdout
}
$identityJson = Invoke-NotificationProbeJson '--inspect-notification-probe-identity'
$identity = $identityJson | ConvertFrom-Json
if ($identity.appId -ne $probeIdentity -or $identity.activationClassId -notmatch '^\{[0-9A-F-]{36}\}$') {
    throw '当前程序未提供预期的通知激活身份。'
}
$classPath = "HKCU:\Software\Classes\CLSID\$($identity.activationClassId)"
$serverPath = "$classPath\LocalServer32"
$serverCommand = '"' + $probeExe + '" --notification-activation-server'
$serverReady = $false
if (Test-Path -LiteralPath $classPath) {
    if (-not (Test-Path -LiteralPath $serverPath)) { throw '通知 COM 类已有其他注册，不覆盖。' }
    $server = Get-Item -LiteralPath $serverPath
    try {
        if ($server.GetValue('') -cne $serverCommand -or $server.GetValueKind('').ToString() -ne 'String') { throw '通知 COM 服务器已指向其他目标，不覆盖。' }
        $executable = $server.GetValue('ServerExecutable')
        if ($null -ne $executable -and $executable -cne $probeExe) { throw '通知 COM 可执行文件冲突，不覆盖。' }
        $serverReady = $executable -ceq $probeExe
    } finally { $server.Close() }
}
$currentName = $null
if (Test-Path -LiteralPath $registryPath) {
    $currentName = (Get-ItemProperty -LiteralPath $registryPath).DisplayName
    if ($null -ne $currentName -and $currentName -ne $displayName) {
        throw '工程通知标识已被不同名称占用，不会覆盖。'
    }
}
if ($InspectOnly) {
    @{ appId=$probeIdentity; activationClassId=$identity.activationClassId; displayNameReady=($currentName -ceq $displayName); comServerReady=$serverReady; shortcutValid=$identity.shortcutValid; activationShortcutValid=$identity.activationShortcutValid } | ConvertTo-Json
    exit 0
}
if (-not (Test-Path -LiteralPath $registryPath)) {
    New-Item -Path $registryPath | Out-Null
}
if (-not $serverReady) {
    New-Item -Path $serverPath -Force | Out-Null
    Set-Item -LiteralPath $serverPath -Value $serverCommand
    New-ItemProperty -LiteralPath $serverPath -Name 'ServerExecutable' -Value $probeExe -PropertyType String -Force | Out-Null
}
if ($null -eq (Get-ItemProperty -LiteralPath $registryPath).DisplayName) {
    New-ItemProperty -LiteralPath $registryPath -Name 'DisplayName' -Value $displayName -PropertyType String | Out-Null
}
& $probeExe --prepare-notification-probe-identity
if ($LASTEXITCODE -ne 0) { throw '工程快捷方式身份准备失败；既有注册项保留供诊断，不覆盖其他目标。' }
Write-Output "已准备本应用的工程通知标识、COM 激活入口及当前用户快捷方式：$probeIdentity"
