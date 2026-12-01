# -*- coding: utf-8 -*-
"""检查 37.2 新卡在两种 ContentMode 下是否真的会出现在商店。"""
import json
import taverngym as t

def sample(mode, seeds=(1, 2, 3)):
    seen, p372, offers = set(), 0, 0
    for seed in seeds:
        g = t.Game(seed=seed, config_json=json.dumps({"content": mode}))
        checked = 0
        while not g.is_over():
            seat = next((s for s in range(g.num_players) if g.needs_action(s)), None)
            if seat is None:
                break
            g.step(seat, g.bot_action(seat))
            if checked % 40:
                checked += 1
                continue
            checked += 1
            st = json.loads(g.state_json())
            for p in st["players"]:
                for it in p.get("shop") or []:
                    item = it.get("item") or {}
                    inner = item.get("Minion") or item.get("Spell") or {}
                    idx = inner.get("card")
                    if idx is None:
                        continue
                    cid = t.card_info(idx)[0]
                    offers += 1
                    seen.add(cid)
                    if cid.startswith("P372_"):
                        p372 += 1
    print(f"{mode:<12} 采样商店条目 {offers} | 不同卡 {len(seen)} | P372 新卡出现 {p372} 次")

for mode in ("Implemented", "AllVanilla"):
    try:
        sample(mode)
    except Exception as exc:
        print(mode, "失败:", type(exc).__name__, exc)
