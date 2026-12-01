//! 37.2 回归 / 调整回归随从的脚本。
//!
//! 官方名单里“进池”不等于“可用”：卡表 `pools` 只决定抽卡池，`implemented()` 还要求
//! 有脚本（或文本只剩关键词）。这里逐张补齐 37.2 回归卡的脚本；确实做不了的卡在
//! `data/patches/37.2-returning-audit.json` 里显式标 `unimplemented`。

use super::*;
use crate::script::{Hook, minion_has};

/// 随机给 `side` 一张符合 `f` 的池内随从牌。
fn random_card_to_hand(c: &mut Ctx, side: Side, f: impl Fn(&crate::cards::CardDef) -> bool) {
    if let Some(card) = c.random_minion(f) {
        c.give_card(side, card);
    }
}

/// 给 `side` 的每个友方随从各打 `n` 张鲜血宝石。
fn gems_on_all(c: &mut Ctx, side: Side, n: i32) {
    let board = c.friendly(side);
    for eid in board {
        gems_on(c, side, eid, n);
    }
}

fn give_gem(c: &mut Ctx, me: Me, id: &str) {
    for _ in 0..me.g() {
        c.give_card(me.side, cid(id));
    }
}

fn give_spell(c: &mut Ctx, me: Me, id: &str) {
    for _ in 0..me.g() {
        c.give_card(me.side, cid(id));
    }
}

