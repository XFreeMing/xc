use super::{Action, Ask, Screen, State, Tx};
use crate::store::Practice;

pub const MEDALS_PER_PAGE: usize = 12;

pub struct PracticeCard {
    pub history: Practice,
    pub page: usize,
    pub code: Option<String>,
    hide_at: f64,
}

impl PracticeCard {
    pub fn pages(&self) -> usize {
        self.history.medals.len().div_ceil(MEDALS_PER_PAGE).max(1)
    }
}

impl State {
    pub(crate) fn open_practice(&mut self, id: i64) -> Result<(), String> {
        if self.screen == Screen::Players && self.members.iter().any(|m| m.id == id) {
            self.practice = Some(PracticeCard {
                history: self.db.practice(self.g.class_id, id)?,
                page: 0,
                code: None,
                hide_at: 0.,
            });
        }
        Ok(())
    }

    pub(super) fn practice_action(&mut self, action: Action, tx: &mut Tx) -> Result<(), String> {
        use Action::*;
        let Some(card) = &mut self.practice else {
            return Ok(());
        };
        let id = card.history.id;
        let class = self.g.class_id;
        match action {
            ClosePractice => {
                self.practice = None;
                self.refresh()?;
            }
            RefreshPractice => {
                card.code = None;
                card.history = self.db.practice(class, id)?;
                card.page = card.page.min(card.pages() - 1);
                self.refresh()?;
            }
            PracticePage(page) if page < card.pages() => card.page = page,
            Confirm(ask @ (Ask::Invite | Ask::Revoke(_))) if !self.volatile => {
                card.code = None;
                self.ask = Some(ask);
            }
            Yes if !self.volatile => {
                match self.ask.take() {
                    Some(Ask::Invite) => {
                        card.code = Some(self.db.issue_code(class, id)?);
                        card.hide_at = self.now + 45.;
                        self.sync_due = self.now + 1.;
                    }
                    Some(Ask::Revoke(unlink)) => self.db.revoke_practice(class, id, unlink)?,
                    _ => return Ok(()),
                }
                card.history = self.db.practice(class, id)?;
            }
            Cancel => self.ask = None,
            Full => tx.toggle_full_screen(),
            _ => {}
        }
        Ok(())
    }

    // Never swap a weapon during a half-answered question, animation or
    // fitting. A classroom save cannot trigger a refresh loop.
    pub(super) fn poll_practice(&mut self, now: f64, mut wake: impl FnMut(f64)) -> bool {
        if self.volatile
            || !(self.screen == Screen::Players || self.answering() && self.g.pending.is_none())
        {
            return false;
        }
        let mut changed = false;
        if let Some(card) = &mut self.practice
            && card.code.is_some()
        {
            if now >= card.hide_at {
                card.code = None;
                changed = true;
            } else {
                wake(card.hide_at - now);
            }
        }
        if now >= self.sync_due {
            self.sync_due = now + if self.practice.is_some() { 1. } else { 3. };
            // Retry a busy database at the next check.
            if let Ok(version) = self.db.data_version()
                && self.sync_version != Some(version)
                && self.refresh().is_ok()
            {
                changed = true;
                self.sync_version = Some(version);
            }
            // Expiry does not require a database write.
            if let Some(card) = &mut self.practice
                && (changed || card.history.pending)
            {
                match self.db.practice(self.g.class_id, card.history.id) {
                    Ok(history) => {
                        changed |= card.history.pending != history.pending;
                        card.history = history;
                        card.page = card.page.min(card.pages() - 1);
                        if !card.history.pending || card.history.bound {
                            card.code = None;
                        }
                    }
                    Err(_) => {
                        changed |= card.code.take().is_some();
                        self.sync_version = None;
                    }
                }
            }
        }
        wake(self.sync_due - now);
        changed
    }
}
