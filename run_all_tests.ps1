$ErrorActionPreference = 'Continue'
Set-Location 'C:\Users\Administrator\Doubao\chats\2026-11-18\new-chat\AutoTavern'
$env:CARGO_HOME = 'E:\AI\rust2\cargo'
$env:RUSTUP_HOME = 'E:\AI\rust2\rustup'
$env:PATH = 'E:\AI\rust2\cargo\bin;' + $env:PATH
$targets = Get-ChildItem 'crates\taverngym\tests\*.rs' | ForEach-Object { $_.BaseName } | Sort-Object
$log = 'final_results_b.txt'
Remove-Item $log -ErrorAction SilentlyContinue
foreach ($t in $targets) {
    $r = cargo test --release -p taverngym --test $t --no-fail-fast 2>&1 | Select-String -Pattern 'test result:' | Select-Object -Last 1
    Add-Content -Encoding utf8 $log "$t : $r"
}
Add-Content -Encoding utf8 $log 'DONE'
