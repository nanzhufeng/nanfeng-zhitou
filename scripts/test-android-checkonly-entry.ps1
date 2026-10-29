param([Parameter(Mandatory)][string]$Output,[switch]$LegacyGuardFixture)
$ErrorActionPreference='Stop'
$taskProject=Split-Path -Parent $PSScriptRoot
$taskOutput=[IO.Path]::GetFullPath($Output)
if(Test-Path -LiteralPath $taskOutput){throw 'Evidence already exists'}
$taskRuntime=[IO.Path]::GetFullPath((Join-Path $taskProject '.runtime'))
$taskFixture=Join-Path $taskRuntime ('checkonly-entry-'+[Guid]::NewGuid().ToString('N'))
$taskScripts=Join-Path $taskFixture '中文工程/scripts'
[IO.Directory]::CreateDirectory($taskScripts) | Out-Null
$taskModule=Import-Module (Join-Path $PSScriptRoot 'android-build-alias.psm1') -Force -PassThru
if(& $taskModule {Get-AndroidAliasTarget 'N:'}){throw 'N: is occupied; no test action permitted'}
$taskPassed=$false;$taskExit=$null;$taskMessage='';$taskAscii=$false;$taskUnicode=$false
try {
 foreach($name in @('android-build.ps1','android-build-alias.psm1')){Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $taskScripts $name)}
 if($LegacyGuardFixture){$taskEntry=Join-Path $taskScripts 'android-build.ps1';$taskText=[IO.File]::ReadAllText($taskEntry);$taskGuard='if ($projectRoot -match';if(-not $taskText.Contains($taskGuard)){throw 'Fixture guard not found'};[IO.File]::WriteAllText($taskEntry,$taskText.Replace($taskGuard,'if (-not $CheckOnly -and $projectRoot -match'),[Text.UTF8Encoding]::new($false))}
 @'
function Resolve-AndroidBuildEnvironment {
 param($ProjectRoot,$AndroidSdkRoot,$GradleCacheRoot,$ConfiguredTarget)
 if($ProjectRoot -match '[^\x00-\x7F]'){throw 'CHECKONLY_UNICODE_STAGE_REACHED'}
 throw 'CHECKONLY_ASCII_STAGE_REACHED'
}
Export-ModuleMember -Function Resolve-AndroidBuildEnvironment
'@ | Set-Content -LiteralPath (Join-Path $taskScripts 'android-build-environment.psm1') -Encoding utf8
 $taskStdout=Join-Path $taskFixture 'stdout.txt';$taskStderr=Join-Path $taskFixture 'stderr.txt'
 $taskProcess=Start-Process -FilePath (Join-Path $PSHOME 'pwsh.exe') -ArgumentList @('-NoProfile','-File',(Join-Path $taskScripts 'android-build.ps1'),'-BuildTarget','aarch64','-CheckOnly','-Offline') -WindowStyle Hidden -RedirectStandardOutput $taskStdout -RedirectStandardError $taskStderr -PassThru
 if(-not $taskProcess.WaitForExit(20000)){$taskProcess.Kill();$taskProcess.WaitForExit();throw 'Isolated entry contract timeout'}
 $taskExit=$taskProcess.ExitCode
 $taskText=(Get-Content -LiteralPath $taskStdout,$taskStderr -Raw -Encoding utf8) -join "`n"
 $taskAscii=$taskText.Contains('CHECKONLY_ASCII_STAGE_REACHED');$taskUnicode=$taskText.Contains('CHECKONLY_UNICODE_STAGE_REACHED')
 $taskPassed=$taskAscii -and -not $taskUnicode -and $taskExit -eq 1 -and -not (& $taskModule {Get-AndroidAliasTarget 'N:'})
 if(-not $taskPassed){$taskMessage='CheckOnly did not reach the ASCII environment boundary or clean its owned alias'}
} finally {
 if(-not [IO.Path]::GetFullPath($taskFixture).StartsWith($taskRuntime+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){throw 'Fixture cleanup path escaped runtime'}
 if(& $taskModule {Get-AndroidAliasTarget 'N:'}){throw 'Alias remains; retain fixture for ownership diagnosis'}
 Remove-Item -LiteralPath $taskFixture -Recurse -Force
}
@{passed=$taskPassed;childExit=$taskExit;asciiStageReached=$taskAscii;unicodeStageReached=$taskUnicode;legacyGuardOnlyInIsolatedFixture=[bool]$LegacyGuardFixture;expectedSyntheticBoundaryFailure=$true;nativeCompilerStarted=$false;onlyThreeSmallScriptFixtures=$true;aliasCleanupVerified=$true;message=$taskMessage;atUtc=[DateTime]::UtcNow.ToString('o')} | ConvertTo-Json | Set-Content -LiteralPath $taskOutput -Encoding utf8
if(-not $taskPassed){throw $taskMessage}
Write-Output 'CheckOnly forwarded through the production ASCII entry and cleaned its owned alias.'
