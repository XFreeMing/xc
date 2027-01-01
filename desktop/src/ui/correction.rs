use super::*;
use crate::app::AnswerEditor;
use crate::game::Correction;

impl Layout {
    pub(super) fn correction(&mut self, s: &State, editor: &AnswerEditor) {
        let g = &s.g;
        let i = editor.index;
        let q = &bank()[g.deck[i]];
        let options = g.options_at(i);
        let draft = editor.draft(g);
        let letters = ["A", "B", "C", "D"];
        let key = g.answer_slot(i, &draft.answer);

        self.block([0, 0, 1600, 102], NAV, 0);
        self.book([51, 8, 223, 81], "修改答案", 48, GOLD);
        self.block([300, 29, 2, 44], SELECT, 0);
        self.txt(
            [319, 13, 325, 74],
            format!("教师台　·　第 {} 题", i + 1),
            28,
            WHITE,
        );
        if let Some(turn) = g.turns.get(i) {
            let choices = (0..2)
                .filter_map(|side| {
                    let choice = turn.answer_for(side)?.choice?;
                    Some(format!("{}选了 {}", TEAM[side], letters[choice]))
                })
                .collect::<Vec<_>>();
            self.txt([710, 13, 525, 74], choices.join("　"), 26, WHITE);
        }
        self.button([1286, 18, 251, 61], "恢复原答案", 26, SELECT, ResetAnswer);

        self.panel([60, 126, 1480, 154], LIGHT, BORDER, 13);
        self.txt([85, 133, 1430, 43], q.instruction(), 27, DIM);
        self.quotation([85, 178, 1430, 93], &q.marked(), 52);
        for (k, label) in options.into_iter().enumerate() {
            let x = 60 + 375 * k as i32;
            let selected = draft.answer == label;
            let rect = [x, 303, 355, 85];
            let fill = if selected { GREEN } else { LIGHT };
            let text = if selected { WHITE } else { INK };
            self.block(
                [x, 307, 355, 85],
                if selected { 0x154735 } else { BORDER },
                11,
            );
            self.panel(rect, fill, if selected { GREEN } else { BORDER }, 11);
            let badge = [x + 14, 319, 54, 53];
            self.block(badge, if selected { WHITE } else { INK }, 7);
            self.txt(badge, letters[k], 32, if selected { GREEN } else { GOLD });
            self.txt([x + 75, 303, 267, 85], label, 32, text);
            self.hit(
                rect,
                &format!("选 {} {label} 为正确答案", letters[k]),
                ChooseAnswer(k),
            );
        }

        self.txt([60, 424, 180, 71], "正确答案", 31, INK);
        self.put(
            self.entry(
                &editor.answer,
                [252, 424, 509, 71],
                "answer-key",
                "点选上方选项，或直接填写",
            )
            .label("正确答案")
            .on_edit_opt(|s: &mut State| Some(&mut s.answer_editor.as_mut()?.answer)),
        );
        let hint = if draft.answer.is_empty() {
            "请点击一个选项，或填写正确答案".to_owned()
        } else if !options.contains(&draft.answer.as_str()) {
            format!(
                "将改写 {} 项的文字，按 {} 项判分",
                letters[key], letters[key]
            )
        } else {
            format!(
                "已选 {} 项　·　选项里没有时可手填，最多 {} 字",
                letters[key],
                Correction::ANSWER_LIMIT
            )
        };
        self.txt([786, 424, 750, 71], hint, 26, DIM);

        self.txt([60, 515, 180, 71], "修改解析", 31, INK);
        self.put(
            self.entry(
                &editor.explain,
                [252, 515, 1288, 71],
                "answer-note",
                &format!(
                    "选填，最多 {} 字。留空使用下方解析",
                    Correction::EXPLAIN_LIMIT
                ),
            )
            .label("修改解析")
            .on_edit_opt(|s: &mut State| Some(&mut s.answer_editor.as_mut()?.explain)),
        );
        self.panel([60, 614, 1480, 122], LIGHT, BORDER, 12);
        self.txt([60, 614, 180, 122], "解析预览", 27, DIM);
        self.block([243, 637, 2, 76], BORDER, 0);
        if let Err(message) = draft.validate() {
            self.txt([265, 622, 1248, 106], message, 28, SEAL);
        } else {
            self.lines([265, 622, 1248, 106], &draft.explain, 28, INK);
        }
        self.block([0, 768, 1600, 132], NAV, 0);
        let scope = if s.volatile {
            "临时演练，退出后不保存"
        } else {
            "这台电脑的所有班级共用订正后的答案"
        };
        self.txt([40, 783, 817, 49], scope, 27, GOLD);
        self.txt(
            [40, 833, 817, 45],
            "本局按新答案重新判分，其他对局的成绩保留",
            24,
            WHITE,
        );
        self.button([918, 793, 242, 77], "取消", 30, SELECT, Cancel);
        self.button([1190, 793, 348, 77], "保存修改", 32, GREEN, SaveAnswer);
    }
}
