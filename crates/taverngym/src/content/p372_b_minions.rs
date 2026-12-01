//! 37.2 新卡 B 类（补现有事件/计数器/酒馆减费即可）的随从脚本。
//!
//! 这批卡复用现有事件：购买、施法、被攻击、失去圣盾、磁力、召唤、复仇、
//! 回合开始/结束和铸币计数器；只有“友方获得额外关键词”需要新增事件。

use super::*;

fn all_friendly_buff(c: &mut Ctx, side: Side, a: i32, h: i32) {
    for eid in c.friendly(side) {
        if c.combat {
            c.buff(eid, a, h);
        } else {
            c.buff_perm(side, eid, a, h);
        }
    }
}

fn temp_keyword(c: &mut Ctx, eid: EntityId) {
    let have = c.minion(eid).map_or(Kw::NONE, |m| m.kw);
    let pool: Vec<Kw> = BONUS_KWS
        .iter()
        .copied()
        .filter(|k| !have.has(*k))
        .collect();
    if let Some(k) = c.g.rng.pick(&pool).copied() {
        c.give_kw_temp(eid, k);
    }
}

/// M05: after you spend 5 Gold, gain a random extra keyword until next turn.
fn m05_keyword(c: &mut Ctx, me: Me) {
    temp_keyword(c, me.eid);
}

/// M07/M30: take one Gold off every card currently in the Tavern.
fn discount_shop(c: &mut Ctx, side: Side, only: Option<&[usize]>) {
    let Some(p) = c.owner[side] else {
        return;
    };
    let minion_base = c.g.minion_price(p);
    let slots: Vec<usize> = match only {
        Some(x) => x.to_vec(),
        None => (0..c.g.players[p].shop.len()).collect(),
    };
    for i in slots {
        let card = c.g.players[p].shop[i].item.card();
        let base = match &c.g.players[p].shop[i].item {
            Item::Minion(_) => minion_base,
            _ => c.g.spell_price(p, card),
        };
        let cur = c.g.players[p].shop[i]
            .price
            .unwrap_or(base)
            .saturating_sub(1)
            .max(0);
        c.g.players[p].shop[i].price = Some(cur);
    }
}

/// M30: pick two random Tavern slots at the start of the turn.
fn m30_discount(c: &mut Ctx, me: Me) {
    let Some(p) = c.owner[me.side] else {
        return;
    };
    let n = c.g.players[p].shop.len();
    if n == 0 {
        return;
    }
    let mut picks: Vec<usize> = (0..n).collect();
    for i in (1..picks.len()).rev() {
        let j = c.g.rng.below(i + 1);
        picks.swap(i, j);
    }
    picks.truncate(2);
    discount_shop(c, me.side, Some(&picks));
}

/// M62: summon tentacles and give each the source's Attack.
fn spawn_tentacles(c: &mut Ctx, me: Me, pos: usize) {
    let atk = c.minion(me.eid).map_or(0, |m| m.atk);
    let ids = c.summon_card(me.side, pos, cid("P372_M62t"), 2);
    for id in ids {
        c.buff(id, atk, 0);
    }
}

/// M61: summon an Ape, improved by Tavern spells cast this game.
fn spawn_ape(c: &mut Ctx, me: Me, pos: usize) {
    let n = c
        .player_ref(me.side)
        .map_or(0, |p| p.stats.tavern_spells_cast + 1);
    let id = c.summon_card(me.side, pos, cid("P372_M61t"), 1);
    if let Some(&id) = id.first() {
        let a = 2 * n * me.g();
        let h = 2 * n * me.g();
        c.buff(id, a, h);
    }
}

/// M15: one minion of each type gets +3/+3 (improved by its own counter).
fn m15_end_of_turn(c: &mut Ctx, me: Me) {
    const TYPES: [Races; 11] = [
        Races::BEAST,
        Races::MURLOC,
        Races::DEMON,
        Races::MECH,
        Races::UNDEAD,
        Races::PIRATE,
        Races::ELEMENTAL,
        Races::QUILBOAR,
        Races::DRAGON,
        Races::ABERRATION,
        Races::NAGA,
    ];
    let k = c.minion(me.eid).map_or(0, |m| m.counter) + 1;
    let a = 3 * me.g() * k;
    for r in TYPES {
        let cands: Vec<EntityId> = c
            .friendly(me.side)
            .into_iter()
            .filter(|e| c.minion(*e).is_some_and(|m| m.is(r)))
            .collect();
        if let Some(&e) = c.g.rng.pick(&cands) {
            c.buff(e, a, a);
        }
    }
    if let Some(m) = c.minion_mut(me.eid) {
        m.counter += 1;
    }
}

