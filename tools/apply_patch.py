"""把补丁 JSON 打到 cards.json 上（不依赖官方 content pack）。

为什么需要它：官方 tools/gen_carddb.py 需要一份未分发的 content pack 才能重新生成
cards.json；我们只有官网补丁说明，所以改成"增量补丁"的方式。

补丁格式（data/patches/<patch>.json）::

    {
      "meta": {"patch": "37.2", "note": "..."},
      "remove_from_pool": {"minion": ["卡牌中文名", ...], "spell": [...]},
      "add_to_pool":      {"minion": ["卡牌中文名", ...], "spell": [...]},
                                                  # 回归卡：恢复进池
      "update_by_name": [ {"name_zh": "卡名", "set": {"atk": 5, "hp": 3, "tier": 5}}, ... ],
      "add_cards": [ {完整卡牌字典, 至少含 id/kind/name_zh/pools}, ... ]
    }

用法::

    python tools/apply_patch.py data/patches/37.2.json --dry-run   # 先看匹配情况
    python tools/apply_patch.py data/patches/37.2.json             # 写入 cards.json
    python tools/apply_patch.py data/patches/37.2.json --revert    # 从备份还原
"""
import argparse
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "taverngym" / "data" / "cards.json"
BACKUP = ROOT / "crates" / "taverngym" / "data" / "cards.patched.orig.json"


def norm(s: str) -> str:
    """名字归一化：去掉所有空白与全角/半角差异，便于按中文名匹配。"""
    return "".join((s or "").split()).replace("\u3000", "")


def load():
    return json.loads(CARDS.read_text(encoding="utf-8"))


def save(db):
    db["meta"]["count"] = len(db["cards"])
    CARDS.write_text(
        json.dumps(db, ensure_ascii=False, separators=(",", ":")), encoding="utf-8"
    )


def build_index(cards):
    by_id, by_name = {}, {}
    for c in cards:
        by_id[c["id"]] = c
        for key in ("name_zh", "name"):
            k = norm(c.get(key, ""))
            if k:
                by_name.setdefault(k, []).append(c)
    return by_id, by_name


def resolve(by_id, by_name, ref):
    """ref 可以是 id，也可以是 {"name_zh": ...} / {"name": ...}。"""
    if isinstance(ref, str):
        c = by_id.get(ref)
        return [c] if c else []
    for key in ("name_zh", "name"):
        if key in ref:
            return by_name.get(norm(ref[key]), [])
    raise ValueError(f"无法解析引用: {ref}")


def pool_toggle(card, tag, add):
    pools = set(card.get("pools") or [])
    if add:
        pools.add(tag)
    else:
        pools.discard(tag)
    card["pools"] = sorted(pools)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("patch")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--revert", action="store_true")
    args = ap.parse_args()

    if args.revert:
        if not BACKUP.exists():
            sys.exit("没有找到备份 cards.patched.orig.json")
        shutil.copyfile(BACKUP, CARDS)
        print(f"已还原: {CARDS}")
        return

    patch = json.loads(Path(args.patch).read_text(encoding="utf-8"))
    if not BACKUP.exists():
        shutil.copyfile(CARDS, BACKUP)
        print(f"首次运行，已备份原始库: {BACKUP.name}")

    db = load()
    cards = db["cards"]
    by_id, by_name = build_index(cards)

    report = {"removed": [], "add_to_pool": [], "updated": [], "added": [], "skipped": [], "unmatched": []}

    for tag, names in (patch.get("remove_from_pool") or {}).items():
        for name in names:
            hits = by_name.get(norm(name), [])
            if not hits:
                report["unmatched"].append(f"移除未匹配: {name}")
                continue
            for c in hits:
                if tag in (c.get("pools") or []):
                    pool_toggle(c, tag, False)
                    report["removed"].append(f"{name} <- {c['id']}")

    for tag, names in (patch.get("add_to_pool") or {}).items():
        for name in names:
            hits = by_name.get(norm(name), [])
            if not hits:
                report["unmatched"].append(f"进池未匹配: {name}")
                continue
            for c in hits:
                # 只把普通卡放进池：金色卡（normal 非空）进池会让 t03 校验挂掉，
                # 而 reachable 在退池卡上是 false，不能拿来过滤（否则回归卡全被挡）。
                if c.get("normal"):
                    report["skipped"].append(f"不进池（金卡）: {name} {c['id']}")
                    continue
                if tag not in (c.get("pools") or []):
                    pool_toggle(c, tag, True)
                    report["add_to_pool"].append(f"{name} -> {c['id']}")

    for item in patch.get("update_by_name") or []:
        ref = {k: item[k] for k in ("name_zh", "name", "id") if k in item}
        hits = resolve(by_id, by_name, ref["id"]) if "id" in ref else resolve(by_id, by_name, ref)
        if not hits:
            report["unmatched"].append(f"改动未匹配: {item}")
            continue
        for c in hits:
            c.update(item["set"])
            report["updated"].append(f"{c['id']} {item['set']}")

    for card in patch.get("add_cards") or []:
        if card["id"] in by_id:
            report["unmatched"].append(f"新增卡 id 重复: {card['id']}")
            continue
        cards.append(card)
        by_id[card["id"]] = card
        report["added"].append(f"{card['id']} {card.get('name_zh', '')}")

    print(f"补丁: {patch.get('meta', {}).get('patch', '?')}")
    for k, v in report.items():
        print(f"  {k}: {len(v)}")
    for line in report["unmatched"]:
        print(f"    ! {line}")

    if args.dry_run:
        print("dry-run，未写入")
        return

    save(db)
    print(f"已写入 {CARDS}（共 {len(cards)} 张卡）")
    print("下一步: .\\rebuild.ps1")


if __name__ == "__main__":
    main()
