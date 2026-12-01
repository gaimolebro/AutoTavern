//! 37.2 剩余三张法术：野兽全局 +1/+1、双随机酒馆法术、给亡灵亡语。

use super::*;

fn s03(c: &mut Ctx, me: Me, _t: EntityId) {
    c.bump_player_stat(me.side, |st| {
        st.beast_atk += 1;
        st.beast_hp += 1;
    });
}

fn s08(c: &mut Ctx, me: Me, t: EntityId) {
    let tier = c.tier(me.side);
    for _ in 0..2 {
        let Some(card) =
            c.random_spell(|d| d.kind == crate::cards::CardKind::TavernSpell && d.tier <= tier)
        else {
            return;
        };
        c.cast_spell(me.side, card, 0, t, 0);
    }
}

fn s09(c: &mut Ctx, _me: Me, t: EntityId) {
    if let Some(m) = c.minion_mut(t)
        && m.races.intersects(Races::UNDEAD)
    {
        m.gained_dr.push(cid("BG28_300"));
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        (
            "P372_S03",
            Script {
                spell: Some(s03),
                ..E
            },
        ),
        (
            "P372_S08",
            Script {
                spell: Some(s08),
                spell_target: TargetSpec::Friendly,
                ..E
            },
        ),
        (
            "P372_S09",
            Script {
                spell: Some(s09),
                spell_target: TargetSpec::FriendlyRace(Races::UNDEAD),
                ..E
            },
        ),
    ]
}
