"""Run from the project root with python -m unittest discover -s parse."""

import json
import re
import unittest
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

if __package__:
    from .convert_to_json import parse_markdown_to_json
else:
    from convert_to_json import parse_markdown_to_json


SOURCE = Path(__file__).with_name("虚词资料.md")
OUTPUT = SOURCE.with_name("虚词数据.json")

# 逐行复核过的 38 个双字位条目。键是源文件行号，值是保留标点的 Unicode 下标。
# 对举句中两处用法一致时只取前一处。重要的异义位置单独列注核查。
EXPECTED_REPEATED = {
    10: 8, 29: 2, 45: 1,  # 而：并列、承接、转折
    149: 2, 170: 2, 178: 1,  # 乎：生乎吾前
    202: 13,  # 乃有二十八骑，限制范围
    237: 2, 297: 0, 298: 5, 309: 3,  # 其：定语、选择、调节音节
    372: 1, 413: 2,  # 若所为、道之所存
    444: 2, 453: 4, 459: 0, 475: 5,  # 为国 / 为积威之所劫
    481: 6, 491: 1,  # 谁为大王
    556: 13, 559: 2,  # 或师焉、盘盘焉
    832: 4, 844: 2, 851: 3, 864: 9, 885: 3,  # 取之于蓝 / 青于蓝
    964: 4, 965: 2, 969: 1, 988: 8,  # 位卑则足羞 / 官盛则近谀
    1092: 6,  # 树之以桑
    1098: 1, 1110: 1, 1116: 1, 1129: 2, 1137: 4, 1138: 4, 1147: 1,
}


class QuestionBankTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.bank = parse_markdown_to_json(SOURCE)
        cls.actions = cls.bank["emptyWordActions"]
        cls.examples = cls.bank["exampleSentences"]
        cls.lines = SOURCE.read_text(encoding="utf-8").splitlines()

    def test_source_order_and_coverage(self):
        words = "而何乎乃其且若所为焉也以因于与则者之"
        self.assertEqual(list(dict.fromkeys(a["emptyWord"] for a in self.actions)), list(words))
        self.assertEqual(len(self.actions), 182)
        self.assertEqual(len(self.examples), 505)
        self.assertEqual(
            Counter(e["emptyWord"] for e in self.examples),
            dict(zip(words, [51, 20, 14, 18, 37, 15, 17, 15, 37, 18, 18, 77, 18, 31, 24, 19, 20, 56])),
        )
        numbered = [i for i, row in enumerate(self.lines, 1) if re.match(r"\d+\. ", row)]
        bullets = [i for i, row in enumerate(self.lines, 1) if row.strip().startswith("- ")]
        self.assertEqual([a["sourceLine"] for a in self.actions], numbered)
        self.assertEqual([e["sourceLine"] for e in self.examples], bullets)
        for number, action in enumerate(self.actions, 1):
            self.assertEqual(action["id"], number)
            raw = self.lines[action["sourceLine"] - 1]
            original = raw.split(". ", 1)[1].replace("：", ":", 1)
            label, _, translation = original.partition(":")
            self.assertEqual((action["action"], action["translation"]), (label, translation))
            pos_header = next(x for x in reversed(self.lines[:action["sourceLine"]]) if x.startswith("### "))
            self.assertEqual(action["posName"], pos_header[4:])
        for number, example in enumerate(self.examples, 1):
            self.assertEqual(example["id"], number)
            line = example["sourceLine"]
            self.assertEqual(example["sentence"], self.lines[line - 1].strip()[2:])
            self.assertEqual(example["sentence"][example["targetIndex"]], example["emptyWord"])
            meaning = self.actions[example["actionId"] - 1]
            self.assertEqual(meaning["emptyWord"], example["emptyWord"])
            self.assertEqual(meaning["sourceLine"], max(n for n in numbered if n < line))

    def test_keeps_meanings_without_colon_or_translation(self):
        untranslated = {a["id"]: a for a in self.actions if a["translation"] == ""}
        self.assertEqual([a["sourceLine"] for a in untranslated.values()], [
            738, 743, 747, 752, 874, 919, 925, 930, 934, 938, 942, 946, 1006, 1010, 1015, 1151
        ])
        self.assertTrue(all(a["action"] for a in untranslated.values()))
        self.assertEqual(sum(e["actionId"] in untranslated for e in self.examples), 26)
        self.assertEqual(self.examples[-1]["sentence"], "杳不知其所之也")
        self.assertEqual(self.actions[-1]["action"], "到……去")

    def test_all_repeated_characters(self):
        repeated = [e for e in self.examples if e["sentence"].count(e["emptyWord"]) > 1]
        self.assertEqual({e["sourceLine"]: e["targetIndex"] for e in repeated}, EXPECTED_REPEATED)
        self.assertTrue(all(e.get("targetNote") for e in repeated))

    def test_preserves_both_disputed_readings(self):
        disputed = [e for e in self.examples if e.get("ambiguous")]
        self.assertEqual([e["sourceLine"] for e in disputed], [698, 721])
        self.assertEqual(
            {(e["sentence"], e["targetIndex"]) for e in disputed},
            {("斯亦伐根以求木茂", 4)},
        )
        self.assertEqual(
            [self.actions[e["actionId"] - 1]["action"] for e in disputed],
            ["表目的", "表转折"],
        )

    def test_published_bank_matches_source(self):
        self.assertEqual(self.bank, json.loads(OUTPUT.read_text(encoding="utf-8")))


class ParserTest(unittest.TestCase):
    def parse(self, text):
        with TemporaryDirectory() as temp:
            path = Path(temp, "test.md")
            path.write_text(text, encoding="utf-8-sig", newline="\r\n")
            return parse_markdown_to_json(path)

    def test_unicode_colons_and_repeated_bullets(self):
        bank = self.parse(
            "## 十二、以\n### 动词\n1. 任用\n  - 𫐓，以。 \n  - 𫐓，以。\n\n"
            "2. 认为：\n   - 皆以美于徐公\n3. 使用: 拿：用\n- 以物易物"
        )
        self.assertEqual([a["translation"] for a in bank["emptyWordActions"]], ["", "", "拿：用"])
        self.assertEqual([e["targetIndex"] for e in bank["exampleSentences"]], [2, 2, 1, 0])
        self.assertFalse(any(e.get("ambiguous") for e in bank["exampleSentences"]))

    def test_malformed_source_reports_its_line(self):
        with self.assertRaisesRegex(ValueError, "第 4 行"):
            self.parse("## 十八、之\n### 代词\n1. 指代\n- 君子博学")
        with self.assertRaisesRegex(ValueError, "第 3 行"):
            self.parse("## 十八、之\n### 代词\n- 五亩之宅，树之以桑")


if __name__ == "__main__":
    unittest.main()
