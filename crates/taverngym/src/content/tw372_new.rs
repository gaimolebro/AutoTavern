//! 37.2 Timewarped Tavern additions, first simple batch.
//!
//! Cards are added by `data/patches/37.2-timewarp.json`; this module only fills scripts for
//! effects that reuse existing primitives. Complex two-stage/mission/second-Hero-Power cards
//! stay `unimplemented` until their own batch.

use super::*;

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

fn give_one(c: &mut Ctx, side: Side, card: &'static str) {
    give_n(c, side, card, 1);
}

fn discover_timewarp_minions(c: &mut Ctx, me: Me, major: bool) {
    let cands = super::timewarp::discover_minions(c, me.side, major, 2, 3);
    let options = cands
        .into_iter()
        .map(|x| Item::Minion(c.new_minion(me.side, x)))
        .collect();
    c.offer_discover(me.side, me.card, options);
}

/// "Make 'X' your second Hero Power" for the five 37.2 Timewarp spells. Their text is Chinese,
/// so the power is chosen by card id rather than parsed out of the text.
fn second_power(c: &mut Ctx, me: Me, _: EntityId) {
    let hp = match db().get(db().normal_of(me.card)).id.as_str() {
        "BG37_TW_S001" => cid("BG32_HERO_002p"), // 藏品增生 / Growing Collection
        "BG37_TW_S002" => cid("BG34_HERO_002p"), // 双倍速 / Double Time
        "BG37_TW_S003" => cid("BG34_HERO_000p"), // 平行时间线 / Alternate Timeline
        "BG37_TW_S004" => cid("BG28_HERO_400p"), // 好运当投 / Lucky Roll
        "BG37_TW_S005" => cid("BG31_HERO_005p"), // 克隆展览 / Cloning Gallery
        _ => return,
    };
    storm_replaced(c, me.side, 1);
    c.set_hero_power(me.side, 1, hp);
}

/// Timewarped Holmes: guess a minion from your next opponent's warband; the Discover shows three
/// of its actual minions, so the pick is a copy of one of them.
fn holmes_guess(c: &mut Ctx, me: Me, _: EntityId) {
    let Some(p) = c.owner[me.side] else { return };
    let board = match c.g.players[p].next_opponent {
        Some(o) => c.g.fought_board(o),
        None => match c.g.eliminated.last() {
            Some(&e) if c.g.players[p].next_is_ghost => c.g.fought_board(e),
            _ => return,
        },
    };
    let mut cards: Vec<CardId> = board.iter().map(|m| db().normal_of(m.card)).collect();
    let mut seen = Vec::new();
    cards.retain(|x| {
        let new = !seen.contains(x);
        seen.push(*x);
        new
    });
    if cards.is_empty() {
        return;
    }
    let picks = c.g.rng.sample_indices(cards.len(), 3);
    let options = picks
        .into_iter()
        .map(|i| Item::Minion(c.new_minion(me.side, cards[i])))
        .collect();
    c.offer_discover(me.side, me.card, options);
}

/// Timewarped Clean-up Bot: get a Magnetic Satellite with the sold minion's stats and extra
/// keywords (`Ctx::last_sold` is the snapshot taken before the `on_sell` callbacks). Golden gets
/// two Satellites, each with the full copied stats.
fn cleanup_bot(c: &mut Ctx, me: Me) {
    let Some((a, h, extra)) = c.last_sold else {
        return;
    };
    for _ in 0..me.g() {
        let mut sat = c.new_minion(me.side, cid("BG31_171t"));
        sat.set_stats(a, h);
        if extra.0 != 0 {
            sat.give(extra);
        }
        c.add_to_hand(me.side, Item::Minion(sat));
    }
}

/// Timewarped Reflection Engineer: after you cast a Tavern spell on a friendly minion, this casts
/// the same spell on the minion to its left (its own casts don't repeat, card data = busy).
fn reflection_engineer(c: &mut Ctx, me: Me, e: &Event) {
    let Event::SpellCast {
        side,
        card,
        target,
        data,
        opt,
        ..
    } = e
    else {
        return;
    };
    if *side != me.side || *target == 0 || !c.cast_on_friendly || c.card_data(me.side, me.card) != 0
    {
        return;
    }
    let Some((board_side, i)) = c.locate(me.eid) else {
        return;
    };
    if i == 0 {
        return;
    }
    let left = c.boards[board_side][i - 1].eid;
    // The spell must be able to target that minion.
    let spec = effect_target_spec(*card).unwrap_or(TargetSpec::Friendly);
    if !c
        .legal_targets(me.side, spec, 0)
        .into_iter()
        .any(|x| x == left)
    {
        return;
    }
    let (card, data, opt) = (*card, *data, *opt);
    c.set_card_data(me.side, me.card, 1);
    c.cast_spell(me.side, card, data, left, opt);
    c.set_card_data(me.side, me.card, 0);
}

/// Timewarped Shining Guardian: after a friendly Divine Shield prevents damage, gain that much
/// Attack. Golden gains twice the prevented amount. A multi-hit shield emits one event per hit,
/// so every prevented hit counts (not just the hit that finally breaks the shield).
fn shining_guardian(c: &mut Ctx, me: Me, e: &Event) {
    let Event::ShieldPrevented { side, amount, .. } = e else {
        return;
    };
    if *side != me.side {
        return;
    }
    if let Some(m) = c.minion_mut(me.eid) {
        m.add_stats(amount.saturating_mul(me.g()), 0);
    }
}

/// Timewarped Piggy Bank: gains 1 Gold each turn it is held; its value lives in the spell's `data`
/// (2 at acquisition, 3 after one turn in hand).
fn piggy_bank_tick(c: &mut Ctx, me: Me) {
    let Some(p) = c.owner[me.side] else { return };
    let Some(h) = c.g.players[p].hand.iter_mut().find(|h| h.hid == me.eid) else {
        return;
    };
    if let Item::Spell { data, .. } = &mut h.item {
        h.upgrade = h.upgrade.max(2) + 1;
        *data = h.upgrade;
    }
}

fn piggy_bank_spend(c: &mut Ctx, me: Me, _: EntityId) {
    c.gain_gold(me.side, me.data.max(2));
}

const CHROMADRAKES: [&str; 5] = [
    "BG34_634t",
    "BG34_635t",
    "BG34_636t",
    "BG34_637t",
    "BG34_638t",
];

