"""One transaction per player action. Classroom and mobile share the same ledger view."""

import json
from pathlib import Path
import random
import secrets
import sqlite3

from . import medals

ROOT = Path(__file__).resolve().parents[1]
DATA = json.loads((ROOT / "wechat/data.js").read_text("utf8").split("=", 1)[1].strip().rstrip(";"))
BANK = DATA["bank"]
POOL = DATA["pool"]
SHARED = (ROOT / "desktop/practice.sql").read_text("utf8")
SCHEMA = """
CREATE TABLE IF NOT EXISTS practice_sessions(
    digest BLOB PRIMARY KEY, player_id INTEGER NOT NULL UNIQUE
    REFERENCES practice_bindings(player_id) ON DELETE CASCADE, expires INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS practice_rounds(
    player_id INTEGER PRIMARY KEY REFERENCES players(id) ON DELETE CASCADE,
    state TEXT NOT NULL
);
"""


class Problem(Exception):
    def __init__(self, message, status=400):
        super().__init__(message)
        self.status = status


def connect(path):
    # Never create a second, empty classroom if the path was mistyped.
    db = sqlite3.connect(Path(path).resolve().as_uri() + "?mode=rw", uri=True, timeout=5)
    db.row_factory = sqlite3.Row
    try:
        db.execute("PRAGMA foreign_keys=ON")
        db.execute("SELECT name,role,weapon FROM players LIMIT 0")
        db.execute("SELECT paid,level,form FROM outfits LIMIT 0")
        db.execute("SELECT played,bonus,weapon FROM answers LIMIT 0")
        db.execute("SELECT answer,explanation FROM answer_corrections LIMIT 0")
        db.executescript(SHARED + SCHEMA)
        return db
    except Exception:
        db.close()
        raise


def index(value, limit):
    if type(value) is not int or not 0 <= value < limit:
        raise Problem("选项超出范围")
    return value


def questions(db):
    # A free-text correction replaces the printed key only if it isn't already an option.
    result = BANK.copy()
    for qid, answer, explanation in db.execute("SELECT question,answer,explanation FROM answer_corrections"):
        if 0 <= qid < len(result):
            result[qid] = dict(BANK[qid], corrected=True, override=answer, explain=explanation)
    return result


def card(qid, question):
    key = question["labels"][question["answer"]]
    others = list(dict.fromkeys(x for x in question["labels"] if x != key))
    options = random.sample(others, 3) + [key]
    random.shuffle(options)
    answer = question.get("override", key)
    if answer not in options:
        options[options.index(key)] = answer
    return dict(qid=qid, options=options, key=options.index(answer), explain=question["explain"])


def choose(mode, word, mistakes):
    if mode == "review":
        if not mistakes:
            raise Problem("错题已经全部订正")
        return random.sample(mistakes, min(10, len(mistakes)))
    if mode == "word" and word in DATA["words"]:
        ids = [i for i in POOL if BANK[i]["target"] == word]
        return random.sample(ids, min(10, len(ids)))
    if mode == "mixed":
        # A balanced first round, as in the desktop mixed deck.
        return [random.choice([i for i in POOL if BANK[i]["target"] == w])
                for w in random.sample(DATA["words"], 10)]
    raise Problem("请选择练习范围")


def history(db, player, bank):
    """Mirror growth.rs and Store::journey, including deleted/unknown legacy weapons."""
    attempts = []
    tried, words, wrong, fixed, recovered, streak = (set() for _ in range(6))
    best = gain = correct = points = 0
    previous_miss = first = milestone = None
    weapons = {}
    recent = []
    rows = db.execute("""
        SELECT question,delta,bonus,weapon,game_id,round
        FROM personal_answers WHERE player_id=? AND class_id=?
        ORDER BY played,game_id,seq""", (player["id"], player["class_id"]))
    for q, delta, bonus, weapon, game, session in rows:
        right = delta > 0
        points += delta + bonus
        correct += right
        attempts.append((q, right, f"c{game}" if game else f"p{session}"))
        if weapon is not None and 0 <= weapon < len(DATA["weapons"]):
            weapons[weapon] = weapons.get(weapon, 0) + 1
        else:
            weapon = None
        if milestone is None and len(attempts) + correct >= DATA["required"][-1]:
            milestone, first = len(attempts), weapon
        if not 0 <= q < len(bank):
            continue
        tried.add(q)
        words.add(bank[q]["target"])
        if right:
            if q in wrong:
                fixed.add(q)
                wrong.remove(q)
            if previous_miss is not None and previous_miss != q:
                recovered.add(q)
            previous_miss = None
            streak.add(q)
            best = max(best, len(streak))
        else:
            previous_miss = q
            wrong.add(q)
            streak.clear()
        recent = recent[-5:] + [(q, int(right))]
        if len(set(i for i, _ in recent)) == 6:
            gain = max(gain, sum(n for _, n in recent[3:]) - sum(n for _, n in recent[:3]))
    ids = medals.earned(db, player["id"], [a for a in attempts if 0 <= a[0] < len(bank)], bank)
    return dict(
        total=len(attempts), correct=correct, points=points, effort=len(attempts) + correct,
        first=first, milestone=milestone, weapons=weapons, mistakes=sorted(wrong), medals=ids,
        stats=[len(tried), len(words), len(fixed), len(recovered), best, gain],
    )


