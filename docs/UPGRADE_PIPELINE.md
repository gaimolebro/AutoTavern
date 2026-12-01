# TavernGym 版本升级流水线

本文件把 37.0.2 → 37.2 的实际操作固化成可重复的顺序：**输入文件 → 数据写入 → 质量门 → release 重建 → 规则生成 → 数据验收 → 实战验收**。  
统一入口是根目录的 `upgrade.ps1`。

## 1. 输入清单

以 `37.2` 为例，升级前必须准备好：

| 文件 | 作用 | 是否会被入口消费 |
| --- | --- | --- |
| `data/source/37.2/patch372.html`、`patch372.txt` | 官网原始快照，人工比对依据 | 否，只做追溯 |
| `data/patches/37.2-cards.json` | 完整的新卡定义，`add_cards` 数组；37.2 共 312 条，含基础新卡与时空扭曲新卡 | 是，`apply_patch.py` |
| `data/patches/37.2-pool.json` | 普通池的移除/加入 | 是，`apply_patch.py` |
| `data/patches/37.2-stats.json` | 按中文名改 tier/atk/hp/text | 是，`apply_stats_by_name.py` |
| `data/patches/37.2-timewarp.json` | 时空扭曲的 remove/add/returning/adjusted 人工比对清单 | **否**，当前没有通用应用器 |
| `data/rules/37.2.json` | 正式规则开关 | 由 `make_rules.py` 生成，验收时读取 |
| `crates/taverngym/src/content/...` | 新卡脚本、英雄、任务、饰品、黑赐实现 | 由 Rust 编译消费 |

`37.2-cards.json` 是数据层的权威输入。`gen_37_2_new_cards.py` 只生成 37.2 的基础新卡（66 随从、9 法术、若干英雄），**不包含 81 张时空扭曲卡**，不能单独拿来重建完整补丁。

## 2. 统一入口

```powershell
# 最安全：不写任何数据，只跑质量门与验收
.\upgrade.ps1 -Version 37.2 -Games 100

# 从补丁文件重建数据：写 cards.json，然后重建、生成规则、验收
.\upgrade.ps1 -Version 37.2 -ApplyData -Games 100

# 快速排查：只跑 20 局实战
.\upgrade.ps1 -Version 37.2 -Games 20
```

参数：

- `-Version`：当前只注册了 `37.2`。新增版本必须先补验收脚本，再放开 `upgrade.ps1` 里的版本守卫。
- `-ApplyData`：显式允许写 `crates/taverngym/data/cards.json`。默认关闭。
- `-SkipBuild`：跳过 `rebuild.ps1`。不能与 `-ApplyData` 同时使用，因为写完数据必须重建 Python 扩展。
- `-Games`：实战验收局数，默认 100，最小 1。

## 3. 每一步在做什么

### 3.1 数据写入（仅 `-ApplyData`）

1. `tools/apply_patch.py data/patches/37.2-cards.json`
   - 把 `add_cards` 写入 `cards.json`；已存在的 id 跳过。
   - 首次运行会备份到 `cards.patched.orig.json`。
2. `tools/apply_patch.py data/patches/37.2-pool.json`
   - 处理 `remove_from_pool` / `add_to_pool`；只改池子，不删卡定义。
3. `tools/apply_stats_by_name.py data/patches/37.2-stats.json`
   - 按中文名改 `tier/atk/hp/text_zh`；备份到 `cards.stats.bak.json`，支持 `--revert`。
4. `37.2-timewarp.json` **不自动应用**。
   - 它是 small/large 的 `remove/add/returning/adjusted` 清单，结构不是 `apply_patch` 的 schema。
   - 37.2 的时空扭曲新卡已经包含在 `37.2-cards.json` 里；回归旧卡的池子调整需要人工核对后落到 `37.2-cards.json` 或 `37.2-pool.json`，不要直接把这份清单当补丁跑。
5. 37.2 实操中发现并已修正的偏差：`深潜巨兽` 官网 37.2 是 +2 攻击（金色 +4），旧数据和旧代码仍是 +3/+6；`37.2-stats.json` 已补中英文普通/金色文案，`beasts.rs` 和两项测试同步到 +2/+4。这正是 `-ApplyData` 应该暴露的“补丁文件与已落地数据不一致”问题。

### 3.2 质量门

按顺序执行，任一步非零退出即停：

1. `cargo fmt --check`
2. `cargo clippy -j 1 -p taverngym --tests -- -D warnings`
3. `cargo test -j 1 -p taverngym --tests --no-fail-fast`

37.2 的基线：fmt/clippy PASS，全量 40 个测试目标、986 条测试全绿（`mechanics` 501 条）。

### 3.3 release 重建

`rebuild.ps1`：

- 用 `.venv\Scripts\python.exe -m pip install . --no-build-isolation --force-reinstall` 重建扩展；
- 再跑 `quick_test.py` 做一局八人自检。

