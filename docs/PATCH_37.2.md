# 37.2 数据层更新记录

补丁日期：2026-12-02（国服凌晨）｜官网原文：https://hs.blizzard.cn/news/24316976/index.html

## 只取「酒馆战棋更新」这一章

同一个公告页还包含乱斗模式双打、竞技场更新、外观、错误修正四块内容。
乱斗双打用的是构筑卡牌（《黑暗帝国的统治》卡包），不碰战棋卡池；竞技场与外观和战棋无关。
本目录下的数据文件只从「酒馆战棋更新 → 第15赛季：扭曲帝国」抽取，没有混入其它模式的卡。

## 一条命令跑完的数据流水线

在仓库根目录（patch-37.2 分支）依次执行：

```powershell
# 0) 回到 37.0.2 基线（可选，重跑时保证可复现）
Copy-Item crates\taverngym\data\cards.37.0.2.bak.json crates\taverngym\data\cards.json -Force

# 1) 卡池：退环境 / 回归 / 法术增删
.venv\Scripts\python.exe tools\apply_patch.py data\patches\37.2-pool.json

# 2) 新卡：66 随从（自动生成金色版）+ 9 酒馆法术
.venv\Scripts\python.exe tools\gen_37_2_new_cards.py
.venv\Scripts\python.exe tools\apply_patch.py data\patches\37.2-cards.json

# 3) 数值改动：官网「调整后回归」+「改动的随从」，按中文名匹配
.venv\Scripts\python.exe tools\apply_stats_by_name.py data\patches\37.2-stats.json

# 4) 规则开关（饰品下线、黑赐保留）→ data/rules/37.2.json
.venv\Scripts\python.exe tools\make_rules.py

# 5) 编译 + 自检（卡表已在 8192 上限内，不需要瘦身）
.\rebuild.ps1
```

`apply_patch.py` 支持 `--dry-run` / `--revert`，`prune_cards.py` 支持 `--dry-run` / `--revert`，写之前都会留备份。

## 卡表容量：扩到 8192，旧卡一张不删

CardId 是 u16，高位是「同卡多实例」标记，原来的布局只留了 12 位给卡表（4096 条）。
37.0.2 已有 3983 条，37.2 新增 141 条后 4124 条，编译直接 panic：
`card table exceeds the reviewed CardId instance layout`。

处理方式是把实例位从 4 位缩到 3 位（16 个实例 → 8 个），卡表位从 12 位扩到 13 位（8192 条）：

- `INSTANCE_MASK = 0xe000`，`BASE_MASK = 0x1fff`
- `COPY` 仍然是 0x8000（第 2 个实例），前 4096 条卡的编号不变
- 实例编码：`mark = ((ordinal & 1) << 2) | (ordinal >> 1)`，解码反过来

按每个赛季新增约 150 条算，8192 条能撑二十多个赛季，不需要为了容量删任何旧卡。
（中途试过用 `tools/prune_cards.py` 删「不可达且无人引用」的旧定义把表压回 4096，
结果删掉了 450 张旧赛季的战棋卡，已经全部还原；这个脚本现在只在卡表真涨到 8192 附近时当应急手段。）

## 数值改动（37.2-stats.json，26 张）

「经过调整后的回归随从」和「改动的随从」两节里给出的新数值，按中文名匹配到现有 id，
普通版改 tier/atk/hp（部分同时更新描述），金色版按两倍属性、同梯级同步：

| 卡 | 改动 |
| --- | --- |
| 巨大的金刚鹦鹉 | 等级4 5/4 → 等级3 4/3 |
| 影舞者 | 等级5 5/3 → 等级4 4/3 |
| 梦境审判官 | 等级6 6/6 → 等级5 5/5 |
| 废铁枪骑士 | 等级6 8/7 → 等级5 5/5 |
| 邪火咒龙 | 等级5 6/5 → 等级6 8/7 |
| 巨狼戈德林 | 等级5 7/7 → 等级6 5/5 |
| 老迈的船长 | 等级2 2/3 → 等级6 6/6 |
| 掠夺大师钩牙 | 5/5 → 8/8 |
| 提克迪奥斯 | 等级5 4/4 → 等级6 4/8 |
| 深潜巨兽 | 3/9 → 3/8 |
| 恶魔干扰者 | 4/7 → 5/8 |
| 虚空幼龙 | 4/8 → 4/12 |
| 佩吉·斯特迪伯 / 气泡枪手 | 各 +1 生命 |
| 吵吵模组 | 等级3 → 等级2 |
| 浅鳍秘法师 | 等级3 4/4 → 等级2 3/3 |
| 冲浪的希尔梵 | 等级2 1/2 → 等级3 2/4 |
| 新锐植物学家 | 等级2 3/4 → 等级3 4/5 |
| 救援机器人 | 等级3 2/1 → 等级4 4/1 |
| 神圣火花机器人 | 等级5 4/2 → 等级4 4/1 |
| 高效机师 / 生火专家 / 温和的灯神 / 雷鸣憎恶 / 古墓捣蛋鬼 | 梯级调整 + 新描述 |

