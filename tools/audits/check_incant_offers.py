# -*- coding: utf-8 -*-
"""确认 4 张元素祈咒在 Implemented 模式的商店里真的会刷出来。"""
import json
import taverngym as t

TARGET = ["P372_S01", "P372_S04", "P372_S05", "P372_S06", "P372_S07", "P372_M16", "P372_M59"]
seen = {k: 0 for k in TARGET}
offers = 0
for seed in (1, 2, 3, 4, 5):
    g = t.Game(seed=seed, config_json=json.dumps({"content": "Implemented"}))
    checked = 0
    while not g.is_over():
        seat = next((s for s in range(g.num_players) if g.needs_action(s)), None)
        if seat is None:
            break
        g.step(seat, g.bot_action(seat))
        if checked % 20:
            checked += 1
            continue
        checked += 1
        st = json.loads(g.state_json())
        for p in st["players"]:
            for it in p.get("shop") or []:
                item = it.get("item") or {}
                inner = item.get("Minion") or item.get("Spell") or {}
                idx = inner.get("card")
                # state_json 里的 card 是 0 起的卡 id，card_info 收的是 1 起的序号
                if not idx:
                    continue
                cid = t.card_info(idx + 1)[0]
                offers += 1
                if cid in seen:
                    seen[cid] += 1

print("采样商店条目", offers)
for k, v in seen.items():
    print(k, v)
