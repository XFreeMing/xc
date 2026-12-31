"""核对补录例句的来源、订正、虚词编号及实际考查字位，无需安装第三方库。"""

import json
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def normalize(text):
    return "".join(char for char in text if char.isalnum())


def check():
    words = {}
    examples = set()
    for line in (ROOT / "虚词资料.md").read_text(encoding="utf-8-sig").splitlines():
        if line.startswith("## "):
            word = line.split("、", 1)[1].strip()
        elif re.match(r"^\d+\.\s", line):
            words[len(words) + 1] = word
        elif line.lstrip().startswith("- "):
            examples.add(normalize(line))
    assert len(words) == 182, "用法总数已改变，需重新核对 actionId"

    by_text = defaultdict(list)
    source = {}
    for line in (ROOT / "所有句子.md").read_text(encoding="utf-8-sig").splitlines():
        if not line.strip():
            continue
        number, text = line.split(". ", 1)
        key = int(number)
        assert key not in source, f"原始编号重复 {key}"
        source[key] = text
        by_text[normalize(text)].append(key)

    missing = {k: v for k, v in by_text.items() if k not in examples}
    rows = json.loads((ROOT / "补充题目.json").read_text(encoding="utf-8-sig"))
    assert len(by_text) - len(missing) == 326
    assert len(rows) == len(missing) == 34
    for row in rows:
        numbers = row["sourceNumbers"]
        original = normalize(source[numbers[0]])
        assert missing.pop(original, None) == numbers, f"漏列、重复或错误来源 {numbers}"
        text = row["sentence"]
        word = row["emptyWord"]
        assert words[row["actionId"]] == word, f"虚词编号不符 {numbers}"
        index = row["targetIndex"]
        assert 0 <= index < len(text) and text[index] == word, f"虚词字位不符 {numbers}"
        if normalize(text) != original:
            # 订正后的同句在用法资料里已有，可借此防止引入新错字。
            assert normalize(text) in examples and "订为" in row["note"], numbers
        assert row["note"].strip(), numbers
    assert not missing, missing
    print(f"核验通过。{len(by_text)} 个不同原句，其中 326 句已收录，补录 {len(rows)} 句。")


if __name__ == "__main__":
    check()
