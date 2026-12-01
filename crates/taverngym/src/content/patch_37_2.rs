//! 37.2 新卡脚本：元素祈咒（土 / 火 / 气 / 水）与号令元素。
//!
//! 祈咒是酒馆法术：给一个随从加属性，目标若是元素，再额外获得直到下回合的关键词。
//! 关键词走 `Ctx::give_kw_temp`，在拥有者下个回合开始时由 `flow::start_turn` 清掉。

use super::*;

const ANY: TargetSpec = TargetSpec::FriendlyOrTavern;

fn incantation(c: &mut Ctx, me: Me, t: EntityId, atk: i32, hp: i32, kw: Kw) {
    spell_buff(c, me, t, atk, hp);
    if c.minion(t).is_some_and(|m| m.is(Races::ELEMENTAL)) {
        c.give_kw_temp(t, kw);
    }
}

fn earth(c: &mut Ctx, me: Me, t: EntityId) {
    incantation(c, me, t, 3, 3, Kw::TAUNT);
}

fn fire(c: &mut Ctx, me: Me, t: EntityId) {
    incantation(c, me, t, 4, 4, Kw::REBORN);
}

fn air(c: &mut Ctx, me: Me, t: EntityId) {
    incantation(c, me, t, 5, 5, Kw::WINDFURY);
}

fn water(c: &mut Ctx, me: Me, t: EntityId) {
    incantation(c, me, t, 6, 6, Kw::DIVINE_SHIELD);
}

fn tsp(spec: TargetSpec, f: crate::script::FxT) -> Script {
    Script {
        spell: Some(f),
        spell_target: spec,
        ..E
    }
}

fn sp(f: crate::script::FxT) -> Script {
    Script {
        spell: Some(f),
        ..E
    }
}

/// 4 张祈咒的 id；「随机获取一张元素祈咒」从这里抽。
const INCANTATIONS: [&str; 4] = ["P372_S04", "P372_S05", "P372_S06", "P372_S07"];

fn random_incantation(c: &mut Ctx, side: Side) {
    if let Some(id) = c.g.rng.pick(&INCANTATIONS).copied() {
        c.give_card(side, cid(id));
    }
}

/// 号令元素：获取全部 4 张元素祈咒。手牌塞不下时按引擎规则溢出即烧掉。
fn command_the_elementals(c: &mut Ctx, me: Me, _t: EntityId) {
    for id in INCANTATIONS {
        c.give_card(me.side, cid(id));
    }
}

/// 2026-11-30 37.2 两名新英雄。
///
/// 梵妮莎（战术利刃，2 费）：发现一个等级 1 的随从，本回合每买过一个随从就升一级。
fn vanessa(c: &mut Ctx, me: Me, _t: EntityId) {
    let bought = c
        .player(me.side)
        .map(|p| p.stats.minions_bought_turn)
        .unwrap_or(0);
    let tier = (1 + bought).clamp(1, 6) as u8;
    c.discover_minion(me.side, me.card, 3, |d| d.tier == tier);
}

/// 伊特努丝（永恒黎明）：跳过第一回合（没有铸币），改为打开大型时空扭曲；
/// 在那里买的牌由 `hold_for_hero` 锁到本局累计花掉 45 枚铸币。计数器显示剩余额度。
fn ithunus(c: &mut Ctx, me: Me) {
    const GOAL: i32 = 45;
    if c.g.turn == 1 {
        if let Some(p) = c.player(me.side) {
            p.gold = 0;
            p.skipping = true;
        }
        crate::content::timewarp::open(c, me.side, true);
    }
    let spent = c
        .player(me.side)
        .map(|p| p.stats.gold_spent_total)
        .unwrap_or(0);
    if let Some(h) = c.power_mut(me.side, me.card) {
        h.counter = (GOAL - spent).max(0);
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        ("P372_S01", sp(command_the_elementals)),
        ("P372_S04", tsp(ANY, air)),
        ("P372_S05", tsp(ANY, earth)),
        ("P372_S06", tsp(ANY, fire)),
        ("P372_S07", tsp(ANY, water)),
        // 热火舞者（4/4）：战吼、亡语 随机获取一张元素祈咒。
        (
            "P372_M16",
            Script {
                battlecry: Some(|c, me, _t| random_incantation(c, me.side)),
                deathrattle: Some(|c, me| random_incantation(c, me.side)),
                ..E
            },
        ),
        // 海啸冲浪者（3/3）：在你的回合结束时，随机获取一张元素祈咒。
        (
            "P372_M59",
            Script {
                end_of_turn: Some(|c, me| random_incantation(c, me.side)),
                ..E
            },
        ),
        // 大头目梵妮莎——战术利刃（2 费）：发现一个随从，本回合每买一个随从升一级。
        (
            "BG37_HERO_101p",
            Script {
                hero_power: Some(vanessa),
                shown: Some(|c, sh| {
                    let bought = c
                        .player_ref(sh.side)
                        .map(|p| p.stats.minions_bought_turn)
                        .unwrap_or(0);
                    vec![(1 + bought).clamp(1, 6)]
                }),
                ..E
            },
        ),
        // 伊特努丝——永恒黎明（被动）：跳第一回合，去大型时空扭曲，买的牌锁到花掉 45 枚。
        (
            "BG37_HERO_100p",
            Script {
                flags: flag::PASSIVE,
                hero_power_uses: 0,
                start_of_turn: Some(ithunus),
                shown: Some(|c, sh| {
                    let left = c.power_counter(sh.side, sh.card).max(0);
                    // Before the first start-of-turn hook runs the counter is still 0; the
                    // printed "45 Gold left!" is the right thing to show then.
                    let left = if left == 0 && c.g.turn <= 1 { 45 } else { left };
                    vec![45, left]
                }),
                ..E
            },
        ),
    ]
}
