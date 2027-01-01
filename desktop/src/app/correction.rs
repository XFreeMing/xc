use super::{Action, State, TextEdit, Tx};
use crate::game::{Correction, Game, bank};

pub struct AnswerEditor {
    pub index: usize,
    pub answer: TextEdit,
    pub explain: TextEdit,
    restoring: bool,
}

impl AnswerEditor {
    pub fn draft(&self, g: &Game) -> Correction {
        let q = &bank()[g.deck[self.index]];
        let answer = self.answer.text.trim();
        let note = self.explain.text.trim();
        let explain = if !note.is_empty() {
            note.to_owned()
        } else if self.restoring && answer == q.label(q.key()) {
            q.explain.clone()
        } else if answer == g.answer_at(self.index) {
            g.explanation_at(self.index).to_owned()
        } else if answer == q.label(q.key()) {
            q.explain.clone()
        } else {
            format!("教师订正 · 「{}」的{}是「{answer}」。", q.target, q.prompt)
        };
        Correction {
            answer: answer.to_owned(),
            explain,
        }
    }
}

impl State {
    pub(crate) fn open_answer_editor(&mut self, index: usize) {
        self.show = None;
        self.scene_due = 0.;
        self.notice_until = 0.;
        self.answer_editor = Some(AnswerEditor {
            index,
            answer: TextEdit::new(self.g.answer_at(index).to_owned()),
            explain: TextEdit::new(""),
            restoring: false,
        });
    }

    pub(super) fn edit_answer(&mut self, action: Action, tx: &mut Tx) -> Result<(), String> {
        use Action::*;
        let Some(editor) = &mut self.answer_editor else {
            return Ok(());
        };
        let index = editor.index;
        let q = &bank()[self.g.deck[index]];
        match action {
            ChooseAnswer(k) if k < 4 => {
                editor.answer = TextEdit::new(self.g.label_at(index, k).to_owned());
            }
            ResetAnswer => {
                editor.answer = TextEdit::new(q.label(q.key()));
                editor.explain = TextEdit::new("");
                editor.restoring = true;
            }
            SaveAnswer => {
                let draft = editor.draft(&self.g);
                // Simply viewing an old result must not erase a later edit in another class.
                if !editor.restoring
                    && draft.answer == self.g.answer_at(index)
                    && draft.explain == self.g.explanation_at(index)
                {
                    self.answer_editor = None;
                    self.alert("答案和解析未变更");
                    return Ok(());
                }
                let original = draft.answer == q.label(q.key()) && draft.explain == q.explain;
                let regrade = index < self.g.turns.len() && draft.answer != self.g.answer_at(index);
                self.db
                    .correct_answer(&mut self.g, index, (!original).then_some(draft))?;
                self.answer_editor = None;
                self.promotion = [None; 2];
                self.refresh()?;
                self.alert(if regrade {
                    "答案已保存，本局已重新判分"
                } else if original {
                    "已恢复题库原答案和解析"
                } else {
                    "已保存本题答案和解析"
                });
            }
            Cancel => self.answer_editor = None,
            Full => tx.toggle_full_screen(),
            _ => {}
        }
        Ok(())
    }
}
