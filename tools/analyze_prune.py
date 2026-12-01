# -*- coding: utf-8 -*-
"""统计 cards.json 里"没人引用、不在任何池子、也不被源码字面量引用"的卡，评估能否靠瘦身在 4096 上限内留出余量。"""
import json, re, pathlib

root = pathlib.Path(__file__).resolve().parent.parent
db = json.loads((root / "crates/taverngym/data/cards.json").read_text(encoding="utf-8"))
cards = db["cards"]
print("总卡数", len(cards), "| CardId 上限 4096")

REF_FIELDS = ["golden", "normal", "hero_power", "spellcraft", "reward_card", "buddy", "pool_tag"]
refs = set()
for c in cards:
    for f in ("golden", "normal", "hero_power", "spellcraft", "reward_card", "buddy"):
        v = c.get(f) or ""
        if v:
            refs.add(v)

# 源码里的字符串字面量
lit = set()
for p in (root / "crates/taverngym/src").rglob("*.rs"):
    for s in re.findall(r'"([A-Za-z0-9_]{3,60})"', p.read_text(encoding="utf-8", errors="ignore")):
        lit.add(s)
for p in (root / "crates/taverngym/tests").rglob("*.rs"):
    for s in re.findall(r'"([A-Za-z0-9_]{3,60})"', p.read_text(encoding="utf-8", errors="ignore")):
        lit.add(s)
print("源码字面量条目", len(lit))

pool_false = [c for c in cards if not c.get("pools")]
cand = [c for c in pool_false if not c.get("reachable") and c["id"] not in refs and c["id"] not in lit]
print("无池的卡", len(pool_false), "| 其中无引用/不可达/非字面量", len(cand))
from collections import Counter
print("候选 kind 分布", dict(Counter(c["kind"] for c in cand)))
print("候选示例", [(c["id"], c["name"], c["kind"], c["text"][:30]) for c in cand[:10]])

need = len(cards) - 4096
print(f"需要至少裁掉 {need} 张才回到 4096 以内；当前富余候选 {len(cand)}")