另外「经过调整后的回归随从」有 16 张此前不在池里（巨大的金刚鹦鹉、影舞者、梦境审判官、
高效机师、虚空幼龙、生火专家、温和的灯神、神圣火花机器人、废铁枪骑士、原始鱼人画家、
佩吉·斯特迪伯、老迈的船长、雷鸣憎恶、古墓捣蛋鬼、螳螂妖女皇、魔刃豹），已补进 `37.2-pool.json`。

缺一条：**翡翠始祖雏龙**官网有，但 37.0.2 卡库里没有同名条目（可能中文译名或 dbf 尚未进库），
暂列在 `37.2-stats.json` 的 `missing_in_carddb` 里，等 upstream 数据出来再补。

## 已下线的系统（data/rules/37.2.json）

第15赛季饰品、黑赐和任务整套退出常规入口，时空扭曲返场；特殊英雄技能仍可打开这些系统。`tools/make_rules.py` 生成一份完整配置（基于默认值只改这几项）：

```json
{"trinkets_enabled": false, "lesser_trinket_turn": 0, "greater_trinket_turn": 999, "dark_gift_uses": 0, "timewarp_enabled": true}
```

- `trinkets_enabled = false`：只关闭常规 Lesser/Greater 饰品回合；Marin/Buttons 英雄技能、任务奖励等显式效果仍会发放
- `lesser_trinket_turn = 0`、`greater_trinket_turn = 999`：保留的双保险，普通发放回合永不成立
- `dark_gift_uses = 0`：黑赐按钮整套下线，`can_dark_gift` 恒为 false；Xavius、Tras'tath 这类发现黑赐随从的英雄技能不受影响
- `timewarp_enabled = true`：时空扭曲酒馆返场

用法：`Game(seed=1, config_json=open('data/rules/37.2.json').read())`。
实测一局八人：常规饰品回合和黑赐按钮相关日志 0 行；英雄技能仍可正常发饰品/发现黑赐。

## 旧赛季的卡还在不在

卡定义留在 `cards.json`（4295 条，一张没删），但**不在 `pools` 里就永远不会被抽到**。
现在 `pools` 里只有 245 张普通随从 + 72 张法术 + 116 英雄（饰品池条目还留着，但发放被上面配置关掉）。
旧饰品/老法术/老英雄技能的卡只是数据留档，用来做衍生卡或以后回归，不会出现在 37.2 的对局里。

## 新卡未实现的标记

官网只给文字，没有 card id，也没有脚本。ContentMode::Implemented 原本按「有脚本 或 文字为空 或 文字只有关键词」判断，
新卡文字为空就会被当白板塞进商店，比不放更糟。

所以给 cards.json 加了一个标记 `unimplemented: true`：
cards.rs 读出该字段，script.rs::implemented() 见到它直接返回 false。
生成器自动判定：把圣盾/嘲讽/复生/风怒/烈毒/战吼/亡语/进击/复仇这些引擎已实现的关键词剥掉后还有剩余文字，就标 true。

实测（3 个种子、8 人局）：

| 模式 | 商店采样条目 | P372 新卡出现 |
| --- | --- | --- |
| Implemented（默认） | 2048 | 0 次 |
| AllVanilla | 3166 | 963 次 |

也就是说：默认模式下是「37.2 的卡池 + 37.0.2 的行为」，不会出现只会站着不触发效果的新卡；
要让新卡真正生效，需要写行为层脚本（content/patch_37_2.rs 一类）。

## 37.2 新卡脚本进度（66 张随从 + 3 张法术）

