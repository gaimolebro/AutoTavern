# -*- coding: utf-8 -*-
"""37.2 时空扭曲实战验收：用正式规则跑多局八人对局，检查小型/大型时空扭曲。

检查项：
  1. 每局正常结束，没有模拟器截断或回合上限收尾；
  2. 日志里每个存活玩家在小型/大型回合都进入时空扭曲；
  3. 能抓到的时空扭曲邀请里至少有一张“第二英雄技能”；
  4. 时空扭曲只提供已实现且有脚本的新卡，不出现 unimplemented；
  5. 81 张新增卡（70 随从 + 11 法术）都能被实际抽到；
  6. 37.2 规则下黑赐按钮关闭、不使用，小型回合开始时没有饰品发放。

用法：
  .venv\\Scripts\\python.exe verify_timewarp_games.py
  .venv\\Scripts\\python.exe verify_timewarp_games.py --games 100 --seed 1
"""
from __future__ import annotations

import argparse
import json
import sys
import time

import taverngym as t

RULES = "data/rules/37.2.json"
MINOR_TURN, MAJOR_TURN = 6, 9
POWER_TEXT = "第二英雄技能"


def load_catalog() -> tuple[list[dict], dict[int, dict], set[str]]:
    catalog = json.loads(t.catalog_json())
    by_cid = {c["cid"]: c for c in catalog}
    new_ids = {
        c["id"]
        for c in catalog
        if c["id"].startswith("BG37_TW") and not c["id"].endswith("_G")
    }
    return catalog, by_cid, new_ids


def option_card(option: list) -> dict | None:
    """A Timewarp option is [CardOrMinion, chronum]; return its card index."""
    if not isinstance(option, list) or len(option) < 1:
        return None
    item = option[0]
    if not isinstance(item, dict) or len(item) != 1:
        return None
    payload = next(iter(item.values()))
    if isinstance(payload, int):
        return payload
    if isinstance(payload, dict):
        card = payload.get("card")
        if isinstance(card, int):
            return card
    return None


def timewarp_pending(player: dict) -> dict | None:
    for entry in player.get("pending") or []:
        if isinstance(entry, dict) and "Timewarp" in entry:
            return entry["Timewarp"]
    return None


def is_power(card: dict) -> bool:
    return card["id"].startswith("BG34_HeroPowerSpell_") or POWER_TEXT in (
        card.get("text_zh") or ""
    )


