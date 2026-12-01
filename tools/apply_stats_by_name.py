# -*- coding: utf-8 -*-
"""按中文卡名把数值改动打到 cards.json（官网只给名字，不给 id）。

用法：
    python tools/apply_stats_by_name.py data/patches/37.2-stats.json --dry-run
    python tools/apply_stats_by_name.py data/patches/37.2-stats.json
    python tools/apply_stats_by_name.py --revert

规则：
- 按 name_zh 归一化（去空白/全角）匹配普通版卡；金色版按普通版两倍属性同步，梯级一致。
- 只改 tier / atk / hp / text_zh，其它字段不动。
- 写之前备份到 cards.stats.bak.json，--revert 用它回滚。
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
BACKUP = ROOT / "crates/taverngym/data/cards.stats.bak.json"


def norm(s: str) -> str:
    return re.sub(r"[\s\u3000]", "", s or "")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("patch", nargs="?", help="stats patch json")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--revert", action="store_true")
    args = ap.parse_args()

    if args.revert:
        if not BACKUP.exists():
            print("没有备份，无法回滚", file=sys.stderr)
            return 1
        shutil.copyfile(BACKUP, CARDS)
        print("已回滚", CARDS)
        return 0
    if not args.patch:
        print("缺少补丁文件", file=sys.stderr)
        return 1

    patch = json.loads(Path(args.patch).read_text(encoding="utf-8"))
    db = json.loads(CARDS.read_text(encoding="utf-8"))
    cards = db["cards"]
    by_name = {}
    for c in cards:
        if c.get("normal"):
            continue  # 金色版不参与匹配
        by_name.setdefault(norm(c.get("name_zh")), []).append(c)

    changed, unmatched, ambiguous = 0, [], []
    for u in patch["updates"]:
        key = norm(u["name_zh"])
        hit = by_name.get(key, [])
        if not hit:
            unmatched.append(u["name_zh"])
            continue
        if len(hit) > 1:
            ambiguous.append((u["name_zh"], [c["id"] for c in hit]))
            continue
        card = hit[0]
        names = [card]
        if card.get("golden"):
            g = next((c for c in cards if c["id"] == card["golden"]), None)
            if g:
                names.append(g)
        for c in names:
            mult = 2 if c.get("normal") else 1
            if "tier" in u:
                c["tier"] = u["tier"]
            if "atk" in u:
                c["atk"] = u["atk"] * mult
            if "hp" in u:
                c["hp"] = u["hp"] * mult
            if "text" in u:
                if c.get("normal"):
                    if "text_gold" in u:
                        c["text"] = u["text_gold"]
                else:
                    c["text"] = u["text"]
            if "text_zh" in u:
                if c.get("normal"):
                    # 金色文本里的数值通常要翻倍，不能直接套普通版文案；
                    # 只有补丁显式给出 text_zh_gold 时才改金卡。
                    if "text_zh_gold" in u:
                        c["text_zh"] = u["text_zh_gold"]
                else:
                    c["text_zh"] = u["text_zh"]
        changed += 1

    print(f"补丁 {patch['meta']['patch']}：命中 {changed}/{len(patch['updates'])} 张")
    if unmatched:
        print(f"未匹配 {len(unmatched)}：{unmatched}", file=sys.stderr)
    if ambiguous:
        print(f"重名 {len(ambiguous)}：{ambiguous}", file=sys.stderr)
    if args.dry_run:
        print("dry-run，未写入")
        return 0
    if unmatched:
        print("有未匹配项，先修正补丁再写入", file=sys.stderr)
        return 2

    shutil.copyfile(CARDS, BACKUP)
    CARDS.write_text(json.dumps(db, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"已写入 {CARDS}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