66 张新随从已全部生效：原先的 3 张（热火舞者、强韧地狱犬、海啸冲浪者）+ A 类 12 张 + B 类 26 张 + C 类使命 10 张 + C 类全局 5 张 + 神明 2 张 + 手牌/弃牌 5 张 + 商店/战斗 3 张。A 类脚本在 `src/content/p372_minions.rs`，B 类在 `src/content/p372_b_minions.rs`，使命在 `src/content/p372_missions.rs`，其余在 `p372_globals.rs`、`p372_gods.rs`、`p372_hand.rs`、`p372_shop_combat.rs`。

C 类使命 10 张（`M01`、`M04`、`M06`、`M08`、`M27`、`M31`、`M34`、`M37`、`M42`、`M56`）用 `Minion::counter` 存进度、完成后置 -1；`M08` 直接累加已有点 `PlayerStats::undead_atk`，`M56` 累加 `gem_atk/gem_hp`。战斗内召唤不能触发 `M42` 的永久 +2/+1，否则会把战斗状态写回常驻棋盘——`persistence::combat_never_leaks_into_persistent_boards` 曾因此挂过，现已在 `m42_full_board` 加 `c.combat` 守卫。

B 类新增了 `Event::KeywordGained`（永久/临时关键词都触发，供沙漠决斗者、飘荡灯神、虚触大地祭司使用）、`TargetSpec::HandMinion`、`PlayerStats` 的 `battlecry_discount` / `minions_since_spell_reward` / `dragon_storm`，并补了 `P372_M61t` 猿猴、`P372_M62t` 触手两个衍生 token；`P372_S02` 巨龙风暴和 `BG33_817` 圣洁庇护也补了法术脚本。

“成长软泥怪” `P372_M38t` 是 T1 2/1 畸变怪衍生 token，不进商店、没有金卡，所以不会三连。弃掉时给全场随从和神明 +2/+1，并让之后每张的弃牌效果递增；弃牌结算在 `content::on_discard`。

固定酒馆价格不再借用卡面的 `cost`（那是炉石法力值，很多老随从都非 0）。`CardDef` 新增 `shop_price: Option<i32>`，
只有 `P372_M10`/`_G` 写了 `shop_price=2`，`ShopSlot::new` 只认这个字段。

A 类 12 张、B 类 26 张、C 类使命 10 张、C 类全局 5 张、神明 2 张、手牌/弃牌 5 张、商店/战斗 3 张已全部收尾；**66 张新随从（普通+金色）实现完毕，P372 未实现记录为 0**。

剩余三张法术在 `src/content/p372_spells.rs`：`P372_S03` 直接加 `beast_atk/beast_hp`；`P372_S08` 用 `random_spell` 连抽两个并用 `cast_spell` 以选中随从为目标；`P372_S09` 把 `BG28_300` 的亡语塞进目标的 `gained_dr`，目标限定 `TargetSpec::FriendlyRace(Races::UNDEAD)`。

全局 5 张（`M17`、`M33`、`M40`、`M44`、`M49`）在 `src/content/p372_globals.rs`；`M40` 的属性在 `engine::bonus_of` 按 `PlayerStats::hero_damage_taken` 计算，英雄受伤与回退时同步维护该计数。

## 当前数据状态

| 项 | 数值 |
| --- | --- |
| 卡表总数 | 4295（37.0.2 的 3983 + 37.2 补丁 312，其中 162 张为时空扭曲新增卡的普通/金色定义） |
| 随从池 | 245 张普通随从（金色不在池里） |
| 法术池条目 | 72 |
| 英雄 | 118 |
| 饰品 / 时空扭曲 / 7 星 | 234 / 253 / 12 |
| 退环境 | 随从 108、法术 9（已全部从池里移除） |
| 回归 | 随从 39（23 张原样 + 16 张「调整后回归」）、法术 2 |
| 数值改动 | 26 张（含 5 张仅梯级/描述改动） |
| 新卡 | 随从 66 + 金色 66 + 法术 9 + 3 个衍生 token = 144（普通卡入池、金色与 token 只在卡表里） |

工程坑：`add_to_pool` 与生成器一开始把金色卡也塞进了 `pools`，池里出现 `BG19_010_G` 这类条目，`t03`（每个池随从都要能解析到金色）直接挂，还会浪费池内份数。已改为「只有普通卡进池」，现在池里 245 张全普通版。

## 坚韧已实现

