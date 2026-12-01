//! 37.2「元素祈咒」：给一个随从加属性；目标若是元素，再获得直到下回合的关键词。

mod common;
use common::*;

const INCANTATIONS: [&str; 4] = ["P372_S04", "P372_S05", "P372_S06", "P372_S07"];

/// 手里的祈咒张数。
fn hand_incantations(g: &Game, p: PlayerId) -> Vec<String> {
    g.players[p]
        .hand
        .iter()
        .map(|it| db().get(it.item.card()).id.clone())
        .filter(|id| INCANTATIONS.contains(&id.as_str()))
        .collect()
}

/// 号令元素：获取全部 4 张元素祈咒。
#[test]
fn command_the_elementals_gives_all_four() {
    let mut g = game(21);
    set_board(&mut g, 0, &["BG30_MagicItem_442t"]);
    give(&mut g, 0, "P372_S01");
    g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
    let mut got = hand_incantations(&g, 0);
    got.sort();
    assert_eq!(got, {
        let mut v: Vec<String> = INCANTATIONS.iter().map(|s| s.to_string()).collect();
        v.sort();
        v
    });
}

/// 热火舞者：战吼随机给一张祈咒。
#[test]
fn hot_dancer_battlecry_gives_one_incantation() {
    let mut g = game(22);
    give(&mut g, 0, "P372_M16");
    play_last(&mut g, 0);
    assert_eq!(g.players[0].board.len(), 1);
    assert_eq!(hand_incantations(&g, 0).len(), 1);
}

/// 热火舞者：亡语再给一张。
#[test]
fn hot_dancer_deathrattle_gives_one_incantation() {
    let mut g = game(23);
    set_board(&mut g, 0, &["P372_M16"]);
    let eid = g.players[0].board[0].eid;
    {
        let mut c = combat_ctx(&mut g);
        c.destroy(eid);
        c.resolve_deaths();
    }
    assert_eq!(hand_incantations(&g, 0).len(), 1);
}

/// 海啸冲浪者：回合结束时给一张。
#[test]
fn tsunami_surfer_end_of_turn_gives_one_incantation() {
    let mut g = game(24);
    set_board(&mut g, 0, &["P372_M59"]);
    g.players[0].board[0].hp = 200;
    g.players[0].board[0].max_hp = 200;
    end_turn_all(&mut g);
    assert_eq!(hand_incantations(&g, 0).len(), 1);
}

/// 5 本的两张（号令元素、水之祈咒）也必须在法术池里，否则高本商店永远刷不到。
#[test]
fn tier5_spells_are_in_spell_universe() {
    let g = game(25);
    for id in ["P372_S01", "P372_S07", "P372_S04", "P372_S05", "P372_S06"] {
        assert!(g.spell_universe.contains(&cid(id)), "{id} 不在法术池");
    }
}

/// 4 张祈咒、号令元素、两张给祈咒的随从都有脚本，应算已实现。
#[test]
fn incantation_cards_are_implemented() {
    for id in [
        "P372_S01", "P372_S04", "P372_S05", "P372_S06", "P372_S07", "P372_M16", "P372_M59",
    ] {
        assert!(taverngym::script::implemented(cid(id)), "{id} 应该有脚本");
    }
}

/// 火之祈咒（P372_S06）：元素得 +4/+4 并临时获得复生。
#[test]
fn fire_incantation_gives_stats_and_temp_reborn_to_elemental() {
    let mut g = game(11);
    set_board(&mut g, 0, &["BG27_012"]); // 海中召唤师 2/4 元素
    let before = stats(&g, 0)[0];
    give(&mut g, 0, "P372_S06");
    cast_on(&mut g, 0, 0);
    let m = &g.players[0].board[0];
    assert_eq!((m.atk, m.hp), (before.0 + 4, before.1 + 4));
    assert!(m.has(Kw::REBORN));
    assert!(m.temp_kw.has(Kw::REBORN), "复生必须是临时的");
}

/// 土之祈咒（P372_S05）对非元素：只加 +3/+3，不给嘲讽。
#[test]
fn earth_incantation_on_non_elemental_only_buffs() {
    let mut g = game(12);
    set_board(&mut g, 0, &["BG30_MagicItem_442t"]); // 鲜血魔像 1/1，无种族无关键词
    give(&mut g, 0, "P372_S05");
    cast_on(&mut g, 0, 0);
    let m = &g.players[0].board[0];
    assert_eq!((m.atk, m.hp), (4, 4));
    assert!(!m.has(Kw::TAUNT));
    assert!(!m.temp_kw.has(Kw::TAUNT));
}

/// 水之祈咒（P372_S07）：元素 +6/+6 且临时圣盾；气之祈咒（P372_S04）+5/+5 且临时风怒。
#[test]
fn water_and_air_incantations_on_elemental() {
    let mut g = game(13);
    set_board(&mut g, 0, &["BG27_012", "BG27_012"]);
    give(&mut g, 0, "P372_S07");
    cast_on(&mut g, 0, 0);
    let m = &g.players[0].board[0];
    assert_eq!((m.atk, m.hp), (8, 10));
    assert!(m.temp_kw.has(Kw::DIVINE_SHIELD));

    give(&mut g, 0, "P372_S04");
    cast_on(&mut g, 0, 1);
    let m = &g.players[0].board[1];
    assert_eq!((m.atk, m.hp), (7, 9));
    assert!(m.temp_kw.has(Kw::WINDFURY));
}

/// 「直到下回合」：回合结束后临时关键词消失，属性留下。
#[test]
fn temp_keyword_expires_next_turn() {
    let mut g = game(14);
    set_board(&mut g, 0, &["BG27_012"]); // 2/4 元素
    give(&mut g, 0, "P372_S05");
    cast_on(&mut g, 0, 0);
    assert!(g.players[0].board[0].temp_kw.has(Kw::TAUNT));

    // 撑过一整个回合（含战斗）：临时关键词被清掉。
    g.players[0].board[0].hp = 200;
    g.players[0].board[0].max_hp = 200;
    let (atk, hp) = stats(&g, 0)[0];
    end_turn_all(&mut g);
    let m = &g.players[0].board[0];
    assert!(!m.temp_kw.has(Kw::TAUNT), "临时关键词应在下回合清掉");
    assert_eq!((m.atk, m.hp), (atk, hp), "属性是永久的");
}