def run_game(seed: int, cfg_text: str, by_cid: dict[int, dict], new_ids: set[str]):
    g = t.Game(seed=seed, config_json=cfg_text)
    problems: list[str] = []
    captured: set[tuple[int, int]] = set()
    target_alive: dict[int, int] = {}
    missing_snapshots = 0
    snapshots = 0
    power_missing = []
    unimplemented = []
    unscripted_new = []
    offered_new: set[str] = set()
    trinket_leaks = []
    skill_trinkets = []
    dark_gift_bad = []
    actions = 0
    t0 = time.perf_counter()

    while not g.is_over():
        turn = g.turn
        for seat in range(g.num_players):
            if not g.needs_action(seat):
                continue
            key = (turn, seat)
            if turn in (MINOR_TURN, MAJOR_TURN) and key not in captured:
                captured.add(key)
                state = json.loads(g.state_json())
                if turn not in target_alive:
                    target_alive[turn] = sum(1 for p in state["players"] if p.get("alive"))
                if state["cfg"].get("dark_gift_uses") != 0:
                    dark_gift_bad.append(
                        f"seed {seed}: dark_gift_uses={state['cfg'].get('dark_gift_uses')}"
                    )
                player = state["players"][seat]
                if not player.get("alive"):
                    continue
                tw = timewarp_pending(player)
                if tw is None:
                    # 玩家要等到第一次动作才触发 start_turn，抓不到邀请本身不是失败；
                    # 访问数量另由 record_log 的 “visits the ... Timewarp” 核对。
                    missing_snapshots += 1
                    continue
                snapshots += 1
                if player.get("dark_gift_uses"):
                    dark_gift_bad.append(
                        f"seed {seed} p{seat}: dark_gift_uses={player['dark_gift_uses']}"
                    )
                if player.get("trinkets"):
                    skill_trinkets.append(
                        f"seed {seed} p{seat} t{turn}: {player['trinkets']}"
                    )

                cards = []
                for option in tw.get("options") or []:
                    cid = option_card(option)
                    if cid is None or cid not in by_cid:
                        problems.append(f"seed {seed} p{seat} t{turn}: 无法解析选项 {option!r}")
                        continue
                    card = by_cid[cid]
                    cards.append(card)
                    if not card.get("implemented"):
                        unimplemented.append(f"{card['id']} ({card['name_zh']})")
                    if card["id"] in new_ids:
                        offered_new.add(card["id"])
                        if not card.get("scripted"):
                            unscripted_new.append(card["id"])
                if (
                    turn == MINOR_TURN
                    and len(player.get("powers") or []) < 2
                    and not any(is_power(c) for c in cards)
                ):
                    power_missing.append(
                        f"seed {seed} p{seat}: {[c['id'] for c in cards]}"
                    )
            g.step(seat, g.bot_action(seat))
            actions += 1

    dt = time.perf_counter() - t0
    if g.truncated_combats:
        problems.append(f"seed {seed}: {g.truncated_combats} 场战斗被截断")
    if g.turn_limit_end:
        problems.append(f"seed {seed}: 触发了回合上限收尾")

    logs = g.log()
    log_minor = sum("visits the Minor Timewarp" in line for line in logs)
    log_major = sum("visits the Major Timewarp" in line for line in logs)
    trinket_leaks = [
        line
        for line in logs
        if "scheduled " in line and "Trinket offer" in line
    ]
    if trinket_leaks:
        problems.append(
            f"seed {seed}: {len(trinket_leaks)} 次常规饰品回合计发"
        )
    for turn, actual in ((MINOR_TURN, log_minor), (MAJOR_TURN, log_major)):
        expected = target_alive.get(turn, 0)
        if expected and actual < expected:
            problems.append(
                f"seed {seed} t{turn}: {actual} 次时空扭曲访问，少于存活玩家 {expected}"
            )

    return {
        "seed": seed,
        "actions": actions,
        "seconds": dt,
        "log_minor": log_minor,
        "log_major": log_major,
        "expected_minor": target_alive.get(MINOR_TURN, 0),
        "expected_major": target_alive.get(MAJOR_TURN, 0),
        "missing_snapshots": missing_snapshots,
        "power_missing": power_missing,
        "unimplemented": unimplemented,
        "unscripted_new": unscripted_new,
        "offered_new": offered_new,
        "trinket_leaks": trinket_leaks,
        "skill_trinkets": skill_trinkets,
        "dark_gift_bad": dark_gift_bad,
        "snapshots": snapshots,
        "problems": problems,
        "placements": list(g.placements()),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--games", type=int, default=50, help="对局数（默认 50）")
    parser.add_argument("--seed", type=int, default=1, help="起始种子（默认 1）")
    parser.add_argument("--rules", default=RULES, help="规则 JSON（默认 data/rules/37.2.json）")
    parser.add_argument("--json", action="store_true", help="额外输出机器可读摘要")
    args = parser.parse_args()

    cfg = json.loads(open(args.rules, encoding="utf-8").read())
    # 访问数量靠日志核对，验收时强制打开记录。
    cfg["record_log"] = True
    cfg_text = json.dumps(cfg, ensure_ascii=False)
    _, by_cid, new_ids = load_catalog()
    seeds = list(range(args.seed, args.seed + args.games))

    print("=== 37.2 时空扭曲实战验收 ===")
    print(f"规则 {args.rules} | 对局 {args.games} 局 | 种子 {seeds[0]}..{seeds[-1]}")
    if not cfg.get("timewarp_enabled"):
        print("FAIL: 规则没有开启 timewarp_enabled")
        return 1
    if cfg.get("dark_gift_uses") != 0:
        print("FAIL: 37.2 规则没有关闭黑赐按钮")
        return 1

    t_start = time.perf_counter()
    results = []
    crashes = []
    for seed in seeds:
        try:
            results.append(run_game(seed, cfg_text, by_cid, new_ids))
        except Exception as exc:  # noqa: BLE001 - 验收脚本需要把异常计入报告
            crashes.append(f"seed {seed}: {type(exc).__name__}: {exc}")

    total_time = time.perf_counter() - t_start
    ok_games = len(results)
    total_actions = sum(r["actions"] for r in results)
    total_snapshots = sum(r["snapshots"] for r in results)
    total_expected = sum(r["expected_minor"] + r["expected_major"] for r in results)
    total_log_visits = sum(r["log_minor"] + r["log_major"] for r in results)
    all_problems = list(crashes)
    power_missing = []
    unimplemented = []
    unscripted_new = []
    trinket_leaks = []
    skill_trinkets = []
    dark_gift_bad = []
    offered_new: set[str] = set()
    placements_bad = []
    for r in results:
        all_problems.extend(r["problems"])
        power_missing.extend(r["power_missing"])
        unimplemented.extend(r["unimplemented"])
        unscripted_new.extend(r["unscripted_new"])
        trinket_leaks.extend(r["trinket_leaks"])
        skill_trinkets.extend(r["skill_trinkets"])
        dark_gift_bad.extend(r["dark_gift_bad"])
        offered_new |= r["offered_new"]
        if sorted(r["placements"]) != list(range(1, len(r["placements"]) + 1)):
            placements_bad.append(r["seed"])

    missing_new = sorted(new_ids - offered_new)
    print(
        f"完成 {ok_games}/{args.games} 局 | 动作 {total_actions} | "
        f"用时 {total_time*1000:.0f} ms | 解析邀请 {total_snapshots}"
    )
    print(
        f"时空扭曲访问: 日志 {total_log_visits} 次 / 存活玩家 {total_expected} 次"
    )
    print(f"小型第二英雄技能: {'缺失 ' + str(len(power_missing)) if power_missing else '抓到的邀请都有'}")
    print(f"新增卡覆盖: {len(offered_new)}/{len(new_ids)}")
    if missing_new:
        print("  未出现:", missing_new)
    print(
        f"时空扭曲卡池: unimplemented {len(unimplemented)} | "
        f"新增卡无脚本 {len(unscripted_new)}"
    )
    print(
        f"黑赐配置/使用异常 {len(dark_gift_bad)} | 常规饰品回合计发 {len(trinket_leaks)} | "
        f"技能/任务发饰品 {len(skill_trinkets)} | 名次异常 {len(placements_bad)}"
    )

    failures = []
    if ok_games != args.games:
        failures.append(f"{args.games - ok_games} 局异常退出")
    failures.extend(all_problems)
    if power_missing:
        failures.append(f"{len(power_missing)} 个小型邀请没有第二英雄技能")
    if unimplemented:
        failures.append(f"{len(unimplemented)} 个未实现卡进入时空扭曲")
    if unscripted_new:
        failures.append(f"{len(unscripted_new)} 张新增卡没有脚本")
    if missing_new:
        failures.append(f"{len(missing_new)} 张新增卡未被抽到")
    if trinket_leaks:
        failures.append(f"{len(trinket_leaks)} 次常规饰品回合计发")
    if dark_gift_bad:
        failures.append(f"{len(dark_gift_bad)} 处黑赐未关闭")
    if placements_bad:
        failures.append(f"{len(placements_bad)} 局名次不是 1..8")

    if args.json:
        print(
            "JSON",
            json.dumps(
                {
                    "games": args.games,
                    "completed": ok_games,
                    "actions": total_actions,
                    "ms": round(total_time * 1000, 1),
                    "visits": total_log_visits,
                    "expected_visits": total_expected,
                    "new_covered": len(offered_new),
                    "new_total": len(new_ids),
                    "missing_new": missing_new,
                    "unimplemented": len(unimplemented),
                    "power_missing": len(power_missing),
                    "trinket_leaks": len(trinket_leaks),
                    "skill_trinkets": len(skill_trinkets),
                    "dark_gift_bad": len(dark_gift_bad),
                    "failures": len(failures),
                },
                ensure_ascii=False,
            ),
        )

    if failures:
        print("\nFAIL")
        for f in failures[:20]:
            print(" -", f)
        if len(failures) > 20:
            print(f" ... 另有 {len(failures)-20} 条")
        return 1

    print("\nPASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