- `Kw::RUGGED = 1 << 12`（`types.rs`，`NAMES` 追加 `"RUGGED"`，卡表 `keywords` 写 `RUGGED` 即可）
- `Ctx::damage_from_attack(source, target, amount)`（`engine.rs`）：目标有坚韧时 `(amount + 1) / 2`，向上取整
- `combat.rs` 三处改成 `damage_from_attack`：攻击者打防守方、顺劈溅射、防守方反击
- 法术、亡语、光环等直接走 `damage` 的伤害不受影响
- 生成器关键词映射加了 `("坚韧", "RUGGED")`，所以「强韧地狱犬」1/4 这种纯关键词卡现在算“已实现”，会正常进 `Implemented` 模式的商店（实测出现 81 次）

测试：`crates/taverngym/tests/rugged.rs`，3 条全过（7 点攻击只吃 4、5 点吃 3、普通卡照常吃满、`damage` 不减半）。

## 元素祈咒已实现

4 张酒馆法术写成同一个模板（`crates/taverngym/src/content/patch_37_2.rs`）：先 `spell_buff` 加属性（含酒馆法术加值），再看目标是否 `m.is(Races::ELEMENTAL)`，是就走 `Ctx::give_kw_temp` 给临时关键词；目标规格是 `TargetSpec::FriendlyOrTavern`（和别的酒馆法术一致）。

| id | 卡 | 数值 | 临时关键词 |
| --- | --- | --- | --- |
| P372_S05 | 土之祈咒 | +3/+3 | 嘲讽 |
| P372_S06 | 火之祈咒 | +4/+4 | 复生 |
| P372_S04 | 气之祈咒 | +5/+5 | 风怒 |
| P372_S07 | 水之祈咒 | +6/+6 | 圣盾 |

- 注册在 `content/mod.rs` 的 `all_scripts()` 里（`v.extend(patch_37_2::scripts())`）
- 生成器加了 `SCRIBED_SPELLS = {1,4,5,6,7}`、`SCRIBED_MINIONS = {16,59}`，这些卡不再标 `unimplemented`；`cards.json` 里同步清掉了标记
- 临时关键词由 `flow::expire_temp` 在拥有者下回合开始时清掉，属性永久

祈咒链路补完（同一个文件）：

- 「号令元素」P372_S01：一次 `give_card` 4 张祈咒；手牌满时按引擎既有规则溢出烧掉（和真实对局一致，没做额外保护）
- 「热火舞者」P372_M16（4/4）：战吼 + 亡语各 `random_incantation` 一次
- 「海啸冲浪者」P372_M59（3/3）：`end_of_turn` 一次
- 随机抽取用 `c.g.rng.pick(&INCANTATIONS)`，4 张等概率；金色版走同一脚本

测试：`crates/taverngym/tests/incantations.rs`，10 条全过（属性+临时关键词、非元素只加属性、水火气对应圣盾/风怒、跨回合关键词消失、号令元素给满 4 张、战吼给 1 张、亡语给 1 张、回合结束给 1 张、5 张法术都在法术池、7 张相关卡都算已实现）。

### 上线时踩的两个坑

1. 新法术的 `kind` 必须是 `"tavern_spell"`。写成 `"spell"` 时 `flow.rs` 组 `spell_universe` 的 `c.kind == CardKind::TavernSpell` 会把它全部滤掉，商店永远刷不出来（9 张新法术一开始全踩了）。生成器和卡表都改过后，`spell_universe` 里 5 张法术齐全（Rust 测试断言）。
2. Python 端 `state_json` 里的 `card` 是 **0 起的卡 id**，而 `t.card_info(i)` 收的是 **1 起的序号**（内部 `CardId(i - 1)`），必须写 `card_info(idx + 1)`。写 `card_info(idx)` 会整体错一张，症状是「未实现的卡出现在商店里」——其实看到的是隔壁那张。12 局重新采样：气 218、土 329、火 153、号令元素 38、水 87；热火舞者 524（金 310）、海啸冲浪者 776（金 459）。

测试扩到 9 条（新增：号令元素给满 4 张、战吼给 1 张、亡语给 1 张、回合结束给 1 张、7 张相关卡都算已实现）。

## 新英雄已实现

两张英雄卡 + 技能卡都在 `tools/gen_37_2_new_cards.py` 的 `HEROES` 里生成（`BG37_HERO_100`/`100p`、`BG37_HERO_101`/`101p`，官网没给 card id，自造）。护甲官网没写，统一设 0（`armor` 字段改一下就能调）。

