# Windows-only build utility. It never starts or contacts Android devices.
Set-StrictMode -Version Latest

if (-not ('Nanfeng.AndroidBuild.DosDevices' -as [type])) {
    Add-Type -Namespace Nanfeng.AndroidBuild -Name DosDevices -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode, SetLastError=true)]
public static extern uint QueryDosDevice(string name, System.Text.StringBuilder target, int capacity);
'@
}

function Get-AndroidAliasTarget {
    param([string]$Drive)
    $buffer = [Text.StringBuilder]::new(32768)
    $length = [Nanfeng.AndroidBuild.DosDevices]::QueryDosDevice($Drive, $buffer, $buffer.Capacity)
    if ($length -eq 0) {
        $errorCode = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
        if ($errorCode -eq 2) { return $null }
        throw "无法核对盘符 $Drive 的所有权，Windows 错误 $errorCode；保留现场。"
    }
    return $buffer.ToString().Split([char]0)[0]
}

function Get-AndroidAliasUsers {
    param([string]$Drive, [string]$ProjectRoot)
    $filter = "Name='cargo.exe' OR Name='rustc.exe' OR Name='clang.exe' OR Name='make.exe' OR Name='java.exe' OR Name='aapt2.exe' OR Name='adb.exe' OR Name='emulator.exe' OR Name='qemu-system-x86_64.exe' OR Name='qemu-system-aarch64.exe' OR Name='nanfeng-zhitou.exe'"
    $aliasPattern = '(?i)(?<![A-Za-z0-9])' + [regex]::Escape($Drive) + '[\\/]'
    @(Get-CimInstance Win32_Process -Filter $filter -ErrorAction Stop | Where-Object {
        ($_.CommandLine -and ($_.CommandLine -match $aliasPattern -or $_.CommandLine.Contains($ProjectRoot, [StringComparison]::OrdinalIgnoreCase))) -or
        ($_.ExecutablePath -and $_.ExecutablePath.StartsWith($ProjectRoot + '\', [StringComparison]::OrdinalIgnoreCase))
    } | Select-Object Name, ProcessId)
}

function Invoke-AndroidBuildAlias {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][string]$ProjectRoot,
        [ValidatePattern('^[D-Zd-z]$')][string]$DriveLetter = 'N',
        [Parameter(Mandatory)][scriptblock]$BuildAction
    )
    $ErrorActionPreference = 'Stop'
    $resolved = Resolve-Path -LiteralPath $ProjectRoot
    if ($resolved.Provider.Name -ne 'FileSystem' -or -not (Test-Path -LiteralPath $resolved.ProviderPath -PathType Container)) {
        throw '构建别名目标必须为现有本地目录。'
    }
    $projectDirectory = $resolved.ProviderPath.TrimEnd('\')
    if ($projectDirectory -notmatch '^[A-Za-z]:\\.+') { throw '构建别名仅支持本地绝对目录。' }
    $drive = $DriveLetter.ToUpperInvariant() + ':'
    $expected = '\??\' + $projectDirectory
    $subst = Join-Path $env:SystemRoot 'System32/subst.exe'
    $mutex = [Threading.Mutex]::new($false, ('Local\NanfengZhitou.AndroidBuild.Alias.' + $DriveLetter.ToUpperInvariant()))
    $locked = $false
    $created = $false
    $failure = $null
    try {
        try { $locked = $mutex.WaitOne(0) } catch [Threading.AbandonedMutexException] { $locked = $true }
        if (-not $locked) { throw "盘符 $drive 正由另一个本项目构建入口管理。" }
        if ((Get-AndroidAliasTarget $drive) -or [Environment]::GetLogicalDrives().Contains($drive + '\')) {
            throw "盘符 $drive 已占用；不复用或覆盖既有映射。可显式指定其他空闲 -AliasDrive。"
        }
        & $subst $drive $projectDirectory
        if ($LASTEXITCODE -ne 0) { throw "创建构建盘符 $drive 失败。" }
        $created = $true
        if ((Get-AndroidAliasTarget $drive) -cne $expected) { throw "盘符 $drive 创建后的 Unicode 所有权核对失败。" }
        Write-Host "已创建本次构建盘符 $drive，并核对其指向当前项目。"
        & $BuildAction ($drive + '/')
    } catch {
        $failure = $_
    } finally {
        if ($created) {
            try {
                $actual = Get-AndroidAliasTarget $drive
                if (-not [string]::Equals($actual, $expected, [StringComparison]::OrdinalIgnoreCase)) {
                    throw "盘符 $drive 已改变或消失，未执行回收；不触碰非本轮所有的映射。"
                }
                $users = @(Get-AndroidAliasUsers -Drive $drive -ProjectRoot $projectDirectory)
                if ($users.Count) {
                    $ids = ($users | ForEach-Object { "$($_.Name):$($_.ProcessId)" }) -join ', '
                    throw "仍有本项目工具可能使用盘符 $drive，保留映射：$ids"
                }
                & $subst $drive /d
                if ($LASTEXITCODE -ne 0 -or (Get-AndroidAliasTarget $drive)) { throw "盘符 $drive 回收未完成。" }
                Write-Host "已回收本次创建且所有权未变的构建盘符 $drive。"
            } catch {
                if ($failure) { Write-Warning $_.Exception.Message } else { $failure = $_ }
            }
        }
        if ($locked) { $mutex.ReleaseMutex() }
        $mutex.Dispose()
    }
    if ($failure) { throw $failure }
}

Export-ModuleMember -Function Invoke-AndroidBuildAlias
