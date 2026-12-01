# -*- coding: utf-8 -*-
"""37.2 数据层验收：新卡是否入库 / 是否入池 / 金色配对是否成立 / 两种 ContentMode 下的池子规模。"""
import json, collections, sys
import taverngym as t

def load():
    return json.loads(t.catalog_json())

TOKENS = {"P372_M38t", "P372_M61t", "P372_M62t"}

def report(tag) -> int:
    cards = load()
    by_id = {c["id"]: c for c in cards}
    p372 = [c for c in cards if c["id"].startswith("P372_")]
    mins = [c for c in p372 if c["kind"] == "minion" and not c["id"].endswith("_G")]
    tokens = [c for c in mins if c["id"] in TOKENS]
    mins = [c for c in mins if c["id"] not in TOKENS]
    golds = [c for c in p372 if c["kind"] == "minion" and c["id"].endswith("_G")]
    spells = [c for c in p372 if c["kind"] in ("spell", "tavern_spell")]
    print(f"=== {tag} ===")
    print(f"总卡数 {len(cards)} | P372 共 {len(p372)}（随从 {len(mins)} + 衍生 token {len(tokens)} + 金色 {len(golds)} + 法术 {len(spells)}）")
    bad_golden, not_pool, no_race = [], [], []
    for c in mins:
        g = by_id.get((c["golden_id"] or ""))
        if not g or g["normal_id"] != c["id"]:
            bad_golden.append(c["name_zh"])
        if not c["in_pool"]:
            not_pool.append(c["name_zh"])
        if not c["races"]:
            no_race.append(c["name_zh"])
    for s in spells:
        if not s["in_pool"]:
            not_pool.append(s["name_zh"])
    print(f"金色配对异常 {len(bad_golden)} {bad_golden[:5]} | 未入池 {len(not_pool)} {not_pool[:5]} | 无种族 {len(no_race)} {no_race[:5]}")
    tier = collections.Counter(c["tier"] for c in mins)
    print("新随从梯级分布", dict(sorted(tier.items())))
    race = collections.Counter(r for c in mins for r in c["races"])
    print("新随从种族分布", dict(race))
    print("示例:", [(c["name_zh"], c["tier"], c["atk"], c["hp"], c["races"], c["in_pool"], c["scripted"]) for c in mins[:4]])
    print("法术示例:", [(s["name_zh"], s["tier"], s["cost"], s["in_pool"]) for s in spells[:4]])
    if not mins:
        print("FAIL: 没有任何 P372 普通随从")
        return 1
    if bad_golden or not_pool:
        print(f"FAIL: 金色配对异常 {len(bad_golden)}，未入池 {len(not_pool)}")
        return 1
    if no_race:
        print(f"WARN: 有 {len(no_race)} 张普通随从没有种族（中立随从允许）：{no_race}")
    print("PASS: 金色配对、入池检查全部通过")
    return 0

print(t.version(), "server_rules", t.server_rules_version(), "game", t.game_version())
cfg = json.loads(t.default_config_json())
raise SystemExit(report("content_mode=" + str(cfg.get("content_mode", "?")) + " 默认配置"))