fn buff_race(c: &mut Ctx, side: Side, races: Races, a: i32, h: i32) {
    let board = c.friendly_where(side, |m| m.is(races));
    for eid in board {
        if c.combat {
            c.buff(eid, a, h);
        } else {
            c.buff_perm(side, eid, a, h);
        }
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // 暗膘爵士乐手：战吼，本局鲜血宝石额外 +1 生命（金色 +2）。
        (
            "BG26_159",
            Script {
                battlecry: Some(|c, me, _| gem_bonus(c, me.side, 0, me.g())),
                ..E
            },
        ),
        // 刺头吹笛人：亡语，本局鲜血宝石额外 +1 攻击（金色 +2）。
        (
            "BG26_160",
            Script {
                deathrattle: Some(|c, me| gem_bonus(c, me.side, me.g(), 0)),
                ..E
            },
        ),
        // 护猪牧人：战吼获取一张能让野猪人获得圣盾的鲜血宝石。
        (
            "BG33_888",
            Script {
                battlecry: Some(|c, me, _| give_gem(c, me, "BG20_GEM_DivineShield")),
                ..E
            },
        ),
        // 赤牙荆棘培育师：回合结束获取一张能让野猪人获得复生的鲜血宝石。
        (
            "BG35_433",
            Script {
                end_of_turn: Some(|c, me| give_gem(c, me, "BG20_GEM_Reborn")),
                ..E
            },
        ),
        // 刺背恶霸：亡语获取一张能让野猪人获得嘲讽的鲜血宝石。
        (
            "BG35_432",
            Script {
                deathrattle: Some(|c, me| give_gem(c, me, "BG20_GEM_Taunt")),
                ..E
            },
        ),
        // 三只小野猪：亡语，本随从对你的所有野猪人各使用 3（金色 6）张鲜血宝石。
        (
            "BG26_867",
            Script {
                deathrattle: Some(|c, me| {
                    let board = c.friendly_where(me.side, |m| m.is(Races::QUILBOAR));
                    for eid in board {
                        gems_on(c, me.side, eid, 3 * me.g());
                    }
                }),
                ..E
            },
        ),
        // 温和的灯神：亡语随机获取一张元素牌。
        (
            "BGS_121",
            Script {
                deathrattle: Some(|c, me| {
                    for _ in 0..me.g() {
                        random_card_to_hand(c, me.side, |d| d.races.intersects(Races::ELEMENTAL));
                    }
                }),
                ..E
            },
        ),
        // 报废废铁回收机：亡语随机获取 1（金色 2）张磁力机械牌。
        (
            "BG26_148",
            Script {
                deathrattle: Some(|c, me| {
                    for _ in 0..me.g() {
                        random_card_to_hand(c, me.side, |d| {
                            d.races.intersects(Races::MECH) && d.mech.has(Mech::MAGNETIC)
                        });
                    }
                }),
                ..E
            },
        ),
        // 自动装配机：磁力；亡语召唤一个星元自动机（金色召唤金色的）。
        (
            "BG32_172",
            Script {
                deathrattle: Some(|c, me| {
                    let token = if me.golden {
                        "BG_TTN_401_G"
                    } else {
                        "BG_TTN_401"
                    };
                    c.summon_card(me.side, me.pos, cid(token), 1);
                }),
                ..E
            },
        ),
        // 深水酋长：战吼和亡语各获取一张深水族群（金色 2 张）。
        (
            "BG35_143",
            Script {
                battlecry: Some(|c, me, _| give_spell(c, me, "BG35_149")),
                deathrattle: Some(|c, me| give_spell(c, me, "BG35_149")),
                ..E
            },
        ),
        // 神圣火花机器人：亡语获取圣洁庇护。
        (
            "BG33_809",
            Script {
                deathrattle: Some(|c, me| give_spell(c, me, "BG33_817")),
                ..E
            },
        ),
        // 影舞者：亡语获取富足之杖。
        (
            "BG32_891",
            Script {
                deathrattle: Some(|c, me| give_spell(c, me, "BG28_886")),
                ..E
            },
        ),
        // 冬拥食尸鬼：亡语获取惊扰墓穴。
        (
            "BG34_694",
            Script {
                deathrattle: Some(|c, me| give_spell(c, me, "BG34_888")),
                ..E
            },
        ),
        // 生火专家：回合结束随机获取 2（金色 4）张酒馆法术。
        (
            "BG28_595",
            Script {
                end_of_turn: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..2 * me.g() {
                        if let Some(s) = c.draw_pool_spell(|d| d.tier <= tier) {
                            c.give_card(me.side, s);
                        }
                    }
                }),
                ..E
            },
        ),
        // 鳛芙的学徒：回合结束 +2/+2（金色 +4/+4）和 1（金色 2）个随机额外关键词。
        (
            "BG32_332",
            Script {
                end_of_turn: Some(|c, me| {
                    c.buff_perm(me.side, me.eid, 2 * me.g(), 2 * me.g());
                    for _ in 0..me.g() {
                        give_random_bonus_keyword(c, me.eid);
                    }
                }),
                ..E
            },
        ),
        // 虚空幼龙：回合结束你的龙 +2/+2 并提升此效果。
        (
            "BG24_003",
            Script {
                end_of_turn: Some(|c, me| {
                    let step = c.minion(me.eid).map_or(0, |m| m.counter);
                    let k = 2 * (me.g() + step);
                    let board = c.friendly_where(me.side, |m| m.is(Races::DRAGON));
                    for eid in board {
                        c.buff_perm(me.side, eid, k, k);
                    }
                    c.counter_perm(me.side, me.eid, me.g());
                }),
                flags: flag::IMPROVES,
                shown: Some(|_, sh| {
                    let k = 2 * (sh.g() + sh.counter());
                    vec![k, k]
                }),
                ..E
            },
        ),
        // 佩吉·斯特迪伯：每当你获得一张手牌，另一个友方海盗 +2/+2。
        (
            "BG25_032",
            Script {
                on_event: Some(|c, me, e| {
                    if c.combat {
                        return;
                    }
                    let Event::CardAdded { side, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    if let Some(t) = c.random_friendly_other(me, |m| m.is(Races::PIRATE)) {
                        c.buff_perm(me.side, t, 2 * me.g(), 2 * me.g());
                    }
                }),
                listens: ev::CARD_ADDED,
                ..E
            },
        ),
        // 原始鱼人画家：使用等级 3 或以下的牌后，你的鱼人 +4/+4。
        (
            "BG33_893",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::CardPlayed { side, card, .. } = e else {
                        return;
                    };
                    if *side != me.side || db().get(*card).tier > 3 {
                        return;
                    }
                    buff_race(c, me.side, Races::MURLOC, 4 * me.g(), 4 * me.g());
                }),
                listens: ev::CARD_PLAYED,
                ..E
            },
        ),
        // 梦境审判官：施放酒馆法术后，英雄受 1 点伤害，恶魔 +1/+1（金色触发两次）。
        (
            "BG32_892",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::SpellCast { side, tavern, .. } = e else {
                        return;
                    };
                    if *side != me.side || !*tavern {
                        return;
                    }
                    for _ in 0..me.g() {
                        c.hero_damage(me.side, 1);
                        buff_race(c, me.side, Races::DEMON, 1, 1);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // 老迈的船长：施放酒馆法术后，海盗 +3/+2。
        (
            "BG33_826",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::SpellCast { side, tavern, .. } = e else {
                        return;
                    };
                    if *side != me.side || !*tavern {
                        return;
                    }
                    buff_race(c, me.side, Races::PIRATE, 3 * me.g(), 2 * me.g());
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // 废铁枪骑士：磁力吸附后，你的随从 +5/+5（金色 +10/+10）。
        (
            "BG34_175",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Magnetized { side, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let board = c.friendly(me.side);
                    for eid in board {
                        c.buff_perm(me.side, eid, 5 * me.g(), 5 * me.g());
                    }
                }),
                listens: ev::MAGNETIZED,
                ..E
            },
        ),
        // 偏折机器人：战斗中每召唤一个机械，本随从 +2 攻并重获圣盾。
        (
            "BGS_071",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Summoned { side, eid } = e else {
                        return;
                    };
                    if !c.combat || *side != me.side {
                        return;
                    }
                    if c.minion(*eid).is_some_and(|m| m.is(Races::MECH)) {
                        c.buff(me.eid, 2 * me.g(), 0);
                        c.give_kw(me.eid, Kw::DIVINE_SHIELD);
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // 火铸唤魔师：战斗开始使龙 +2/+2（金色 +4/+4），每施放酒馆法术永久提升。
        (
            "BG32_822",
            Script {
                start_of_combat: Some(|c, me| {
                    let step = c.minion(me.eid).map_or(0, |m| m.counter);
                    let k = 2 * (me.g() + step);
                    let board = c.friendly_where(me.side, |m| m.is(Races::DRAGON));
                    for eid in board {
                        c.buff(eid, k, k);
                    }
                }),
                on_event: Some(|c, me, e| {
                    let Event::SpellCast { side, tavern, .. } = e else {
                        return;
                    };
                    if *side == me.side && *tavern {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                }),
                listens: ev::SPELL_CAST,
                flags: flag::IMPROVES,
                shown: Some(|_, sh| {
                    let k = 2 * (sh.g() + sh.counter());
                    vec![k, k]
                }),
                ..E
            },
        ),
        // 废铁残械：选择一个友方机械，发现一个机械并磁力吸附到它（金色发现两个）。
        (
            "BG29_503",
            Script {
                battlecry: Some(|c, me, t| {
                    for _ in 0..me.g() {
                        offer_targeted_transform(c, me.side, me.card, t, 3, |d| {
                            d.races.intersects(Races::MECH)
                        });
                    }
                }),
                battlecry_target: TargetSpec::FriendlyRace(Races::MECH),
                ..E
            },
        ),
        // 星元自动机：动态属性由 `engine::bonus_of` 按本局召唤计数计算，这里只登记脚本。
        ("BG_TTN_401", Script { ..E }),
        // 虚空幼犬训练师：酒馆中 3 星及以下随从永久 +3/+3（金色 +6/+6）。
        (
            "BG35_152",
            Script {
                battlecry: Some(|c, me, _| {
                    let n = 3 * me.g();
                    if let Some(p) = c.player(me.side) {
                        p.stats.tavern_low_atk = p.stats.tavern_low_atk.saturating_add(n);
                        p.stats.tavern_low_hp = p.stats.tavern_low_hp.saturating_add(n);
                    }
                    c.buff_tavern_tier(me.side, n, n, 3);
                }),
                ..E
            },
        ),
        // 古墓捣蛋鬼：即将召唤但放不下时，全体友方随从永久 +2/+2（金色 +4/+4）。
        (
            "BG30_129",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::SummonOverflow { side, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let ids = c.friendly(me.side);
                    for eid in ids {
                        c.buff_perm(me.side, eid, 2 * me.g(), 2 * me.g());
                    }
                }),
                listens: ev::SUMMON_OVERFLOW,
                ..E
            },
        ),
        // 雷鸣憎恶：每召唤一个亡灵永久 +2/+2；放不下时改为 +6/+6（金色翻倍）。
        (
            "BG30_124",
            Script {
                on_event: Some(|c, me, e| match e {
                    Event::Summoned { side, eid } => {
                        if *side == me.side && c.minion(*eid).is_some_and(|m| m.is(Races::UNDEAD)) {
                            c.buff_perm(me.side, me.eid, 2 * me.g(), 2 * me.g());
                        }
                    }
                    Event::SummonOverflow { side, .. } if *side == me.side => {
                        c.buff_perm(me.side, me.eid, 6 * me.g(), 6 * me.g());
                    }
                    _ => {}
                }),
                listens: ev::SUMMONED | ev::SUMMON_OVERFLOW,
                ..E
            },
        ),
        // 海礁探险者：战吼发现你尚未控制的一个类型的随从（金色发现 2 张）。
        (
            "BG23_016",
            Script {
                battlecry: Some(|c, me, _| {
                    let owned: Vec<Races> = c
                        .friendly(me.side)
                        .into_iter()
                        .filter_map(|eid| c.minion(eid).map(|m| m.races))
                        .filter(|r| !r.is_none())
                        .collect();
                    for _ in 0..me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            !d.races.is_none() && !owned.iter().any(|r| d.races.intersects(*r))
                        });
                    }
                }),
                ..E
            },
        ),
        // 坎格尔的学徒：亡语召唤本场战斗中最先死亡的 2 个机械的原始版复制。
        (
            "BGS_012",
            Script {
                deathrattle: Some(|c, me| {
                    let dead: Vec<CardId> = c.cs[me.side]
                        .dead
                        .iter()
                        .filter(|r| r.races.intersects(Races::MECH))
                        .take(2)
                        .map(|r| r.card)
                        .collect();
                    for (i, card) in dead.into_iter().enumerate() {
                        let m = c.new_minion(me.side, card);
                        c.summon(me.side, me.pos + i, m);
                    }
                }),
                ..E
            },
        ),
        // 巨大的金刚鹦鹉：进击触发你最左边的亡语（本随从的除外）。
        (
            "BGS_078",
            Script {
                rally: Some(|c, me, _| {
                    let target = c.boards[me.side]
                        .iter()
                        .filter(|m| m.eid != me.eid && m.alive())
                        .find(|m| minion_has(m, Hook::Deathrattle))
                        .map(|m| m.eid);
                    if let Some(t) = target {
                        c.trigger_deathrattles(me.side, t);
                    }
                }),
                ..E
            },
        ),
        // 螳螂妖女皇（37.2 调整）：战斗开始，每个随从类型给 +5/+5 和一个随机额外关键词；
        // 金色触发两次。
        (
            "BG22_402",
            Script {
                start_of_combat: Some(|c, me| {
                    let n = distinct_type_count(c, me.side) * me.g();
                    c.buff(me.eid, 5 * n, 5 * n);
                    for _ in 0..n {
                        give_random_bonus_keyword(c, me.eid);
                    }
                }),
                ..E
            },
        ),
        // 大地之歌萨满祭司：回合结束对所有随从各打一张鲜血宝石，每个额外关键词重复一次；
        // 金色每轮 2 张。
        (
            "BG35_431",
            Script {
                end_of_turn: Some(|c, me| {
                    let own = c.minion(me.eid).map_or(Kw::NONE, |m| m.kw);
                    let extras = BONUS_KWS
                        .iter()
                        .filter(|k| **k != Kw::WINDFURY && own.has(**k))
                        .count() as i32;
                    for _ in 0..=extras {
                        gems_on_all(c, me.side, me.g());
                    }
                }),
                ..E
            },
        ),
        // 混响幼龙：战吼对一条友方龙施放回响咆哮（金色触发两次）。
        (
            "BG31_300",
            Script {
                battlecry: Some(|c, me, t| {
                    for _ in 0..me.g() {
                        c.cast_spell(me.side, cid("BG28_814"), 0, t, 0);
                    }
                }),
                battlecry_target: TargetSpec::FriendlyRace(Races::DRAGON),
                ..E
            },
        ),
        // 高效机师：发动（1），触发另一个友方随从的回合结束效果。
        (
            "BG31_301",
            Script {
                activate: Some((1, TargetSpec::FriendlyOther, |c, me, t| {
                    let Some(m) = c.minion(t).cloned() else {
                        return;
                    };
                    let Some(fx) = script(m.card).and_then(|s| s.end_of_turn) else {
                        return;
                    };
                    let pos = c.locate(t).map_or(0, |(_, i)| i + 1);
                    let inner = Me {
                        side: me.side,
                        eid: t,
                        card: m.card,
                        golden: m.golden,
                        opt: 0,
                        pos,
                        data: 0,
                    };
                    fx(c, inner);
                })),
                ..E
            },
        ),
    ]
}
