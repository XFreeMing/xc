//! Recompute rewards from submissions, independent of how often a match is saved.
//! The base delta still describes the answer, even when a final award is booked
//! against a student's last submission and that particular answer was wrong.
use super::{Game, Hit, Turn};
use std::collections::HashMap;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bonus {
    pub run: usize,
    pub knockout: i32,
    pub accuracy: i32,
}

impl Bonus {
    pub fn streak(self) -> i32 {
        match self.run {
            3 => 5,
            5 => 10,
            10 => 20,
            _ => 0,
        }
    }

    pub fn total(self) -> i32 {
        self.streak() + self.knockout + self.accuracy
    }
}

#[derive(Hash, PartialEq, Eq)]
enum Participant {
    Student(i64),
    Guest(usize),
    Retired(usize),
}

#[derive(Default)]
struct Record {
    attempts: usize,
    correct: usize,
    run: usize,
    last: (usize, usize),
}

#[derive(Default)]
pub(super) struct Scorebook(HashMap<Participant, Record>);

impl Scorebook {
    pub(super) fn record(&mut self, i: usize, turn: &mut Turn, hit: Option<Hit>) {
        let players = turn.players;
        for a in turn.answers_mut() {
            let Some(side) = a.team.filter(|_| a.choice.is_some() && a.delta != 0) else {
                continue;
            };
            let participant = match (players[side], a.retired) {
                (Some(id), _) => Participant::Student(id),
                (_, Some(seq)) => Participant::Retired(seq),
                _ => Participant::Guest(side),
            };
            let p = self.0.entry(participant).or_default();
            p.last = (i, side);
            p.attempts += 1;
            if a.delta < 0 {
                p.run = 0;
            } else {
                p.correct += 1;
                p.run += 1;
                a.bonus.run = p.run;
                if hit.is_some_and(|h| h.attacker == side && h.knocked_out) {
                    a.bonus.knockout = 5;
                }
            }
        }
    }

    // Each participant has their own last answer, possibly earlier than the
    // final question of the match. Do not fabricate a submission for a bonus.
    pub(super) fn settle(self, turns: &mut [Turn]) {
        for p in self.0.values() {
            if p.attempts >= 5 && p.correct * 10 >= p.attempts * 9 {
                let (index, side) = p.last;
                if let Some(a) = turns[index].answers_mut().find(|a| a.team == Some(side)) {
                    a.bonus.accuracy = 20;
                }
            }
        }
    }
}

