//! 37.2 两个新英雄：伊特努丝（永恒黎明）与 大头目梵妮莎（战术利刃）。

mod common;
use common::*;

fn set_hero(g: &mut Game, hero: &str, power: &str) {
    g.players[0].hero = Some(cid(hero));
    g.set_hero_power(0, 0, cid(power));
}

/// 两个新英雄都要能进英雄选择。
#[test]
fn new_heroes_are_offered_in_hero_select() {
    let mut seen = std::collections::HashSet::new();
    for seed in 1..=300u64 {
        let g = Game::new(seed, RulesConfig::default());
        for p in &g.players {
            if let Some(Pending::HeroSelect { options }) = p.pending.last() {
                for o in options {
                    seen.insert(db().get(*o).id.clone());
                }
            }
        }
    }
    for id in ["BG37_HERO_100", "BG37_HERO_101"] {
        assert!(seen.contains(id), "{id} 没进英雄选择");
    }
}

/// 梵妮莎：本回合没买随从 → 发现 1 本。
#[test]
fn vanessa_discovers_tier_one_without_purchases() {
    let mut g = game(41);
    set_hero(&mut g, "BG37_HERO_101", "BG37_HERO_101p");
    g.players[0].stats.minions_bought_turn = 0;
    g.apply(0, Action::HeroPower(0)).unwrap();
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(g.players[0].hand.len(), 1);
    assert_eq!(db().get(g.players[0].hand[0].item.card()).tier, 1);
}

/// 梵妮莎：本回合买了 2 个随从 → 发现 3 本。
#[test]
fn vanessa_raises_the_tier_with_each_minion_bought() {
    let mut g = game(42);
    set_hero(&mut g, "BG37_HERO_101", "BG37_HERO_101p");
    g.players[0].stats.minions_bought_turn = 2;
    g.players[0].powers[0].uses_turn = 0;
    g.players[0].gold = 10;
    g.apply(0, Action::HeroPower(0)).unwrap();
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(db().get(g.players[0].hand[0].item.card()).tier, 3);
}

/// 伊特努丝：第一回合直接跳过（没铸币），改为打开大型时空扭曲。
#[test]
fn ithunus_skips_turn_one_and_opens_the_major_timewarp() {
    let mut g = game(43);
    set_hero(&mut g, "BG37_HERO_100", "BG37_HERO_100p");
    g.players[0].pending.clear();
    g.with_recruit(0, |c| {
        c.run_player_hook(0, |s| s.start_of_turn, "start of turn")
    });
    assert_eq!(g.players[0].gold, 0, "第一回合没有铸币");
    assert!(g.players[0].skipping, "第一回合被跳过");
    assert!(
        matches!(
            g.players[0].pending.last(),
            Some(Pending::Timewarp { major: true, .. })
        ),
        "应该打开大型时空扭曲"
    );
}

/// 伊特努丝：时空扭曲里买的牌锁到花掉 45 枚铸币。
#[test]
fn ithunus_holds_timewarp_purchases_until_45_gold() {
    let mut g = game(44);
    set_hero(&mut g, "BG37_HERO_100", "BG37_HERO_100p");
    give(&mut g, 0, "P372_S05");
    let hid = g.players[0].hand[0].hid;
    g.with_recruit(0, |c| taverngym::content::hold_for_hero(c, 0, hid));
    let h = &g.players[0].hand[0];
    assert!(h.held, "买来的牌要锁住");
    assert_eq!(h.locked, 1);
    assert_eq!(h.held_gold, 45, "还差 45 枚才解锁");

    // 花掉 45 枚后解锁。
    g.with_recruit(0, |c| taverngym::content::release_ready_held(c, 0, 45));
    let h = &g.players[0].hand[0];
    assert!(!h.held);
    assert_eq!(h.locked, 0);
}

/// 两个英雄技能的动态文本：伊特努丝剩余额度、梵妮莎当前发现等级。
#[test]
fn hero_power_texts_show_live_numbers() {
    use taverngym::script::{Shown, script};

    let mut g = game(46);
    set_hero(&mut g, "BG37_HERO_100", "BG37_HERO_100p");
    g.players[0].powers[0].counter = 30;
    let sh = Shown {
        side: 0,
        card: cid("BG37_HERO_100p"),
        golden: false,
        minion: None,
        data: 0,
    };
    let nums = g.with_recruit(0, |c| {
        script(cid("BG37_HERO_100p")).unwrap().shown.unwrap()(c, &sh)
    });
    assert_eq!(nums, vec![45, 30], "固定 45 + 剩余 30");

    set_hero(&mut g, "BG37_HERO_101", "BG37_HERO_101p");
    g.players[0].stats.minions_bought_turn = 2;
    let sh = Shown {
        side: 0,
        card: cid("BG37_HERO_101p"),
        golden: false,
        minion: None,
        data: 0,
    };
    let nums = g.with_recruit(0, |c| {
        script(cid("BG37_HERO_101p")).unwrap().shown.unwrap()(c, &sh)
    });
    assert_eq!(nums, vec![3], "买 2 个后显示等级 3");
}

/// 别的英雄在时空扭曲里买牌不会锁。
#[test]
fn other_heroes_keep_timewarp_purchases_free() {
    let mut g = game(45);
    set_hero(&mut g, "BG37_HERO_101", "BG37_HERO_101p");
    give(&mut g, 0, "P372_S05");
    let hid = g.players[0].hand[0].hid;
    g.with_recruit(0, |c| taverngym::content::hold_for_hero(c, 0, hid));
    assert!(!g.players[0].hand[0].held);
}