**大头目梵妮莎——战术利刃（2 费，发现）**
- `hero_power` 脚本在 `content/patch_37_2.rs`：`tier = 1 + 本回合已购买随从数`，夹到 1..6，然后 `discover_minion(3 选 1)`
- 为此给 `PlayerStats` 加了 `minions_bought_turn`（`state.rs`），在 `flow.rs` 回合开始清零、`recruit.rs` 买随从时 +1。这张是通用字段，以后“本回合每买一个随从”的卡直接可用

**伊特努丝——永恒黎明（被动）**
- 第一回合：`gold = 0` + `skipping = true`（复用跳回合机制，和 Faelin 一样），然后 `timewarp::open(major = true)` 打开大型时空扭曲
- 在那买的牌：`timewarp.rs` 的 `bought_inner` 加了一条 `content::hold_for_hero`，把刚进手的牌 `held` 住、`held_gold = 45 - 本局已花铸币`；引擎原有的 `release_ready_held`（每次花铸币、升级、回合开始都会调用）会自动扣减，扣到 0 解锁
- 技能计数器显示「还剩 N 枚」，每回合开始刷新
- 注意：`held_gold` 是按“本局累计已花”折算的剩余量，所以多张牌是同一个解锁点（花满 45 枚一起解锁），和官方描述一致

测试：`crates/taverngym/tests/heroes_372.rs`，6 条全过（1 本发现、买 2 个升到 3 本、第一回合跳过+开大型时空扭曲、买的牌锁到 45 枚、别的英雄不锁、两个英雄都能进英雄选择）。

## 测试现状（37.2 数据落地后）

全量 40 个测试目标（39 个集成测试 + lib 单元测试）逐个跑完：**全绿，0 失败，0 忽略**（984 条用例通过；其中集成测试 969 条，`mechanics` 499 条，`tw372_*` 50 条）。
24 条 37.0.2 写死的旧期望已统一改成「从卡表读当前值」：

- `mechanics.rs`（443 过）：攻防/等级基数改成 `base(id)`（`db().get` 的 atk/hp）再加机制常量；退池卡（`BG36_345`、`BGS_040`、`BG36_371`）做夹具的测试改成从 `g.universe` 动态选池内卡；`patch_37_0_2_data_and_defaults` 改成池结构断言（>200 张、等级 1..7），不再绑定具体卡；盲盒/阮大师这类候选池缩小的用例改成「有候选才校验、至少有一个种子给出选择」。
- `s_tier_engines.rs`（27 过）：巴尔琳达、火花钳、多面辅助无人机全部按 `base()` 重算。
- `shown_minions_a.rs`（11 过）：顺带修了 `BG35_602` 中文描述与英文不同步（+2 → +3，金色 +6），`cards.json` 已改。
- `tw_beasts.rs`（12 过）：野猪第三条命的金色野兽用例原来挂，根因是 37.2 回归的 1 级野兽（雄斑虎 `BG_CFM_315`、魔刃豹 `BG26_800`）只被补进了 `pools`，但 `text` 非空又没有脚本，`implemented()` 判为未实现，于是被排除在 `universe` 之外——1 级酒馆里 `random_minion(tier <= 1 && BEAST)` 自然拿不到野兽。给雄斑虎补战吼召唤雌斑虎、给魔刃豹补亡语召唤两只豹宝宝（金色四只 0/1）后，用例在 1 级酒馆正常通过，`ignore` 已去掉。教训：回归卡进池不等于可用，`add_to_pool` 之后还要确认它有脚本或只含关键词。

黑暗赠礼已确认：第15赛季整套下线，`37.2.json` 写 `dark_gift_uses: 0`，`can_dark_gift` 恒为 false，按钮不再出现。旧的槽位规则（第 6 回合起两个选项是场上最多类型）仍保留在引擎里供旧版本配置使用，但 37.2 不会走到。

这一批现在不影响训练/对局：`quick_test.py`、`verify_heroes_372.py`、`verify_37_2.py` 都过。

## 回归卡脚本审计

37.2 的 `37.2-pool.json` 往普通池加了 40 张随从，逐张查过 `implemented()`，现在全部能真正出现在酒馆里；审计文件 `data/patches/37.2-returning-audit.json` 的 39 条均为 `implemented`，`unimplemented` 已清空。

