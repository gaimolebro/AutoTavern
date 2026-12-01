# 重新编译 taverngym（改了卡牌/规则代码后跑这个）
# 用法: 在 PowerShell 里执行  .\rebuild.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$env:CARGO_HOME  = "E:\AI\rust2\cargo"
$env:RUSTUP_HOME = "E:\AI\rust2\rustup"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:PATH = "E:\AI\rust2\cargo\bin;$root\.venv\Scripts;$env:PATH"

Write-Host "==> 编译中（release 模式，首次或大改后会比较久）" -ForegroundColor Cyan
& "$root\.venv\Scripts\python.exe" -m pip install . --no-build-isolation --force-reinstall
if ($LASTEXITCODE -ne 0) { Write-Host "编译失败" -ForegroundColor Red; exit 1 }

Write-Host "==> 自检：跑一局完整八人对局" -ForegroundColor Cyan
& "$root\.venv\Scripts\python.exe" -X utf8 "$root\quick_test.py"
