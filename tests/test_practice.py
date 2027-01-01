"""Drive the mobile API and an independent classroom writer against a temporary save."""

from concurrent.futures import ThreadPoolExecutor
from io import BytesIO
import json
from pathlib import Path
import sqlite3
import tempfile
import time
import unittest

from practice.domain import BANK, POOL
from practice.server import Application


# Only the columns used by the practice service. Application creates the same
# practice tables and views as the classroom on top of these existing tables.
CLASSROOM = """
PRAGMA foreign_keys=ON;
CREATE TABLE players(id INTEGER PRIMARY KEY, class_id INTEGER, name TEXT,
                     role INTEGER DEFAULT 0, weapon INTEGER DEFAULT 0, UNIQUE(class_id,name));
CREATE TABLE matches(id INTEGER PRIMARY KEY, class_id INTEGER);
CREATE TABLE answers(game_id INTEGER, seq INTEGER, question INTEGER, red INTEGER,
                     blue INTEGER, team INTEGER, choice INTEGER, delta INTEGER,
                     bonus INTEGER, weapon INTEGER, played INTEGER, PRIMARY KEY(game_id,seq));
CREATE TABLE outfits(player_id INTEGER, slot INTEGER, skin INTEGER, paid INTEGER,
                     equipped INTEGER, level INTEGER DEFAULT 1, form INTEGER DEFAULT 1,
                     PRIMARY KEY(player_id,slot,skin));
CREATE UNIQUE INDEX equipped_slot ON outfits(player_id,slot) WHERE equipped=1;
CREATE TABLE answer_corrections(question INTEGER PRIMARY KEY, answer TEXT, explanation TEXT);
INSERT INTO players(id,class_id,name) VALUES (1,1,'小禾'), (2,1,'阿言'), (3,2,'小禾');
INSERT INTO matches VALUES(1,1), (2,2);
"""

CODES = {1: "ABCDEFGH2345", 2: "ABCDEFGH2346", 3: "ABCDEFGH2347"}


def correct(card):
    q = BANK[card["qid"]]
    return card["options"].index(q["labels"][q["answer"]])


class PracticeTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        path = Path(directory.name) / "模拟课堂.sqlite3"
        self.db = sqlite3.connect(path, isolation_level=None)
        self.addCleanup(self.db.close)
        self.db.executescript(CLASSROOM)
        self.app = Application(path, authenticate=lambda code: "fake-app:" + code)
        self.db.executemany("INSERT INTO practice_codes VALUES(?,?,?)",
                            [(pid, code, int(time.time()) + 600) for pid, code in CODES.items()])

    def post(self, op, token=None, status=200, **body):
        payload = json.dumps(body).encode()
        env = {
            "REQUEST_METHOD": "POST", "PATH_INFO": "/v1/" + op,
            "CONTENT_TYPE": "application/json; charset=utf-8", "CONTENT_LENGTH": str(len(payload)),
            "wsgi.input": BytesIO(payload),
        }
        if token:
            env["HTTP_AUTHORIZATION"] = "Bearer " + token

        def respond(line, headers):
            self.assertEqual(int(line.split()[0]), status, op)
            self.assertEqual(dict(headers)["Cache-Control"], "no-store")

        result = json.loads(b"".join(self.app(env, respond)))
        if status != 200:
            self.assertIn("error", result)
            self.assertNotIn("profile", result)
            return None
        return result if op == "login" else result["profile"]

    def bind(self, pid=1):
        return self.post("login", code=f"wechat-{pid}", binding=CODES[pid])["token"]

    def classroom_answers(self, count):
        self.db.executemany(
            "INSERT INTO answers VALUES(1,?,?,1,2,0,0,10,0,7,?)",
            [(i, POOL[i], i) for i in range(1, count + 1)],
        )

    def test_binding_is_single_use_and_revocable(self):
        self.post("profile", status=401)
        self.post("login", code="wx", status=403)
        first = self.post("login", code="wx", binding="abcd-efgh-2345")
        self.assertEqual(first["profile"]["name"], "小禾")
        self.post("login", code="other", binding=CODES[1], status=400)
        self.post("login", code="wx", binding=CODES[2], status=409)
        self.assertEqual(self.post("profile", self.bind(2))["name"], "阿言")

        fresh = self.post("login", code="wx")["token"]
        self.post("profile", first["token"], status=401)
        self.db.execute("UPDATE practice_sessions SET expires=0 WHERE player_id=1")
        self.post("profile", fresh, status=401)
        fresh = self.post("login", code="wx")["token"]
        self.db.execute("DELETE FROM practice_bindings WHERE player_id=1")
        self.post("profile", fresh, status=401)
        self.post("login", code="wx", status=403)
        self.db.execute("UPDATE practice_codes SET expires=0 WHERE player_id=3")
        self.post("login", code="other", binding=CODES[3], status=400)

    def test_student_isolation_across_teams_and_same_name_in_another_class(self):
        self.db.executescript("""
            INSERT INTO answers VALUES
              (1,1,0,1,2,0,0,10,5,7,1),(1,2,0,1,2,1,1,-5,0,3,2),
              (1,3,1,1,2,0,NULL,10,0,2,3),(2,1,2,1,3,1,0,10,0,NULL,4);
            INSERT INTO practice_medals VALUES (1,100);
            INSERT INTO outfits VALUES (1,1,1,10,1,1,1);
        """)
        a, b, c = self.bind(), self.bind(2), self.bind(3)
        pa = self.post("profile", a, player_id=2)
        self.assertEqual((pa["total"], pa["effort"], pa["points"], pa["balance"]), (1, 2, 15, 5))
        self.assertEqual(pa["medals"], [1, 100])
        self.assertEqual(pa["items"][0]["skin"], 1)
        pb = self.post("profile", b)
        self.assertEqual((pb["mistakes"], pb["effort"], pb["balance"]), ([0], 1, 0))
        pc = self.post("profile", c)
        self.assertEqual((pc["points"], pc["weapons"], pc["items"]), (10, {}, []))
        self.assertNotIn(100, pc["medals"])

        session = self.post("begin", a, mode="mixed")["round"]
        self.post("answer", b, player_id=1, round=session["id"], index=0, choice=0, status=409)
        self.post("loadout", b, player_id=1, role=47, weapon=191)
        self.assertEqual(self.db.execute("SELECT role,weapon FROM players ORDER BY id").fetchall(),
                         [(0, 0), (47, 191), (0, 0)])
        self.db.execute("UPDATE players SET role=4, weapon=5 WHERE id=1")
        resumed = self.post("profile", a)
        self.assertEqual((resumed["role"], resumed["weapon"], resumed["round"]), (4, 5, session))

    def test_round_scoring_and_retries(self):
        token = self.bind()
        session = self.post("begin", token, mode="mixed")["round"]
        deck = session["deck"]
        self.assertEqual(len(deck), 10)
        self.assertEqual(len({BANK[c["qid"]]["target"] for c in deck}), 10)
        self.assertTrue(all(set(c) == {"qid", "options"} and len(set(c["options"])) == 4 for c in deck))
        rid = session["id"]
        self.post("answer", token, round=rid, index=1, choice=0, status=409)
        for invalid in (-1, 4, True, None, "0"):
            self.post("answer", token, round=rid, index=0, choice=invalid, status=400)

        def first(_):
            return self.post("answer", token, round=rid, index=0, choice=correct(deck[0]), bonus=999)

        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(first, range(2)))
        self.assertEqual([r["points"] for r in results], [10, 10])
        self.post("answer", token, round=rid, index=0, choice=(correct(deck[0]) + 1) % 4, status=409)
        for i, card in enumerate(deck[1:], start=1):
            profile = self.post("answer", token, round=rid, index=i, choice=correct(card))
        self.assertEqual([a["bonus"] for a in profile["round"]["answers"]],
                         [0, 0, 5, 0, 10, 0, 0, 0, 0, 40])
        self.assertEqual((profile["points"], profile["balance"], profile["effort"]), (155, 155, 20))
        self.assertEqual(profile["stats"], [10, 10, 0, 0, 10, 0])
        retry = self.post("answer", token, round=rid, index=9, choice=correct(deck[9]))
        self.assertEqual(retry, profile)
        self.assertEqual(self.db.execute("SELECT count(*) FROM practice_answers").fetchone()[0], 10)
        self.assertEqual(self.db.execute("SELECT count(*) FROM answers").fetchone()[0], 0)
        self.assertEqual([r[0] for r in self.db.execute(
            "SELECT medal FROM practice_auto_medals WHERE player_id=1 ORDER BY medal")], profile["medals"])
        self.post("begin", token, mode="word", word="而")
        self.post("answer", token, round=rid, index=9, choice=correct(deck[9]), status=409)

    def test_ninety_percent_bonus_and_mistakes(self):
        for wrong_count in (1, 2):
            token = self.bind(wrong_count)
            session = self.post("begin", token, mode="word", word="而")["round"]
            self.assertEqual(len(session["deck"]), 10)
            for i, card in enumerate(session["deck"]):
                self.assertEqual(BANK[card["qid"]]["target"], "而")
                choice = (correct(card) + (i < wrong_count)) % 4
                p = self.post("answer", token, round=session["id"], index=i, choice=choice)
            self.assertEqual(p["correct"], 10 - wrong_count)
            self.assertEqual(p["points"], 120 if wrong_count == 1 else 85)
            self.assertEqual(p["mistakes"], sorted(c["qid"] for c in session["deck"][:wrong_count]))
            self.assertEqual(p["stats"][3:], [1, 10 - wrong_count, wrong_count])

    def test_review_uses_teacher_keys_and_clears_classroom_mistakes(self):
        token = self.bind()
        self.post("begin", token, mode="review", status=400)
        # Legacy question 12 has exactly four labels. Its new key already
        # exists. Question 0 receives a new free-text option instead.
        keys = {0: "自定义答案", 12: BANK[12]["labels"][1]}
        for seq, (qid, key) in enumerate(keys.items(), 1):
            self.db.execute("INSERT INTO answers VALUES(1,?,?,1,2,0,1,-5,0,5,?)", (seq, qid, seq))
            self.db.execute("INSERT INTO answer_corrections VALUES(?,?,?)", (qid, key, "教师解析"))
        session = self.post("begin", token, mode="review")["round"]
        self.assertEqual({c["qid"] for c in session["deck"]}, set(keys))
        for i, c in enumerate(session["deck"]):
            self.assertEqual(len(set(c["options"])), 4)
            choice = c["options"].index(keys[c["qid"]])
            p = self.post("answer", token, round=session["id"], index=i, choice=choice)
            self.assertEqual(p["round"]["answers"][i]["explain"], "教师解析")
        self.assertEqual((p["mistakes"], p["stats"][2], p["points"], p["effort"]), ([], 2, 10, 6))
        self.assertEqual(self.db.execute("SELECT played FROM practice_answers ORDER BY id").fetchall(),
                         [(3,), (4,)])
        self.post("begin", token, mode="review", status=400)

    def test_wardrobe_uses_real_costs_and_keeps_unlocked_forms(self):
        token = self.bind()
        self.post("dress", token, slot=2, skin=1, pay=True, status=400)
        self.classroom_answers(13)
        self.post("dress", token, slot=2, skin=1, status=400)
        self.post("dress", token, slot=2, skin=1, form=2, pay=True, status=400)
        self.post("dress", token, slot=1, skin=17, pay=True, status=400)
        self.assertEqual(self.post("profile", token)["items"], [])
        for form, expected in [(1, 120), (2, 90), (2, 90), (3, 30), (1, 30)]:
            p = self.post("dress", token, slot=2, skin=1, form=form, pay=True, cost=0)
            self.assertEqual(p["balance"], expected)
        self.assertEqual(self.db.execute("SELECT paid,level,form FROM outfits").fetchone(), (100, 3, 1))
        self.post("dress", token, slot=2, skin=1, form=3)
        self.post("dress", token, slot=2, skin=9, pay=True, status=400)
        self.post("dress", token, slot=0, skin=1, pay=True)
        self.post("dress", token, slot=0, skin=2, pay=True)
        self.post("dress", token, slot=0, skin=0)
        p = self.post("dress", token, slot=0, skin=1)
        self.assertEqual(p["balance"], 0)
        self.assertEqual(sorted((x["slot"], x["skin"], x["form"]) for x in p["items"] if x["equipped"]),
                         [(0, 1, 1), (2, 1, 3)])
        self.db.execute("UPDATE outfits SET form=2 WHERE player_id=1 AND slot=2")
        self.db.execute("DELETE FROM answers")
        p = self.post("profile", token)
        self.assertEqual((p["points"], p["balance"], len(p["items"])), (0, 0, 3))
        self.assertEqual(next(i["form"] for i in p["items"] if i["slot"] == 2), 2)

    def test_artifact_tracks_weapon_at_milestone_and_replays_classroom_undo(self):
        self.classroom_answers(34)
        token = self.bind()
        self.post("loadout", token, weapon=18)
        session = self.post("begin", token, mode="mixed")["round"]
        p = self.post("answer", token, round=session["id"], index=0, choice=correct(session["deck"][0]))
        self.assertEqual((p["effort"], p["first"], p["milestone"]), (70, 18, 35))
        p = self.post("loadout", token, weapon=42)
        self.assertEqual((p["first"], p["weapons"]), (18, {"7": 34, "18": 1}))
        self.db.execute("DELETE FROM answers WHERE seq=34")
        p = self.post("profile", token)
        self.assertEqual((p["effort"], p["first"], p["milestone"]), (68, None, None))
        self.db.execute("INSERT INTO answers VALUES(1,34,2,1,2,0,1,10,0,42,36)")
        p = self.post("profile", token)
        self.assertEqual((p["effort"], p["first"], p["milestone"]), (70, 42, 35))
