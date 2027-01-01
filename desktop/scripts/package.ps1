#requires -Version 7.0
[CmdletBinding()]
param([switch]$Offline, [switch]$Guide)
$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
$previous = $env:RUSTFLAGS
Push-Location -LiteralPath $project
try {
    $env:RUSTFLAGS = "$previous -C target-feature=+crt-static".Trim()
    $argsList = @('build','--locked','--release','--target',$target,'--target-dir','target/portable','-j','8')
    if ($Offline) { $argsList += '--offline' }
    & cargo @argsList
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }
    $outDir = Join-Path $project 'dist'
    $null = New-Item -ItemType Directory -Force -Path $outDir
    Copy-Item -LiteralPath "target/portable/$target/release/word-army.exe" -Destination "$outDir/一字成军.exe"
    Copy-Item -LiteralPath 'THIRD-PARTY-NOTICES.txt' -Destination $outDir
    Get-Content -LiteralPath '使用说明.txt' -Raw -Encoding UTF8 | Set-Content -LiteralPath "$outDir/使用说明.txt" -NoNewline -Encoding utf8BOM
    @('@echo off','chcp 65001 >nul','start "" "%~dp0一字成军.exe" --cpu --windowed') | Set-Content -LiteralPath "$outDir/兼容模式.cmd" -Encoding utf8NoBOM
    $files = @('一字成军.exe','使用说明.txt','兼容模式.cmd','THIRD-PARTY-NOTICES.txt') | ForEach-Object { Join-Path $outDir $_ }
    if ($Guide) {
        & node scripts/build-guide.cjs
        if ($LASTEXITCODE -ne 0) { throw 'Could not build the offline weapon guide.' }
        $files += Join-Path $outDir '一字成军-武器图鉴.html'
    }
    $info = (Get-Item -LiteralPath $files[0]).VersionInfo
    $version = "$($info.ProductMajorPart).$($info.ProductMinorPart).$($info.ProductBuildPart)"
    if (-not (Select-String -LiteralPath 'Cargo.toml' -SimpleMatch ('version = "' + $version + '"') -Quiet)) {
        throw "Executable version $version does not match Cargo.toml."
    }
    $zip = Join-Path $outDir "一字成军-v$version-Windows-x64.zip"
    Compress-Archive -LiteralPath $files -DestinationPath $zip -Force
    Get-FileHash -Algorithm SHA256 -LiteralPath $files[0],$zip | Format-Table -AutoSize
} finally {
    $env:RUSTFLAGS = $previous
    Pop-Location
}
