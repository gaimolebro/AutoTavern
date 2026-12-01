# -*- coding: utf-8 -*-
"""37.2 两个新英雄的实战验收：整局能跑、梵妮莎发现等级、伊特努丝锁牌。

用法：.\.venv\Scripts\python.exe verify_heroes_372.py
"""
import json
import taverngym as t

BASE = {"num_players": 2, "hero_pool": [], "guaranteed_heroes": []}


def cfg_for(hero, **over):
    c = dict(BASE)
    c["hero_pool"] = [hero]
    c["guaranteed_heroes"] = [hero]
    c.update(over)
    return json.dumps(c)


def new_game(hero, **over):
    g = t.Game(seed=1, config_json=cfg_for(hero, **over))
    while g.needs_action(0):
        g.step(0, g.bot_action(0))
    while g.needs_action(1):
        g.step(1, g.bot_action(1))
    return g


def uses_power(g):
    m = g.legal_mask(0)
    i = next(i for i in range(t.N_ACTIONS) if m[i] and t.action_name(i).startswith("HeroPower"))
    g.step(0, i)
    for p in json.loads(g.state_json())["players"][0]["pending"]:
        if "Discover" in p:
            return [
                t.card_info((o.get("Minion") or o.get("Spell") or {}).get("card") + 1)[3]
                for o in p["Discover"]["options"]
            ]
    return []


def check_full_games():
    print("== 整局机器人对局（两位新英雄同时在池里）==")
    for seed in range(1, 6):
        turns = t.run_bot_games(1, seed=seed, config_json=cfg_for("BG37_HERO_100"))
        print(" 伊特努丝 seed", seed, "结束回合", turns)
    for seed in range(1, 6):
        turns = t.run_bot_games(1, seed=seed, config_json=cfg_for("BG37_HERO_101"))
        print(" 梵妮莎   seed", seed, "结束回合", turns)


def check_vanessa():
    print("== 梵妮莎：发现等级随本回合购买数 ==")
    for buys in (0, 1, 2):
        g = new_game("BG37_HERO_101", start_gold=12 if buys else 4)
        for _ in range(buys):
            m = g.legal_mask(0)
            i = next((i for i in range(t.N_ACTIONS) if m[i] and t.action_name(i).startswith("Buy")), None)
            if i is None:
                break
            g.step(0, i)
        tiers = uses_power(g)
        print(" 买了", buys, "个 -> 发现等级", tiers)


def check_ithunus():
    print("== 伊特努丝：第一回合跳过 + 时空扭曲锁牌 ==")
    g = t.Game(seed=1, config_json=cfg_for("BG37_HERO_100"))
    steps = 0
    first_hand = None
    last_held = None
    while not g.is_over() and steps < 800:
        st = json.loads(g.state_json())
        p = st["players"][0]
        held = [(h["hid"], h.get("held_gold")) for h in (p["hand"] or []) if h.get("held")]
        if st["turn"] == 1 and steps < 40:
            print(" turn1 gold", p["gold"], "skip", p["skipping"],
                  "pending", [list(x.keys()) for x in (p["pending"] or [])])
        if held and first_hand is None:
            first_hand = (st["turn"], held[0])
            print(" 时空扭曲买到的第一张牌：turn", st["turn"], "hid", held[0][0], "held_gold", held[0][1])
        if held and held != last_held:
            last_held = held
        seat = next((s for s in (0, 1) if g.needs_action(s)), None)
        if seat is None:
            break
        g.step(seat, g.bot_action(seat))
        steps += 1
    print(" 最后一次看到的锁牌状态", last_held, "（held_gold 随铸币花费递减，降到 0 解锁）")


if __name__ == "__main__":
    check_full_games()
    check_vanessa()
    check_ithunus()
