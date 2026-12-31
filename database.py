#!/usr/bin/env python3
# -*- coding: utf-8 -*-

import json
import sqlite3
from contextlib import contextmanager
from datetime import datetime
from typing import Dict, List, Optional


class Database:
    def __init__(self, db_path="虚词大战.db"):
        self.db_path = db_path
        self.init_db()

    def init_db(self):
        """初始化数据库"""
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()

        # EmptyWordAction 表
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS empty_word_action (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                empty_word TEXT NOT NULL,
                part_of_speech TEXT NOT NULL,
                action TEXT NOT NULL,
                translation TEXT,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        """)

        # Sentence 表（句子基础表）
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS sentence (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sentence TEXT NOT NULL UNIQUE,
                nos TEXT NOT NULL,
                tags TEXT
            )
        """)

        # ExampleSentence 表
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS example_sentence (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sentence_id INTEGER NOT NULL,
                empty_word TEXT NOT NULL,
                action_id INTEGER,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (sentence_id) REFERENCES sentence(id),
                FOREIGN KEY (action_id) REFERENCES empty_word_action(id)
            )
        """)

        # Sentence_Action 关联表（一个句子可以有多个虚词用法）
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS sentence_action (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sentence_id INTEGER NOT NULL,
                action_id INTEGER NOT NULL,
                FOREIGN KEY (sentence_id) REFERENCES example_sentence(id),
                FOREIGN KEY (action_id) REFERENCES empty_word_action(id),
                UNIQUE(sentence_id, action_id)
            )
        """)

        # Paper 表
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS paper (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                question_count INTEGER DEFAULT 0,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        """)

        # Question 表
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS question (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                paper_id INTEGER NOT NULL,
                sentence_id INTEGER NOT NULL,
                action_id INTEGER NOT NULL,
                question_order INTEGER NOT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (paper_id) REFERENCES paper(id),
                FOREIGN KEY (sentence_id) REFERENCES example_sentence(id),
                FOREIGN KEY (action_id) REFERENCES empty_word_action(id)
            )
        """)

        # Option 表（每个题目有多个选项）
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS question_option (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                question_id INTEGER NOT NULL,
                action_id INTEGER NOT NULL,
                is_correct BOOLEAN DEFAULT 0,
                option_order INTEGER NOT NULL,
                FOREIGN KEY (question_id) REFERENCES question(id),
                FOREIGN KEY (action_id) REFERENCES empty_word_action(id)
            )
        """)

        conn.commit()
        conn.close()

    @contextmanager
    def get_connection(self):
        """获取数据库连接（上下文管理器）"""
        conn = sqlite3.connect(self.db_path)
        conn.row_factory = sqlite3.Row
        try:
            yield conn
            conn.commit()
        except Exception as e:
            conn.rollback()
            raise e
        finally:
            conn.close()

    # EmptyWordAction CRUD
    def create_empty_word_action(
        self, empty_word: str, part_of_speech: str, action: str, translation: str = ""
    ):
        """创建虚词用法"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute(
                """
                INSERT INTO empty_word_action (empty_word, part_of_speech, action, translation)
                VALUES (?, ?, ?, ?)
            """,
                (empty_word, part_of_speech, action, translation),
            )
            return cursor.lastrowid

    def get_all_empty_word_actions(self, empty_word: Optional[str] = None):
        """获取所有虚词用法"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            if empty_word:
                cursor.execute(
                    "SELECT * FROM empty_word_action WHERE empty_word = ?",
                    (empty_word,),
                )
            else:
                cursor.execute(
                    "SELECT * FROM empty_word_action ORDER BY empty_word, id"
                )
            return [dict(row) for row in cursor.fetchall()]

    def get_empty_word_action(self, action_id: int):
        """获取单个虚词用法"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute("SELECT * FROM empty_word_action WHERE id = ?", (action_id,))
            row = cursor.fetchone()
            return dict(row) if row else None

    def update_empty_word_action(
        self,
        action_id: int,
        empty_word: str,
        part_of_speech: str,
        action: str,
        translation: str = "",
    ):
        """更新虚词用法"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute(
                """
                UPDATE empty_word_action
                SET empty_word = ?, part_of_speech = ?, action = ?, translation = ?
                WHERE id = ?
            """,
                (empty_word, part_of_speech, action, translation, action_id),
            )

    def delete_empty_word_action(self, action_id: int):
        """删除虚词用法"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute("DELETE FROM empty_word_action WHERE id = ?", (action_id,))

    # Sentence CRUD
    def create_sentence(self, sentence: str, nos: List[int], tags: List[str] = None):
        """创建句子"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            nos_str = ",".join(map(str, nos))
            tags_str = ",".join(tags) if tags else ""

            cursor.execute(
                """
                INSERT OR REPLACE INTO sentence (sentence, nos, tags)
                VALUES (?, ?, ?)
            """,
                (sentence, nos_str, tags_str),
            )
            return cursor.lastrowid

    def get_all_sentences(self, empty_word_filter: Optional[str] = None):
        """获取所有句子，支持虚词模糊搜索"""
        with self.get_connection() as conn:
            cursor = conn.cursor()

            if empty_word_filter:
                # 如果指定了虚词，查找包含该虚词的句子
                cursor.execute(
                    """
                    SELECT DISTINCT s.* 
                    FROM sentence s
                    JOIN example_sentence es ON s.id = es.sentence_id
                    WHERE es.empty_word = ?
                    ORDER BY s.id
                """,
                    (empty_word_filter,),
                )
            else:
                cursor.execute("SELECT * FROM sentence ORDER BY id")

            sentences = []
            for row in cursor.fetchall():
                sentence = dict(row)
                sentence["nos"] = (
                    [int(n) for n in row["nos"].split(",")] if row["nos"] else []
                )
                sentence["tags"] = row["tags"].split(",") if row["tags"] else []
                sentences.append(sentence)

            return sentences

    def update_sentence(
        self, sentence_id: int, sentence: str, nos: List[int], tags: List[str] = None
    ):
        """更新句子"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            nos_str = ",".join(map(str, nos))
            tags_str = ",".join(tags) if tags else ""

            cursor.execute(
                """
                UPDATE sentence
                SET sentence = ?, nos = ?, tags = ?
                WHERE id = ?
            """,
                (sentence, nos_str, tags_str, sentence_id),
            )

    def delete_sentence(self, sentence_id: int):
        """删除句子"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute(
                "DELETE FROM example_sentence WHERE sentence_id = ?", (sentence_id,)
            )
            cursor.execute("DELETE FROM sentence WHERE id = ?", (sentence_id,))

    # ExampleSentence CRUD
    def create_example_sentence(
        self, sentence: str, tags: List[str], empty_word: str, action_ids: List[int]
    ):
        """创建例句"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            tags_str = ",".join(tags) if tags else ""
            cursor.execute(
                """
                INSERT INTO example_sentence (sentence, tags, empty_word)
                VALUES (?, ?, ?)
            """,
                (sentence, tags_str, empty_word),
            )
            sentence_id = cursor.lastrowid

            # 创建句子-用法关联
            for i, action_id in enumerate(action_ids):
                cursor.execute(
                    """
                    INSERT INTO sentence_action (sentence_id, action_id)
                    VALUES (?, ?)
                """,
                    (sentence_id, action_id),
                )

            return sentence_id

    def get_all_example_sentences(
        self, empty_words: List[str] = None, action_id: Optional[int] = None
    ):
        """获取所有例句"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            query = """
                SELECT es.*, 
                       s.sentence,
                       GROUP_CONCAT(DISTINCT ewa.id) as action_ids,
                       GROUP_CONCAT(DISTINCT ewa.action) as actions
                FROM example_sentence es
                LEFT JOIN sentence s ON es.sentence_id = s.id
                LEFT JOIN sentence_action sa ON es.id = sa.sentence_id
                LEFT JOIN empty_word_action ewa ON sa.action_id = ewa.id
            """
            params = []
            conditions = []

            if empty_words:
                placeholders = ",".join(["?"] * len(empty_words))
                conditions.append(f"es.empty_word IN ({placeholders})")
                params.extend(empty_words)
            if action_id:
                conditions.append("sa.action_id = ?")
                params.append(action_id)

            if conditions:
                query += " WHERE " + " AND ".join(conditions)

            query += " GROUP BY es.id ORDER BY es.id DESC"
            cursor.execute(query, tuple(params))

            sentences = []
            for row in cursor.fetchall():
                sentence = dict(row)
                sentence["action_ids"] = (
                    [int(id) for id in row["action_ids"].split(",")]
                    if row["action_ids"]
                    else []
                )
                sentence["actions"] = (
                    row["actions"].split(",") if row["actions"] else []
                )
                sentences.append(sentence)

            return sentences

    def get_example_sentence(self, sentence_id: int):
        """获取单个例句"""
        sentences = self.get_all_example_sentences()
        for s in sentences:
            if s["id"] == sentence_id:
                return s
        return None

    def update_example_sentence(
        self,
        sentence_id: int,
        sentence: str,
        tags: List[str],
        empty_word: str,
        action_ids: List[int],
    ):
        """更新例句"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            tags_str = ",".join(tags) if tags else ""
            cursor.execute(
                """
                UPDATE example_sentence
                SET sentence = ?, tags = ?, empty_word = ?
                WHERE id = ?
            """,
                (sentence, tags_str, empty_word, sentence_id),
            )

            # 删除旧关联
            cursor.execute(
                "DELETE FROM sentence_action WHERE sentence_id = ?", (sentence_id,)
            )

            # 创建新关联
            for action_id in action_ids:
                cursor.execute(
                    """
                    INSERT INTO sentence_action (sentence_id, action_id)
                    VALUES (?, ?)
                """,
                    (sentence_id, action_id),
                )

    def delete_example_sentence(self, sentence_id: int):
        """删除例句"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute(
                "DELETE FROM sentence_action WHERE sentence_id = ?", (sentence_id,)
            )
            cursor.execute("DELETE FROM example_sentence WHERE id = ?", (sentence_id,))

    # 自动识别句子中的虚词
    def detect_empty_words_in_sentence(self, sentence: str):
        """检测句子中包含的虚词"""
        EMPTY_WORDS = [
            "而",
            "何",
            "乎",
            "乃",
            "其",
            "且",
            "若",
            "所",
            "为",
            "焉",
            "也",
            "以",
            "因",
            "于",
            "与",
            "则",
            "者",
            "之",
        ]
        found_words = []
        for word in EMPTY_WORDS:
            if word in sentence:
                found_words.append(word)
        return found_words

    # Paper 和 Question 管理
    def create_paper(self, title: str, questions: List[Dict]):
        """创建试卷"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute(
                """
                INSERT INTO paper (title, question_count)
                VALUES (?, ?)
            """,
                (title, len(questions)),
            )
            paper_id = cursor.lastrowid

            for order, question in enumerate(questions, 1):
                cursor.execute(
                    """
                    INSERT INTO question (paper_id, sentence_id, action_id, question_order)
                    VALUES (?, ?, ?, ?)
                """,
                    (paper_id, question["sentence_id"], question["action_id"], order),
                )
                question_id = cursor.lastrowid

                # 添加选项
                for opt_order, option in enumerate(question.get("options", []), 1):
                    cursor.execute(
                        """
                        INSERT INTO question_option (question_id, action_id, is_correct, option_order)
                        VALUES (?, ?, ?, ?)
                    """,
                        (
                            question_id,
                            option["action_id"],
                            option["is_correct"],
                            opt_order,
                        ),
                    )

            return paper_id

    def get_all_papers(self):
        """获取所有试卷"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute("SELECT * FROM paper ORDER BY created_at DESC")
            return [dict(row) for row in cursor.fetchall()]

    def get_paper(self, paper_id: int):
        """获取试卷详情"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute("SELECT * FROM paper WHERE id = ?", (paper_id,))
            paper = dict(cursor.fetchone())

            # 获取题目
            cursor.execute(
                """
                SELECT q.*, es.sentence, sa.action_id
                FROM question q
                JOIN example_sentence es ON q.sentence_id = es.id
                LEFT JOIN sentence_action sa ON es.id = sa.sentence_id
                WHERE q.paper_id = ?
                ORDER BY q.question_order
            """,
                (paper_id,),
            )
            questions = cursor.fetchall()

            # 组装题目数据
            question_dict = {}
            for row in questions:
                q_id = row["id"]
                if q_id not in question_dict:
                    question_dict[q_id] = {
                        "id": q_id,
                        "sentence_id": row["sentence_id"],
                        "action_id": row["action_id"],
                        "sentence": row["sentence"],
                        "options": [],
                        "question_order": row["question_order"],
                    }

                # 获取选项
                cursor.execute(
                    """
                    SELECT ewa.*, qo.is_correct, qo.option_order
                    FROM question_option qo
                    JOIN empty_word_action ewa ON qo.action_id = ewa.id
                    WHERE qo.question_id = ?
                    ORDER BY qo.option_order
                """,
                    (q_id,),
                )
                options = [dict(row) for row in cursor.fetchall()]
                question_dict[q_id]["options"] = options

            paper["questions"] = list(question_dict.values())
            return paper

    def delete_paper(self, paper_id: int):
        """删除试卷"""
        with self.get_connection() as conn:
            cursor = conn.cursor()
            cursor.execute("SELECT id FROM question WHERE paper_id = ?", (paper_id,))
            question_ids = [row[0] for row in cursor.fetchall()]

            for q_id in question_ids:
                cursor.execute(
                    "DELETE FROM question_option WHERE question_id = ?", (q_id,)
                )

            cursor.execute("DELETE FROM question WHERE paper_id = ?", (paper_id,))
            cursor.execute("DELETE FROM paper WHERE id = ?", (paper_id,))

    # 初始化数据（从"所有句子.md"导入）
    def import_from_markdown(self, md_file: str):
        """从Markdown文件导入句子数据，并进行深度去重"""
        import re

        def normalize_text(text):
            return re.sub(r"[^\w\u4e00-\u9fa5]", "", text)

        # 句子字典，用于处理重复
        # key: normalized_text, value: {sentence: original_text, nos: [], tags: []}
        temp_sentences = {}

        with open(md_file, "r", encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line:
                    continue

                # 匹配格式：序号. 句子内容
                match = re.match(r"^(\d+)\.\s+(.+)$", line)
                if match:
                    no = int(match.group(1))
                    sentence = match.group(2).strip()
                    norm_text = normalize_text(sentence)

                    if norm_text in temp_sentences:
                        # 如果已存在，保留长度较长的版本
                        if len(sentence) > len(temp_sentences[norm_text]["sentence"]):
                            temp_sentences[norm_text]["sentence"] = sentence
                        temp_sentences[norm_text]["nos"].append(no)
                    else:
                        temp_sentences[norm_text] = {
                            "sentence": sentence,
                            "nos": [no],
                            "tags": [],
                        }

        # 处理包含关系（子集去重）
        # 先按长度降序排序
        sorted_items = sorted(
            temp_sentences.items(),
            key=lambda x: len(normalize_text(x[1]["sentence"])),
            reverse=True,
        )

        final_sentences_dict = {}  # key: sentence (original), value: nos
        kept_normalized_texts = []

        for norm_text, data in sorted_items:
            # 检查是否是已保留句子的子集
            is_subset = False
            for kept_norm in kept_normalized_texts:
                if norm_text in kept_norm:
                    is_subset = True
                    break

            if not is_subset:
                final_sentences_dict[data["sentence"]] = data["nos"]
                kept_normalized_texts.append(norm_text)
            else:
                print(f"Skipping subset sentence: {data['sentence']}")

        # 导入到数据库
        with self.get_connection() as conn:
            cursor = conn.cursor()

            for sentence, nos in final_sentences_dict.items():
                nos_str = ",".join(map(str, nos))
                cursor.execute(
                    """
                    INSERT OR IGNORE INTO sentence (sentence, nos, tags)
                    VALUES (?, ?, ?)
                """,
                    (sentence, nos_str, ""),
                )
        print(f"成功导入 {len(final_sentences_dict)} 个去重后的句子")

    def import_from_json(self, json_file: Optional[str] = None):
        """按完整原句、虚词和用法增量导入，保留已有记录及其本地编号。"""
        if json_file is None:
            from pathlib import Path

            json_file = Path(__file__).parent / "parse" / "虚词数据.json"
        with open(json_file, encoding="utf-8-sig") as source:
            data = json.load(source)

        with self.get_connection() as conn:
            # 两个导入进程不能同时读到「尚不存在」并各自插入一份。
            conn.execute("PRAGMA foreign_keys = ON")
            conn.execute("BEGIN IMMEDIATE")

            # 文件内的编号只用于关联。现有库可能在相同编号上有其他手工用法。
            actions = {}
            for entry in data["emptyWordActions"]:
                source_id = entry["id"]
                if source_id in actions:
                    raise ValueError(f"重复的用法编号 {source_id}")
                key = (
                    entry["emptyWord"],
                    entry["partOfSpeech"],
                    entry["action"],
                    entry.get("translation") or "",
                )
                existing = conn.execute(
                    """
                    SELECT id FROM empty_word_action
                    WHERE empty_word = ? AND part_of_speech = ?
                      AND action = ? AND COALESCE(translation, '') = ?
                    ORDER BY id LIMIT 1
                    """,
                    key,
                ).fetchone()
                if existing:
                    action_id = existing["id"]
                else:
                    action_id = conn.execute(
                        """
                        INSERT INTO empty_word_action
                            (empty_word, part_of_speech, action, translation)
                        VALUES (?, ?, ?, ?)
                        """,
                        key,
                    ).lastrowid
                actions[source_id] = (entry["emptyWord"], action_id)

            for example in data["exampleSentences"]:
                text, word = example["sentence"], example["emptyWord"]
                source_id = example["actionId"]
                if source_id not in actions or actions[source_id][0] != word:
                    raise ValueError(f"例句“{text}”的用法编号 {source_id} 与“{word}”不符")
                if not word or word not in text:
                    raise ValueError(f"例句“{text}”中找不到“{word}”")
                action_id = actions[source_id][1]

                # 不用包含关系合并长短句，也不替换手工设置的序号、标签。
                sentence = conn.execute(
                    "SELECT id FROM sentence WHERE sentence = ?", (text,)
                ).fetchone()
                if sentence:
                    sentence_id = sentence["id"]
                else:
                    sentence_id = conn.execute(
                        "INSERT INTO sentence (sentence, nos, tags) VALUES (?, '', '')",
                        (text,),
                    ).lastrowid

                # 旧数据可能只在关联表里记录用法。该表的 sentence_id 指向
                # example_sentence.id，而非基础表 sentence.id。
                existing = conn.execute(
                    """
                    SELECT es.id, sa.action_id AS linked
                    FROM example_sentence AS es
                    LEFT JOIN sentence_action AS sa
                      ON sa.sentence_id = es.id AND sa.action_id = ?
                    WHERE es.sentence_id = ? AND es.empty_word = ?
                      AND (es.action_id = ? OR sa.action_id IS NOT NULL)
                    ORDER BY sa.action_id IS NOT NULL DESC, es.id LIMIT 1
                    """,
                    (action_id, sentence_id, word, action_id),
                ).fetchone()
                if existing:
                    if existing["linked"] is not None:
                        continue
                    example_id = existing["id"]
                else:
                    example_id = conn.execute(
                        """
                        INSERT INTO example_sentence (sentence_id, empty_word, action_id)
                        VALUES (?, ?, ?)
                        """,
                        (sentence_id, word, action_id),
                    ).lastrowid
                conn.execute(
                    "INSERT INTO sentence_action (sentence_id, action_id) VALUES (?, ?)",
                    (example_id, action_id),
                )


if __name__ == "__main__":
    db = Database()
    # 导入初始数据
    try:
        # 先导入所有句子
        db.import_from_markdown("parse/所有句子.md")
        # 再导入虚词数据和例句关联
        db.import_from_json("parse/虚词数据.json")
        print("数据导入成功")
    except Exception as e:
        print(f"数据导入失败: {e}")
        import traceback

        traceback.print_exc()
