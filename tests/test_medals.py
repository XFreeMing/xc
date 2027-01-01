import json
import random
import sqlite3
import subprocess
import unittest
from pathlib import Path

from practice.medals import automatic, earned, from_album, import_album

ROOT = Path(__file__).resolve().parents[1]


def catalog(filename):
    return json.loads((ROOT / "wechat" / filename).read_text(encoding="utf-8")
                      .split("=", 1)[1].rstrip().removesuffix(";"))


BANK = [
    {"target": word, "instruction": "用法", "labels": [meaning], "answer": 0, "text": text}
    for word, meaning, text in (
        ("而", "并列", "原文甲"), ("以", "凭借", "原文乙"),
        ("而", "并列", "原文丙"), ("以", "目的", "原文丁"),
        ("而", "目的", "原文戊"), ("以", "比较", "原文己"),
        ("何", "如何", "原文庚"), ("也", "语气", "原文辛"),
        ("而", "并列", "原文，甲。"),
    )
]


def attempts(*games):
    # Each digit is a question number, prefixed by '-' for an incorrect answer.
    return [(int(token[-1]), not token.startswith("-"), game)
            for game, row in enumerate(games) for token in row.split()]


class BadgeReplayTest(unittest.TestCase):
    def test_all_automatic_conditions_have_witnesses(self):
        examples = {
            1: ("-0",), 2: ("0 1",), 5: ("0 1 6",),
            11: ("-0 -2",), 14: ("-0 1",), 17: ("-0", "1"),
            21: ("-0 0",), 23: ("-0 -2 0",), 24: ("-0 -0 0",),
            26: ("-0 1 6 0",), 28: ("-0 0 0",),
            31: ("0 2",), 32: ("0 -4",), 38: ("-0 1 4 2",),
            53: ("-0 0 -1 1",), 55: ("0", "4"), 58: ("0 4",),
            61: ("0", "0"), 62: ("0 1 4",), 63: ("0", "1", "2"),
            64: ("0", "1", "0"), 67: ("0 1", "0 1"), 68: ("0 1 2 3",),
            69: ("0 1 2 3 4 5 6 0",),
        }
        badges = catalog("medals.js")
        self.assertEqual([b["id"] for b in badges], list(range(1, 101)))
        self.assertEqual(set(examples), {b["id"] for b in badges if b["auto"]})
        for medal, games in examples.items():
            with self.subTest(medal=medal):
                answers = attempts(*games)
                before = automatic(answers[:-1], BANK)
                self.assertEqual(automatic(answers, BANK) - before, {medal})

    def test_one_award_per_answer_and_no_invented_evidence(self):
        self.assertEqual(automatic([], BANK), set())
        self.assertEqual(automatic(attempts("-0 -0 0"), BANK), {1, 24})
        self.assertEqual(automatic(attempts("0 0 8"), BANK), {1})
        self.assertNotIn(68, automatic(attempts("0 1 0 1 0 1 0 1"), BANK))
        self.assertNotIn(69, automatic(attempts("0 1 2 3 4 5 0"), BANK))
        self.assertNotIn(64, automatic([(0, True, 1), (1, True, 2), (0, True, 1)], BANK))
        for flag in ({"instruction": "词性"}, {"corrected": True}):
            self.assertNotIn(31, automatic(attempts("0 2"), [BANK[0] | flag, *BANK[1:]]))

    def test_guest_and_server_agree_on_random_sessions(self):
        rng = random.Random(6852)
        for bank in (BANK, catalog("data.js")["bank"]):
            sessions = [
                [(rng.randrange(len(bank)), rng.choice([True, False]), i // 9)
                 for i in range(length)]
                for length in range(100)
            ]
            js = """
            const [bank,sessions] = JSON.parse(require('fs').readFileSync(0, 'utf8'))
            const automatic = require('./wechat/awards.js')
            process.stdout.write(JSON.stringify(sessions.map(a => automatic(a, bank))))
            """
            result = subprocess.run(
                ["node", "-e", js], cwd=ROOT, check=True, capture_output=True,
                text=True, input=json.dumps([bank, sessions]),
            )
            self.assertEqual(json.loads(result.stdout),
                             [sorted(automatic(s, bank)) for s in sessions])


class BadgeImportTest(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        self.db.executescript("""
            PRAGMA foreign_keys=ON;
            CREATE TABLE classes(id INTEGER PRIMARY KEY, name TEXT);
            CREATE TABLE players(id INTEGER PRIMARY KEY, class_id INTEGER, name TEXT);
            INSERT INTO classes VALUES(1,'甲班'),(2,'乙班');
            INSERT INTO players VALUES(1,1,'小满'),(2,2,'小满');
        """)
        self.db.executescript((ROOT / "desktop/practice.sql").read_text(encoding="utf-8"))
        person = {
            "name": "代号", "seed": None, "events": [
                {"id": 1, "met": True, "section": 0},
                {"id": 90, "met": False, "section": 8},
                {"id": 100, "met": True, "section": 9, "note": "个人评语"},
            ]
        }
        self.backup = {"format": "word-army-1", "persons": [
            {"name": "示例", "seed": [""]}, {}, {}, person,
        ]}

    def test_all_100_badges_exported_by_the_original_album(self):
        source = """
        import { student, record } from './desktop/achievements/progress.mjs'
        import { badges } from './desktop/achievements/catalog.mjs'
        const p = student('小河')
        for (const b of badges) record(p, b, b.id % 3, true, '证据' + b.id)
        const persons = [student('甲', []), student('乙', []), student('丙', []), p]
        console.log(JSON.stringify({ format:'word-army-1', persons }))
        """
        data = json.loads(subprocess.check_output(
            ["node", "--input-type=module", "-e", source], cwd=ROOT,
        ))
        self.assertEqual(import_album(self.db, data, "小河", "乙班", "小满"), 100)
        self.assertEqual(earned(self.db, 2, [], BANK), list(range(1, 101)))

    def test_merge_retry_undo_and_same_name_in_different_class(self):
        for count in (2, 0):
            self.assertEqual(import_album(self.db, self.backup, "代号", "乙班", "小满"), count)
        self.assertEqual(earned(self.db, 1, [], BANK), [])
        self.assertEqual(earned(self.db, 2, attempts("-0 0"), BANK), [1, 21, 100])
        self.assertEqual(earned(self.db, 2, [], BANK), [1, 100])
        self.assertEqual(self.db.execute("SELECT * FROM practice_auto_medals").fetchall(), [])
        self.assertNotIn("个人评语", "".join(self.db.iterdump()))

    def test_reject_mistaken_identity_invalid_metadata_and_sample_profiles(self):
        for alias in ("不存在", "示例"):
            with self.assertRaises(ValueError):
                from_album(self.backup, alias)
        with self.assertRaises(ValueError):
            import_album(self.db, self.backup, "代号", "其他班", "小满")
        record = self.backup["persons"][-1]["events"][-1]
        for bad in ({"id": True}, {"id": 101}, {"met": "false"}, {"section": 0}):
            before = record.copy()
            record.update(bad)
            with self.assertRaises(ValueError):
                import_album(self.db, self.backup, "代号", "甲班", "小满")
            record.update(before)
        self.assertEqual(self.db.execute("SELECT * FROM practice_medals").fetchall(), [])


if __name__ == "__main__":
    unittest.main()