/// Timewarped Twilight Interceptor: get a random Chromadrake and trigger its Battlecry. The
/// drake is "got" (goes to hand), not summoned; all five Chromadrake Battlecries are
/// non-targeted, so they can resolve even when the board is full. Golden gets two drakes and
/// triggers both Battlecries.
fn twilight_interceptor(c: &mut Ctx, me: Me) {
    for _ in 0..me.g() {
        let card = cid(c.g.rng.pick(&CHROMADRAKES).unwrap());
        let m = c.new_minion(me.side, card);
        let eid = m.eid;
        c.add_to_hand(me.side, Item::Minion(m));
        c.trigger_battlecry_part(me.side, eid, card, 0, 0, 1);
    }
}

const BOUNTIES: [&str; 5] = ["BG33_811", "BG33_812", "BG33_813", "BG33_814", "BG33_815"];

/// Timewarped Lost City Looter: Tavern minions of Tier 2 or below become random Bounties.
fn lost_city_looter(c: &mut Ctx, me: Me) {
    let Some(p) = c.owner[me.side] else { return };
    let lows: Vec<usize> = c.g.players[p]
        .shop
        .iter()
        .enumerate()
        .filter(|(_, s)| s.item.as_minion().is_some_and(|m| m.tier <= 2))
        .map(|(i, _)| i)
        .collect();
    for i in lows {
        let slot = &mut c.g.players[p].shop[i];
        let old = std::mem::replace(
            &mut slot.item,
            Item::spell(cid(c.g.rng.pick(&BOUNTIES).unwrap())),
        );
        slot.price = None;
        let Item::Minion(m) = old else { continue };
        c.g.pool.return_minion(&m);
    }
}

fn wisdomball_helpful(c: &mut Ctx, me: Me, _: EntityId) {
    let Some(p) = c.owner[me.side] else { return };
    c.g.players[p].helpful_turn = c.g.turn;
}

fn discover_timewarp_cards(c: &mut Ctx, me: Me, major: bool) {
    let cands = super::timewarp::discover_cards(c, me.side, major, 2, 3, false);
    let options = cands
        .into_iter()
        .map(|x| {
            if db().get(x).kind == crate::cards::CardKind::Minion {
                Item::Minion(c.new_minion(me.side, x))
            } else {
                Item::spell(x)
            }
        })
        .collect();
    c.offer_discover(me.side, me.card, options);
}

/// Taunt / Divine Shield / Reborn Blood Gem, one per copy of the minion.
/// The minions adjacent to a Deathrattle's owner: its neighbours if it is still on the
/// board, otherwise the minions around the place where it died.
fn dr_neighbors(c: &Ctx, me: Me) -> Vec<EntityId> {
    if c.on_board(me.eid) {
        return c.neighbors(me.eid);
    }
    let b = &c.boards[me.side];
    let mut v = vec![];
    if me.pos > 0
        && let Some(m) = b.get(me.pos - 1)
    {
        v.push(m.eid);
    }
    if let Some(m) = b.get(me.pos) {
        v.push(m.eid);
    }
    v
}

/// Give the Bonus Keywords of `from` that are not printed on `base`.
fn give_bonus_kws(c: &mut Ctx, eid: EntityId, from: Kw, base: Kw, mult: i32) {
    for k in BONUS_KWS {
        if from.has(k) && !base.has(k) {
            for _ in 0..mult.max(0) {
                c.give_kw(eid, k);
            }
        }
    }
}

/// Discover a minion of the same type as `target` (any type when the target is typeless).
fn discover_same_type(c: &mut Ctx, me: Me, target: EntityId) {
    let race = c.minion(target).map_or(Races::NONE, |m| m.races);
    let ws: Vec<(CardId, u64)> =
        c.g.universe
            .iter()
            .copied()
            .filter(|x| {
                let d = db().get(*x);
                d.kind == crate::cards::CardKind::Minion
                    && c.g.pool.get(*x) > 0
                    && (race.is_none() || d.races.intersects(race))
            })
            .map(|x| (x, 1u64))
            .collect();
    let picked = c.weighted_distinct(ws, 3);
    let options = picked
        .into_iter()
        .map(|x| Item::Minion(c.new_minion(me.side, x)))
        .collect();
    c.offer_discover(me.side, me.card, options);
}

/// Use `n` Blood Gems on every other friendly minion.
fn gems_on_others(c: &mut Ctx, me: Me, n: i32) {
    let ids: Vec<_> = c
        .friendly_where(me.side, |m| m.eid != me.eid)
        .into_iter()
        .collect();
    for _ in 0..n.max(0) {
        for &eid in &ids {
            c.play_gem(me.side, eid);
        }
    }
}

