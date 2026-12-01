//! 37.2 手牌/弃牌批次：回合结束复制法术、弃牌给复生、弃相邻牌换铸币。

use super::*;

/// M03：回合结束时，施放手牌中最左边一张酒馆法术的复制，尽量以本随从为目标。
fn m03_end_turn(c: &mut Ctx, me: Me) {
    let Some((card, data)) = c.player_ref(me.side).and_then(|p| {
        p.hand.iter().find_map(|h| match h.item {
            Item::Spell { card, data } => Some((card, data)),
            Item::Minion(_) => None,
        })
    }) else {
        return;
    };
    c.cast_spell(me.side, card, data, me.eid, 0);
}

/// M19：弃一张牌，使你最左边的畸变怪获得直到下回合的复生。
fn m19_discard(c: &mut Ctx, me: Me, t: EntityId) {
    if crate::recruit::discard_card(c, me.side, t).is_none() {
        return;
    }
    let left = c.boards[me.side]
        .iter()
        .find(|m| m.alive() && db().get(m.card).races.intersects(Races::ABERRATION))
        .map(|m| m.eid);
    if let Some(e) = left {
        c.give_kw_temp(e, Kw::REBORN);
    }
}

/// M50：弃一张牌和它左右相邻的牌，每弃掉一张获得 1 枚铸币。
fn m50_discard(c: &mut Ctx, me: Me, t: EntityId) {
    let hand: Vec<EntityId> = c
        .player_ref(me.side)
        .map(|p| p.hand.iter().map(|h| h.hid).collect())
        .unwrap_or_default();
    let Some(i) = hand.iter().position(|h| *h == t) else {
        return;
    };
    let mut targets = Vec::new();
    if i > 0 {
        targets.push(hand[i - 1]);
    }
    targets.push(hand[i]);
    if i + 1 < hand.len() {
        targets.push(hand[i + 1]);
    }
    let mut n = 0;
    for hid in targets {
        if crate::recruit::discard_card(c, me.side, hid).is_some() {
            n += 1;
        }
    }
    if n > 0 {
        c.gain_gold(me.side, n);
    }
}

/// M52：选择手牌中一张给随从加属性的酒馆法术，使它额外 +3/+3。
fn m52_empower(c: &mut Ctx, me: Me, t: EntityId) {
    let Some(p) = c.owner[me.side] else { return };
    let Some(h) = c.g.players[p].hand.iter_mut().find(|h| h.hid == t) else {
        return;
    };
    let card = h.item.card();
    let d = db().get(card);
    if d.kind != crate::cards::CardKind::TavernSpell || !d.text_zh.contains("获得+") {
        return;
    }
    h.spell_atk_bonus = h.spell_atk_bonus.saturating_add(3);
    h.spell_hp_bonus = h.spell_hp_bonus.saturating_add(3);
}

/// M09：发现一张亡语随从牌，直到下回合复制它的亡语。
fn m09_activate(c: &mut Ctx, me: Me) {
    c.discover_minion(me.side, me.card, 3, |d| {
        d.kind == crate::cards::CardKind::Minion && d.mech.has(Mech::DEATHRATTLE)
    });
}

fn m09_pick(
    c: &mut Ctx,
    side: Side,
    source: CardId,
    item: crate::state::Item,
) -> Option<crate::state::Item> {
    if let Item::Minion(_) = item
        && let Some(m) = c.boards[side]
            .iter_mut()
            .find(|m| db().normal_of(m.card) == db().normal_of(source))
    {
        m.temp_dr.push(item.card());
    }
    None
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        (
            "P372_M03",
            Script {
                end_of_turn: Some(m03_end_turn),
                ..E
            },
        ),
        (
            "P372_M19",
            Script {
                activate: Some((0, TargetSpec::Hand, m19_discard)),
                ..E
            },
        ),
        (
            "P372_M50",
            Script {
                activate: Some((0, TargetSpec::Hand, m50_discard)),
                ..E
            },
        ),
        (
            "P372_M52",
            Script {
                activate: Some((0, TargetSpec::Hand, m52_empower)),
                ..E
            },
        ),
        (
            "P372_M09",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| m09_activate(c, me))),
                discover_pick: Some(m09_pick),
                ..E
            },
        ),
    ]
}
