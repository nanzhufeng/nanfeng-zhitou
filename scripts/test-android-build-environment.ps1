$ErrorActionPreference = 'Stop'
Import-Module (Join-Path $PSScriptRoot 'android-build-environment.psm1') -Force
$fixture = Join-Path (Split-Path -Parent $PSScriptRoot) '.runtime/asset-access-qa/environment-fixture'
New-Item -ItemType Directory -Path (Join-Path $fixture '.runtime') -Force | Out-Null
$config = Join-Path $fixture '.runtime/build-cache.json'
Set-Content -LiteralPath $config -Value '{"target_dir":"D:/CodexBuildCache/nanfeng-zhitou-target"}' -Encoding UTF8
$actual = Resolve-AndroidBuildEnvironment -ProjectRoot $fixture -AndroidSdkRoot 'C:/Android/Sdk' -GradleCacheRoot 'C:/Gradle/cache'
if ($actual.TargetRoot -ne 'D:\CodexBuildCache\nanfeng-zhitou-target' -or $actual.TargetRoot -eq (Join-Path $fixture 'target')) { throw 'Fixed Rust cache lost' }
if ($actual.SdkRoot -ne 'C:\Android\Sdk' -or $actual.GradleRoot -ne 'C:\Gradle\cache') { throw 'Explicit environment lost' }
$refused = $false
try { Resolve-AndroidBuildEnvironment -ProjectRoot $fixture -ConfiguredTarget 'C:/another-target' | Out-Null } catch { $refused = $_.Exception.Message -match '第二套' }
if (-not $refused) { throw 'Conflicting target was accepted' }
New-Item -ItemType Directory -Path (Join-Path $fixture '.tools/android-sdk'), (Join-Path $fixture '.tools/gradle') -Force | Out-Null
$existing = Resolve-AndroidBuildEnvironment -ProjectRoot $fixture
if ($existing.SdkRoot -ne (Join-Path $fixture '.tools/android-sdk') -or $existing.GradleRoot -ne (Join-Path $fixture '.tools/gradle')) { throw 'Existing project environments were replaced' }
Set-Content -LiteralPath $config -Value '{"target_dir":"relative-target"}' -Encoding UTF8
$relativeRefused = $false
try { Resolve-AndroidBuildEnvironment -ProjectRoot $fixture | Out-Null } catch { $relativeRefused = $_.Exception.Message -match '绝对路径' }
if (-not $relativeRefused) { throw 'Relative target was accepted' }
$tokens = $null; $errors = $null
[System.Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'android-build.ps1'), [ref]$tokens, [ref]$errors) | Out-Null
if ($errors.Count) { throw ($errors.Message -join '; ') }
Write-Output 'Android environment: fixed cache, explicit paths, conflict rejection, existing cache preference, relative-path rejection and script syntax passed.'