环境依赖：`CARGO_HOME=E:\AI\rust2\cargo`、`RUSTUP_HOME=E:\AI\rust2\rustup`、`PATH` 前置 `E:\AI\rust2\cargo\bin`。`upgrade.ps1` 已统一设置。

### 3.4 规则生成（仅 `-ApplyData`）

`tools/make_rules.py` 用新扩展的 `default_config_json()` 生成 `data/rules/37.2.json`，并跑一局检查饰品/黑赐日志。37.2 的开关：

```json
{
  "trinkets_enabled": false,
  "lesser_trinket_turn": 0,
  "greater_trinket_turn": 999,
  "dark_gift_uses": 0,
  "timewarp_enabled": true
}
```

口径：这些开关只关**常规入口**，不关特殊英雄技能/任务。Marin、Buttons 仍可发饰品；Sire Denathrius 仍可开任务；Xavius、Tras'tath 等仍能发现黑赐词条。

### 3.5 数据验收

`verify_37_2.py` 检查：

- P372 新卡是否入库；
- 普通/金色是否成对；
- 是否入池；
- 中立随从无种族只告警，不判失败；
- 金色配对异常或未入池大于 0 时退出码为 1。

37.2 基线：总卡 4295，P372 共 144（随从 66 + 衍生 token 3 + 金色 66 + 法术 9），金色配对异常 0，未入池 0，4 张中立随从无种族告警。

### 3.6 实战验收

`verify_timewarp_games.py --games 100 --seed 1`：

- 每局正常结束，无模拟器截断；
- 每个存活玩家都进入小型/大型时空扭曲；
- 时空扭曲邀请里至少有一张“第二英雄技能”；
- 只提供已实现且有脚本的新卡；
- 81 张新增卡都能实际抽到；
- 37.2 规则下黑赐按钮关闭，小型回合开始没有常规饰品发放。

37.2 基线：100 局 PASS，102359 个动作，时空扭曲访问 1602 次，81/81 新卡覆盖，unimplemented 0，新增卡无脚本 0。

## 4. 下一版本“只换输入文件”还差什么

流水线入口已经只认 `data/patches/<版本>-*.json` 和 `data/rules/<版本>.json`，但当前代码里仍有版本硬编码，换版本时要逐项改：

1. `tools/gen_37_2_new_cards.py`
   - `OUT` 写死 `data/patches/37.2-cards.json`；
   - 卡表只覆盖基础新卡，不含时空扭曲；
   - 下一版要么扩展这个生成器，要么直接用人工/新脚本产出的完整 `-cards.json`。
2. `tools/make_rules.py`
   - `OUT` 写死 `data/rules/37.2.json`；
   - `OVERRIDES` 写死 37.2 的五个开关；
   - 下一版必须改输出路径和开关，不能直接复用。
3. `verify_37_2.py`
   - 卡 id 前缀 `P372_`、token 集合、文件名都写死。
4. `verify_timewarp_games.py`
   - `RULES = "data/rules/37.2.json"`、`MINOR_TURN/MAJOR_TURN = 6/9`、新卡前缀 `BG37_TW` 都写死。
5. `upgrade.ps1`
   - 版本守卫当前只允许 `37.2`；新增版本补完 3、4 的验收脚本后再放开。

因此“只换输入文件”目前适用于：**已经有人产出了完整 `-cards.json`、`-pool.json`、`-stats.json`，且验收脚本已支持新版本** 的情况。否则还要改上述生成器/验收器。

## 5. 回滚与留痕

- Git 回退点：`main` 在 `1c2086a`（37.0.2）；37.2 提交 `232ad52`，标签 `v37.2`。
- 数据回滚：
  - 卡定义：`cards.patched.orig.json`；
  - 数值：`cards.stats.bak.json`（`apply_stats_by_name.py --revert`）。
- 每次入口运行都会写 `logs/upgrade-<版本>-<时间戳>.log`，该目录已被 `.gitignore` 忽略。
- `run_all_tests.ps1` 是旧脚本：硬编码绝对路径、逐测试目标跑 release、写 `final_results_b.txt`；新流水线不依赖它，保留仅作历史记录。

## 6. 37.2 的实际执行顺序（复盘）

```text
官网快照 → 人工整理 37.2-cards/pool/stats/timewarp
→ apply_patch(cards) → apply_patch(pool) → apply_stats_by_name(stats)
→ cargo fmt --check → cargo clippy → cargo test
→ rebuild.ps1 → make_rules.py
→ verify_37_2.py → verify_timewarp_games.py --games 100 --seed 1
→ git add/commit → tag v37.2
```

本流水线把其中“质量门 → 重建 → 规则 → 验收”串成 `upgrade.ps1`；数据整理仍是人工/版本相关步骤，入口不假装它能自动完成。
