#requires -Version 7.0
# Regenerate from the pinned Windows and macOS builds and local source archives.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$targets = 'x86_64-pc-windows-msvc', 'aarch64-apple-darwin', 'x86_64-apple-darwin'
$treeTargets = $targets | ForEach-Object { "--target=$_" }
$platforms = $targets | ForEach-Object { "--filter-platform=$_" }
$manifest = Join-Path $root 'Cargo.toml'
$flags = @('--offline', '--locked', '--manifest-path', $manifest)
$tree = & cargo tree @flags @treeTargets --edges normal,build --prefix none --format '{p}'
if ($LASTEXITCODE) { throw 'Unable to resolve the local desktop dependency trees.' }
$metadata = & cargo metadata @flags --format-version 1 @platforms | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Unable to locate the cached package sources.' }

$used = @{}
foreach ($line in $tree) {
    if (-not $line.Trim()) { continue }
    if ($line -notmatch '^([\w-]+) v(\S+)') { throw "Unrecognized cargo tree output: $line" }
    $used["$($Matches[1]) $($Matches[2])"] = $true
}
$packages = @($metadata.packages | Where-Object { $used["$($_.name) $($_.version)"] } | Sort-Object name,version)
if ($used.Count -ne $packages.Count) { throw 'The desktop graphs and package metadata disagree.' }
$project = $packages | Where-Object id -eq $metadata.resolve.root
$rune = $packages | Where-Object name -eq 'rune'
$runeRoot = (Get-Item -LiteralPath $rune.manifest_path).Directory.Parent.Parent.FullName
$revision = ($rune.source -split '#')[-1]
if ($revision -notmatch '^[a-f0-9]{40}$') { throw 'Missing Rune revision.' }

$doc = [System.Text.StringBuilder]::new()
function Add-NoticeSection([string]$title, [string]$text) {
    if (-not $text.Trim()) { throw "Empty notice: $title" }
    [void]$doc.AppendLine($title).AppendLine('-' * 72).AppendLine($text.TrimEnd()).AppendLine()
}
function Read-Notice([string]$file) {
    return [IO.File]::ReadAllText($file).Replace("`r`n", "`n").TrimEnd()
}

Add-NoticeSection "一字成军 $($project.version)  |  第三方声明  |  Third-party notices" @"
Windows x64 / macOS  ·  $($targets -join ', ')
本文件列出此版本的运行与构建依赖，以及相关字体和资源的许可声明。
同一许可文本适用于其上方列出的所有组件。可选择多种许可时，下文收录所采用的许可文本。
游戏应用图标及像素角色由本项目绘制。中文字体调用本机已安装字体。
"@

$runePackages = $packages | Where-Object source -eq $rune.source
$runeList = ($runePackages | ForEach-Object { "$($_.name) $($_.version)    $($_.license)" }) -join "`n"
Add-NoticeSection 'Rune  ·  MIT' "https://github.com/anomalyco/rune/tree/$revision`n`n$runeList`n`n$(Read-Notice "$runeRoot/LICENSE")"
Add-NoticeSection 'Rune SVG  ·  BSD-3-Clause' (Read-Notice "$runeRoot/crates/rune-svg/LICENSE-BSD-3-CLAUSE")
# Only the Windows cursor and Win32 notices apply from the pinned Rune root file.
$upstream = Read-Notice "$runeRoot/THIRD_PARTY_NOTICES.md"
$start = $upstream.IndexOf('## 3. Chromium Windows Cursor Bitmaps')
if ($start -lt 0 -or $upstream -notmatch '## 4. Minimal Win32') { throw 'Recheck the upstream Rune notices.' }
Add-NoticeSection 'Rune  ·  THIRD_PARTY_NOTICES.md (Windows)' $upstream.Substring($start)
$tables = Read-Notice "$runeRoot/crates/rune-unicode/src/tables/ascii.rs"
$notice = [regex]::Match($tables, '(?s)// UNICODE LICENSE V3.*?(?=\n\n)').Value -replace '(?m)^// ?', ''
Add-NoticeSection 'Rune Unicode tables  ·  Unicode-3.0' $notice
foreach ($face in 'Inter','IBMPlexMono') {
    Add-NoticeSection "$face  ·  OFL-1.1" (Read-Notice "$runeRoot/crates/rune-text-fonts/assets/$face-LICENSE.txt")
}

$sql = $packages | Where-Object name -eq 'libsqlite3-sys'
$source = Join-Path (Split-Path -Parent $sql.manifest_path) 'sqlite3/sqlite3.c'
$header = (Get-Content -LiteralPath $source -TotalCount 500 -Encoding utf8) -join "`n"
$version = [regex]::Match($header, '#define SQLITE_VERSION\s+"([\d.]+)"').Groups[1].Value
if (-not $version) { throw 'Missing SQLite version.' }
$blessing = [regex]::Match($header, '(?s)\*\* The author disclaims copyright.*?you give\.').Value -replace '(?m)^\*\* ?', ''
Add-NoticeSection "SQLite $version  ·  https://sqlite.org/" $blessing

# Group identical texts, keeping distinct copyrights and additional notices intact.
$groups = [ordered]@{}
foreach ($pkg in $packages) {
    if ($pkg.id -eq $project.id -or $pkg.source -eq $rune.source) { continue }
    if ($pkg.source -notlike 'registry+*') { throw "Review source for $($pkg.name)" }
    $dir = Split-Path -Parent $pkg.manifest_path
    $files = Get-ChildItem -LiteralPath $dir -File
    $license = $files | Where-Object Name -Match '^LICENSE-MIT(\.md)?$|^LICENSE$' | Select-Object -First 1
    if (-not $license -or $pkg.license -notmatch 'MIT|^Zlib$' -or
        ($pkg.license -match ' AND ' -and $pkg.name -ne 'unicode-ident')) {
        throw "Review license for $($pkg.name)"
    }
    $texts = @(Read-Notice $license.FullName)
    foreach ($more in ($files | Where-Object Name -Match '^(COPYRIGHT|COPYING|NOTICE|LICENSE-UNICODE)$')) {
        $texts += Read-Notice $more.FullName
    }
    $key = $texts -join "`n`n"
    $groups[$key] += @("$($pkg.name) $($pkg.version)    $($pkg.license)")
}
foreach ($group in $groups.GetEnumerator()) {
    Add-NoticeSection ($group.Value -join "`n") $group.Key
}

$rust = (& rustc --version).Split(' ')[1]
$licenses = Join-Path (& rustc --print sysroot) 'share/doc/rust/licenses'
$mit = Read-Notice "$licenses/MIT.txt"
$mit = $mit.Replace('Copyright (c) <year> <copyright holders>', 'Copyright (c) The Rust Project Developers (https://thanks.rust-lang.org)')
Add-NoticeSection "Rust Standard Library $rust  ·  MIT" "https://doc.rust-lang.org/$rust/COPYRIGHT-library.html`n`n$mit"

$targetPath = Join-Path $root 'THIRD-PARTY-NOTICES.txt'
$doc.ToString().TrimEnd().ReplaceLineEndings("`n") | Set-Content -LiteralPath $targetPath -Encoding utf8BOM
Write-Output "Generated $targetPath for $($packages.Count - 1) packages."