fn scrap_gem(c: &mut Ctx, me: Me) {
    const GEMS: [&str; 3] = ["BG20_GEM_Taunt", "BG20_GEM_DivineShield", "BG20_GEM_Reborn"];
    for _ in 0..me.g() {
        if let Some(&id) = c.g.rng.pick(&GEMS) {
            c.give_card(me.side, cid(id));
        }
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // Timewarped Deepsea Amalgam: Activate (1): Discover a minion of another friendly
        // minion's type.
        (
            "BG37_TW_S006",
            Script {
                activate: Some((1, TargetSpec::FriendlyOther, |c, me, t| {
                    discover_same_type(c, me, t)
                })),
                ..E
            },
        ),
        // Timewarped Two-Headed Dragon: Deathrattle: trigger the Battlecries of adjacent
        // minions.
        (
            "BG37_TW_S030",
            Script {
                deathrattle: Some(|c, me| {
                    for n in dr_neighbors(c, me) {
                        c.trigger_battlecry_ext(me.side, n);
                    }
                }),
                ..E
            },
        ),
        // Timewarped Gem Smuggler: Battlecry and Activate (0): use 2 Blood Gems on each of
        // your other minions.
        (
            "BG37_TW_L016",
            Script {
                battlecry: Some(|c, me, _| gems_on_others(c, me, 2 * me.g())),
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    gems_on_others(c, me, 2 * me.g())
                })),
                ..E
            },
        ),
        // Timewarped Void Construct: Activate (1): double the stats of minions in the Tavern.
        (
            "BG37_TW_L026",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    for sid in c.tavern_minions(me.side) {
                        if let Some(m) = c.find_any_mut(sid) {
                            let (a, h) = (m.atk, m.max_hp);
                            m.add_stats(a, h);
                        }
                    }
                })),
                ..E
            },
        ),
        // Timewarped Valo: Activate (3): Discover a Tier 4+ minion of your most common type
        // with a Dark Gift.
        (
            "BG37_TW_L043",
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    let race = c.most_common_race_ex(me.side, true).unwrap_or(Races::NONE);
                    let cands: Vec<CardId> =
                        c.g.universe
                            .iter()
                            .copied()
                            .filter(|x| {
                                let d = db().get(*x);
                                d.kind == crate::cards::CardKind::Minion
                                    && d.tier >= 4
                                    && c.g.pool.get(*x) > 0
                                    && (race.is_none() || d.races.intersects(race))
                            })
                            .collect();
                    let gifts = super::gifts::window_gifts(c);
                    let options =
                        super::gifts::gifted_options(c, me.side, &cands, 3, &gifts, race, false);
                    c.offer_discover(me.side, me.card, options);
                })),
                ..E
            },
        ),
        // Timewarped Avalanche Caller: Activate (0): sell a friendly Elemental to gain its
        // Bonus Keywords and stats.
        (
            "BG37_TW_S008",
            Script {
                activate: Some((
                    0,
                    TargetSpec::FriendlyRaceOther(Races::ELEMENTAL),
                    |c, me, t| {
                        let Some((a, h, kw, base)) = c.minion(t).map(|m| {
                            let base = db().get(db().normal_of(m.card)).kw;
                            (m.atk, m.max_hp, m.kw, base)
                        }) else {
                            return;
                        };
                        if let Some((side, idx)) = c.locate(t) {
                            c.sell_minion(side, idx);
                        }
                        c.buff(me.eid, a, h);
                        give_bonus_kws(c, me.eid, kw, base, me.g());
                    },
                )),
                ..E
            },
        ),
        // Timewarped Blaster: Battlecry, Deathrattle, Rally: get a Lockbox, or open yours
        // sooner.
        (
            "BG37_TW_S009",
            Script {
                battlecry: Some(|c, me, _| lockbox_or_hasten(c, me.side, me.g())),
                deathrattle: Some(|c, me| lockbox_or_hasten(c, me.side, me.g())),
                rally: Some(|c, me, _| lockbox_or_hasten(c, me.side, me.g())),
                ..E
            },
        ),
        // Timewarped Mycologist: Activate (1): Discover a Tavern spell, get a 1/1 Murloc taught
        // it.
        (
            "BG37_TW_S020",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let mut picked: Vec<CardId> = vec![];
                    for _ in 0..30 {
                        if picked.len() >= 3 {
                            break;
                        }
                        if let Some(s) = c.random_spell(|d| {
                            d.kind == crate::cards::CardKind::TavernSpell && d.tier <= 4
                        }) && !picked.contains(&s)
                        {
                            picked.push(s);
                        }
                    }
                    let options = picked.into_iter().map(Item::spell).collect();
                    c.offer_discover(me.side, me.card, options);
                })),
                discover_pick: Some(|c, side, _source, item| {
                    if let Item::Spell { card, .. } = item {
                        let mut a = c.new_minion(side, cid("BG33_890t"));
                        a.counter = card.0 as i32 + 1;
                        c.add_to_hand(side, Item::Minion(a));
                    }
                    None
                }),
                ..E
            },
        ),
        // Timewarped Picky Hyena: Activate (0): devour a Tavern minion, gaining its stats and
        // Bonus Keywords.
        (
            "BG37_TW_S023",
            Script {
                activate: Some((0, TargetSpec::Tavern, |c, me, t| {
                    let Some((a, h, kw, base)) = c.find_any(t).map(|m| {
                        let base = db().get(db().normal_of(m.card)).kw;
                        (m.atk, m.max_hp, m.kw, base)
                    }) else {
                        return;
                    };
                    if let Some(p) = c.player(me.side)
                        && let Some(i) = p.shop.iter().position(|s| s.sid == t)
                    {
                        p.shop.remove(i);
                    }
                    c.buff(me.eid, a, h);
                    give_bonus_kws(c, me.eid, kw, base, me.g());
                })),
                ..E
            },
        ),
        // Timewarped Soldier: whenever this gains stats, your Deity gains the same.
        (
            "BG37_TW_S032",
            Script {
                on_create: Some(|m| {
                    m.counter = m.max_hp;
                    m.gift_data = m.atk;
                }),
                on_stats: Some(|c, me| {
                    let Some((atk, hp)) = c.minion(me.eid).map(|m| (m.atk, m.max_hp)) else {
                        return;
                    };
                    let (old_atk, old_hp) = c
                        .minion(me.eid)
                        .map_or((atk, hp), |m| (m.gift_data, m.counter));
                    let (da, dh) = ((atk - old_atk).max(0), (hp - old_hp).max(0));
                    if da > 0 || dh > 0 {
                        if let Some(m) = c.minion_mut(me.eid) {
                            m.gift_data = atk;
                            m.counter = hp;
                        }
                        buff_deity(c, me.side, da, dh);
                    }
                }),
                ..E
            },
        ),
        // Timewarped Senior Scout: when sold, Discover a Tier 2 minion with a Dark Gift; the
        // Tier improves every turn.
        (
            "BG37_TW_S033",
            Script {
                on_create: Some(|m| m.counter = 2),
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid)
                        && m.counter < 6
                    {
                        m.counter += 1;
                    }
                }),
                on_sell: Some(|c, me| {
                    let tier = me.data.clamp(2, 6) as u8;
                    let cands: Vec<CardId> =
                        c.g.universe
                            .iter()
                            .copied()
                            .filter(|x| {
                                let d = db().get(*x);
                                d.kind == crate::cards::CardKind::Minion
                                    && d.tier == tier
                                    && c.g.pool.get(*x) > 0
                            })
                            .collect();
                    let gifts = super::gifts::window_gifts(c);
                    let options = super::gifts::gifted_options(
                        c,
                        me.side,
                        &cands,
                        3,
                        &gifts,
                        Races::NONE,
                        false,
                    );
                    c.offer_discover(me.side, me.card, options);
                }),
                ..E
            },
        ),
        // Timewarped Dimensional Telescope: Discover a minion of your most common type with a
        // Dark Gift.
        (
            "BG37_TW_S034",
            Script {
                spell: Some(|c, me, _| {
                    let race = c.most_common_race_ex(me.side, true).unwrap_or(Races::NONE);
                    let cands: Vec<CardId> =
                        c.g.universe
                            .iter()
                            .copied()
                            .filter(|x| {
                                let d = db().get(*x);
                                d.kind == crate::cards::CardKind::Minion
                                    && c.g.pool.get(*x) > 0
                                    && (race.is_none() || d.races.intersects(race))
                            })
                            .collect();
                    let gifts = super::gifts::window_gifts(c);
                    let options =
                        super::gifts::gifted_options(c, me.side, &cands, 3, &gifts, race, false);
                    c.offer_discover(me.side, me.card, options);
                }),
                ..E
            },
        ),
        // Timewarped Growth: whenever you discard a minion card, gain its printed stats and
        // Bonus Keywords.
        (
            "BG37_TW_S036",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Discarded { side, card } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let d = db().get(*card);
                    if d.kind != crate::cards::CardKind::Minion {
                        return;
                    }
                    c.buff(me.eid, d.atk, d.hp);
                    for k in BONUS_KWS {
                        if d.kw.has(k) {
                            c.give_kw(me.eid, k);
                        }
                    }
                }),
                listens: ev::DISCARDED,
                ..E
            },
        ),
        // Timewarped Sergeant: Deathrattle: give your other minions +3 Health; each Attack this
        // gained permanently improves it.
        (
            "BG37_TW_L033",
            Script {
                on_create: Some(|m| {
                    m.counter = if m.golden { 6 } else { 3 };
                    m.gift_data = m.atk;
                }),
                on_stats: Some(|c, me| {
                    let Some(m) = c.minion(me.eid) else { return };
                    let atk = m.atk;
                    let prev = m.gift_data;
                    if atk > prev
                        && let Some(m) = c.minion_mut(me.eid)
                    {
                        m.counter = m.counter.saturating_add((atk - prev) * me.g());
                        m.gift_data = atk;
                    }
                }),
                deathrattle: Some(|c, me| {
                    let n = c
                        .dead_record(me.side, me.eid)
                        .map_or(if me.golden { 6 } else { 3 }, |d| d.counter)
                        .max(0);
                    let ids: Vec<_> = c
                        .friendly_where(me.side, |m| m.eid != me.eid)
                        .into_iter()
                        .collect();
                    for eid in ids {
                        c.buff(eid, 0, n);
                    }
                }),
                ..E
            },
        ),
        // Timewarped Duke: +4/+4 for every card discarded this game, wherever this is. The
        // scaling lives in engine::bonus_of so hand/shop/board copies all track it.
        ("BG37_TW_S014", Script { ..E }),
        // Timewarped Mindflayer: Activate (1): get 3 random Tavern spells; after you play one,
        // discard the rest. A linked group with one play left does exactly that.
        (
            "BG37_TW_S037",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let mut picked: Vec<CardId> = vec![];
                    for _ in 0..30 {
                        if picked.len() >= 3 {
                            break;
                        }
                        if let Some(s) = c.random_spell(|d| {
                            d.kind == crate::cards::CardKind::TavernSpell && d.tier <= 4
                        }) && !picked.contains(&s)
                        {
                            picked.push(s);
                        }
                    }
                    crate::recruit::give_linked_group(c, me.side, &picked, 1);
                })),
                ..E
            },
        ),
        // Timewarped Nightmare Fuel: Discover two Tier 6 minions with a Dark Gift.
        (
            "BG37_TW_L014",
            Script {
                spell: Some(|c, me, _| {
                    for _ in 0..2 {
                        let cands: Vec<CardId> =
                            c.g.universe
                                .iter()
                                .copied()
                                .filter(|x| {
                                    let d = db().get(*x);
                                    d.kind == crate::cards::CardKind::Minion
                                        && d.tier == 6
                                        && c.g.pool.get(*x) > 0
                                })
                                .collect();
                        let gifts = super::gifts::window_gifts(c);
                        let options = super::gifts::gifted_options(
                            c,
                            me.side,
                            &cands,
                            3,
                            &gifts,
                            Races::NONE,
                            false,
                        );
                        c.offer_discover(me.side, me.card, options);
                    }
                }),
                ..E
            },
        ),
        // Timewarped Horror Rite: pick a minion, get an original copy of it, then give it a Dark
        // Gift.
        (
            "BG37_TW_L030",
            Script {
                spell: Some(|c, me, t| {
                    let Some(card) = c.minion(t).map(|m| m.normal_card()) else {
                        return;
                    };
                    let cands = [card];
                    let gifts = super::gifts::window_gifts(c);
                    let options = super::gifts::gifted_options(
                        c,
                        me.side,
                        &cands,
                        3,
                        &gifts,
                        Races::NONE,
                        false,
                    );
                    c.offer_discover(me.side, me.card, options);
                }),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ),
        // Timewarped Hahadron: whenever you play a Deathrattle or Rally minion, trigger its
        // Deathrattle and Rally effects.
        (
            "BG37_TW_L018",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Played { side, eid, .. } = e else {
                        return;
                    };
                    if *side != me.side || *eid == me.eid {
                        return;
                    }
                    let (has_dr, has_rally) = match c.minion(*eid) {
                        Some(m) => (
                            crate::script::minion_has(m, crate::script::Hook::Deathrattle),
                            crate::script::minion_has(m, crate::script::Hook::Rally),
                        ),
                        None => return,
                    };
                    if has_dr {
                        c.trigger_deathrattles(me.side, *eid);
                    }
                    if has_rally {
                        c.trigger_rally(me.side, *eid, 0);
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // Timewarped Blademaster: Mission: put 15 cards into your hand -> your Tavern spells
        // give an extra +5/+5 this game.
        (
            "BG37_TW_S013",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::CardAdded { side, .. } = e
                        && *side == me.side
                        && mission_add(c, me.eid, 15, 1)
                        && let Some(p) = c.player(me.side)
                    {
                        p.stats.spell_atk = p.stats.spell_atk.saturating_add(5 * me.g());
                        p.stats.spell_hp = p.stats.spell_hp.saturating_add(5 * me.g());
                    }
                }),
                listens: ev::CARD_ADDED,
                ..E
            },
        ),
        // Timewarped Gym-Bot: Mission: magnetize 3 Mechs onto this -> double this minion's
        // stats.
        (
            "BG37_TW_S019",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Magnetized { side, host, .. } = e else {
                        return;
                    };
                    if *side == me.side
                        && *host == me.eid
                        && mission_add(c, me.eid, 3, 1)
                        && let Some(m) = c.minion(me.eid)
                    {
                        let (a, h) = (m.atk, m.hp);
                        c.buff(me.eid, a, h);
                    }
                }),
                listens: ev::MAGNETIZED,
                ..E
            },
        ),
        // Timewarped Nightmare: Deathrattle: grant a different friendly Undead "Deathrattle:
        // summon a Timewarped Nightmare".
        (
            "BG37_TW_L027",
            Script {
                deathrattle: Some(|c, me| {
                    let cands: Vec<_> = c
                        .friendly_where(me.side, |m| m.is(Races::UNDEAD))
                        .into_iter()
                        .collect();
                    if let Some(&eid) = c.g.rng.pick(&cands)
                        && let Some(m) = c.minion_mut(eid)
                    {
                        m.gained_dr.push(me.card);
                    }
                }),
                ..E
            },
        ),
        // Timewarped Courier: Activate (2): Discover a Tier 4 Golden minion.
        (
            "BG37_TW_L009",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let ws: Vec<_> =
                        c.g.universe
                            .iter()
                            .copied()
                            .filter(|x| {
                                let d = db().get(*x);
                                d.kind == crate::cards::CardKind::Minion
                                    && d.tier == 4
                                    && c.g.pool.get(*x) > 0
                            })
                            .map(|x| (x, 1u64))
                            .collect();
                    let picked = c.weighted_distinct(ws, 3);
                    let options = picked
                        .into_iter()
                        .map(|x| {
                            let mut m = c.new_minion(me.side, x);
                            super::spells::make_golden(&mut m);
                            Item::Minion(m)
                        })
                        .collect();
                    c.offer_discover(me.side, me.card, options);
                })),
                ..E
            },
        ),
        // Timewarped Tickatus: Activate (2): Discover a Tier 3 Darkmoon Prize.
        (
            "BG37_TW_L040",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    super::darkmoon::discover_prize(c, me.side, me.card, 3);
                })),
                ..E
            },
        ),
        (
            "BG37_TW_S018",
            Script {
                activate: Some((4, TargetSpec::None, |c, me, _| {
                    discover_timewarp_minions(c, me, false)
                })),
                ..E
            },
        ),
        // Timewarped Nozdormu: Activate (0): Discover a 2-Cost card from the Major Timewarp.
        (
            "BG37_TW_L025",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    discover_timewarp_cards(c, me, true)
                })),
                ..E
            },
        ),
        // Timewarped Laboratory Assistant: Battlecry and Rally: add a Fodder to your next 3
        // Refreshes.
        (
            "BG37_TW_S007",
            Script {
                battlecry: Some(|c, me, _| c.add_fodder(me.side, me.g() as u8, 3)),
                rally: Some(|c, me, _| c.add_fodder(me.side, me.g() as u8, 3)),
                ..E
            },
        ),
        // Timewarped Fruit Vendor: Activate (0): get 3 Banana Bunches.
        (
            "BG37_TW_S015",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    give_n(c, me.side, "BG28_897", 3);
                })),
                ..E
            },
        ),
        // Timewarped Wolf Pup: Deathrattle: get a Blessing of Goldrinn.
        (
            "BG37_TW_S012",
            Script {
                deathrattle: Some(|c, me| give_one(c, me.side, "P372_S03")),
                ..E
            },
        ),
        // Timewarped Amalgam: Divine Shield, Taunt, Windfury, Poisonous; Deathrattle: summon
        // two 1/1 Plants.
        (
            "BG37_TW_L001",
            Script {
                deathrattle: Some(|c, me| summon_n(c, me, "UNG_999t2t1", 2, false)),
                ..E
            },
        ),
        // Timewarped Bronze Gatekeeper: Magnetic, Rugged. Static keywords only.
        (
            "BG37_TW_L003",
            Script {
                innate: Kw(Kw::MAGNETIC.0 | Kw::RUGGED.0),
                ..E
            },
        ),
        // Timewarped Eye of C'Thun: Start of Combat: gain your Deity's stats.
        (
            "BG37_TW_L012",
            Script {
                start_of_combat: Some(|c, me| {
                    let (a, h) = c
                        .player_ref(me.side)
                        .and_then(|p| p.deity.as_ref())
                        .map_or((0, 0), |d| (d.atk, d.hp));
                    c.buff(me.eid, a, h);
                }),
                ..E
            },
        ),
        // Timewarped Chrono-Rider: Battlecry, Deathrattle, Rally: get a Dragonstorm.
        (
            "BG37_TW_L024",
            Script {
                battlecry: Some(|c, me, _| give_one(c, me.side, "P372_S02")),
                deathrattle: Some(|c, me| give_one(c, me.side, "P372_S02")),
                rally: Some(|c, me, _| give_one(c, me.side, "P372_S02")),
                ..E
            },
        ),
        // Timewarped Feeder: Battlecry: make another friendly Murloc Golden.
        (
            "BG37_TW_L034",
            Script {
                battlecry: Some(|c, _me, t| {
                    if let Some(m) = c.minion_mut(t) {
                        super::spells::make_golden(m);
                    }
                }),
                battlecry_target: TargetSpec::FriendlyRaceOther(Races::MURLOC),
                ..E
            },
        ),
        // Timewarped Sweet Tooth: Battlecry and Deathrattle: get a Corrupted Coin.
        (
            "BG37_TW_L037",
            Script {
                battlecry: Some(|c, me, _| give_one(c, me.side, "BG36_303")),
                deathrattle: Some(|c, me| give_one(c, me.side, "BG36_303")),
                ..E
            },
        ),
        // Timewarped Thunder Knight: Battlecry and Deathrattle: get a Command Elemental.
        (
            "BG37_TW_L039",
            Script {
                battlecry: Some(|c, me, _| give_one(c, me.side, "P372_S01")),
                deathrattle: Some(|c, me| give_one(c, me.side, "P372_S01")),
                ..E
            },
        ),
        // Timewarped Minion Ball: Activate (3): another friendly minion gains this minion's
        // stats.
        (
            "BG37_TW_L002",
            Script {
                activate: Some((3, TargetSpec::FriendlyOther, |c, me, t| {
                    let (a, h) = c.minion(me.eid).map_or((0, 0), |m| (m.atk, m.hp));
                    c.buff(t, a, h);
                })),
                ..E
            },
        ),
        // Timewarped Rocking Decimator: Activate (1): another friendly Demon gets +15 Health
        // and Rugged.
        (
            "BG37_TW_L023",
            Script {
                activate: Some((
                    1,
                    TargetSpec::FriendlyRaceOther(Races::DEMON),
                    |c, _me, t| {
                        c.buff(t, 0, 15);
                        c.give_kw(t, Kw::RUGGED);
                    },
                )),
                ..E
            },
        ),
        // Timewarped Jujutsu Murloc: Rally: your Tavern spells give an extra +1/+1 this game.
        (
            "BG37_TW_S011",
            Script {
                rally: Some(|c, me, _| {
                    if let Some(p) = c.player(me.side) {
                        p.stats.spell_atk = p.stats.spell_atk.saturating_add(me.g());
                        p.stats.spell_hp = p.stats.spell_hp.saturating_add(me.g());
                    }
                }),
                ..E
            },
        ),
        // Timewarped Clan Trainer: Activate (2): double the stats of your two lowest-Attack
        // minions.
        (
            "BG37_TW_S010",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let mut v: Vec<_> = c
                        .friendly_where(me.side, |_| true)
                        .into_iter()
                        .filter_map(|eid| c.minion(eid).map(|m| (m.atk, eid)))
                        .collect();
                    v.sort_unstable();
                    for (_, eid) in v.into_iter().take(2) {
                        if let Some(m) = c.minion(eid) {
                            let (a, h) = (m.atk, m.hp);
                            c.buff(eid, a, h);
                        }
                    }
                })),
                ..E
            },
        ),
        // Timewarped Mechano-Fish: after a different friendly minion loses Divine Shield, gain
        // Divine Shield.
        (
            "BG37_TW_L021",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::ShieldLost { side, eid, .. } = e
                        && *side == me.side
                        && *eid != me.eid
                    {
                        c.give_kw(me.eid, Kw::DIVINE_SHIELD);
                    }
                }),
                listens: ev::SHIELD_LOST,
                ..E
            },
        ),
        // Timewarped Amalgam Warband: whenever you play a card, friendly minions of that tier
        // or higher get +2/+2 (+4/+4).
        (
            "BG37_TW_L041",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Played { side, played, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let tier = played.tier;
                    let ids: Vec<_> = c
                        .friendly_where(me.side, |m| m.tier >= tier)
                        .into_iter()
                        .collect();
                    for eid in ids {
                        c.buff(eid, 2 * me.g(), 2 * me.g());
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // Timewarped Tuskarr Captain: every 5 Gold you spend, cast a Blood Gem on each friendly
        // Quilboar.
        (
            "BG37_TW_L013",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::GoldSpent { side, amount } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter += *amount;
                    }
                    loop {
                        let counter = c.minion(me.eid).map_or(0, |m| m.counter);
                        if counter < 5 {
                            break;
                        }
                        if let Some(m) = c.minion_mut(me.eid) {
                            m.counter -= 5;
                        }
                        let ids: Vec<_> = c
                            .friendly_where(me.side, |m| m.is(Races::QUILBOAR))
                            .into_iter()
                            .collect();
                        for _ in 0..me.g() {
                            for &eid in &ids {
                                c.cast_spell(me.side, cid("BG20_GEM"), 0, eid, 0);
                            }
                        }
                    }
                }),
                listens: ev::GOLD_SPENT,
                ..E
            },
        ),
        // Timewarped K'thir: Activate (0): discard your whole hand; each card gives your
        // minions +5/+5 (+10/+10).
        (
            "BG37_TW_L019",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    for _ in 0..20 {
                        let hid = c.player(me.side).and_then(|p| p.hand.last()).map(|h| h.hid);
                        let Some(hid) = hid else { break };
                        if crate::recruit::discard_card(c, me.side, hid).is_none() {
                            break;
                        }
                        let ids: Vec<_> = c.friendly_where(me.side, |_| true).into_iter().collect();
                        for eid in ids {
                            c.buff(eid, 5 * me.g(), 5 * me.g());
                        }
                    }
                })),
                ..E
            },
        ),
        // Timewarped Amalgam Warband: Deathrattle: one friendly minion of each type gets
        // +2/+2 (+4/+4); playing a typeless minion improves this permanently.
        (
            "BG37_TW_L028",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Played { side, played, .. } = e else {
                        return;
                    };
                    if *side == me.side
                        && played.races == Races::NONE
                        && let Some(m) = c.minion_mut(me.eid)
                    {
                        m.counter += 1;
                    }
                }),
                listens: ev::PLAYED,
                deathrattle: Some(|c, me| {
                    let bonus = 2 + 2 * c.minion(me.eid).map_or(0, |m| m.counter);
                    for race in Races::ALL.iter() {
                        let eid = c
                            .friendly_where(me.side, |m| m.races.intersects(race))
                            .into_iter()
                            .next();
                        if let Some(eid) = eid {
                            c.buff(eid, bonus * me.g(), bonus * me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        // Timewarped Graverobber: Activate (0): destroy another friendly minion; until next
        // turn, gain "Deathrattle: summon that minion".
        (
            "BG37_TW_S016",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    let Some(card) = c.minion(t).map(|m| m.card) else {
                        return;
                    };
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.temp_dr.push(card);
                    }
                    c.destroy(t);
                })),
                ..E
            },
        ),
        // Timewarped Necromancer: Activate (0): discard a card; your leftmost Aberration gains
        // Reborn.
        (
            "BG37_TW_S021",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let hid = c.player(me.side).and_then(|p| p.hand.last()).map(|h| h.hid);
                    if let Some(hid) = hid {
                        crate::recruit::discard_card(c, me.side, hid);
                    }
                    let eid = c.player(me.side).and_then(|p| {
                        p.board
                            .iter()
                            .find(|m| m.is(Races::ABERRATION))
                            .map(|m| m.eid)
                    });
                    if let Some(eid) = eid {
                        c.give_kw(eid, Kw::REBORN);
                    }
                })),
                ..E
            },
        ),
        // Timewarped Echo Drake: Activate (0): cast Echoing Roar on this and another friendly
        // minion.
        (
            "BG37_TW_S028",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    c.cast_spell(me.side, cid("BG28_814"), 0, me.eid, 0);
                    c.cast_spell(me.side, cid("BG28_814"), 0, t, 0);
                })),
                ..E
            },
        ),
        // Timewarped Bubble Robot: Start of Combat: adjacent minions gain Divine Shield; if
        // they already have it, their shield takes 2 more hits.
        (
            "BG37_TW_L004",
            Script {
                start_of_combat: Some(|c, me| {
                    for n in c.neighbors(me.eid) {
                        if c.minion(n).is_some_and(|m| m.has(Kw::DIVINE_SHIELD)) {
                            if let Some(m) = c.minion_mut(n) {
                                m.shield_max += 2;
                                m.shield_hits += 2;
                            }
                        } else {
                            c.give_kw(n, Kw::DIVINE_SHIELD);
                        }
                    }
                }),
                ..E
            },
        ),
        // Timewarped Scrap Reaper: Activate (2): Discover 3 Magnetic Mechs.
        (
            "BG37_TW_L006",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let ws: Vec<_> =
                        c.g.universe
                            .iter()
                            .copied()
                            .filter(|x| {
                                let d = db().get(*x);
                                d.kind == crate::cards::CardKind::Minion
                                    && d.races.intersects(Races::MECH)
                                    && d.kw.has(Kw::MAGNETIC)
                                    && c.g.pool.get(*x) > 0
                            })
                            .map(|x| (x, 1u64))
                            .collect();
                    let picked = c.weighted_distinct(ws, 3);
                    let options = picked
                        .into_iter()
                        .map(|x| Item::Minion(c.new_minion(me.side, x)))
                        .collect();
                    c.offer_discover(me.side, me.card, options);
                })),
                ..E
            },
        ),
        // Timewarped Efficient Engineer: Activate (3): trigger all friendly end-of-turn
        // effects.
        (
            "BG37_TW_L011",
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    c.run_board_hook(me.side, |s| s.end_of_turn, me.g() as u32, "end of turn");
                })),
                ..E
            },
        ),
        // Timewarped Mirror Mage: Activate (0): get an original copy of a random friendly
        // minion (not a Timewarped one).
        (
            "BG37_TW_L022",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let cands: Vec<_> = c
                        .friendly_where(me.side, |m| !db().get(m.card).id.starts_with("BG37_TW_"))
                        .into_iter()
                        .filter_map(|eid| c.minion(eid).map(|m| m.card))
                        .collect();
                    if let Some(&card) = c.g.rng.pick(&cands) {
                        let m = c.new_minion(me.side, card);
                        c.add_to_hand(me.side, Item::Minion(m));
                    }
                })),
                ..E
            },
        ),
        // Timewarped Gnawing Rat: whenever another friendly Beast attacks, cast Blessing of
        // Goldrinn on it.
        (
            "BG37_TW_L005",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Attacks { side, attacker, .. } = e else {
                        return;
                    };
                    if *side == me.side
                        && *attacker != me.eid
                        && c.minion(*attacker).is_some_and(|m| m.is(Races::BEAST))
                    {
                        c.cast_spell(me.side, cid("P372_S03"), 0, *attacker, 0);
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // Timewarped Transformer: Deathrattle: your Deity gains +4/+4, improved by every card
        // you discarded this game.
        (
            "BG37_TW_L008",
            Script {
                deathrattle: Some(|c, me| {
                    let n = c.player(me.side).map_or(0, |p| p.stats.cards_discarded);
                    buff_deity(c, me.side, 4 * me.g() * (1 + n), 4 * me.g() * (1 + n));
                }),
                ..E
            },
        ),
        // Timewarped Steadfast Boar: after you use a Blood Gem on a minion, it gains Rugged
        // until next turn (3 times a turn).
        (
            "BG37_TW_L010",
            Script {
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                on_event: Some(|c, me, e| {
                    let Event::SpellCast {
                        side, card, target, ..
                    } = e
                    else {
                        return;
                    };
                    if *side != me.side || !is_blood_gem(*card) || *target == 0 {
                        return;
                    }
                    let Some(m) = c.minion_mut(me.eid).filter(|m| m.counter < 3) else {
                        return;
                    };
                    m.counter += 1;
                    c.give_kw_temp(*target, Kw::RUGGED);
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Timewarped Sanctuary Pod: at end of turn cast Holy Ward once, plus once per friendly
        // Divine Shield minion.
        (
            "BG37_TW_L032",
            Script {
                end_of_turn: Some(|c, me| {
                    let n = c
                        .friendly_where(me.side, |m| m.has(Kw::DIVINE_SHIELD))
                        .len();
                    for _ in 0..(1 + n) * me.g() as usize {
                        c.cast_spell(me.side, cid("BG33_817"), 0, 0, 0);
                    }
                }),
                ..E
            },
        ),
        // Timewarped Story: give a minion every extra keyword.
        (
            "BG37_TW_L036",
            Script {
                spell: Some(|c, _me, t| {
                    for kw in [
                        Kw::TAUNT,
                        Kw::DIVINE_SHIELD,
                        Kw::WINDFURY,
                        Kw::REBORN,
                        Kw::VENOMOUS,
                        Kw::POISONOUS,
                        Kw::CLEAVE,
                        Kw::RUGGED,
                        Kw::MAGNETIC,
                    ] {
                        c.give_kw(t, kw);
                    }
                }),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ),
        // Timewarped Void Ritualist: after you discard a card, get a copy of it (3 times a
        // turn).
        (
            "BG37_TW_L042",
            Script {
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                on_event: Some(|c, me, e| {
                    let Event::Discarded { side, card } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let Some(m) = c.minion_mut(me.eid).filter(|m| m.counter < 3) else {
                        return;
                    };
                    m.counter += 1;
                    c.give_card(me.side, *card);
                }),
                listens: ev::DISCARDED,
                ..E
            },
        ),
        // Timewarped Hunk: after you cast a spell on this, get a Growing Ooze (twice a turn).
        (
            "BG37_TW_S029",
            Script {
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                on_event: Some(|c, me, e| {
                    let Event::SpellCast { side, target, .. } = e else {
                        return;
                    };
                    if *side != me.side || *target != me.eid {
                        return;
                    }
                    let Some(m) = c.minion_mut(me.eid).filter(|m| m.counter < 2) else {
                        return;
                    };
                    m.counter += 1;
                    give_n(c, me.side, "P372_M38t", 1);
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Timewarped Spawn of N'Zoth: Deathrattle: your Deity gains this minion's maximum
        // stats.
        (
            "BG37_TW_L035",
            Script {
                deathrattle: Some(|c, me| {
                    let (a, h) = c.minion(me.eid).map_or_else(
                        || {
                            let d = db().get(me.card);
                            (d.atk, d.hp)
                        },
                        |m| (m.atk, m.max_hp),
                    );
                    buff_deity(c, me.side, a, h);
                }),
                ..E
            },
        ),
        // Timewarped Duplicator: Deathrattle: discard your rightmost 2 cards to summon a
        // Timewarped Duplicator.
        (
            "BG37_TW_L029",
            Script {
                deathrattle: Some(|c, me| {
                    for _ in 0..2 {
                        let hid = c.player(me.side).and_then(|p| p.hand.last()).map(|h| h.hid);
                        if let Some(hid) = hid {
                            crate::recruit::discard_card(c, me.side, hid);
                        }
                    }
                    summon_n(c, me, "BG37_TW_L029", 1, me.golden);
                }),
                ..E
            },
        ),
        // Timewarped Scrap Smith: Battlecry and Deathrattle: get a Blood Gem that grants
        // Taunt, Divine Shield or Reborn to a Quilboar.
        (
            "BG37_TW_S031",
            Script {
                battlecry: Some(|c, me, _| scrap_gem(c, me)),
                deathrattle: Some(scrap_gem),
                ..E
            },
        ),
        // Timewarped Surging Elemental: whenever you play an Elemental, cast a random Elemental
        // Incantation on it.
        (
            "BG37_TW_S022",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Played {
                        side, eid, played, ..
                    } = e
                    else {
                        return;
                    };
                    if *side != me.side
                        || played.source == me.eid
                        || !played.races.intersects(Races::ELEMENTAL)
                    {
                        return;
                    }
                    if let Some(&id) =
                        c.g.rng
                            .pick(&["P372_S04", "P372_S05", "P372_S06", "P372_S07"])
                    {
                        c.cast_spell(me.side, cid(id), 0, *eid, 0);
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // Timewarped Boar Prophet: after you play a Quilboar, get a Blood Gem and use it on
        // this minion.
        (
            "BG37_TW_S025",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Played { side, played, .. } = e else {
                        return;
                    };
                    if *side == me.side
                        && played.source != me.eid
                        && played.races.intersects(Races::QUILBOAR)
                    {
                        c.give_card(me.side, cid("BG20_GEM"));
                        c.cast_spell(me.side, cid("BG20_GEM"), 0, me.eid, 0);
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // Timewarped Bladefang: whenever a friendly Deathrattle minion dies, your Tavern spells
        // give an extra +1 Attack this game.
        (
            "BG37_TW_L031",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Died { side, card, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let has_dr = script(*card).is_some_and(|s| s.deathrattle.is_some());
                    if has_dr && let Some(p) = c.player(me.side) {
                        p.stats.spell_atk = p.stats.spell_atk.saturating_add(me.g());
                    }
                }),
                listens: ev::DIED,
                ..E
            },
        ),
        // Timewarped Fear Guardian: after you cast a Tavern spell, add 2 Fodder to your next
        // Refresh.
        (
            "BG37_TW_L038",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        c.add_fodder(me.side, 2 * me.g() as u8, 1);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Timewarped Front Desk / Future Fighter: passive price auras implemented in
        // `recruit.rs` (`spell_price` / `slot_price`); an empty script is enough to be offered.
        ("BG37_TW_L007", E),
        ("BG37_TW_L015", E),
        // Timewarped Piggy Bank: 2 Gold, +1 each turn in hand.
        (
            "BG37_TW_S024",
            Script {
                spell: Some(piggy_bank_spend),
                start_of_turn: Some(piggy_bank_tick),
                flags: flag::TURN_IN_HAND,
                ..E
            },
        ),
        // Timewarped Twilight Interceptor: random Chromadrake, then its Battlecry.
        (
            "BG37_TW_S035",
            Script {
                end_of_turn: Some(twilight_interceptor),
                ..E
            },
        ),
        // Timewarped Lost City Looter: low-Tier Tavern minions become Bounties.
        (
            "BG37_TW_L020",
            Script {
                on_attach: Some(lost_city_looter),
                on_fill_shop: Some(lost_city_looter),
                ..E
            },
        ),
        // Timewarped Wisdomball: Refreshes this turn occasionally become helpful (a
        // one-type Tavern page, handled in `recruit.rs::helpful_refresh`).
        (
            "BG37_TW_L044",
            Script {
                spell: Some(wisdomball_helpful),
                ..E
            },
        ),
        // Timewarped Holmes: Activate (0), guess a minion from the next opponent's warband.
        (
            "BG37_TW_S017",
            Script {
                activate: Some((0, TargetSpec::None, holmes_guess)),
                ..E
            },
        ),
        // Timewarped Clean-up Bot: on sell, get a Satellite with its stats and extra keywords.
        (
            "BG37_TW_S026",
            Script {
                on_sell: Some(cleanup_bot),
                ..E
            },
        ),
        // Timewarped Reflection Engineer: copies the Tavern spell onto its left neighbour.
        (
            "BG37_TW_S027",
            Script {
                on_event: Some(reflection_engineer),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Timewarped Shining Guardian: Divine Shield damage becomes Attack.
        (
            "BG37_TW_L017",
            Script {
                on_event: Some(shining_guardian),
                listens: ev::SHIELD_PREVENTED,
                ..E
            },
        ),
        // Power of ...: five 37.2 Timewarp spells that make a named Hero Power your second one.
        ("BG37_TW_S001", power_of_script()),
        ("BG37_TW_S002", power_of_script()),
        ("BG37_TW_S003", power_of_script()),
        ("BG37_TW_S004", power_of_script()),
        ("BG37_TW_S005", power_of_script()),
    ]
}

fn power_of_script() -> Script {
    Script {
        spell: Some(second_power),
        flags: flag::CAST_ON_BUY,
        ..E
    }
}
