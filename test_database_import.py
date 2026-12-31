"""Exercise Database.import_from_json only against temporary SQLite files."""

import json
import unittest
from contextlib import chdir, redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory

from database import Database


DATA = Path(__file__).resolve().parent / "parse"
BANK = DATA / "虚词数据.json"


class ImportTest(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.tmp = Path(directory.name)
        self.db = Database(self.tmp / "test.sqlite3")
        self.data = json.loads(BANK.read_text(encoding="utf-8"))

    def rows(self, sql):
        with self.db.get_connection() as conn:
            return [tuple(row) for row in conn.execute(sql)]

    def snapshot(self):
        with self.db.get_connection() as conn:
            return list(conn.iterdump())

    def associations(self):
        return self.rows("""
            SELECT s.sentence, es.empty_word, a.empty_word, a.part_of_speech,
                   a.action, COALESCE(a.translation, '')
            FROM example_sentence es
            JOIN sentence s ON s.id = es.sentence_id
            JOIN sentence_action sa ON sa.sentence_id = es.id
            JOIN empty_word_action a ON a.id = sa.action_id
        """)

    def expected(self):
        meanings = {a["id"]: a for a in self.data["emptyWordActions"]}
        for ex in self.data["exampleSentences"]:
            a = meanings[ex["actionId"]]
            yield (
                ex["sentence"], ex["emptyWord"], a["emptyWord"],
                a["partOfSpeech"], a["action"], a["translation"],
            )

    def test_full_import_from_default_path_is_repeatable(self):
        with chdir(self.tmp):
            self.db.import_from_json()
        self.assertEqual(len(self.db.get_all_empty_word_actions()), 182)
        self.assertEqual(len(self.db.get_all_sentences()), 478)
        examples = self.db.get_all_example_sentences()
        self.assertEqual(len(examples), 505)
        self.assertTrue(all(ex["action_ids"] == [ex["action_id"]] for ex in examples))
        self.assertCountEqual(self.associations(), self.expected())
        self.assertEqual(self.rows("PRAGMA foreign_key_check"), [])
        self.assertCountEqual(
            [ex["actions"][0] for ex in examples if ex["sentence"] == "斯亦伐根以求木茂"],
            ["表目的", "表转折"],
        )
        before = self.snapshot()
        self.db.import_from_json(str(BANK))
        self.assertEqual(self.snapshot(), before)

    def test_import_after_existing_markdown_does_not_match_substrings(self):
        with redirect_stdout(StringIO()):
            self.db.import_from_markdown(DATA / "所有句子.md")
        before = self.db.get_all_sentences()
        self.db.import_from_json()
        self.assertEqual(self.db.get_all_sentences()[:len(before)], before)
        self.assertCountEqual(self.associations(), self.expected())
        self.assertEqual(len(self.db.get_all_example_sentences()), 505)

    def test_manual_ids_and_legacy_links_are_preserved(self):
        manual = self.db.create_empty_word_action("而", "CONJUNCTION", "并列", "手工释义")
        original = self.db.create_empty_word_action("而", "CONJUNCTION", "并列", "又")
        text = self.data["exampleSentences"][0]["sentence"]
        sid = self.db.create_sentence(text, [81, 82], ["手工标签"])
        with self.db.get_connection() as conn:
            for aid in (manual, original):
                eid = conn.execute(
                    "INSERT INTO example_sentence (sentence_id, empty_word) VALUES (?, '而')",
                    (sid,),
                ).lastrowid
                conn.execute(
                    "INSERT INTO sentence_action (sentence_id, action_id) VALUES (?, ?)",
                    (eid, aid),
                )
        before = self.db.get_all_sentences()[0]
        self.db.import_from_json()
        self.assertEqual(self.db.get_all_sentences()[0], before)
        self.assertEqual(self.db.get_empty_word_action(manual)["translation"], "手工释义")
        self.assertEqual(len(self.db.get_all_empty_word_actions()), 183)
        self.assertEqual(len(self.db.get_all_example_sentences()), 506)
        self.assertEqual(self.db.get_example_sentence(1)["action_ids"], [manual])
        self.assertEqual(self.db.get_example_sentence(2)["action_ids"], [original])
        self.assertIsNone(self.db.get_example_sentence(2)["action_id"])
        expected = list(self.expected()) + [(text, "而", "而", "CONJUNCTION", "并列", "手工释义")]
        self.assertCountEqual(self.associations(), expected)
        before = self.snapshot()
        self.db.import_from_json()
        self.assertEqual(self.snapshot(), before)

    def test_inconsistent_reference_rolls_back_entire_file(self):
        self.db.create_sentence("原有内容", [42])
        before = self.snapshot()
        self.data["exampleSentences"][-1]["actionId"] = 1  # “之”误指向“而”
        path = self.tmp / "invalid.json"
        path.write_text(json.dumps(self.data), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "用法编号"):
            self.db.import_from_json(path)
        self.assertEqual(self.snapshot(), before)


if __name__ == "__main__":
    unittest.main()
