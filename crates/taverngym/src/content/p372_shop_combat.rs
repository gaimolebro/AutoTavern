//! 37.2 商店/战斗召唤批次：战斗空位召唤、出售刷新注入悬赏令、溢出召唤加属性。

use super::*;

/// M43：每场战斗开始，若你有空位，召唤一个星元自动机并让它获得本随从的额外关键词。
fn m43_start_combat(c: &mut Ctx, me: Me) {
    if c.boards[me.side].len() >= 7 {
        return;
    }
    let extra = {
        let Some(m) = c.minion(me.eid) else { return };
        Kw(m.kw.0 & !db().get(m.card).kw.0)
    };
    let pos = c.boards[me.side].len();
    let ids = c.summon_card(me.side, pos, cid("BG_TTN_401"), 1);
    if let Some(e) = ids.first() {
        c.give_kw(*e, extra);
    }
}

/// M45：出售时刷新酒馆，并额外加入两张消耗为 1 的悬赏令。
fn m45_sold(c: &mut Ctx, me: Me, e: &Event) {
    if !matches!(e, Event::Sold { side, eid, .. } if *side == me.side && *eid == me.eid) {
        return;
    }
    c.refresh_shop(me.side);
    let bounties = ["BG33_811", "BG33_812", "BG33_813", "BG33_814", "BG33_815"];
    for _ in 0..2 {
        let card = cid(bounties[c.g.rng.below(bounties.len())]);
        let sid = c.g.alloc_eid();
        let mut slot = crate::state::ShopSlot::new(sid, Item::spell(card));
        slot.price = Some(1);
        let Some(p) = c.owner[me.side] else { return };
        let shop = &mut c.g.players[p].shop;
        if shop.len() >= 7
            && let Some(i) = shop.iter().position(|s| s.filled)
        {
            shop.remove(i);
        }
        shop.push(slot);
    }
}

/// M46：即将召唤放不下的随从时，使你生命值最高的随从 +10/+10。
fn m46_overflow(c: &mut Ctx, me: Me, e: &Event) {
    if !matches!(e, Event::SummonOverflow { side, .. } if *side == me.side) {
        return;
    }
    let best = c.boards[me.side]
        .iter()
        .filter(|m| m.alive())
        .max_by_key(|m| m.hp)
        .map(|m| m.eid);
    if let Some(t) = best {
        c.buff(t, 10, 10);
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        (
            "P372_M43",
            Script {
                start_of_combat: Some(m43_start_combat),
                ..E
            },
        ),
        (
            "P372_M45",
            Script {
                on_event: Some(m45_sold),
                listens: ev::SOLD,
                ..E
            },
        ),
        (
            "P372_M46",
            Script {
                on_event: Some(m46_overflow),
                listens: ev::SUMMON_OVERFLOW,
                ..E
            },
        ),
    ]
}
