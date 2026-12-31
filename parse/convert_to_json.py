#!/usr/bin/env python3
"""按原文顺序将《虚词资料》转换为用法和例句，保留原文行号。"""

import json
import re
from collections import defaultdict
from pathlib import Path


POS_MAP = {
    "连词": "CONJUNCTION",
    "副词": "ADVERB",
    "介词": "PREPOSITION",
    "代词": "PRONOUN",
    "疑问代词": "PRONOUN",
    "疑问副词": "ADVERB",
    "动词": "VERB",
    "名词": "NOUN",
    "语气助词": "PARTICLE",
    "句末语气词": "PARTICLE",
    "句中语气词": "PARTICLE",
    "语气词": "PARTICLE",
    "形容词": "ADJECTIVE",
    "助词": "AUXILIARY",
    "复音虚词": "AUXILIARY",
    "副音虚词": "AUXILIARY",
    "兼词": "PRONOUN",
    "指示代词": "PRONOUN",
    "第三人称代词": "PRONOUN",
    "形容词词尾": "PARTICLE",
}

# 键为（虚词、原始用法、原句），值为（从 0 起的出现次序、命题说明）。
# 不用 Markdown 行号定位，避免增删前文后错标。两处都落在同一用法的
# 对举句只出一道题，默认标前一处。测试按原文逐条核对全部 38 处复现。
_GOVERN = "为国者无使为积威之所劫哉"
_BLUE = "青，取之于蓝，而青于蓝"
_RANK = "位卑则足羞，官盛则近谀"
_TARGETS = {
    ("乎", "相当于“于”", "生乎吾前，其闻道也固先乎吾。"): (
        0, "取“生乎吾前”的“乎”，译为“在”。后一个“乎”译为“比”。"
    ),
    ("乃", "表示对事物范围的限制", "项王乃复引兵而东，至东城，乃有二十八骑。"): (
        1, "取“乃有二十八骑”的“乃”，表示仅剩。前一个“乃”表承接。"
    ),
    ("为", "表治理", _GOVERN): (0, "取“为国”的“为”，意为治理。"),
    ("为", "表被动", _GOVERN): (1, "取“为积威之所劫”的“为”，与“所”呼应。"),
    ("为", "表对象", "谁为大王为此计者"): (
        0, "取“为大王”的“为”，意为替。后一个“为”是动词。"
    ),
    ("焉", "句中语气词", "句读之不知，惑之不解，或师焉，或不焉"): (
        0, "取“或师焉”的“焉”，对应资料标注的句中停顿。"
    ),
    ("于", "表处所/时间", _BLUE): (0, "取“取之于蓝”的“于”，意为从。"),
    ("于", "表比较", _BLUE): (1, "取“青于蓝”的“于”，意为比。"),
    ("于", "表对象", "当其欣于所遇，暂得于己"): (
        0, "取“欣于所遇”的“于”，引出所欣喜的对象。"
    ),
    # 原资料将同一句分别列在顺承和并列下，未标明字位。依出现顺序
    # 分配考点仅为命题约定，不断言两个“则”在语法上必然相异。
    ("则", "表顺承", _RANK): (0, "原文未单标字位，约定取“位卑则足羞”的“则”考顺承。"),
    ("则", "表并列", _RANK): (1, "原文未单标字位，约定取“官盛则近谀”的“则”考两句并列。"),
    ("之", "承前指代", "五亩之宅，树之以桑"): (
        1, "取“树之以桑”的“之”，指代前文的宅地。"
    ),
}


def _source_path(filename: str) -> Path:
    path = Path(filename)
    if path == Path("虚词资料.md") and not path.exists():
        return Path(__file__).with_name(path.name)
    return path


def _example(sentence: str, action: dict, number: int, line: int) -> dict:
    word = action["emptyWord"]
    indices = [i for i, char in enumerate(sentence) if char == word]
    if not indices:
        raise ValueError(f"第 {line} 行例句找不到考查字“{word}”：{sentence}")

    occurrence, note = _TARGETS.get(
        (word, action["action"], sentence),
        (0, f"原资料列为同一用法，取前一个“{word}”。"),
    )
    result = {
        "id": number,
        "sentence": sentence,
        "emptyWord": word,
        "actionId": action["id"],
        "targetIndex": indices[occurrence],
        "sourceLine": line,
    }
    if len(indices) > 1:
        result["targetNote"] = note
    return result


def parse_markdown_to_json(filename: str = "虚词资料.md") -> dict:
    """sourceLine 从 1 起。targetIndex 从 0 起，按 Unicode 码点计入标点。"""
    actions = []
    examples = []
    targets = defaultdict(list)
    word = pos = ""
    action = None

    lines = _source_path(filename).read_text(encoding="utf-8-sig").splitlines()
    for line_no, raw in enumerate(lines, 1):
        text = raw.strip()
        if not text or text == "---" or text.startswith("# "):
            continue
        if section := re.fullmatch(r"##\s+[一二三四五六七八九十]+、\s*(\S)", text):
            word = section[1]
            pos = ""
            action = None
        elif word and text.startswith("### "):
            pos = text[4:].strip()
            action = None
        elif pos and (usage := re.fullmatch(r"\d+\.\s*(.+)", text)):
            # 只在第一个全角或半角冒号处分开。无冒号、冒号后空白都保留用法。
            parts = re.split(r"[:：]", usage[1], maxsplit=1)
            label = parts[0].strip()
            if not label:
                raise ValueError(f"第 {line_no} 行缺少用法名称")
            action = {
                "id": len(actions) + 1,
                "emptyWord": word,
                "partOfSpeech": POS_MAP.get(pos, pos.upper()),
                "action": label,
                "translation": parts[1].strip() if len(parts) > 1 else "",
                "posName": pos,
                "sourceLine": line_no,
            }
            actions.append(action)
        elif action and (bullet := re.fullmatch(r"-\s*(.+)", text)):
            sentence = bullet[1].strip()
            example = _example(sentence, action, len(examples) + 1, line_no)
            examples.append(example)
            targets[word, sentence, example["targetIndex"]].append(example)
        else:
            raise ValueError(f"第 {line_no} 行无法归入虚词、词性、用法或例句：{text}")

    # 相同原句可能考查不同的字，只有同一字位的不同用法才互相冲突。
    for group in targets.values():
        if len(group) == 1:
            continue
        entries = (actions[item["actionId"] - 1] for item in group)
        meanings = {(a["posName"], a["action"], a["translation"]) for a in entries}
        if len(meanings) > 1:
            lines = "、".join(str(item["sourceLine"]) for item in group)
            for item in group:
                item["ambiguous"] = True
                item["targetNote"] = f"资料第 {lines} 行对同一字位给出不同用法，待核对。"

    return {"emptyWordActions": actions, "exampleSentences": examples}


if __name__ == "__main__":
    source = _source_path("虚词资料.md")
    data = parse_markdown_to_json(source)
    output = source.with_name("虚词数据.json")
    contents = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    output.write_text(contents, encoding="utf-8", newline="\n")
    print(
        f"已生成 {output}，共 {len(data['emptyWordActions'])} 条用法、"
        f"{len(data['exampleSentences'])} 条例句。"
    )
