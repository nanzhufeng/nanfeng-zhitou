$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
if (-not ($IsWindows -or $env:OS -eq 'Windows_NT')) { throw '此脚本仅准备 Windows 构建依赖。' }
$toolRoot = Join-Path $projectRoot '.tools'
$archive = Join-Path $toolRoot 'strawberry-perl.zip'
$download = Join-Path $toolRoot 'strawberry-perl.zip.download'
$destination = Join-Path $toolRoot 'perl'
$expected = '32d83be90cf04b807cfb9477482bc36302cdee6f5b04cf57e81adecbd8f07898'
$url = 'https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases/download/SP_54221_64bit/strawberry-perl-5.42.2.1-64bit-portable.zip'
[void][IO.Directory]::CreateDirectory($toolRoot)
if (-not (Test-Path -LiteralPath $archive)) {
    Invoke-WebRequest -Uri $url -OutFile $download
    if ((Get-FileHash -LiteralPath $download -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) {
        throw '便携 Perl 校验失败；保留下载文件供诊断，不执行。'
    }
    $resolvedDownload = [IO.Path]::GetFullPath($download)
    $resolvedArchive = [IO.Path]::GetFullPath($archive)
    $allowedRoot = [IO.Path]::GetFullPath($toolRoot) + [IO.Path]::DirectorySeparatorChar
    if (-not $resolvedDownload.StartsWith($allowedRoot, [StringComparison]::OrdinalIgnoreCase) -or
        -not $resolvedArchive.StartsWith($allowedRoot, [StringComparison]::OrdinalIgnoreCase)) {
        throw '工具下载路径超出项目工具目录。'
    }
    Move-Item -LiteralPath $resolvedDownload -Destination $resolvedArchive
}
if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) {
    throw '缓存的便携 Perl 校验失败，不解压或执行。'
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
[void][IO.Directory]::CreateDirectory($destination)
$allowedDestination = [IO.Path]::GetFullPath($destination) + [IO.Path]::DirectorySeparatorChar
$zip = [IO.Compression.ZipFile]::OpenRead($archive)
try {
    foreach ($entry in $zip.Entries) {
        if ($entry.FullName -notmatch '^(perl/|c/bin/|licenses/|(?i:readme|copying|license))') { continue }
        $entryPath = [IO.Path]::GetFullPath((Join-Path $destination $entry.FullName))
        if (-not $entryPath.StartsWith($allowedDestination, [StringComparison]::OrdinalIgnoreCase)) {
            throw '压缩包条目超出目标目录。'
        }
        if ($entry.FullName.EndsWith('/')) {
            [void][IO.Directory]::CreateDirectory($entryPath)
        } elseif (-not (Test-Path -LiteralPath $entryPath)) {
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($entryPath))
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $entryPath, $false)
        }
    }
} finally { $zip.Dispose() }
$perl = Join-Path $destination 'perl/bin/perl.exe'
$platform = & $perl -e 'print $^O'
if ($LASTEXITCODE -ne 0 -or $platform -ne 'MSWin32') { throw '需要可运行的 Windows 原生 Perl。' }
[PSCustomObject]@{ Version='5.42.2.1'; Platform=$platform; SHA256=$expected; Path=$perl } | ConvertTo-Json
