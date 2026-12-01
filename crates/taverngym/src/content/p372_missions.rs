//! 37.2 新卡 C 类第一批：使命（Mission）进度。
//!
//! 使命是随从自己的一次性进度条：进度存在 `Minion::counter`，完成后置 -1，避免重复发奖。
//! 这里只做 10 张使命牌；全局跨区域光环、神明、手牌复制等留到后续批次。

use super::*;

/// Add `n` to a mission's progress; true on the tick that completes it (once).
fn mission_add(c: &mut Ctx, eid: EntityId, goal: i32, n: i32) -> bool {
    let Some(m) = c.minion_mut(eid) else {
        return false;
    };
    if m.counter < 0 {
        return false;
    }
    m.counter = m.counter.saturating_add(n.max(0));
    if m.counter >= goal {
        m.counter = -1;
        true
    } else {
        false
    }
}

/// Complete a condition-checked mission (M01); true only the first time.
fn mission_finish(c: &mut Ctx, eid: EntityId) -> bool {
    let Some(m) = c.minion_mut(eid) else {
        return false;
    };
    if m.counter < 0 {
        return false;
    }
    m.counter = -1;
    true
}

/// M01: at end of turn with 7+ Attack, raise the Gold cap by 1.
fn m01_end_of_turn(c: &mut Ctx, me: Me) {
    let ready = c.minion(me.eid).is_some_and(|m| m.atk >= 7);
    if ready && mission_finish(c, me.eid) {
        c.add_max_gold(me.side, 1);
    }
}

/// M04: after five friendly minions lose Divine Shield, get two random Magnetic Mechs.
fn m04_shield_lost(c: &mut Ctx, me: Me) {
    if !mission_add(c, me.eid, 5, 1) {
        return;
    }
    for _ in 0..2 {
        if let Some(card) =
            c.random_minion(|d| d.races.intersects(Races::MECH) && d.kw.has(Kw::MAGNETIC))
        {
            c.give_card(me.side, card);
        }
    }
}

/// M06: after friendly minions gain 8 extra keywords, get one Elemental of Surprise.
fn m06_keyword(c: &mut Ctx, me: Me) {
    if mission_add(c, me.eid, 8, 1) {
        c.give_card(me.side, cid("BG26_175"));
    }
}

/// M08: after 18 friendly minions die, your Undead have +10 Attack this game.
fn m08_death(c: &mut Ctx, me: Me) {
    if mission_add(c, me.eid, 18, 1) {
        c.bump_player_stat(me.side, |st| st.undead_atk += 10);
    }
}

/// M27: after taking 20 damage, get one BGS_Treasures_030.
fn m27_damaged(c: &mut Ctx, me: Me, e: &Event) {
    let Event::Damaged { eid, amount, .. } = e else {
        return;
    };
    if *eid != me.eid || *amount <= 0 {
        return;
    }
    if mission_add(c, me.eid, 20, *amount) {
        c.give_card(me.side, cid("BGS_Treasures_030"));
    }
}

/// M31: after being attacked five times, get one random Golden Demon.
fn m31_attacked(c: &mut Ctx, me: Me) {
    if mission_add(c, me.eid, 5, 1)
        && let Some(card) = c.random_minion(|d| d.races.intersects(Races::DEMON))
    {
        c.give_card(me.side, db().golden_of(card));
    }
}

/// M34: after dealing 60 damage, get one random Tier 7 minion.
fn m34_damage_dealt(c: &mut Ctx, me: Me, e: &Event) {
    let Event::Damaged { source, amount, .. } = e else {
        return;
    };
    if *source != me.eid || *amount <= 0 {
        return;
    }
    if mission_add(c, me.eid, 60, *amount)
        && let Some(card) = c.random_minion(|d| d.pools.tier7)
    {
        c.give_card(me.side, card);
    }
}

/// M37: after buying five cards, Discover a Tier 4 minion.
fn m37_bought(c: &mut Ctx, me: Me) {
    if mission_add(c, me.eid, 5, 1) {
        c.discover_minion(me.side, me.card, 3, |d| d.tier == 4);
    }
}

/// M42: once your warband is full, your minions permanently gain +2/+1.
fn m42_full_board(c: &mut Ctx, me: Me) {
    // 只在招募阶段判定“战队已满”；战斗中的召唤不能把 +2/+1 永久写回棋盘。
    if c.combat || c.friendly(me.side).len() < 7 || !mission_finish(c, me.eid) {
        return;
    }
    for eid in c.friendly(me.side) {
        c.buff_perm(me.side, eid, 2, 1);
    }
}

/// M56: after 8 spells are cast on this minion, Blood Gems give an extra +2/+3 this game.
fn m56_spellcast(c: &mut Ctx, me: Me) {
    if mission_add(c, me.eid, 8, 1) {
        c.bump_player_stat(me.side, |st| {
            st.gem_atk += 2;
            st.gem_hp += 3;
        });
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // M01 豪壮的火炮手
        (
            "P372_M01",
            Script {
                end_of_turn: Some(m01_end_of_turn),
                ..E
            },
        ),
        // M04 机器人发射机
        (
            "P372_M04",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ShieldLost { side, .. } if *side == me.side) {
                        m04_shield_lost(c, me);
                    }
                }),
                listens: ev::SHIELD_LOST,
                ..E
            },
        ),
        // M06 整蛊灶火
        (
            "P372_M06",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::KeywordGained { side, .. } if *side == me.side) {
                        m06_keyword(c, me);
                    }
                }),
                listens: ev::KEYWORD_GAINED,
                ..E
            },
        ),
        // M08 地穴爬行者
        (
            "P372_M08",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Died { side, .. } if *side == me.side) {
                        m08_death(c, me);
                    }
                }),
                listens: ev::DIED,
                ..E
            },
        ),
        // M27 灰雾渗透者
        (
            "P372_M27",
            Script {
                on_event: Some(m27_damaged),
                listens: ev::DAMAGED,
                ..E
            },
        ),
        // M31 小鬼大帝
        (
            "P372_M31",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Attacks { defender, .. } if *defender == me.eid) {
                        m31_attacked(c, me);
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // M34 罗缇，魔暴龙形态
        (
            "P372_M34",
            Script {
                on_event: Some(m34_damage_dealt),
                listens: ev::DAMAGED,
                ..E
            },
        ),
        // M37 着魔的工匠
        (
            "P372_M37",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Bought { side, .. } if *side == me.side) {
                        m37_bought(c, me);
                    }
                }),
                listens: ev::BOUGHT,
                ..E
            },
        ),
        // M42 聚集的奴隶主
        (
            "P372_M42",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Summoned { side, .. } if *side == me.side) {
                        m42_full_board(c, me);
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // M56 顽强的棘刺女巫
        (
            "P372_M56",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { target, .. } if *target == me.eid) {
                        m56_spellcast(c, me);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
    ]
}