/// M65: at end of turn, give Elementals +3/+3 once per distinct extra keyword.
fn m65_end_of_turn(c: &mut Ctx, me: Me) {
    let times = distinct_bonus_keywords(c, me.side) + 1;
    for _ in 0..times {
        let els: Vec<EntityId> = c
            .friendly(me.side)
            .into_iter()
            .filter(|e| c.minion(*e).is_some_and(|m| m.is(Races::ELEMENTAL)))
            .collect();
        for e in els {
            c.buff(e, 3 * me.g(), 3 * me.g());
        }
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // 巨龙风暴：使你的龙获得“回合结束时 +2/+2”（可叠加）。
        (
            "P372_S02",
            Script {
                spell: Some(|c, me, _| {
                    c.bump_player_stat(me.side, |s| s.dragon_storm += 1);
                }),
                ..E
            },
        ),
        // 圣洁庇护：使你具有圣盾的随从获得 +6 攻击力。
        (
            "BG33_817",
            Script {
                spell: Some(|c, me, _| {
                    for eid in c.friendly(me.side) {
                        if c.minion(eid).is_some_and(|m| m.has(Kw::DIVINE_SHIELD)) {
                            c.buff(eid, 6, 0);
                        }
                    }
                }),
                ..E
            },
        ),
        // M02 豪壮的新兵：战吼，使手牌中一张随从牌获得 +6/+6，本回合每施放一个酒馆法术重复一次。
        (
            "P372_M02",
            Script {
                battlecry_target: TargetSpec::HandMinion,
                battlecry: Some(|c, me, t| {
                    if t == 0 {
                        return;
                    }
                    let times = c
                        .player_ref(me.side)
                        .map_or(1, |p| p.stats.tavern_spells_cast_turn + 1);
                    c.buff(t, 6 * me.g() * times, 6 * me.g() * times);
                }),
                ..E
            },
        ),
        // M05 残暴的刺棘野猪人：花掉 5 枚铸币后，直到下回合随机获得一个额外关键词。
        (
            "P372_M05",
            Script {
                on_event: Some(|c, me, e| gold_counter(c, me, e, 5, m05_keyword)),
                listens: ev::GOLD_SPENT,
                ..E
            },
        ),
        // M07 违规的银行职员：发动（1），酒馆里的所有牌减 1 费。
        (
            "P372_M07",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    discount_shop(c, me.side, None)
                })),
                ..E
            },
        ),
        // M11 无畏的冒险者：战吼，对另一个友方野猪人打宝石，每有一个不同的额外关键词重复一次。
        (
            "P372_M11",
            Script {
                battlecry_target: TargetSpec::FriendlyRaceOther(Races::QUILBOAR),
                battlecry: Some(|c, me, t| {
                    if t == 0 {
                        return;
                    }
                    let times = distinct_bonus_keywords(c, me.side) + 1;
                    gems_on(c, me.side, t, times * me.g());
                }),
                ..E
            },
        ),
        // M12 防御机械体：每当本随从被攻击，使一个不同的友方随从获得圣盾。
        (
            "P372_M12",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Attacks { defender, .. } = e else {
                        return;
                    };
                    if *defender != me.eid {
                        return;
                    }
                    let cands: Vec<EntityId> = c
                        .friendly(me.side)
                        .into_iter()
                        .filter(|e| {
                            *e != me.eid && c.minion(*e).is_some_and(|m| !m.has(Kw::DIVINE_SHIELD))
                        })
                        .collect();
                    if let Some(&t) = c.g.rng.pick(&cands) {
                        c.give_kw(t, Kw::DIVINE_SHIELD);
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // M13 沙漠决斗者：每当一个友方元素获得额外关键词，使你的随从 +6/+6。
        (
            "P372_M13",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::KeywordGained { side, eid, .. } = e else {
                        return;
                    };
                    if *side == me.side && c.minion(*eid).is_some_and(|m| m.is(Races::ELEMENTAL)) {
                        all_friendly_buff(c, me.side, 6 * me.g(), 6 * me.g());
                    }
                }),
                listens: ev::KEYWORD_GAINED,
                ..E
            },
        ),
        // M14 飘荡灯神：每当一个友方元素获得额外关键词，自身 +3/+4。
        (
            "P372_M14",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::KeywordGained { side, eid, .. } = e else {
                        return;
                    };
                    if *side == me.side && c.minion(*eid).is_some_and(|m| m.is(Races::ELEMENTAL)) {
                        c.buff(me.eid, 3 * me.g(), 4 * me.g());
                    }
                }),
                listens: ev::KEYWORD_GAINED,
                ..E
            },
        ),
        // M15 多面乐师：回合结束，每个类型各一个友方随从 +3/+3，并提升此效果。
        (
            "P372_M15",
            Script {
                end_of_turn: Some(m15_end_of_turn),
                ..E
            },
        ),
        // M21 自由斗士：购买一张 2 费或以下的牌后，你的海盗 +4/+4。
        (
            "P372_M21",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Bought { side, price, .. } = e else {
                        return;
                    };
                    if *side == me.side && *price <= 2 {
                        for eid in c.friendly(me.side) {
                            if c.minion(eid).is_some_and(|m| m.is(Races::PIRATE)) {
                                c.buff(eid, 4 * me.g(), 4 * me.g());
                            }
                        }
                    }
                }),
                listens: ev::BOUGHT,
                ..E
            },
        ),
        // M22 未来的斗士：回合结束，下一张战吼随从牌减 1 费。
        (
            "P372_M22",
            Script {
                end_of_turn: Some(|c, me| {
                    c.bump_player_stat(me.side, |s| s.battlecry_discount += me.g());
                }),
                ..E
            },
        ),
        // M23 鳄鱼人园丁：使用 3 张随从牌后，随机获取一张等级 3 酒馆法术。
        (
            "P372_M23",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Played { side, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let n = {
                        let p = c.player(me.side).unwrap();
                        p.stats.minions_since_spell_reward + 1
                    };
                    if n < 3 {
                        c.bump_player_stat(me.side, |s| s.minions_since_spell_reward = n);
                        return;
                    }
                    c.bump_player_stat(me.side, |s| s.minions_since_spell_reward = 0);
                    for _ in 0..me.g() {
                        if let Some(sp) = c.random_spell(|d| d.tier == 3) {
                            c.give_card(me.side, sp);
                        }
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // M24 墓地潜伏者：发动（0），消灭另一个友方亡灵，获得 2 枚铸币。
        (
            "P372_M24",
            Script {
                activate: Some((
                    0,
                    TargetSpec::FriendlyRaceOther(Races::UNDEAD),
                    |c, me, t| {
                        if t != 0 {
                            c.destroy(t);
                            c.gain_gold(me.side, 2);
                        }
                    },
                )),
                ..E
            },
        ),
        // M28 硬锤英雄：友方失去圣盾时，你的随从 +1/+1；每次磁力吸附后提升。
        (
            "P372_M28",
            Script {
                on_event: Some(|c, me, e| match e {
                    Event::ShieldLost { side, .. } if *side == me.side => {
                        let k = c.minion(me.eid).map_or(1, |m| m.counter + 1);
                        all_friendly_buff(c, me.side, k, k);
                    }
                    Event::Magnetized { side, .. } if *side == me.side => {
                        if let Some(m) = c.minion_mut(me.eid) {
                            m.counter += 1;
                        }
                    }
                    _ => {}
                }),
                listens: ev::SHIELD_LOST | ev::MAGNETIZED,
                ..E
            },
        ),
        // M30 恶意砍价者：回合开始，随机使酒馆里的两张牌减 1 费。
        (
            "P372_M30",
            Script {
                start_of_turn: Some(m30_discount),
                ..E
            },
        ),
        // M32 裂地元素：亡语，使你的元素 +2/+2，本局每使用一张元素牌提升。
        (
            "P372_M32",
            Script {
                deathrattle: Some(|c, me| {
                    let n = c
                        .player_ref(me.side)
                        .map_or(1, |p| p.stats.elementals_played + 1);
                    let els: Vec<EntityId> = c
                        .friendly(me.side)
                        .into_iter()
                        .filter(|e| c.minion(*e).is_some_and(|m| m.is(Races::ELEMENTAL)))
                        .collect();
                    for e in els {
                        c.buff(e, 2 * n, 2 * n);
                    }
                }),
                ..E
            },
        ),
        // M35 无情的看守：复仇（4），对生命值最高的敌人造成自身攻击力伤害。
        (
            "P372_M35",
            Script {
                avenge: Some((4, 4, |c, me| {
                    let atk = c.minion(me.eid).map_or(0, |m| m.atk);
                    let cands: Vec<EntityId> = c.boards[1 - me.side]
                        .iter()
                        .filter(|m| m.alive())
                        .map(|m| m.eid)
                        .collect();
                    let best = cands
                        .into_iter()
                        .max_by_key(|e| c.minion(*e).map_or((0, 0), |m| (m.hp, m.max_hp)));
                    if let Some(t) = best {
                        c.damage(me.eid, t, atk);
                    }
                })),
                ..E
            },
        ),
        // M36 散漫的睡魔：坚韧；每当被攻击，随机获取一张酒馆法术。
        (
            "P372_M36",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Attacks { defender, .. } = e else {
                        return;
                    };
                    if *defender != me.eid {
                        return;
                    }
                    for _ in 0..me.g() {
                        if let Some(sp) = c.random_spell(|_| true) {
                            c.give_card(me.side, sp);
                        }
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // M39 化骨亡灵：每当对本随从施法，召唤一个 1/1 骷髅；每回合限 3 次。
        (
            "P372_M39",
            Script {
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                on_event: Some(|c, me, e| {
                    let Event::SpellCast { target, .. } = e else {
                        return;
                    };
                    if *target != me.eid {
                        return;
                    }
                    let used = c.minion(me.eid).map_or(3, |m| m.counter);
                    if used >= 3 {
                        return;
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter += 1;
                    }
                    for _ in 0..me.g() {
                        c.summon_card(me.side, me.pos, cid("BG_ICC_026t"), 1);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // M47 鳞甲龙君：发动（2）施放巨龙风暴；使用龙牌后复原。
        (
            "P372_M47",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    c.you_cast(me.side, cid("P372_S02"), 0, 0, 0);
                })),
                on_event: Some(|c, me, e| {
                    let Event::Played { side, played, .. } = e else {
                        return;
                    };
                    if *side == me.side
                        && played.races.intersects(Races::DRAGON)
                        && let Some(m) = c.minion_mut(me.eid)
                    {
                        m.activations = 0;
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // M53 电涌圣洁庇护机：对本随从施法后，施放圣洁庇护。
        (
            "P372_M53",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::SpellCast { target, .. } = e else {
                        return;
                    };
                    if *target == me.eid {
                        c.cast_spell(me.side, cid("BG33_817"), 0, me.eid, 0);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // M54 污秽拷问者：召唤畸变怪时使其 +3 攻，本局每弃一张牌提升。
        (
            "P372_M54",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Summoned { side, eid } = e else {
                        return;
                    };
                    if *side != me.side || *eid == me.eid {
                        return;
                    }
                    if c.minion(*eid).is_some_and(|m| m.is(Races::ABERRATION)) {
                        let n = c.player_ref(me.side).map_or(0, |p| p.stats.cards_discarded);
                        c.buff(*eid, 3 + n, 0);
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // M55 神殿守卫：发动（0），使另一个友方随从获得两个随机额外关键词直到下回合。
        (
            "P372_M55",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, _me, t| {
                    if t != 0 {
                        temp_keyword(c, t);
                        temp_keyword(c, t);
                    }
                })),
                ..E
            },
        ),
        // M61 强大的尤尔查：亡语召唤 2/2 猿猴，本局每施放一个酒馆法术提升。
        (
            "P372_M61",
            Script {
                deathrattle: Some(|c, me| spawn_ape(c, me, me.pos)),
                ..E
            },
        ),
        // M62 孢林感染者：亡语召唤两个 1/1 触手，并使其获得本随从攻击力。
        (
            "P372_M62",
            Script {
                deathrattle: Some(|c, me| spawn_tentacles(c, me, me.pos)),
                ..E
            },
        ),
        // M64 虚触大地祭司：每当一个友方随从获得额外关键词，对所有随从各打 2 张鲜血宝石。
        (
            "P372_M64",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::KeywordGained { side, .. } = e else {
                        return;
                    };
                    if *side != me.side {
                        return;
                    }
                    let all: Vec<EntityId> = c.friendly(me.side);
                    for eid in all {
                        gems_on(c, me.side, eid, 2 * me.g());
                    }
                }),
                listens: ev::KEYWORD_GAINED,
                ..E
            },
        ),
        // M65 观潮元素：回合结束，你的元素 +3/+3，每有一个不同的额外关键词重复一次。
        (
            "P372_M65",
            Script {
                end_of_turn: Some(m65_end_of_turn),
                ..E
            },
        ),
    ]
}