impl Game {
    pub(crate) fn forget_player(&mut self, id: i64) {
        // A deleted player's history must neither reset team points nor be
        // combined with a guest or a future student who reuses this database ID.
        if self.players.contains(&Some(id)) {
            self.pending = None;
        }
        let mut first = None;
        for (i, t) in self.turns.iter_mut().enumerate() {
            let players = t.players;
            for (slot, a) in t.answers_mut().enumerate() {
                if a.team.is_some_and(|side| players[side] == Some(id)) {
                    // Old IDs used the question index. Reserve the second
                    // range for the other player who first answered that question.
                    a.retired = Some(*first.get_or_insert(i + slot * super::bank().len()));
                }
            }
            for seat in &mut t.players {
                if *seat == Some(id) {
                    *seat = None;
                }
            }
        }
        for seat in &mut self.players {
            if *seat == Some(id) {
                *seat = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Mode, Phase};

    fn deck(count: usize) -> Game {
        Game::from_deck(1, 1, (0..count).collect(), Mode::Classic)
    }
    fn play(g: &mut Game, side: usize, correct: bool) -> Bonus {
        assert!(g.legacy_answer(side, (g.correct() + usize::from(!correct)) % 4));
        let b = g.turns.last().unwrap().first.bonus;
        assert!(g.next());
        b
    }
    fn reopen(g: &Game) -> Game {
        let mut restored: Game = serde_json::from_str(&serde_json::to_string(g).unwrap()).unwrap();
        restored.restore().unwrap();
        assert_eq!(g.score, restored.score);
        assert_eq!(g.duel, restored.duel);
        restored
    }

    #[test]
    fn personal_thresholds_pay_once_per_run_and_reset_on_a_miss() {
        let mut g = deck(17);
        for i in 1..=13 {
            let award = play(&mut g, 0, true);
            let streak = match i {
                3 => 5,
                5 => 10,
                10 => 20,
                _ => 0,
            };
            assert_eq!(award.run, i);
            assert_eq!(award.streak(), streak);
            assert_eq!(award.knockout, if i % 3 == 0 { 5 } else { 0 });
            assert_eq!(award.accuracy, 0);
        }
        assert_eq!(g.score, [130 + 35 + 20, 0]);
        assert_eq!(play(&mut g, 0, false), Bonus::default());
        assert_eq!(play(&mut g, 0, true).run, 1);
        assert_eq!(play(&mut g, 0, true).run, 2);
        let last = play(&mut g, 0, true);
        assert_eq!((last.streak(), last.accuracy), (5, 20));
        assert_eq!(g.phase, Phase::End);
        assert_eq!(reopen(&g).turns[16].first.bonus, last);
    }

    #[test]
    fn eligibility_uses_personal_unrounded_accuracy_and_a_full_deck() {
        for (right, n, award) in [(4, 4, 0), (5, 5, 20), (9, 10, 20), (26, 29, 0)] {
            let mut g = deck(n);
            for i in 0..n {
                let b = play(&mut g, 1, i < right);
                assert_eq!(b.accuracy, if i + 1 == n { award } else { 0 });
            }
            if n == 29 {
                assert_eq!(g.duel.accuracy(1), Some(90));
            }
            let mut g = reopen(&g);
            let score = g.score;
            let last = g.turns.last().unwrap().clone();
            assert!(g.undo());
            assert!(g.turns.iter().all(|t| t.first.bonus.accuracy == 0));
            assert_eq!(
                g.score[1],
                score[1] - last.first.delta - last.first.bonus.total()
            );
            play(&mut g, 1, n == right);
            assert_eq!(g.score, score);
        }
    }

    #[test]
    fn switching_captains_or_sides_preserves_each_students_own_answers() {
        let mut g = deck(9);
        for (sid, team, run) in [
            (11, 0, 1),
            (12, 0, 1),
            (11, 0, 2),
            (12, 1, 2),
            (11, 1, 3),
            (12, 0, 3),
        ] {
            assert!(g.seat(team, Some(sid)));
            let b = play(&mut g, team, true);
            assert_eq!(b.run, run);
            assert_eq!(b.streak(), if run == 3 { 5 } else { 0 });
        }
        // No one's third answer is awarded merely because the team got three right.
        assert_eq!(g.turns[2].first.bonus.knockout, 5);
        assert_eq!(g.turns[2].first.bonus.streak(), 0);
        let mut g = reopen(&g);
        g.seat(0, Some(11));
        assert_eq!(play(&mut g, 0, true).run, 4);
        g.seat(0, Some(12));
        assert_eq!(play(&mut g, 0, false).run, 0);
        g.seat(0, Some(11));
        let last = play(&mut g, 0, true);
        assert_eq!((last.streak(), last.accuracy), (10, 20));
    }

    #[test]
    fn deleting_an_account_cannot_merge_streaks_or_change_past_team_points() {
        let mut g = deck(9);
        for id in [Some(7), None, Some(7), None, Some(7)] {
            g.seat(0, id);
            play(&mut g, 0, true);
        }
        assert_eq!(g.score, [60, 0]);
        g.forget_player(7);
        let mut g = reopen(&g);
        assert_eq!(play(&mut g, 0, true).run, 3);
        g.seat(0, Some(7));
        assert_eq!(play(&mut g, 0, true).run, 1);
        assert_eq!(play(&mut g, 0, true).run, 2);
        assert_eq!(play(&mut g, 0, true).run, 3);
        assert!(reopen(&g).turns.iter().all(|t| t.first.bonus.accuracy == 0));
    }
}
