# TavernGym 升级流水线统一入口
# 用法：
#   .\upgrade.ps1                                   # 只跑质量门与验收，不写数据（默认最安全）
#   .\upgrade.ps1 -ApplyData                        # 先应用 data/patches/37.2-*.json，再重建、验收
#   .\upgrade.ps1 -ApplyData -SkipBuild             # 不允许：写数据后必须重建 Python 扩展
#   .\upgrade.ps1 -Version 37.2 -Games 20           # 缩小实战验收局数，用于快速排查
#
# 设计原则：默认不修改仓库数据；只有显式 -ApplyData 才写 cards.json。
param(
    [string]$Version = "37.2",
    [switch]$ApplyData,
    [switch]$SkipBuild,
    [int]$Games = 100
)

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$env:CARGO_HOME = "E:\AI\rust2\cargo"
$env:RUSTUP_HOME = "E:\AI\rust2\rustup"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:PATH = "E:\AI\rust2\cargo\bin;$root\.venv\Scripts;$env:PATH"

$py = Join-Path $root ".venv\Scripts\python.exe"
$cargo = Join-Path $env:CARGO_HOME "bin\cargo.exe"
$logDir = Join-Path $root "logs"
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$script:log = Join-Path $logDir "upgrade-$Version-$stamp.log"

function Write-Log {
    param(
        [string]$Text,
        [string]$Color = "Gray"
    )
    Write-Host $Text -ForegroundColor $Color
    Add-Content -LiteralPath $script:log -Value $Text -Encoding utf8
}

function Assert-File {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "缺少必需文件：$Path"
    }
}

function Invoke-Step {
    param(
        [string]$Name,
        [scriptblock]$Action
    )
    Write-Log "==> $Name" Cyan
    & $Action 2>&1 | Tee-Object -FilePath $script:log -Append | Out-Host
    $code = $LASTEXITCODE
    if ($null -eq $code) { $code = 0 }
    if ($code -ne 0) {
        throw "步骤失败：$Name（退出码 $code）"
    }
    Write-Log "PASS: $Name" Green
}

Write-Log "TavernGym 升级流水线：版本 $Version" Cyan
Write-Log "项目目录：$root"
Write-Log "运行日志：$script:log"

if ($Games -lt 1) { throw "-Games 必须 >= 1" }
if ($ApplyData -and $SkipBuild) { throw "-ApplyData 不能和 -SkipBuild 同时使用：写数据后必须重建 Python 扩展" }
if ($Version -ne "37.2") {
    throw "当前只注册了 37.2 的验收脚本（verify_37_2.py / verify_timewarp_games.py）。新增版本时先补对应验收脚本，再放开这里。"
}

Assert-File $py
Assert-File $cargo
Assert-File (Join-Path $root "crates\taverngym\data\cards.json")
Assert-File (Join-Path $root "data\patches\$Version-cards.json")
Assert-File (Join-Path $root "data\patches\$Version-pool.json")
Assert-File (Join-Path $root "data\patches\$Version-stats.json")
Assert-File (Join-Path $root "data\patches\$Version-timewarp.json")

if ($ApplyData) {
    # 注意：37.2-timewarp.json 是人工比对清单（small/large 的 add/remove/returning/adjusted），
    # 当前没有通用应用器；它不在这里自动写入，避免把“清单”误当补丁。
    Invoke-Step "应用卡牌定义（$Version-cards.json）" {
        & $py "$root\tools\apply_patch.py" "$root\data\patches\$Version-cards.json"
    }
    Invoke-Step "应用池子变更（$Version-pool.json）" {
        & $py "$root\tools\apply_patch.py" "$root\data\patches\$Version-pool.json"
    }
    Invoke-Step "应用数值变更（$Version-stats.json）" {
        & $py "$root\tools\apply_stats_by_name.py" "$root\data\patches\$Version-stats.json"
    }
} else {
    Write-Log "跳过数据写入（未指定 -ApplyData）" Yellow
}

Invoke-Step "格式检查 cargo fmt --check" {
    & $cargo fmt --check
}

Invoke-Step "Clippy（-D warnings）" {
    & $cargo clippy -j 1 -p taverngym --tests -- -D warnings
}

Invoke-Step "全量测试" {
    & $cargo test -j 1 -p taverngym --tests --no-fail-fast
}

if (-not $SkipBuild) {
    Invoke-Step "release 重建与自检" {
        & "$root\rebuild.ps1"
    }
}

if ($ApplyData) {
    Invoke-Step "生成正式规则（$Version.json）" {
        & $py -X utf8 "$root\tools\make_rules.py"
    }
}
Assert-File (Join-Path $root "data\rules\$Version.json")

Invoke-Step "数据层验收（verify_37_2.py）" {
    & $py -X utf8 "$root\verify_37_2.py"
}

Invoke-Step "时空扭曲实战验收（$Games 局）" {
    & $py -X utf8 "$root\verify_timewarp_games.py" --games $Games --seed 1
}

Write-Log "PIPELINE PASS：$Version" Green
Write-Log "日志已保存：$script:log"
