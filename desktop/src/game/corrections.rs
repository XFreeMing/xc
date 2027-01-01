//! An answer belongs to a question, never to a shuffled A/B/C/D position.
//! Keep the dealt card intact so old saves and restoring the built-in key agree.
use super::{Game, HashMap, Phase, bank};
use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "corrections/tests.rs"]
mod tests;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Correction {
    pub answer: String,
    pub explain: String,
}

impl Correction {
    pub const ANSWER_LIMIT: usize = 12;
    pub const EXPLAIN_LIMIT: usize = 80;

    pub(crate) fn validate(&self) -> Result<(), String> {
        fn valid(text: &str, limit: usize) -> bool {
            !text.is_empty()
                && text.trim() == text
                && !text.chars().any(char::is_control)
                && text.chars().count() <= limit
        }
        if !valid(&self.answer, Self::ANSWER_LIMIT) {
            return Err(format!(
                "请点选答案，或填写 1 至 {} 个字的答案。",
                Self::ANSWER_LIMIT
            ));
        }
        if !valid(&self.explain, Self::EXPLAIN_LIMIT) {
            return Err(format!(
                "解析请控制在 {} 个字以内，不要换行。",
                Self::EXPLAIN_LIMIT
            ));
        }
        Ok(())
    }
}

impl Game {
    pub(crate) fn set_corrections(&mut self, corrections: HashMap<usize, Correction>) {
        self.corrections = corrections;
    }

    fn correction_at(&self, index: usize) -> Option<&Correction> {
        match self.turns.get(index) {
            Some(turn) => turn.correction.as_ref(),
            None => self.corrections.get(&self.deck[index]),
        }
    }

    pub fn answer_at(&self, index: usize) -> &str {
        let q = &bank()[self.deck[index]];
        self.correction_at(index)
            .map_or(q.label(q.key()), |c| &c.answer)
    }

    pub fn explanation_at(&self, index: usize) -> &str {
        self.correction_at(index)
            .map_or(&bank()[self.deck[index]].explain, |c| &c.explain)
    }

    fn dealt_options(&self, index: usize) -> [&'static str; 4] {
        let q = &bank()[self.deck[index]];
        self.cards[index].options.map(|i| q.label(i))
    }

    // If the new answer wasn't drawn, replace the built-in key in its
    // original slot. Never duplicate a label or reshuffle a live question.
    pub fn answer_slot(&self, index: usize, answer: &str) -> usize {
        let q = &bank()[self.deck[index]];
        let options = self.dealt_options(index);
        options
            .iter()
            .position(|&s| s == answer)
            .unwrap_or_else(|| options.iter().position(|&s| s == q.label(q.key())).unwrap())
    }

    pub fn options_at(&self, index: usize) -> [&str; 4] {
        let mut labels: [&str; 4] = self.dealt_options(index);
        if let Some(change) = self.correction_at(index) {
            labels[self.answer_slot(index, &change.answer)] = &change.answer;
        }
        labels
    }

    pub fn options(&self) -> [&str; 4] {
        self.options_at(self.idx)
    }

    pub(crate) fn label_at(&self, index: usize, option: usize) -> &str {
        self.options_at(index)[option]
    }

    pub fn correct(&self) -> usize {
        self.answer_slot(self.idx, self.answer_at(self.idx))
    }

    pub(crate) fn revise_answer(
        &mut self,
        index: usize,
        change: Option<Correction>,
    ) -> Result<(), String> {
        if index > self.idx || index >= self.deck.len() {
            return Err("只能修改当前题目或本局已答题目。".into());
        }
        let id = self.deck[index];
        if let Some(c) = &change {
            c.validate()?;
            self.corrections.insert(id, c.clone());
        } else {
            self.corrections.remove(&id);
        }
        let q = &bank()[id];
        let answer = change
            .as_ref()
            .map_or(q.label(q.key()), |c| c.answer.as_str());
        for i in 0..self.turns.len() {
            if self.deck[i] != id {
                continue;
            }
            let key = self.answer_slot(i, answer);
            let t = &mut self.turns[i];
            t.correction = change.clone();
            for a in t.answers_mut() {
                if let (Some(_), Some(choice)) = (a.team, a.choice) {
                    a.delta = if choice == key { 10 } else { -5 };
                }
            }
        }
        self.rebuild();
        if matches!(self.phase, Phase::Reveal | Phase::Battle) {
            self.phase = self.settled_phase();
        }
        Ok(())
    }
}
