# -*- coding: utf-8 -*-
"""生成 37.2 的规则配置：时到 37.2 已下线的系统在这里关掉，其它保持 37.0.2 默认。

- 饰品（Lesser/Greater Trinket）：第15赛季下线 → `trinkets_enabled = false`，
  只关闭常规发放回合，保留 0 / 999 双保险；Marin/Buttons 技能和任务奖励仍可发饰品。
- 黑赐（Dark Gift）：第15赛季整套下线 → `dark_gift_uses = 0`，按钮不再可用。
- 时空扭曲酒馆：37.2 返场 → `timewarp_enabled = true`（回合仍用默认值）。

用法：python tools/make_rules.py  →  生成 data/rules/37.2.json
游戏里这样用：Game(seed=..., config_json=open('data/rules/37.2.json').read())
"""
import json
from pathlib import Path

import taverngym as t

OUT = Path(__file__).resolve().parent.parent / "data/rules/37.2.json"

OVERRIDES = {
    "trinkets_enabled": False,
    "lesser_trinket_turn": 0,
    "greater_trinket_turn": 999,
    "dark_gift_uses": 0,
    "timewarp_enabled": True,
}


def main() -> None:
    cfg = json.loads(t.default_config_json())
    before = {k: cfg.get(k) for k in OVERRIDES}
    cfg.update(OVERRIDES)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(cfg, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"写入 {OUT}")
    for k, v in before.items():
        print(f"  {k}: {v} -> {cfg[k]}")

    # 立刻验一遍：能不能构造，跑一局里有没有饰品/黑赐
    g = t.Game(seed=7, config_json=OUT.read_text(encoding="utf-8"))
    while not g.is_over():
        seat = next((s for s in range(g.num_players) if g.needs_action(s)), None)
        if seat is None:
            break
        g.step(seat, g.bot_action(seat))
    log = "\n".join(g.log())
    trinket = sum(1 for line in g.log() if "Trinket" in line or "trinket" in line)
    gift = sum(1 for line in g.log() if "Dark Gift" in line or "dark gift" in line.lower())
    print(f"  对局完成：饰品相关日志 {trinket} 行，黑赐相关日志 {gift} 行")


if __name__ == "__main__":
    main()
