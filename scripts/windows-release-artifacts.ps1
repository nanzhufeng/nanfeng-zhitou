$ErrorActionPreference = 'Stop'
function Get-ReleaseResourceFingerprint([string]$Root) {
    if (-not (Test-Path -LiteralPath $Root -PathType Container)) { throw "Release resources missing: $Root" }
    $resolved = [IO.Path]::GetFullPath($Root).TrimEnd('\')
    if ((Get-Item -LiteralPath $resolved -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Release resource root is a reparse point.' }
    $items = @(Get-ChildItem -LiteralPath $resolved -Recurse -Force)
    if (@($items | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }).Count) { throw 'Release resources contain a reparse point.' }
    $records = @($items | Where-Object { -not $_.PSIsContainer } | Sort-Object FullName | ForEach-Object {
        $_.FullName.Substring($resolved.Length + 1).Replace('\', '/') + ':' + $_.Length + ':' + (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
    })
    if (-not $records.Count) { throw 'Release resources are empty.' }
    $sha = [Security.Cryptography.SHA256]::Create()
    try { return [Convert]::ToHexString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes(($records -join "`n")))) }
    finally { $sha.Dispose() }
}
