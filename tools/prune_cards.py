# -*- coding: utf-8 -*-
"""卡表瘦身：删掉"不在任何池子、不可达、没有任何卡引用、也没被源码字面量引用"的定义。

用途：`CardId` 是 u16，其中 4 个高位是实例标记，所以卡表最多 4096 条定义
（cards.rs 里 `card table exceeds the reviewed CardId instance layout` 就是在拦这个）。
37.2 新卡入库后表涨到 4124 条，必须先瘦身再编译。

    python tools/prune_cards.py --dry-run
    python tools/prune_cards.py
    python tools/prune_cards.py --revert

规则保守：只要 id 出现在别的卡的 golden/normal/hero_power/spellcraft/reward_card/buddy，
或者出现在 crates/**/*.rs 的字符串字面量里，就一律保留。
"""
from __future__ import annotations

import argparse
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CARDS = ROOT / "crates/taverngym/data/cards.json"
BACKUP = ROOT / "crates/taverngym/data/cards.prune.bak.json"
REF_FIELDS = ("golden", "normal", "hero_power", "spellcraft", "reward_card", "buddy")
LIMIT = 4096


def collect_literals() -> set[str]:
    lit: set[str] = set()
    for pat in ("crates/taverngym/src/**/*.rs", "crates/taverngym/tests/**/*.rs",
                "crates/taverngym/benches/**/*.rs"):
        for p in ROOT.glob(pat):
            text = p.read_text(encoding="utf-8", errors="ignore")
            lit.update(re.findall(r'"([A-Za-z0-9_]{3,60})"', text))
    return lit


def refs_of(cards: list[dict]) -> set[str]:
    out: set[str] = set()
    for c in cards:
        for f in REF_FIELDS:
            v = c.get(f) or ""
            if v:
                out.add(v)
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--revert", action="store_true")
    args = ap.parse_args()

    if args.revert:
        if not BACKUP.exists():
            print("没有备份，无法回滚")
            return 1
        shutil.copyfile(BACKUP, CARDS)
        print("已回滚", CARDS)
        return 0

    db = json.loads(CARDS.read_text(encoding="utf-8"))
    cards: list[dict] = db["cards"]
    lit = collect_literals()
    refs = refs_of(cards)

    keep: list[dict] = []
    drop: list[dict] = []
    for c in cards:
        keep_it = bool(c.get("pools")) or c.get("reachable") or c["id"] in refs or c["id"] in lit
        (keep if keep_it else drop).append(c)

    print(f"原表 {len(cards)} 条 → 保留 {len(keep)} 条，删除 {len(drop)} 条（上限 {LIMIT}）")
    from collections import Counter
    print("删除的 kind 分布", dict(Counter(c["kind"] for c in drop)))
    if len(keep) > LIMIT:
        print(f"仍然超出上限 {len(keep) - LIMIT} 条，需要收紧规则或做 CardId 布局扩容", file=sys.stderr)
        if not args.dry_run:
            return 2
    if args.dry_run:
        print("dry-run，未写入")
        return 0

    shutil.copyfile(CARDS, BACKUP)  # 每次覆盖，避免拿到上一次的旧表
    meta = db.get("meta", {})
    meta["count"] = len(keep)
    meta["pruned"] = len(drop)
    db["cards"] = keep
    CARDS.write_text(json.dumps(db, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    print(f"已写入 {CARDS}（{len(keep)} 条）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