- 普通回归 25 张：翡翠始祖雏龙、雄斑虎、下水道老鼠、暗膘爵士乐手、刺头吹笛人、护猪牧人、赤牙荆棘培育师、刺背恶霸、三只小野猪、温和的灯神、报废废铁回收机、自动装配机、深水酋长、神圣火花机器人、影舞者、冬拥食尸鬼、生火专家、鳛芙的学徒、虚空幼龙、海礁探险者、坎格尔的学徒、废铁枪骑士、偏折机器人、火铸唤魔师、雷鸣憎恶。
- 调整回归 9 张：魔刃豹（金色改为四只 0/1）、螳螂妖女皇（改为按类型 +5/+5 和一个随机额外关键词）、巨大的金刚鹦鹉、高效机师、原始鱼人画家、佩吉·斯特迪伯、老迈的船长、混响幼龙、大地之歌萨满祭司。
- 新脚本集中在 `src/content/returning_37_2.rs`；雄斑虎和魔刃豹在 `beasts.rs`。

最后三张已补齐：

- 废铁残械 `BG29_503`：战吼目标 `TargetSpec::FriendlyRace(MECH)`，用 `offer_targeted_transform` 把“选目标”和“发现”串起来；`after_discover` 新增 `BG29_503` 分支，取走发现项后 `magnetize_onto` 到目标。金色 `me.g() == 2` 连开两个发现菜单，测试确认吸附两张。
- 星元自动机 `BG_TTN_401`：`Ctx::summon` 插入后给该实例 `counter += 1`，同时 `PlayerStats.automata_summed` 累加；`engine::bonus_of` 按 `(automata_summed - m.counter).max(0)` 计算 +3/+2（金色翻倍）。手牌/酒馆/战场统一走 `adopt_bonuses` 重算。
- 虚空幼犬训练师 `BG35_152`：`PlayerStats.tavern_low_atk/tavern_low_hp` 记录本局永久增益，`permanent_tavern_aura` 只对 `tier <= 3` 叠加；战吼同时用 `buff_tavern_tier(..., 3)` 立即强化当前酒馆里的低星随从（金色 +6/+6）。

定向测试：`bg29_503_discovers_a_mech_and_magnetizes_it_to_the_chosen_mech`、`bg29_503_golden_discovers_two_mechs`、`bg_ttn_401_counts_other_automatons_game_wide`、`bg35_152_buffs_low_tier_tavern_minions_this_game`，以及 50 条 `tw372_*` 时空卡脚本测试。`mechanics` 现在 499 条通过，debug 全量 984 条通过。

新增回归测试 `tests/audit_impl.rs`：普通池里每张随从必须“有脚本”或“显式 unimplemented”，否则测试失败，防止下一版再把卡悄悄加进池却不可用。

## 时空扭曲酒馆（第 9 步，已完成；2026-12-01 流水线复验）

官方 37.2 的时空扭曲差异已拆成 `data/patches/37.2-timewarp.json`：

- 小型：移除 8 张、新增 37 张、回归 48 张、数值/文本调整 12 张。
- 大型：移除 16 张、新增 44 张、回归 53 张、数值/文本调整 11 张。

已完成第一步：对现有卡应用退池与回归——小型 8 张、大型 16 张移出 `timewarp` 池；回归的 48 + 53 张重新加回 `timewarp` 池；普通/金色成对处理，`pool_is_conserved` 通过。

已完成第二步：81 张新增卡已建普通/金色定义（小型 `BG37_TW_S001..S037`，大型 `BG37_TW_L001..L044`），共 162 条写入 `cards.json` 与 `37.2-cards.json`。费用、攻击/生命、官方中文文本、静态关键词已落表；种族按同名基础卡回填。

已完成第三步：81 / 81 张新增卡全部补了效果脚本并清掉 `unimplemented`，脚本集中在 `src/content/tw372_new.rs`（小型 `S001`–`S037`、大型 `L001`–`L044`）。第五批 `S001`–`S005` 五张“X 之力”卡面写“购买时施放”，脚本统一挂 `CAST_ON_BUY`，按卡 ID 映射到 `藏品增生`（`BG32_HERO_002p`）、`双倍速`（`BG34_HERO_002p`）、`平行时间线`（`BG34_HERO_000p`）、`好运当投`（`BG28_HERO_400p`）、`克隆展览`（`BG31_HERO_005p`），写入第二英雄技能槽；同时处理了替换“风暴之力”槽位和金色副本。

