$ErrorActionPreference = 'Stop'
$root = (Resolve-Path '.').Path
$temple = Join-Path $root 'temple'
$docs = Join-Path $root 'docs\chapters'
$tplPath = Join-Path $temple 'sample_section_template.txt'
$tpl = [System.IO.File]::ReadAllText($tplPath, [System.Text.Encoding]::UTF8)

$log = New-Object System.Collections.ArrayList
$total = 0
$count = 0

$nl = [char]10
$crlf = [string][char]13 + [char]10

function Get-SectionEnd([string]$t, [int]$startIdx) {
    $le = $t.IndexOf([char]10, $startIdx)
    if ($le -lt 0) { $le = $t.IndexOf([char]13, $startIdx) }
    if ($le -lt 0) { return $t.Length }
    $n = [regex]::Match($t.Substring($le), '(?m)^##[^#]')
    if ($n.Success) { return ($le + $n.Index) }
    return $t.Length
}

foreach ($n in 1..44) {
    $id = '{0:d2}' -f $n
    $crate = Join-Path $temple "ch$id"
    $cargoPath = Join-Path $crate 'Cargo.toml'
    if (-not (Test-Path $cargoPath)) { continue }

    $cargo = [System.IO.File]::ReadAllText($cargoPath, [System.Text.Encoding]::UTF8)
    $pkg = ''
    $m = [regex]::Match($cargo, '(?ms)\[package\]\s*\r?\nname\s*=\s*"([^"]+)"')
    if ($m.Success) { $pkg = $m.Groups[1].Value }
    if ($pkg -eq '') { $pkg = "ch$id" }

    $bins = New-Object System.Collections.ArrayList
    foreach ($bm in [regex]::Matches($cargo, '(?ms)\[\[bin\]\]\s*name\s*=\s*"([^"]+)"\s*path\s*=\s*"([^"]+)"')) {
        $null = $bins.Add([pscustomobject]@{ Name = $bm.Groups[1].Value; Path = $bm.Groups[2].Value })
    }
    if ($bins.Count -eq 0) {
        if (Test-Path (Join-Path $crate 'main.rs')) {
            $null = $bins.Add([pscustomobject]@{ Name = 'main'; Path = 'main.rs' })
        }
        else { continue }
    }

    $total += $bins.Count

    $rows = New-Object System.Collections.ArrayList
    foreach ($b in $bins) {
        $binName = $b.Name
        $path = $b.Path
        $rsPath = Join-Path $crate $path
        $desc = ''
        if (Test-Path $rsPath) {
            $line0 = Get-Content $rsPath -TotalCount 1 -Encoding UTF8
            if ($line0) {
                $desc = $line0.Trim()
                $desc = $desc -replace '^//+!?\s*', ''
                $desc = $desc -replace '^/\*+!?\s*', ''
                $desc = $desc -replace '^\u7B2C\d+\u7AE0\s*', ''
                $desc = $desc -replace '^\u6837\u4F8B\s*\d*\s*[\uFF1A:]\s*', ''
                $desc = $desc -replace '^ch\d+[\uFF1A:]\s*', ''
                $desc = $desc -replace '^chapter\s*\d*[\uFF1A:]\s*', ''
            }
        }
        if ($desc -eq '' -or $desc -eq 'fn main() {' -or $desc -match '^placeholder') {
            $fallback = -join ((0x672C, 0x7AE0, 0x5360, 0x4F4D, 0x6837, 0x4F8B, 0xFF08, 0x5F85, 0x6269, 0x5145, 0xFF09) | ForEach-Object { [char]$_ })
            $desc = $fallback
        }
        if ($desc -match '[\r\n]') { continue }
        $desc = $desc -replace '\|', ''
        $row = '| `' + $path + '` | ' + $desc + ' | `cargo run -p ' + $pkg + ' --bin ' + $binName + '` |'
        $null = $rows.Add($row)
    }
    if ($rows.Count -eq 0) { continue }

    $docFile = Get-ChildItem $docs -Filter "ch$id-*.md" | Select-Object -First 1
    if (-not $docFile) { continue }
    $text = [System.IO.File]::ReadAllText($docFile.FullName, [System.Text.Encoding]::UTF8)

    $eol = $nl
    if ($text.Contains($crlf)) { $eol = $crlf }

    $sectionText = $tpl
    $sectionText = $sectionText.Replace('{ID}', $id)
    $sectionText = $sectionText.Replace('{TOTAL}', [string]$rows.Count)
    $sectionText = $sectionText.Replace('{PKG}', $pkg)
    $sectionText = $sectionText.Replace('{ROWS}', ($rows -join $eol))

    $secs = [regex]::Matches($text, '(?m)^##[^\r\n]*\u672C\u7AE0\u53EF\u8FD0\u884C\u6837\u4F8B')
    $haveOld = ($secs.Count -gt 0)
    $oldStart = -1
    $oldEnd = -1
    if ($haveOld) {
        $oldStart = $secs[0].Index
        $oldEnd = Get-SectionEnd $text $secs[$secs.Count - 1].Index
    }

    $checkText = $text
    if ($haveOld) {
        $checkText = $text.Substring(0, $oldStart) + $text.Substring($oldEnd)
    }

    $rfns = New-Object System.Collections.ArrayList
    $rsts = New-Object System.Collections.ArrayList
    $rens = New-Object System.Collections.ArrayList
    $rtrs = New-Object System.Collections.ArrayList
    foreach ($rf in (Get-ChildItem $crate -Filter '*.rs' | Sort-Object Name)) {
        $rt = Get-Content $rf.FullName -Raw -Encoding UTF8
        foreach ($mm in [regex]::Matches($rt, '(?m)\bfn\s+([a-zA-Z_]\w*)')) { $null = $rfns.Add($mm.Groups[1].Value) }
        foreach ($mm in [regex]::Matches($rt, '(?m)\bstruct\s+([A-Z]\w*)')) { $null = $rsts.Add($mm.Groups[1].Value) }
        foreach ($mm in [regex]::Matches($rt, '(?m)\benum\s+([A-Z]\w*)')) { $null = $rens.Add($mm.Groups[1].Value) }
        foreach ($mm in [regex]::Matches($rt, '(?m)\btrait\s+([A-Z]\w*)')) { $null = $rtrs.Add($mm.Groups[1].Value) }
    }
    $sfn = @($rfns | Where-Object { $_ -ne 'main' } | Sort-Object -Unique)
    $sst = @($rsts | Sort-Object -Unique)
    $sen = @($rens | Sort-Object -Unique)
    $str = @($rtrs | Sort-Object -Unique)

    $mf0 = @($sfn | Where-Object { $checkText.IndexOf($_ + ' ') -lt 0 -and $checkText.IndexOf($_ + '(') -lt 0 -and $checkText.IndexOf('"' + $_ + '"') -lt 0 })
    $mf1 = @($sst | Where-Object { $checkText.IndexOf($_) -lt 0 })
    $mf2 = @($sen | Where-Object { $checkText.IndexOf($_) -lt 0 })
    $mf3 = @($str | Where-Object { $checkText.IndexOf($_) -lt 0 })

    $dash = [string][char]0x2014
    $join = ', '
    $l0 = ($mf0 | ForEach-Object { ('`' + $_ + '()`') }) -join $join
    $l1 = ($mf1 | ForEach-Object { ('`' + $_ + '`') }) -join $join
    $l2 = ($mf2 | ForEach-Object { ('`' + $_ + '`') }) -join $join
    $l3 = ($mf3 | ForEach-Object { ('`' + $_ + '`') }) -join $join
    if ($mf0.Count -eq 0) { $l0 = $dash }
    if ($mf1.Count -eq 0) { $l1 = $dash }
    if ($mf2.Count -eq 0) { $l2 = $dash }
    if ($mf3.Count -eq 0) { $l3 = $dash }

    $idgS = $sectionText.IndexOf('{IDG_START}')
    $idgM = '{IDG_END}'
    $idgE = $sectionText.IndexOf($idgM)
    if ($idgS -ge 0 -and $idgE -ge 0) {
        $idgBlock = $sectionText.Substring($idgS, $idgE - $idgS + $idgM.Length)
        if (($mf0.Count + $mf1.Count + $mf2.Count + $mf3.Count) -eq 0) {
            $sectionText = $sectionText.Replace($idgBlock, '')
        }
        else {
            $idgText = $idgBlock
            $idgText = $idgText.Replace('{IDG_START}', '')
            $idgText = $idgText.Replace('{IDG_END}', '')
            $idgText = $idgText.Replace('{FN_LIST}', $l0)
            $idgText = $idgText.Replace('{ST_LIST}', $l1)
            $idgText = $idgText.Replace('{EN_LIST}', $l2)
            $idgText = $idgText.Replace('{TR_LIST}', $l3)
            $sectionText = $sectionText.Replace($idgBlock, $idgText)
        }
    }

    $anchor = -1
    $matches = [regex]::Matches($text, '(?m)^##[^#]')
    if ($matches.Count -gt 0) { $anchor = $matches[$matches.Count - 1].Index }

    if ($haveOld) {
        $before = $text.Substring(0, $oldStart).TrimEnd(([string]$eol).ToCharArray()) + $eol + $eol
        $rest = $text.Substring($oldEnd).TrimStart([char]10, [char]13)
        $newText = $before + $sectionText + $eol + $eol + $rest
    }
    elseif ($anchor -ge 0) {
        $newText = $text.Substring(0, $anchor) + $sectionText + $eol + $eol + $text.Substring($anchor)
    }
    else {
        $newText = $text + $eol + $eol + $sectionText + $eol
    }

    if ($newText -ne $text) {
        [System.IO.File]::WriteAllText($docFile.FullName, $newText, (New-Object System.Text.UTF8Encoding($true)))
        $null = $log.Add(('inserted -> ' + $docFile.Name + ' (bins=' + $rows.Count + ', pkg=' + $pkg + ')'))
        $count++
    }
}

Write-Output ('TOTAL_BINS=' + $total + ' INSERTED=' + $count)
$log | ForEach-Object { Write-Output $_ }