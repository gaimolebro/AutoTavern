//! 37.2「坚韧」：被攻击时受到的伤害减半（向上取整）。

mod common;
use common::*;

/// 1/4 坚韧（P372_M29 强韧地狱犬）：被 7 点攻击打到只吃 4 点。
#[test]
fn rugged_halves_attack_damage_rounding_up() {
    let mut g = game(1);
    set_board(&mut g, 0, &["P372_M29"]);
    let eid = g.players[0].board[0].eid;
    let mut c = combat_ctx(&mut g);
    assert_eq!(c.damage_from_attack(0, eid, 7), 4);
    assert_eq!(c.minion(eid).unwrap().hp, 0);

    let mut g = game(2);
    set_board(&mut g, 0, &["P372_M29"]);
    let eid = g.players[0].board[0].eid;
    let mut c = combat_ctx(&mut g);
    assert_eq!(c.damage_from_attack(0, eid, 5), 3);
    assert_eq!(c.minion(eid).unwrap().hp, 1);
}

/// 只有攻击伤害减半；法术 / 亡语那类直接走 `damage` 的照常吃满。
#[test]
fn rugged_does_not_reduce_plain_damage() {
    let mut g = game(3);
    set_board(&mut g, 0, &["P372_M29"]);
    let eid = g.players[0].board[0].eid;
    let mut c = combat_ctx(&mut g);
    assert_eq!(c.damage(0, eid, 3), 3);
    assert_eq!(c.minion(eid).unwrap().hp, 1);
}

/// 没有坚韧的普通随从照常吃满攻击伤害。
#[test]
fn plain_minion_takes_full_attack_damage() {
    let mut g = game(4);
    set_board(&mut g, 0, &["BG24_300"]); // 瞌睡雏龙 0/4，无坚韧
    let eid = g.players[0].board[0].eid;
    let mut c = combat_ctx(&mut g);
    assert_eq!(c.damage_from_attack(0, eid, 5), 5);
    assert!(!c.minion(eid).unwrap().alive());
}