已完成第四步：23 张调整卡的数据、文本、脚本与断言逐张对齐。费用/身材类（`Power of George/Guff`、`Busker`、`Devourer`、`Caretaker`、`Lil' Quilboar`、`Goldrinn`、`Rewinder`、`Saurolisk` 等）先改表；行为类同步改脚本——`Geomancer` 两块宝石且宝石额外 +2/+2、`Hyena` +2/+3、`Lubber` 酒馆法术额外 +2/+2、`Painter` 每张 3 星及以下 +1/+1、`Prismscale` 两次艾泽里特、`Sensei` 对相邻机械施放维修作业、`Collector` 有其他金色即给圣盾、`Imp-filtrator` 7 费阈值且金卡 +6/+6。`mechanics` 新增专项断言后共 501 条。

已完成第五步（本轮验收）：
1. 修 `experimental_rules` 的回合开始用例：旧夹具 `BG34_PreMadeChamp_076` 已从被动回合开始改成 `Activate(0)`，改用 `BG34_Giant_333` 并断言其计数器只加 1。
2. `Painter` 金卡文本与显示统一为 +2/+2 基础、每张低星卡 +2/+2（`shown` 用 `g + counter`），`shown` 与 `shown_timewarp` 恢复一致。
3. `cargo test -j 1 -p taverngym --tests --no-fail-fast`：40 个目标、986 条全绿。
4. `rebuild.ps1`（release，LTO 关闭、16 codegen units）通过，八人一局 1182 动作、20.0 ms。
5. `verify_37_2.py` 通过：总卡 4295，P372 144 条，金色配对异常 0，未入池 0。
6. 新增 `verify_timewarp_games.py` 跑正式规则八人局：100 局、102359 个动作（流水线复验口径）；日志访问时空扭曲 1602 次，覆盖全部存活玩家；81/81 新增卡被实际抽到；unimplemented 0、新增卡无脚本 0；黑赐按钮 0 次可用、常规饰品回合 0 次、英雄技能/任务发饰品 33 次。
7. 2026-12-01 流水线复验时发现 `深潜巨兽` 旧数据仍为 +3/+6，与官网 37.2 的 +2/+4 不符；已同步 `beasts.rs`、`cards.json`、`37.2-stats.json` 与两项测试，复跑 `upgrade.ps1 -ApplyData` 100 局 PASS。

按用户口径修正规则：
- 第15赛季黑赐整套下线：`dark_gift_uses: 0`，按钮不可用；但 Xavius、Tras'tath 这类“发现带黑赐词条的随从”的英雄技能不受影响，仍会正常生成带黑赐的发现项。
- 饰品版本关闭只停常规 Lesser/Greater 回合：`trinkets_enabled: false` 只挡调度器；Marin / Buttons 英雄技能、任务奖励等显式 `offer_trinkets` 仍可发饰品。
- 任务版本退出只停普通回合任务入口；Sire Denathrius 的初始任务选择、由任务/奖励产生的后续流程仍照常运行。
- 新增 `patch_37_2_keeps_dark_gift_hero_discover` 断言 Xavius 黑赐发现仍有效；`patch_37_2_special_hero_powers_still_open_retired_systems` 断言 Denathrius 任务、Marin 小型饰品、Buttons 大型饰品都能照常打开；`patch_37_2_turns_the_dark_gift_button_off` 同时断言黑赐按钮关闭、常规饰品回合不入队、显式饰品发放仍可用。

已完成第六步（2026-12-01，按官网补齐三个已知降级点）：
- `S035` 暮光拦截者：改为先入手牌、再触发该多彩幼龙战吼；金色循环两次，满场也能触发。五张多彩幼龙战吼均为非指向性，因此不再依赖召唤到场上。
- `S026` 清理机器人：金色改为生成 2 张磁力卫星；`sell_minion` 改为保存并恢复外层 `last_sold` 快照，嵌套出售不再把外层快照清空。
- `L017` 亮盾守卫：新增 `ShieldPrevented` 事件，每次圣盾挡住伤害都发一次，金色按两倍伤害加攻；`ShieldLost` 仍只在破盾时发，旧监听者不受影响。多段护盾按每段分别计数。
- 补了 5 条回归测试：满场战吼、金色双龙、金色双卫星、金色双倍加攻、多段护盾逐段加攻。全量 40 个目标、991 条测试全绿，`mechanics` 506 条；`upgrade.ps1 -Version 37.2 -Games 100` 复验 PASS：100 局、102359 动作、81/81 新卡覆盖、unimplemented 0。
