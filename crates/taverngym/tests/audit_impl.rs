//! 防止“进池但不可用”悄悄发生：普通池里的每张随从必须要么有脚本，要么显式
//! `unimplemented: true`。37.2 回归卡审计就是靠这条兜住的。

use taverngym::cards::db;

#[test]
fn every_pool_minion_is_scripted_or_explicitly_unimplemented() {
    let d = db();
    let mut offenders = Vec::new();
    for c in d.iter().filter(|c| c.pools.minion) {
        if !taverngym::script::implemented(c.cid) && !c.unimplemented {
            offenders.push(format!("{} {} (T{})", c.id, c.name_zh, c.tier));
        }
    }
    assert!(
        offenders.is_empty(),
        "池内随从既没有脚本也没标 unimplemented：\n{}",
        offenders.join("\n")
    );
}

#[test]
fn print_audit_for_debugging() {
    let d = db();
    let mut n = 0;
    for c in d
        .iter()
        .filter(|c| c.pools.minion && !taverngym::script::implemented(c.cid))
    {
        n += 1;
        println!("{}\t{}\t{}", c.id, c.name_zh, c.tier);
    }
    println!("TOTAL {n}");
    assert_eq!(n, 0, "37.2 池内随从已全部有脚本");
}