def outfits(db, pid, points):
    items = [dict(row) for row in db.execute(
        "SELECT slot,skin,paid,equipped,level,form FROM outfits WHERE player_id=?", (pid,))]
    return dict(items=items, balance=max(0, points - sum(item["paid"] for item in items)))


def dress(db, pid, closet, body):
    slot = index(body.get("slot"), len(DATA["prices"]))
    skin = index(body.get("skin"), len(DATA["prices"][slot]))
    form = index(body.get("form", 1), 4)
    if form < 1 or (form > 1 and (slot != 2 or skin == 0)):
        raise Problem("伙伴形态无效")
    owned = next((i for i in closet["items"] if i["slot"] == slot and i["skin"] == skin), None)
    level = owned["level"] if owned else 0
    if form > level + 1:
        raise Problem("请按顺序解锁形态")
    cost = DATA["prices"][slot][skin] if not owned else DATA["evolution"][form] if form > level else 0
    if cost and body.get("pay") is not True:
        raise Problem("请先确认兑换")
    if cost > closet["balance"]:
        raise Problem("可用积分不足")
    db.execute("UPDATE outfits SET equipped=0 WHERE player_id=? AND slot=? AND equipped=1", (pid, slot))
    if skin:
        db.execute("""
            INSERT INTO outfits(player_id,slot,skin,paid,equipped,level,form)
            VALUES(?,?,?,?,1,?,?)
            ON CONFLICT(player_id,slot,skin) DO UPDATE SET equipped=1,paid=paid+excluded.paid,
            level=excluded.level,form=excluded.form""", (pid, slot, skin, cost, max(form, level), form))


def submit(db, player, session, body):
    if not session or session["id"] != body.get("round"):
        raise Problem("练习已变更，请刷新档案", 409)
    deck, answers = session["deck"], session["answers"]
    i = index(body.get("index"), len(deck))
    choice = index(body.get("choice"), 4)
    if i < len(answers) and choice == answers[i]["choice"]:
        return  # A lost response can be retried without charging or rewarding twice.
    if i != len(answers):
        raise Problem("已提交其他选项，请刷新档案", 409)
    current = deck[i]
    right = choice == current["key"]
    streak = (answers[-1]["streak"] + 1 if answers else 1) if right else 0
    bonus = {3: 5, 5: 10, 10: 20}.get(streak, 0)
    correct = sum(a["delta"] > 0 for a in answers) + right
    if i + 1 == len(deck) and len(deck) >= 5 and correct * 10 >= len(deck) * 9:
        bonus += 20
    delta = 10 if right else -5
    answers.append(dict(choice=choice, key=current["key"], explain=current["explain"],
                        delta=delta, bonus=bonus, streak=streak))
    db.execute("""
        INSERT INTO practice_answers(player_id,question,choice,delta,bonus,weapon,played,round)
        VALUES(?,?,?,?,?,?,(SELECT played FROM next_answer_order),?)""",
        (player["id"], current["qid"], choice, delta, bonus, player["weapon"], session["id"]))


def action(db, pid, operation, body):
    player = db.execute("SELECT id,class_id,name,role,weapon FROM players WHERE id=?", (pid,)).fetchone()
    if not player:
        raise Problem("档案不存在", 401)
    row = db.execute("SELECT state FROM practice_rounds WHERE player_id=?", (pid,)).fetchone()
    session = json.loads(row[0]) if row else None
    bank = questions(db)
    if operation == "answer":
        submit(db, player, session, body)
    progress = history(db, player, bank)
    closet = outfits(db, pid, progress["points"])
    role, weapon = player["role"], player["weapon"]
    if operation == "begin":
        mode, word = body.get("mode"), body.get("word") if body.get("mode") == "word" else None
        ids = choose(mode, word, progress["mistakes"])
        session = dict(id=secrets.token_hex(12), mode=mode, word=word, answers=[],
                       deck=[card(i, bank[i]) for i in ids])
    elif operation == "dress":
        dress(db, pid, closet, body)
        closet = outfits(db, pid, progress["points"])
    elif operation == "loadout":
        role = index(body.get("role", role), len(DATA["roles"]))
        weapon = index(body.get("weapon", weapon), len(DATA["weapons"]))
        db.execute("UPDATE players SET role=?,weapon=? WHERE id=?", (role, weapon, pid))
    elif operation not in ("profile", "answer"):
        raise Problem("未知操作", 404)
    if operation in ("begin", "answer"):
        db.execute("""INSERT INTO practice_rounds(player_id,state) VALUES(?,?)
                      ON CONFLICT(player_id) DO UPDATE SET state=excluded.state""",
                   (pid, json.dumps(session, ensure_ascii=False)))
    if session:
        session["deck"] = [dict(qid=c["qid"], options=c["options"]) for c in session["deck"]]
    return dict(name=player["name"], role=role, weapon=weapon, round=session, **progress, **closet)
