"""把官网 37.2 新卡表转换成 data/patches/37.2-cards.json。

设计说明：
- 官网只给中文名/类型/等级/攻血/描述，没有 card id，所以这里自造 P372_Mxx / P372_Sxx。
  没有脚本的新卡在 ContentMode::Implemented 下会被自动排除出池；
  要让它进池跑 37.2 的发牌环境，需要用 AllVanilla 模式（效果不触发，只有身材+关键词）。
- 每张随从自动生成一张金色版（id 加 _G、攻血翻倍、互指 golden/normal）。
- 坚韧 / 使命 / 元素祈咒 三个新关键词目前不写 keywords（引擎还不认识，写了会解析失败），
  只保留在描述文本里。
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data" / "patches" / "37.2-cards.json"

# (中文名, 类型, 等级, 攻, 血, 描述)
MINIONS = [
    ("豪壮的火炮手", "PIRATE", 2, 1, 7, "使命：在你的回合结束时本随从具有7点或以上攻击力，即可使你的铸币上限提高1枚。"),
    ("豪壮的新兵", "MURLOC", 4, 6, 6, "战吼：使你手牌中的一张随从牌获得+6/+6。（在本回合中你每施放过一个酒馆法术都会提升！）"),
    ("血鳍智者", "MURLOC", 5, 6, 8, "在你的回合结束时，施放你手牌中最左边的酒馆法术牌的一张复制（尽可能以本随从为目标）。"),
    ("机器人发射机", "MECHANICAL", 3, 3, 1, "圣盾。使命：一旦5个友方随从失去圣盾，随机获取两张磁力机械牌。"),
    ("残暴的刺棘野猪人", "QUILBOAR", 4, 4, 7, "在你花掉5枚铸币后，直到下回合，随机获得一个额外关键词。（还剩5枚！）"),
    ("整蛊灶火", "ELEMENTAL", 4, 7, 7, "使命：一旦友方随从获得额外关键词总计8次，获取一张惊喜元素。（还剩8次！）"),
    ("违规的银行职员", "PIRATE", 4, 5, 6, "发动（1）：酒馆中卡牌消耗的铸币减少（1）枚。"),
    ("地穴爬行者", "UNDEAD", 3, 5, 6, "使命：一旦18个友方随从死亡，在本局对战中你的亡灵拥有+10攻击力（无论它们在哪）。（还剩18个！）"),
    ("狡诈的变色龙", "BEAST", 4, 9, 3, "发动（2）：发现一张亡语随从牌。直到下回合，复制其亡语。"),
    ("廉价船员", "PIRATE", 1, 2, 2, "嘲讽。本随从消耗的铸币为（2）枚。"),
    ("无畏的冒险者", "QUILBOAR", 5, 4, 4, "战吼：本随从对一个友方野猪人施放2张鲜血宝石。（你的战队中每有一个不同的额外关键词都会提升！）"),
    ("防御机械体", "MECHANICAL", 5, 3, 10, "嘲讽。每当本随从被攻击，使一个不同的友方随从获得圣盾。"),
    ("沙漠决斗者", "ELEMENTAL", 6, 6, 6, "每当一个友方元素获得一个额外关键词，使你的随从获得+6/+6。"),
    ("飘荡灯神", "ELEMENTAL", 3, 6, 5, "每当一个友方元素获得一个额外关键词，获得+3/+4。"),
    ("多面乐师", None, 5, 6, 6, "在你的回合结束时，使每个类型的各一个友方随从获得+3/+3并提升此效果。"),
    ("热火舞者", "ELEMENTAL", 4, 4, 4, "战吼，亡语：随机获取一张元素祈咒。"),
    ("年迈的枭兽", "BEAST", 6, 9, 9, "每当你对本随从施放法术，使你的野兽在本局对战中获得+2/+2（无论它们在哪）。"),
    ("迸裂眼柄", "ABERRATION", 3, 1, 6, "每当你召唤一个畸变怪，使本随从和你的神明获得+2/+1。"),
    ("无面通灵师", "ABERRATION", 3, 5, 1, "复生。发动（0）：弃掉一张牌，使你最左边的畸变怪获得直到下回合的复生。"),
    ("飞猴", "BEAST", 3, 4, 4, "亡语：获取2张香蕉果盘。"),
    ("自由斗士", "PIRATE", 5, 6, 6, "每当你购买消耗为（2）或以下的牌，使你的海盗获得+4/+4。"),
    ("未来的斗士", "DRAGON", 2, 2, 2, "在你的回合结束时，使你购买的下一张战吼随从牌的消耗减少（1）枚。"),
    ("鳄鱼人园丁", "MURLOC", 5, 4, 6, "在你使用3张随从牌后，随机获取一张等级3的酒馆法术牌。（还剩3张！）"),
    ("墓地潜伏者", "UNDEAD", 3, 5, 5, "发动（0）：消灭一个其他友方亡灵以获得2枚铸币。"),
    ("巨硕恐狼", "BEAST", 4, 6, 6, "进击：获取一张戈德林的祝福。"),
    ("巨狼幼崽", "BEAST", 3, 4, 5, "战吼：获取一张戈德林的祝福。"),
    ("灰雾渗透者", "MURLOC", 3, 4, 6, "使命：一旦本随从受到20点伤害，获取一张布莱恩的好戏。（还剩20点！）"),
    ("硬锤英雄", "MECHANICAL", 4, 4, 4, "在一个友方随从失去圣盾后，使你的随从获得+1/+1。在你磁力吸附之后，提升此效果。"),
    ("强韧地狱犬", "DEMON", 2, 1, 4, "坚韧。"),
    ("恶意砍价者", "PIRATE", 2, 3, 4, "在你的回合开始时，随机使酒馆中两张牌的消耗减少（1）枚。"),
    ("小鬼大帝", "DEMON", 3, 4, 6, "嘲讽。坚韧。使命：一旦本随从被攻击5次，随机获取一张金色恶魔牌。（还剩5次！）"),
    ("裂地元素", "ELEMENTAL", 6, 8, 3, "亡语：使你的元素获得+2/+2。（在本局对战中，你每使用过一张元素牌都会提升！）"),
    ("明光生成机", "MECHANICAL", 6, 6, 6, "在一个友方随从失去圣盾后，你的酒馆法术在本局对战中使随从额外获得+1攻击力。"),
    ("罗缇，魔暴龙形态", "BEAST", 5, 10, 10, "使命：一旦本随从造成60点伤害，随机获取一张等级7的随从牌。（还剩60点！）"),
    ("无情的看守", "ABERRATION", 6, 5, 11, "复仇（4）：对生命值最高的敌方随从造成等同于本随从攻击力的伤害。"),
    ("散漫的睡魔", "DEMON", 5, 6, 5, "坚韧。每当本随从被攻击时，随机获取一张酒馆法术牌。"),
    ("着魔的工匠", None, 2, 4, 4, "使命：购买5张牌，即可发现一个等级4的随从。（还剩5张！）"),
    ("噩兆软泥怪", "ABERRATION", 5, 5, 3, "战吼，亡语：获取一张成长软泥怪。"),
    ("化骨亡灵", "UNDEAD", 4, 4, 4, "每当你对本随从施放法术，召唤一个1/1的骷髅。（每回合限3次。）"),
    ("痛苦汇集者", "DEMON", 4, 6, 3, "在本局对战中，你的英雄每受到过一点伤害，便拥有+1/+2（无论本随从在哪）。"),
    ("巡逻石像鬼", "UNDEAD", 2, 3, 3, "战吼：获取一张邪恶仪式。"),
    ("聚集的奴隶主", None, 1, 2, 3, "使命：填满你的战队，即可使你的随从永久获得+2/+1。"),
    ("原型构筑机", "MECHANICAL", 3, 1, 1, "每场战斗中，一旦你有空位，召唤一个星元自动机。使其获得本随从的额外关键词。"),
    ("蛙鸣魔法师", "BEAST", 5, 4, 8, "复仇（4）：在本局对战中，你的酒馆法术使随从额外获得+1/+2。"),
    ("无情的追猎者", "PIRATE", 3, 4, 3, "当你出售本随从时，刷新酒馆，使其中额外加入两张消耗为（1）的悬赏令。"),
    ("萨隆邪铁巨怪", "UNDEAD", 4, 4, 6, "每当你即将召唤放不下的随从，使你生命值最高的随从获得+10/+10。"),
    ("鳞甲龙君", "DRAGON", 6, 5, 7, "发动（2）：施放巨龙风暴。在你使用一张龙牌后，复原此效果。"),
    ("惊悚管理员", "UNDEAD", 4, 5, 4, "发动（1）：对另一个亡灵施放邪恶仪式。"),
    ("被缚的影魔", "UNDEAD", 5, 4, 8, "每当一个友方亡语随从死亡，你的亡灵在本局对战中拥有+2攻击力（无论它们在哪）。"),
    ("蹒跚的暗影魔", "ABERRATION", 5, 4, 8, "发动（0）：弃一张牌以及相邻的牌。每弃掉一张，获得1枚铸币。"),
    ("粘稠软泥怪", "ABERRATION", 3, 2, 4, "进击：获取一张成长软泥怪。"),
    ("滑滑", "MURLOC", 3, 4, 3, "发动（0）：选择你手牌中一张使随从获得属性值的酒馆法术牌，使其额外获得+3/+3。"),
    ("电涌圣洁庇护机", "MECHANICAL", 6, 4, 8, "在你对本随从施放法术后，施放圣洁庇护。"),
    ("污秽拷问者", "ABERRATION", 5, 4, 9, "每当你召唤一个畸变怪，使其获得+3攻击力。（在本局对战中你每弃掉一张牌都会提升！）"),
    ("神殿守卫", None, 4, 3, 5, "发动（0）：直到下回合，使另一个随从获得2个随机额外关键词。"),
    ("顽强的棘刺女巫", "QUILBOAR", 3, 3, 3, "使命：一旦对本随从施放8个法术，你的鲜血宝石在本局对战中使随从额外获得+2/+3。（还剩8个！）"),
    ("雷霆骑士", "ELEMENTAL", 5, 5, 5, "当你出售本随从时，获取一张号令元素。"),
    ("越时坐骑", "DRAGON", 4, 4, 6, "亡语，进击：获取一张回响咆哮。"),
    ("海啸冲浪者", "ELEMENTAL", 3, 3, 3, "在你的回合结束时，随机获取一张元素祈咒。"),
    ("暮光截击飞龙", "DRAGON", 4, 3, 5, "在你的回合结束时，随机获取一张多彩幼龙。"),
    ("强大的尤尔查", "BEAST", 4, 4, 4, "亡语：召唤一只2/2的猿猴。（在本局对战中你每施放一个酒馆法术都会提升！）"),
    ("孢林感染者", "ABERRATION", 4, 6, 4, "亡语：召唤两个1/1的触手，并使其获得本随从的攻击力。"),
    ("复仇的布道者", "ABERRATION", 4, 2, 7, "复仇（3）：使你的神明获得+7/+7。"),
    ("虚触大地祭司", "QUILBOAR", 5, 5, 7, "每当一个友方随从获得一个额外关键词，本随从对你的所有随从各施放2张鲜血宝石。"),
    ("观潮元素", "ELEMENTAL", 5, 4, 8, "在你的回合结束时，使你的元素获得+3/+3。你的战队中每有一个不同的额外关键词，重复一次。"),
    ("年轻的穆克拉", "BEAST", 2, 1, 1, "战吼：获取2张香蕉果盘。"),
]

# (中文名, 等级, 铸币消耗, 描述)
SPELLS = [
    ("号令元素", 5, 3, "获取全部4张元素祈咒。"),
    ("巨龙风暴", 6, 3, "使你的龙获得“在你的回合结束时，获得+2/+2。”"),
    ("戈德林的祝福", 4, 1, "在本局对战中，你的野兽拥有+1/+1（无论它们在哪）。"),
    ("气之祈咒", 4, 1, "使一个随从获得+5/+5。如果该随从是元素，还会使其获得直到下回合的风怒。"),
    ("土之祈咒", 2, 1, "使一个随从获得+3/+3。如果该随从是元素，还会使其获得直到下回合的嘲讽。"),
    ("火之祈咒", 3, 1, "使一个随从获得+4/+4。如果该随从是元素，还会使其获得直到下回合的复生。"),
    ("水之祈咒", 5, 1, "使一个随从获得+6/+6。如果该随从是元素，还会使其获得直到下回合的圣盾。"),
    ("剧烈生长", 4, 2, "选择一个随从。随机施放2个酒馆法术（尽可能以其为目标）。"),
    ("邪恶仪式", 3, 1, "使一个亡灵获得“亡语：召唤两个1/1的骷髅。”"),
]

# 文本里能直接映射到引擎已实现关键词的部分
KEYWORD_RULES = [
    ("圣盾", "DIVINE_SHIELD"),
    ("嘲讽", "TAUNT"),
    ("复生", "REBORN"),
    ("风怒", "WINDFURY"),
    ("烈毒", "VENOMOUS"),
    ("坚韧", "RUGGED"),
    ("战吼", "BATTLECRY"),
    ("亡语", "DEATHRATTLE"),
    ("进击", "BACON_RALLY"),
    ("复仇", "AVENGE"),
]


def keywords_of(text: str) -> list[str]:
    return sorted({tag for word, tag in KEYWORD_RULES if word in text})


def unimplemented_of(text: str) -> bool:
    """只剩引擎已实现的关键词（如“嘲讽，复生”）时算白板可跑；还有别的效果就算未实现。

    未实现的标记会让 `ContentMode::Implemented` 把这张卡排除出池，避免无效果白板冒充正式卡。
    """
    rest = text or ""
    for word, _ in KEYWORD_RULES:
        rest = rest.replace(word, "")
    for ch in "，。、；：,.;: 　()（）":
        rest = rest.replace(ch, "")
    return bool(rest)


def minion(name, race, tier, atk, hp, text, idx):
    base = {
        "id": f"P372_M{idx:02d}",
        "dbf": 0,
        "kind": "minion",
        "name": "",
        "name_zh": name,
        "tier": tier,
        "atk": atk,
        "hp": hp,
        "armor": 0,
        "cost": 0,
        "races": [race] if race else [],
        "assoc": [],
        "keywords": keywords_of(text),
        "pools": ["minion"],
        "text": "",
        "text_zh": text,
        "unimplemented": unimplemented_of(text) and idx not in SCRIBED_MINIONS,
        "pool_tag": 0,
        "reachable": True,
    }
    gold = dict(base)
    gold.update(
        {
            "id": base["id"] + "_G",
            "atk": atk * 2,
            "hp": hp * 2,
            "golden": "",
            "normal": base["id"],
            "pools": [],  # 金色卡不进池（只有普通卡在商店池里）
        }
    )
    base["golden"] = gold["id"]
    base["normal"] = ""
    return [base, gold]


SCRIBED_MINIONS = {16, 59}  # 热火舞者、海啸冲浪者：脚本已在 content/patch_37_2.rs 里实现
SCRIBED_SPELLS = {1, 4, 5, 6, 7}  # 号令元素 + 元素祈咒 4 张：脚本已在 content/patch_37_2.rs 里实现


def spell(name, tier, cost, text, idx):
    return {
        "id": f"P372_S{idx:02d}",
        "dbf": 0,
        "kind": "tavern_spell",
        "name": "",
        "name_zh": name,
        "tier": tier,
        "atk": 0,
        "hp": 0,
        "armor": 0,
        "cost": cost,
        "races": [],
        "assoc": [],
        "keywords": keywords_of(text),
        "golden": "",
        "normal": "",
        "pools": ["spell"],
        "text": "",
        "text_zh": text,
        "unimplemented": unimplemented_of(text) and idx not in SCRIBED_SPELLS,
        "pool_tag": 0,
        "reachable": True,
    }


# 37.2 两个新英雄：(英雄 id, 中文名, 技能中文名, 技能费用, 技能描述)
HEROES = [
    (
        "BG37_HERO_100",
        "伊特努丝",
        "永恒黎明",
        0,
        "跳过你的第一回合，改为前往大型时空扭曲。锁定你在其中购买的牌，直到你花掉45枚铸币才可以使用。（还剩45枚！）",
    ),
    (
        "BG37_HERO_101",
        "大头目梵妮莎",
        "战术利刃",
        2,
        "发现一个等级1的随从。（在本回合中你每购买过一个随从都会提升！）",
    ),
]


def hero(hero_id, name_zh, power_zh, cost, text):
    """英雄卡 + 技能卡。官网没给护甲值，统一用 0（和卡池里其他英雄一样由 armor 字段决定）。"""
    power = f"{hero_id}p"
    base = {
        "dbf": 0,
        "tier": 0,
        "atk": 0,
        "hp": 0,
        "armor": 0,
        "races": [],
        "assoc": [],
        "keywords": [],
        "golden": "",
        "normal": "",
        "pool_tag": 0,
        "reachable": True,
    }
    hero_card = dict(
        base,
        id=hero_id,
        kind="hero",
        name="",
        name_zh=name_zh,
        hp=30,
        cost=0,
        pools=["hero"],
        text="",
        text_zh="",
        hero_power=power,
        buddy="",
    )
    power_card = dict(
        base,
        id=power,
        kind="hero_power",
        name="",
        name_zh=power_zh,
        cost=cost,
        pools=[],
        text="",
        text_zh=text,
        unimplemented=False,
    )
    return [hero_card, power_card]


def main():
    cards = []
    for i, row in enumerate(MINIONS, start=1):
        cards.extend(minion(*row, idx=i))
    for i, row in enumerate(SPELLS, start=1):
        cards.append(spell(*row, idx=i))
    for row in HEROES:
        cards.extend(hero(*row))

    patch = {
        "meta": {
            "patch": "37.2",
            "source": "https://hs.blizzard.cn/news/24316976/index.html",
            "note": "第15赛季新随从/新酒馆法术/新英雄。id 为自造（官网未给 card id）；"
                    "护甲官网未给，统一 0。",
            "counts": {"minions": len(MINIONS), "spells": len(SPELLS), "heroes": len(HEROES)},
        },
        "add_cards": cards,
    }
    OUT.write_text(json.dumps(patch, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"写入 {OUT}：{len(MINIONS)} 随从（含金色共 {len(MINIONS) * 2} 条）+ {len(SPELLS)} 法术 + {len(HEROES)} 英雄")


if __name__ == "__main__":
    main()
