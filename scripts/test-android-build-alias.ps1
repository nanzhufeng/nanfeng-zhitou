param(
    [ValidatePattern('^[D-Zd-z]$')][string]$DriveLetter = 'N',
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$outputPath = [IO.Path]::GetFullPath($Output)
if (Test-Path -LiteralPath $outputPath) { throw '证据已存在；请选择新输出路径。' }
Import-Module (Join-Path $PSScriptRoot 'android-build-alias.psm1') -Force
$drive = $DriveLetter.ToUpperInvariant() + ':'
function Read-Target {
    $buffer = [Text.StringBuilder]::new(32768)
    if ([Nanfeng.AndroidBuild.DosDevices]::QueryDosDevice($drive, $buffer, $buffer.Capacity)) {
        return $buffer.ToString().Split([char]0)[0]
    }
    if ([Runtime.InteropServices.Marshal]::GetLastWin32Error() -ne 2) { throw '测试无法核对盘符。' }
    return $null
}
function Assert-True([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
Assert-True (-not (Read-Target)) '测试盘符已占用；不执行测试。'
$fixture = Join-Path $projectRoot ('.runtime/alias-contract-' + [guid]::NewGuid().ToString('N'))
$primary = Join-Path $fixture '工程目录'
$foreign = Join-Path $fixture '既有映射'
[IO.Directory]::CreateDirectory($primary) | Out-Null
[IO.Directory]::CreateDirectory($foreign) | Out-Null
$subst = Join-Path $env:SystemRoot 'System32/subst.exe'
$shell = Join-Path $PSHOME 'pwsh.exe'
$results = [Collections.Generic.List[string]]::new()
$state = @{ Entered = $false; ChildExit = $null }

try {
    Invoke-AndroidBuildAlias -ProjectRoot $primary -DriveLetter $DriveLetter -BuildAction {
        param($aliasRoot)
        [IO.File]::WriteAllText($aliasRoot + 'marker.txt', 'alias-contract-v1')
    }
    Assert-True ([IO.File]::ReadAllText((Join-Path $primary 'marker.txt')) -ceq 'alias-contract-v1') '别名未写到预期物理目录。'
    Assert-True (-not (Read-Target)) '成功后未回收映射。'
    $results.Add('success: Unicode target and cleanup')

    $caught = $false
    try {
        Invoke-AndroidBuildAlias -ProjectRoot $primary -DriveLetter $DriveLetter -BuildAction { throw 'synthetic action failure' }
    } catch { $caught = $_.Exception.Message -like '*synthetic action failure*' }
    Assert-True $caught '回调异常未保留。'
    Assert-True (-not (Read-Target)) '异常后未回收映射。'
    $results.Add('exception: original failure and cleanup')

    $caught = $false
    try {
        Invoke-AndroidBuildAlias -ProjectRoot $primary -DriveLetter $DriveLetter -BuildAction {
            & $shell -NoProfile -Command 'exit 7'
            $state.ChildExit = $LASTEXITCODE
            if ($LASTEXITCODE -ne 0) { throw "synthetic build exit $LASTEXITCODE" }
        }
    } catch { $caught = $_.Exception.Message -like '*synthetic build exit 7*' }
    Assert-True ($caught -and $state.ChildExit -eq 7) '真实子进程非零退出未保留。'
    Assert-True (-not (Read-Target)) '子构建失败后未回收映射。'
    $results.Add('child failure: exit 7 and cleanup')

    Invoke-AndroidBuildAlias -ProjectRoot $foreign -DriveLetter $DriveLetter -BuildAction {
        param($aliasRoot)
        $caught = $false
        try {
            Invoke-AndroidBuildAlias -ProjectRoot $primary -DriveLetter $DriveLetter -BuildAction { $state.Entered = $true }
        } catch { $caught = $_.Exception.Message -like '*已占用*' }
        Assert-True ($caught -and -not $state.Entered) '既有盘符未拒绝或错误进入构建。'
        [IO.File]::WriteAllText($aliasRoot + 'preserved.txt', 'original-mapping')
    }
    Assert-True ([IO.File]::ReadAllText((Join-Path $foreign 'preserved.txt')) -ceq 'original-mapping') '占用拒绝后原映射受损。'
    Assert-True (-not (Read-Target)) '外层自有测试映射未回收。'
    $results.Add('occupied: action rejected and original mapping preserved')

    $caught = $false
    try {
        Invoke-AndroidBuildAlias -ProjectRoot $primary -DriveLetter $DriveLetter -BuildAction {
            Assert-True ((Read-Target) -ceq ('\??\' + $primary)) '变更实验开始前所有权不符。'
            & $subst $drive /d
            if ($LASTEXITCODE -ne 0) { throw '移除自有实验映射失败。' }
            & $subst $drive $foreign
            if ($LASTEXITCODE -ne 0) { throw '准备变更归属实验失败。' }
        }
    } catch { $caught = $_.Exception.Message -like '*已改变或消失*' }
    Assert-True $caught '所有权改变后未报告失败。'
    Assert-True ((Read-Target) -ceq ('\??\' + $foreign)) '错误回收了归属已改变的映射。'
    $results.Add('ownership changed: refused cleanup and retained replacement')
} finally {
    # Only the explicit ownership-change experiment can leave this mapping.
    $remaining = Read-Target
    if ($remaining -ceq ('\??\' + $foreign)) {
        & $subst $drive /d
        if ($LASTEXITCODE -ne 0) { throw '实验自建替代映射回收失败。' }
    } elseif ($remaining) {
        Write-Warning '发现非预期映射，保留，不清理。'
    }
}
Assert-True (-not (Read-Target)) '测试结束后盘符仍在。'
$report = @{ Passed = $true; Checks = $results.ToArray(); Count = $results.Count; Fixture = $fixture; DevicesUsed = $false; AliasRemaining = $false }
$json = $report | ConvertTo-Json -Depth 4
$stream = [IO.File]::Open($outputPath, [IO.FileMode]::CreateNew)
try {
    $bytes = [Text.Encoding]::UTF8.GetBytes($json)
    $stream.Write($bytes, 0, $bytes.Length)
} finally { $stream.Dispose() }
$json
