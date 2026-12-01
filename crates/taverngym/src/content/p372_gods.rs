//! 37.2 神明子系统：畸变怪召唤给本随从/神明加属性，复仇给神明加属性。

use super::*;

/// M18：每当你召唤一个畸变怪，使本随从和你的神明 +2/+1。
fn m18_summoned(c: &mut Ctx, me: Me, e: &Event) {
    let Event::Summoned { side, eid } = *e else {
        return;
    };
    if side != me.side {
        return;
    }
    let Some(m) = c.minion(eid) else { return };
    if !db().get(m.card).races.intersects(Races::ABERRATION) {
        return;
    }
    c.buff(me.eid, 2, 1);
    buff_deity(c, me.side, 2, 1);
}

/// M63：复仇（3），使你的神明 +7/+7。
fn m63_avenge(c: &mut Ctx, me: Me) {
    buff_deity(c, me.side, 7, 7);
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        (
            "P372_M18",
            Script {
                on_event: Some(m18_summoned),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        (
            "P372_M63",
            Script {
                avenge: Some((3, 3, m63_avenge)),
                ..E
            },
        ),
    ]
}
