"""Personal badges derived from the answer ledger and teacher-issued badges."""

import argparse
import json
import sqlite3
from collections import Counter, defaultdict, deque
from collections.abc import Iterable, Sequence
from contextlib import closing
from itertools import combinations
from pathlib import Path

# IDs and criteria follow desktop/achievements/catalog.mjs. The caller supplies
# only this student's valid answers, in play order, with distinct game IDs
# across the classroom and solo modes.
Attempt = tuple[int, bool, str]


def automatic(attempts: Iterable[Attempt], questions: Sequence[dict]) -> set[int]:
    """Replay the first-tier conditions, awarding at most one medal per answer."""
    earned = set()
    games = {}
    game_words = defaultdict(set)
    game_correct = defaultdict(lambda: defaultdict(set))
    game_repeated = defaultdict(set)
    tried = defaultdict(set)
    first_game = {}
    first_right = {}
    right_words = set()
    meanings = defaultdict(set)
    right_meanings = defaultdict(set)
    right_texts = defaultdict(set)
    wrong_texts = defaultdict(set)
    errors = Counter()
    pending = defaultdict(set)
    last_seen = {}
    corrected = set()
    recent = deque(maxlen=7)
    previous = None

    for i, (q, ok, game) in enumerate(attempts):
        item = questions[q]
        word = item["target"]
        new_game = game not in games
        order = games.setdefault(game, len(games))
        # Resuming a suspended game is not an additional attended match.
        latest = order == len(games) - 1
        fixed = ok and q in pending[word]
        candidates = []

        # Prioritize specific events over general milestones on the same answer.
        if i == 0:
            candidates.append(1)  # 破土而出
        if fixed:
            if errors[q] >= 2:
                candidates.append(24)  # 宿敌终结者
            if len(pending[word]) >= 2:
                candidates.append(23)  # 解开连环
            if i - last_seen[q] > 2:
                candidates.append(26)  # 时光回转
            candidates.append(21)  # 金缮如初
        if ok and q in corrected:
            candidates.append(28)  # 钉牢一处
        if q in first_right:
            game_repeated[game].add(q)
            if ok and order - first_right[q] >= 2:
                candidates.append(64)  # 年轮有记
            if ok and i - last_seen[q] > 6 and not fixed:
                candidates.append(69)  # 雪里青松
            if len(game_repeated[game]) >= 2:
                candidates.append(67)  # 开箱验宝
        if (ok and latest and order >= 2 and word in game_words[order - 2]
                and word not in game_words[order - 1] and word not in game_words[order]):
            candidates.append(63)  # 燕子归巢
        if previous:
            prev_q, prev_ok = previous
            if new_game and not prev_ok:
                candidates.append(17)  # 竹节有力
            if not prev_ok and q != prev_q:
                if ok:
                    candidates.append(14)  # 逆流一跃
                candidates.append(11)  # 不灭之火
            if latest and ok and game_correct[order - 1][word] - {q}:
                candidates.append(55)  # 星月相随
            if questions[prev_q]["target"] != word and tried[word] - {q}:
                candidates.append(62)  # 回旋有声
        if 68 not in earned and any(
            a == c != word and b == word and len({x, y, z, q}) == 4
            for (a, x), (b, y), (c, z) in combinations(recent, 3)
        ):
            candidates.append(68)  # 各循其轨

        # A part-of-speech question or teacher override does not establish a usage.
        if not item.get("corrected") and "用法" in item["instruction"]:
            meaning = item["labels"][item["answer"]]
            key = (word, meaning)
            text = "".join(c for c in item["text"] if c.isalnum())
            if ok:
                if wrong_texts[key] - {text}:
                    candidates.append(38)  # 移木生根
                if right_texts[key] - {text}:
                    candidates.append(31)  # 一枝双花
                if right_meanings[word] - {meaning}:
                    candidates.append(58)  # 晶簇渐成
                right_texts[key].add(text)
                right_meanings[word].add(meaning)
            else:
                wrong_texts[key].add(text)
            if meanings[word] - {meaning}:
                candidates.append(32)  # 三路分锋
            meanings[word].add(meaning)

        if ok and tried[word] and word not in right_words:
            candidates.append(53)  # 破壳第一声
        if first_game.setdefault(q, game) != game:
            candidates.append(61)  # 翻到下一页
        if i and not tried[word]:
            candidates.append(2)  # 小舟离岸
        if game_words[order] - {word}:
            candidates.append(5)  # 山河入卷
        for medal in candidates:
            if medal not in earned:
                earned.add(medal)
                break

        recent.append((word, q))
        game_words[order].add(word)
        last_seen[q] = i
        tried[word].add(q)
        if fixed:
            corrected.add(q)
        else:
            corrected.discard(q)
        if ok:
            pending[word].discard(q)
            game_correct[order][word].add(q)
            first_right.setdefault(q, order)
            right_words.add(word)
        else:
            pending[word].add(q)
            errors[q] += 1
        previous = q, ok

    return earned


