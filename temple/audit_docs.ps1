# ===========================================================
# temple sample <-> chapter doc consistency audit v2 (PowerShell)
# Usage: cd temple; .\audit_docs.ps1
# Changes vs v1:
#   - deps: exclude Cargo metadata keys (path/publish/edition/profile/...)
#   - identifier search scope: WHOLE doc text (prose + code), not only ```rust
#   - add check: sample .rs basename mentioned anywhere in doc
# ===========================================================

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root
$docsDir = Join-Path (Split-Path -Parent $root) "docs\chapters"

$metaKeys = @('path','publish','package','edition','version','name','workspace','resolver','members','default-members','exclude','dependencies','dev-dependencies','build-dependencies','profile','release','toolchain','features','default','lto','codegen-units','strip')

function Get-Idents([string]$text, [string]$kind) {
    switch ($kind) {
        "fn"  { @([regex]::Matches($text, '(?m)\bfn\s+([a-zA-Z_]\w*)') | ForEach-Object { $_.Groups[1].Value }) }
        "struct" { @([regex]::Matches($text, '(?m)\bstruct\s+([A-Z]\w*)') | ForEach-Object { $_.Groups[1].Value }) }
        "enum"   { @([regex]::Matches($text, '(?m)\benum\s+([A-Z]\w*)')  | ForEach-Object { $_.Groups[1].Value }) }
        "trait"  { @([regex]::Matches($text, '(?m)\btrait\s+([A-Z]\w*)') | ForEach-Object { $_.Groups[1].Value }) }
        "crates" { @([regex]::Matches($text, '(?m)\buse\s+([a-zA-Z_][\w_]*)') | ForEach-Object { $_.Groups[1].Value }) }
    }
}

$all = @()

Get-ChildItem ch* -Directory | Where-Object { $_.Name -match '^ch\d+' -and (Test-Path (Join-Path $_.FullName 'Cargo.toml')) } | Sort-Object Name | ForEach-Object {
    $ch = $_.Name
    $docs = Get-ChildItem $docsDir -Filter "$ch-*.md"
    if (-not $docs) { $all += "$ch : MISS (no doc)"; return }
    $docFull = Get-Content $docs[0].FullName -Raw

    $rsTexts = Get-ChildItem $_.FullName -Filter *.rs | ForEach-Object { Get-Content $_.FullName -Raw }
    $rsAll = $rsTexts -join [char]10

    $sFn = Get-Idents $rsAll "fn" | Where-Object { $_ -ne 'main' } | Sort-Object -Unique
    $sSt = Get-Idents $rsAll "struct" | Sort-Object -Unique
    $sEn = Get-Idents $rsAll "enum"   | Sort-Object -Unique
    $sTr = Get-Idents $rsAll "trait"  | Sort-Object -Unique

    $missFn = @($sFn | Where-Object { $docFull.IndexOf($_ + ' ') -lt 0 -and $docFull.IndexOf($_ + '(') -lt 0 -and $docFull.IndexOf("`"$_`"") -lt 0 })
    $missSt = @($sSt | Where-Object { $docFull.IndexOf($_) -lt 0 })
    $missEn = @($sEn | Where-Object { $docFull.IndexOf($_) -lt 0 })
    $missTr = @($sTr | Where-Object { $docFull.IndexOf($_) -lt 0 })

    # dependency check
    $cargo = Get-Content (Join-Path $_.FullName "Cargo.toml") -Raw
    $cargoDeps = @([regex]::Matches($cargo, '(?m)^([a-zA-Z0-9_][\w-]*)\s*=\s*\{?[^#]?(version)?') | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique | Where-Object { $_ -notin $metaKeys })
    $tomlBlocks = @()
    $tp = '(?ms)```toml\r?\n(.*?)```'
    foreach ($m in [regex]::Matches($docFull, $tp)) { $tomlBlocks += $m.Groups[1].Value }
    $tomlDoc = $tomlBlocks -join [char]10
    $missDep = @($cargoDeps | Where-Object { $_ -and $tomlDoc.IndexOf($_ + ' =') -lt 0 })

    # sample file names zero mention
    $defined = @()
    foreach ($rs in (Get-ChildItem $_.FullName -Filter *.rs)) {
        $bn = $rs.BaseName
        if ($bn -ne 'main' -and $docFull.IndexOf($bn) -lt 0) { $defined += $bn }
    }
    $missFile = @($defined)

    $nMiss = $missFn.Count + $missSt.Count + $missEn.Count + $missTr.Count + $missDep.Count + $missFile.Count
    $status = if ($nMiss -eq 0) { 'PASS' } else { 'MISS' }
    $detail = ""
    if ($missFn) { $detail += " fn:[$($missFn -join ',')]" }
    if ($missSt) { $detail += " struct:[$($missSt -join ',')]" }
    if ($missEn) { $detail += " enum:[$($missEn -join ',')]" }
    if ($missTr) { $detail += " trait:[$($missTr -join ',')]" }
    if ($missDep) { $detail += " dep:[$($missDep -join ',')]" }
    if ($missFile) { $detail += " file:[$($missFile -join ',')]" }
    $all += "$ch : $status missing=$nMiss$detail"
}

$all
"`n======================== SUMMARY ========================"
$missChapters = @($all | Where-Object { $_ -match ' : MISS ' })
"$($missChapters.Count) chapters inconsistent (out of $($all.Count))"
$missChapters | ForEach-Object { ""; $_ }