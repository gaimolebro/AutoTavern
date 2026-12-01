//! 37.2 新卡 A 类（现有模式可直接补）的随从脚本。
//!
//! 这批只做“获取一张牌 / 固定费用 / 单目标施法”，不引入新子系统。

use super::*;

fn give_n_fixed(c: &mut Ctx, side: Side, id: &str, n: usize) {
    for _ in 0..n {
        c.give_card(side, cid(id));
    }
}

/// Growing Ooze: "If you discard this, give your minions and Deity +2/+1. Improve
/// future Growing Oozes' effect by that much." The extra grows after every discard,
/// so the second copy gives +4/+1, the third +6/+1, and so on.
pub fn growing_ooze_discarded(c: &mut Ctx, side: Side) {
    let extra = c
        .player_ref(side)
        .map_or(0, |p| p.stats.growing_ooze_extra.max(0));
    let k = extra + 1;
    let a = 2 * k;
    let h = k;
    for eid in c.friendly(side) {
        if c.combat {
            c.buff(eid, a, h);
        } else {
            c.buff_perm(side, eid, a, h);
        }
    }
    buff_deity(c, side, a, h);
    c.bump_player_stat(side, |st| st.growing_ooze_extra += 1);
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // 成长软泥怪 token：弃牌效果在 content::on_discard 里，登记脚本只为标记已实现。
        ("P372_M38t", E),
        // 噩兆软泥怪：战吼，亡语各获取成长软泥怪（金色 2 张）。
        (
            "P372_M38",
            Script {
                battlecry: Some(|c, me, _| give_n_fixed(c, me.side, "P372_M38t", me.g() as usize)),
                deathrattle: Some(|c, me| give_n_fixed(c, me.side, "P372_M38t", me.g() as usize)),
                ..E
            },
        ),
        // 粘稠软泥怪：进击获取成长软泥怪（金色 2 张）。
        (
            "P372_M51",
            Script {
                rally: Some(|c, me, _| give_n_fixed(c, me.side, "P372_M38t", me.g() as usize)),
                ..E
            },
        ),
        // 飞猴 / 年轻的穆克拉：获取 2 张香蕉果盘。
        (
            "P372_M20",
            Script {
                deathrattle: Some(|c, me| give_n_fixed(c, me.side, "BG28_897", 2)),
                ..E
            },
        ),
        (
            "P372_M66",
            Script {
                battlecry: Some(|c, me, _| give_n_fixed(c, me.side, "BG28_897", 2)),
                ..E
            },
        ),
        // 巨硕恐狼：进击获取一张戈德林的祝福。
        (
            "P372_M25",
            Script {
                rally: Some(|c, me, _| give_n_fixed(c, me.side, "P372_S03", 1)),
                ..E
            },
        ),
        // 巨狼幼崽：战吼获取一张戈德林的祝福。
        (
            "P372_M26",
            Script {
                battlecry: Some(|c, me, _| give_n_fixed(c, me.side, "P372_S03", 1)),
                ..E
            },
        ),
        // 巡逻石像鬼：战吼获取一张邪恶仪式。
        (
            "P372_M41",
            Script {
                battlecry: Some(|c, me, _| give_n_fixed(c, me.side, "P372_S09", 1)),
                ..E
            },
        ),
        // 惊悚管理员：发动（1），对另一个亡灵施放邪恶仪式。
        (
            "P372_M48",
            Script {
                activate: Some((
                    1,
                    TargetSpec::FriendlyRaceOther(Races::UNDEAD),
                    |c, me, t| {
                        c.cast_spell(me.side, cid("P372_S09"), 0, t, 0);
                    },
                )),
                ..E
            },
        ),
        // 雷霆骑士：出售时获取一张号令元素。
        (
            "P372_M57",
            Script {
                on_sell: Some(|c, me| give_n_fixed(c, me.side, "P372_S01", 1)),
                ..E
            },
        ),
        // 越时坐骑：亡语和进击各获取一张回响咆哮。
        (
            "P372_M58",
            Script {
                deathrattle: Some(|c, me| give_n_fixed(c, me.side, "BG28_814", 1)),
                rally: Some(|c, me, _| give_n_fixed(c, me.side, "BG28_814", 1)),
                ..E
            },
        ),
        // 暮光截击飞龙：回合结束随机获取一张多彩幼龙（5 种颜色之一）。
        (
            "P372_M60",
            Script {
                end_of_turn: Some(|c, me| {
                    const DRAGONS: [&str; 5] = [
                        "BG34_634t",
                        "BG34_635t",
                        "BG34_636t",
                        "BG34_637t",
                        "BG34_638t",
                    ];
                    let card = if me.golden {
                        const GOLDEN: [&str; 5] = [
                            "BG34_634_Gt",
                            "BG34_635_Gt",
                            "BG34_636_Gt",
                            "BG34_637_Gt",
                            "BG34_638_Gt",
                        ];
                        GOLDEN[c.g.rng.below(5)]
                    } else {
                        DRAGONS[c.g.rng.below(5)]
                    };
                    c.give_card(me.side, cid(card));
                }),
                ..E
            },
        ),
    ]
}
