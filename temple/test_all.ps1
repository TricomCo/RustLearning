# ===========================================================
# temple 全书样例自动化验证脚本 (Windows PowerShell)
# 用法:  cd temple; .\test_all.ps1
#   遍历 ch01..chNN 每个 crate 的全部 [[bin]] 样例:
#   1. cargo build（编译必须零错误）
#   2. cargo run（运行必须退出码0 / 断言通过）
#   3. cargo clippy（静态检查零 error）
# 任一失败 → 红色 FAIL 并报告包名/样例名；全部通过 → 绿色 PASS
# ===========================================================

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$pass = 0
$fail = 0
$failed = @()

# 只处理包含 Cargo.toml 的章目录（纯概念章没有目录）
$crates = Get-ChildItem "$root" -Directory | Where-Object {
    $_.Name -match "^ch\d" -and (Test-Path (Join-Path $_.FullName "Cargo.toml"))
} | Sort-Object Name

Write-Host "发现 $($crates.Count) 个样例 crate，开始验证..." -ForegroundColor Cyan

foreach ($c in $crates) {
    $pkg = $c.Name
    Write-Host "`n===== $pkg =====" -ForegroundColor Yellow
    # 1) 编译检查
    cargo build -p $pkg --quiet 2>$null
    if ($LASTEXITCODE -ne 0) {
        $fail++; $failed += "$pkg [build]";
        Write-Host "  [FAIL] build 失败" -ForegroundColor Red
        continue
    }
    # 2) clippy（仅错误级别）
    cargo clippy -p $pkg --quiet 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        $fail++; $failed += "$pkg [clippy]"
        Write-Host "  [FAIL] clippy 有 error" -ForegroundColor Red
        continue
    }
    # 3) 逐个运行所有 [[bin]] 样例
    $raw = Get-Content (Join-Path $c.FullName "Cargo.toml") -Raw
    # 提取 [[bin]] 段中的 name = "..."
    $binNames = @()
    $matches2 = [regex]::Matches($raw, "\[\[bin\]\]\s*name\s*=\s*`"([^`"]+)`"")
    foreach ($m in $matches2) { $binNames += $m.Groups[1].Value }
    if ($binNames.Count -eq 0) { $binNames = @("main") }
    $pkgOk = $true
    foreach ($bn in $binNames) {
        Write-Host "  running --bin $bn ..." -NoNewline
        $out = cargo run -p $pkg --bin $bn 2>&1
        if ($LASTEXITCODE -eq 0) {
            $pass++; Write-Host " PASS" -ForegroundColor Green
        } else {
            $pkgOk = $false
            $fail++; $failed += "$pkg::$bn [run]"
            Write-Host " FAIL (exit=$LASTEXITCODE)" -ForegroundColor Red
            $out | Select-Object -Last 8 | ForEach-Object { Write-Host "      $_" -ForegroundColor DarkRed }
        }
    }
}

Write-Host ""
Write-Host "======================== 验证结果 ========================"
if ($fail -eq 0) {
    Write-Host "全部通过! PASS=$pass  FAIL=$fail" -ForegroundColor Green
} else {
    Write-Host "存在失败: PASS=$pass  FAIL=$fail" -ForegroundColor Red
    $failed | ForEach-Object { Write-Host "  FAIL -> $_" -ForegroundColor Red }
}
exit $fail
