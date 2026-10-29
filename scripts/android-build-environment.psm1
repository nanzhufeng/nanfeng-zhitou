function Resolve-AndroidBuildEnvironment {
    param([Parameter(Mandatory)][string]$ProjectRoot, [string]$AndroidSdkRoot,
        [string]$GradleCacheRoot, [string]$ConfiguredTarget)
    $ErrorActionPreference = 'Stop'
    $projectRootPath = [IO.Path]::GetFullPath($ProjectRoot)
    $cacheFile = Join-Path $projectRootPath '.runtime/build-cache.json'
    if (-not (Test-Path -LiteralPath $cacheFile)) { throw '缺少项目固定编译缓存配置。' }
    $cache = Get-Content -LiteralPath $cacheFile -Raw -Encoding UTF8 | ConvertFrom-Json
    if (-not [IO.Path]::IsPathFullyQualified($cache.target_dir)) { throw '固定编译缓存必须是绝对路径。' }
    $target = [IO.Path]::GetFullPath($cache.target_dir)
    if ($ConfiguredTarget -and [IO.Path]::GetFullPath($ConfiguredTarget) -ne $target) {
        throw 'CARGO_TARGET_DIR 与项目固定缓存不同；停止以避免第二套编译树。'
    }
    if (-not $AndroidSdkRoot) {
        $projectSdk = Join-Path $projectRootPath '.tools/android-sdk'
        $AndroidSdkRoot = if (Test-Path -LiteralPath $projectSdk) { $projectSdk }
            elseif ($env:ANDROID_HOME) { $env:ANDROID_HOME }
            else { Join-Path $env:LOCALAPPDATA 'Android/Sdk' }
    }
    if (-not $GradleCacheRoot) {
        $projectGradle = Join-Path $projectRootPath '.tools/gradle'
        $GradleCacheRoot = if (Test-Path -LiteralPath $projectGradle) { $projectGradle }
            elseif ($env:GRADLE_USER_HOME) { $env:GRADLE_USER_HOME }
            else { Join-Path ([Environment]::GetFolderPath('UserProfile')) '.gradle' }
    }
    if (-not [IO.Path]::IsPathFullyQualified($AndroidSdkRoot) -or -not [IO.Path]::IsPathFullyQualified($GradleCacheRoot)) {
        throw 'Android SDK 与 Gradle 缓存必须是绝对路径。'
    }
    [pscustomobject]@{ SdkRoot = [IO.Path]::GetFullPath($AndroidSdkRoot)
        NdkRoot = Join-Path ([IO.Path]::GetFullPath($AndroidSdkRoot)) 'ndk/29.0.14206865'
        GradleRoot = [IO.Path]::GetFullPath($GradleCacheRoot); TargetRoot = $target }
}
Export-ModuleMember -Function Resolve-AndroidBuildEnvironment
