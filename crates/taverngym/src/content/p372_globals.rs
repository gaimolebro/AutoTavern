//! 37.2 C 类第二批：本局跨区域全局增益（野兽 / 亡灵 / 酒馆法术 / 英雄伤害）。
//!
//! 这些效果不依赖某个在场单位持续活着，进度写到 `PlayerStats`，由引擎的
//! `bonus_of` / Tavern-spell 加成统一套到棋盘、手牌、酒馆和之后生成的随从上。

use super::*;

/// M17：对本随从施法后，你的野兽本局 +2/+2（无论在哪）。
fn m17_spell(c: &mut Ctx, me: Me) {
    c.bump_player_stat(me.side, |st| {
        st.beast_atk += 2;
        st.beast_hp += 2;
    });
}

/// M33：友方随从失去圣盾后，你的酒馆法术本局额外 +1 攻。
fn m33_shield_lost(c: &mut Ctx, me: Me) {
    c.bump_player_stat(me.side, |st| st.spell_atk += 1);
}

/// M44：复仇（4），你的酒馆法术本局额外 +1/+2。
fn m44_avenge(c: &mut Ctx, me: Me) {
    c.bump_player_stat(me.side, |st| {
        st.spell_atk += 1;
        st.spell_hp += 2;
    });
}

/// M49：友方亡语随从死亡，你的亡灵本局 +2 攻。
fn m49_deathrattle_death(c: &mut Ctx, me: Me) {
    c.bump_player_stat(me.side, |st| st.undead_atk += 2);
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // M17 年迈的枭兽
        (
            "P372_M17",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { target, .. } if *target == me.eid) {
                        m17_spell(c, me);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // M33 明光生成机
        (
            "P372_M33",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ShieldLost { side, .. } if *side == me.side) {
                        m33_shield_lost(c, me);
                    }
                }),
                listens: ev::SHIELD_LOST,
                ..E
            },
        ),
        // M40 痛苦汇集者：属性在 engine::bonus_of 里按 hero_damage_taken 算，这里只占脚本位。
        ("P372_M40", Script { ..E }),
        // M44 蛙鸣魔法师
        (
            "P372_M44",
            Script {
                avenge: Some((4, 4, m44_avenge)),
                ..E
            },
        ),
        // M49 被缚的影魔
        (
            "P372_M49",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Died { side, card, .. } = e else {
                        return;
                    };
                    if *side == me.side && db().get(*card).mech.has(Mech::DEATHRATTLE) {
                        m49_deathrattle_death(c, me);
                    }
                }),
                listens: ev::DIED,
                ..E
            },
        ),
    ]
}