def earned(db: sqlite3.Connection, player_id: int, attempts: Iterable[Attempt],
           questions: Sequence[dict]) -> list[int]:
    """Refresh the desktop cache and return the union, inside the caller's transaction."""
    derived = automatic(attempts, questions)
    old = {r[0] for r in db.execute(
        "SELECT medal FROM practice_auto_medals WHERE player_id=?", (player_id,)
    )}
    if old != derived:
        db.execute("DELETE FROM practice_auto_medals WHERE player_id=?", (player_id,))
        db.executemany(
            "INSERT INTO practice_auto_medals(player_id,medal) VALUES(?,?)",
            ((player_id, medal) for medal in derived),
        )
    manual = {r[0] for r in db.execute(
        "SELECT medal FROM practice_medals WHERE player_id=?", (player_id,)
    )}
    return sorted(derived | manual)


def from_album(backup: dict, alias: str) -> set[int]:
    """Read only earned IDs from a teacher's local word-army-1 backup."""
    if (not isinstance(backup, dict) or backup.get("format") != "word-army-1"
            or not isinstance(backup.get("persons"), list)):
        raise ValueError("请选择「百枚成长勋章」导出的完整 JSON 备份")
    # The album reserves the first three records for its sample students.
    matches = [p for p in backup["persons"][3:]
               if isinstance(p, dict) and p.get("name") == alias]
    if len(matches) != 1 or matches[0].get("seed") is not None:
        raise ValueError("找不到唯一的正式学生代号，示例档案不能导入")
    events = matches[0].get("events")
    if not isinstance(events, list):
        raise ValueError("缺少勋章记录")
    medals = set()
    for event in events:
        if not isinstance(event, dict):
            raise ValueError("无效的勋章记录")
        medal = event.get("id")
        if (type(medal) is not int or not 1 <= medal <= 100
                or type(event.get("met")) is not bool
                or event.get("section") != (medal - 1) // 10):
            raise ValueError("勋章编号、章节或达成标记无效")
        if event["met"]:
            medals.add(medal)
    return medals


def import_album(db: sqlite3.Connection, backup: dict, alias: str,
                 classroom: str, student: str) -> int:
    """Merge one student's teacher awards. No aliases or private notes are copied."""
    medals = from_album(backup, alias)
    row = db.execute(
        "SELECT p.id FROM players p JOIN classes c ON p.class_id=c.id "
        "WHERE c.name=? AND p.name=?", (classroom, student),
    ).fetchone()
    if not row:
        raise ValueError("请核对课堂版的班级名和学生昵称")
    return db.executemany(
        "INSERT INTO practice_medals(player_id,medal) VALUES(?,?) "
        "ON CONFLICT(player_id,medal) DO NOTHING",
        ((row[0], medal) for medal in medals),
    ).rowcount


def main():
    parser = argparse.ArgumentParser(description="将离线勋章册中一名学生已获的勋章合入课堂档案")
    parser.add_argument("db", type=Path, help="课堂版 classroom.sqlite3 路径")
    parser.add_argument("backup", type=Path, help="勋章册「备份全部」导出的 JSON 文件")
    parser.add_argument("--classroom", required=True, help="课堂版班级名")
    parser.add_argument("--student", required=True, help="课堂版学生昵称")
    parser.add_argument("--alias", help="勋章册学生代号，默认同课堂版昵称")
    args = parser.parse_args()
    try:
        backup = json.loads(args.backup.read_text(encoding="utf-8-sig"))
        with closing(sqlite3.connect(args.db.resolve().as_uri() + "?mode=rw", uri=True)) as db:
            db.execute("PRAGMA foreign_keys=ON")
            with db:
                db.execute("BEGIN IMMEDIATE")
                count = import_album(db, backup, args.alias or args.student,
                                     args.classroom, args.student)
    except (OSError, ValueError, sqlite3.Error) as err:
        parser.error(str(err))
    print(f"已新增 {count} 枚勋章，已有勋章保留。")


if __name__ == "__main__":
    main()
