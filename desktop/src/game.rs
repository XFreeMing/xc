//! Deterministic quiz and combat state. UI timers never award points or flags.
use rand::{Rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

#[path = "questions.rs"]
mod questions;
pub use questions::{Question, WORDS, bank, pool};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Classic,
    Mixed,
    Word(usize),
    Mistakes,
    Campaign,
    Review,
}
impl Mode {
    pub fn title(self) -> &'static str {
        match self {
            Self::Classic => "经典对战",
            Self::Mixed => "混合挑战",
            Self::Word(_) => "单字专项",
            Self::Mistakes => "错题强化",
            Self::Campaign => "全题库征战",
            Self::Review => "本局重练",
        }
    }
}
pub fn word_total(index: usize) -> usize {
    pool()
        .iter()
        .filter(|&&id| bank()[id].target == WORDS[index])
        .count()
}
pub const WEAPONS: [&str; 3] = ["弓", "刀", "盾"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    #[serde(alias = "Answer")]
    Ready,
    Forge,
    Reveal,
    Battle,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Soldier {
    pub kind: usize,
    pub elite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Card {
    options: [usize; 4],
    roll: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Turn {
    pub players: [Option<i64>; 2],
    pub team: Option<usize>,
    pub choice: Option<usize>,
    pub delta: i32,
    forged: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(default)]
    pub mode: Mode,
    pub class_id: i64,
    pub match_id: i64,
    pub players: [Option<i64>; 2],
    pub phase: Phase,
    pub deck: Vec<usize>,
    pub idx: usize,
    pub score: [i32; 2],
    pub flags: [usize; 2],
    pub team: Option<usize>,
    pub choice: Option<usize>,
    pub roll: usize,
    pub armies: [Vec<Soldier>; 2],
    pub wrong: Vec<usize>,
    pub(crate) turns: Vec<Turn>,
    cards: Vec<Card>,
    padding: [usize; 2],
}

fn formation(soldiers: &[Soldier]) -> (usize, Option<usize>) {
    let mut count = [0; 3];
    let mut points = soldiers.len();
    for soldier in soldiers {
        count[soldier.kind] += 1;
        points += usize::from(soldier.elite);
    }
    let kind = count.iter().position(|&n| n >= 2);
    if let Some(k) = kind {
        points += if count[k] == 3 { 3 } else { 1 };
    }
    (points, kind)
}

fn compare(armies: &[Vec<Soldier>; 2]) -> [usize; 2] {
    let (mut red, a) = formation(&armies[0]);
    let (mut blue, b) = formation(&armies[1]);
    if let (Some(a), Some(b)) = (a, b) {
        if (a + 1) % 3 == b {
            red += 1;
        }
        if (b + 1) % 3 == a {
            blue += 1;
        }
    }
    [red, blue]
}

impl Game {
    pub(crate) fn new(class_id: i64, match_id: i64, count: usize, review: &[usize]) -> Self {
        let mut rng = rand::thread_rng();
        let mut deck = if count == 0 {
            review.to_vec()
        } else {
            pool().to_vec()
        };
        deck.shuffle(&mut rng);
        if count > 0 {
            deck.truncate(count);
        }
        Self::from_deck(
            class_id,
            match_id,
            deck,
            if count == 0 {
                Mode::Review
            } else {
                Mode::Classic
            },
        )
    }

    pub fn from_deck(class_id: i64, match_id: i64, deck: Vec<usize>, mode: Mode) -> Self {
        let mut rng = rand::thread_rng();
        let cards: Vec<_> = deck
            .iter()
            .map(|&i| {
                let q = &bank()[i];
                let mut wrong: Vec<usize> =
                    (0..q.option_count()).filter(|&n| n != q.key()).collect();
                wrong.shuffle(&mut rng);
                let mut options = [q.key(), wrong[0], wrong[1], wrong[2]];
                options.shuffle(&mut rng);
                Card {
                    options,
                    roll: rng.gen_range(0..3),
                }
            })
            .collect();
        Self {
            mode,
            class_id,
            match_id,
            players: [None; 2],
            phase: Phase::Ready,
            deck,
            idx: 0,
            score: [0; 2],
            flags: [0; 2],
            team: None,
            choice: None,
            roll: cards[0].roll,
            armies: Default::default(),
            wrong: vec![],
            turns: vec![],
            cards,
            padding: std::array::from_fn(|_| rng.gen_range(0..3)),
        }
    }

    pub fn question(&self) -> &'static Question {
        &bank()[self.deck[self.idx]]
    }
    pub fn options(&self) -> [&'static str; 4] {
        self.cards[self.idx]
            .options
            .map(|i| self.question().label(i))
    }
    pub(crate) fn label_at(&self, index: usize, option: usize) -> &'static str {
        bank()[self.deck[index]].label(self.cards[index].options[option])
    }
    pub fn correct(&self) -> usize {
        self.cards[self.idx]
            .options
            .iter()
            .position(|&i| i == self.question().key())
            .unwrap()
    }
    pub fn winner(&self) -> Option<usize> {
        let a = (self.score[0], self.flags[0]);
        let b = (self.score[1], self.flags[1]);
        (a != b).then_some(usize::from(b > a))
    }
    pub fn power(&self) -> [usize; 2] {
        compare(&self.armies)
    }
    pub fn preview(&self, kind: usize) -> [usize; 2] {
        if self.phase != Phase::Forge || kind >= 3 {
            return self.power();
        }
        let mut armies = self.armies.clone();
        self.recruit(self.idx, Some(kind), &mut armies);
        compare(&armies)
    }
    pub fn seat(&mut self, team: usize, player: Option<i64>) -> bool {
        if team >= 2 || self.phase == Phase::Forge {
            return false;
        }
        if player.is_some() && player == self.players[1 - team] {
            self.players.swap(0, 1);
        } else {
            self.players[team] = player;
        }
        true
    }
    /// The first valid input resolves the question before the next event can run.
    pub fn answer(&mut self, team: usize, option: usize) -> bool {
        if self.phase != Phase::Ready || team >= 2 || option >= 4 {
            return false;
        }
        self.team = Some(team);
        self.choice = Some(option);
        self.record(if option == self.correct() { 10 } else { -5 });
        true
    }
    pub fn skip(&mut self) -> bool {
        if self.phase != Phase::Ready {
            return false;
        }
        self.team = None;
        self.choice = None;
        self.record(0);
        true
    }
    fn record(&mut self, delta: i32) {
        self.turns.push(Turn {
            players: self.players,
            team: self.team,
            choice: self.choice,
            delta,
            forged: None,
        });
        self.phase = if delta > 0 {
            Phase::Forge
        } else {
            self.after_recruitment()
        };
        self.rebuild();
    }
    fn after_recruitment(&self) -> Phase {
        if self.idx % 3 == 2 || self.idx + 1 == self.deck.len() {
            Phase::Battle
        } else {
            Phase::Reveal
        }
    }
    pub fn forge(&mut self, kind: usize) -> bool {
        if kind >= 3 || self.phase != Phase::Forge {
            return false;
        }
        self.turns[self.idx].forged = Some(kind);
        self.phase = self.after_recruitment();
        self.rebuild();
        true
    }
    pub fn next(&mut self) -> bool {
        if !matches!(self.phase, Phase::Reveal | Phase::Battle) {
            return false;
        }
        if self.idx + 1 == self.deck.len() {
            self.phase = Phase::End;
        } else {
            self.ready();
        }
        true
    }
    pub fn undo(&mut self) -> bool {
        if self.turns.pop().is_none() {
            return false;
        }
        self.ready();
        true
    }
    fn ready(&mut self) {
        self.idx = self.turns.len();
        self.phase = Phase::Ready;
        self.roll = self.cards[self.idx].roll;
        self.team = None;
        self.choice = None;
        self.rebuild();
    }
    fn recruit(&self, index: usize, forged: Option<usize>, armies: &mut [Vec<Soldier>; 2]) {
        for (team, army) in armies.iter_mut().enumerate() {
            let elite = forged.filter(|_| self.turns[index].team == Some(team));
            army.push(Soldier {
                kind: elite.unwrap_or(self.cards[index].roll),
                elite: elite.is_some(),
            });
            // A short review still ends with a full formation. Both sides get the same fillers.
            if index + 1 == self.deck.len() {
                for &kind in self.padding.iter().take(3 - army.len()) {
                    army.push(Soldier { kind, elite: false });
                }
            }
        }
    }
    // Replay the current deck so undo, animation skips and restored matches stay identical.
    fn rebuild(&mut self) {
        self.score = [0; 2];
        self.flags = [0; 2];
        self.wrong.clear();
        let mut armies: [Vec<Soldier>; 2] = Default::default();
        for i in 0..=self.idx {
            if i % 3 == 0 {
                armies.iter_mut().for_each(Vec::clear);
            }
            let Some(t) = self.turns.get(i) else {
                break;
            };
            if let Some(team) = t.team {
                self.score[team] += t.delta;
            }
            if t.delta <= 0 {
                self.wrong.push(self.deck[i]);
            }
            if t.delta > 0 && t.forged.is_none() {
                break;
            }
            self.recruit(i, t.forged, &mut armies);
            if armies[0].len() == 3 {
                let [a, b] = compare(&armies);
                if a != b {
                    self.flags[usize::from(b > a)] += 1;
                }
            }
        }
        self.armies = armies;
    }
    pub(crate) fn restore(&mut self) -> Result<(), String> {
        let resolved = self.phase != Phase::Ready;
        // Legacy "Answer" meant a team had buzzed, but no answer had been submitted.
        if !resolved {
            self.team = None;
            self.choice = None;
        }
        if self.idx >= self.deck.len()
            || matches!(self.mode, Mode::Word(n) if n>=WORDS.len())
            || (self.phase == Phase::Forge && (self.team.is_none() || self.choice.is_none()))
            || self.deck.len() > bank().len()
            || self.turns.len() != self.idx + usize::from(resolved)
            || self.cards.len() != self.deck.len()
            || self.padding.iter().any(|&k| k >= 3)
            || self.team.is_some_and(|t| t > 1)
            || self.choice.is_some_and(|c| c > 3)
            || self.deck.iter().zip(&self.cards).any(|(&i, c)| {
                i >= bank().len()
                    || c.roll > 2
                    || !c.options.contains(&bank()[i].key())
                    || c.options.iter().any(|&k| k >= bank()[i].option_count())
                    || c.options
                        .iter()
                        .enumerate()
                        .any(|(j, k)| c.options[..j].contains(k))
            })
            || self.turns.iter().any(|t| {
                t.team.is_some_and(|x| x >= 2)
                    || t.choice.is_some_and(|x| x >= 4)
                    || t.forged.is_some_and(|x| x >= 3)
            })
        {
            return Err("存档内容与题包不符".into());
        }
        self.roll = self.cards[self.idx].roll;
        self.rebuild();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_packet_and_only_one_valid_choice() {
        let mut g = Game::from_deck(1, 1, (0..30).collect(), Mode::Classic);
        let mut seen = [false; 30];
        let mut categories = [0; 7];
        for i in 0..30 {
            let q = g.question();
            assert!(q.text.contains(q.target));
            assert!(!seen[g.deck[i]]);
            seen[g.deck[i]] = true;
            categories[q.category] += 1;
            let options = g.options();
            assert_eq!(
                options[g.correct()],
                if q.target == '何' {
                    "为什么"
                } else {
                    questions::CATEGORIES[q.category]
                }
            );
            for k in 0..4 {
                assert!(!options[..k].contains(&options[k]));
            }
            assert!(g.skip());
            assert_eq!(
                g.phase,
                if i % 3 == 2 {
                    Phase::Battle
                } else {
                    Phase::Reveal
                }
            );
            assert!(g.next());
        }
        assert_eq!(categories, [2, 2, 7, 6, 10, 1, 2]);
        assert_eq!(g.phase, Phase::End);
        assert_eq!(g.wrong.len(), 30);
        assert_eq!(g.flags, [0, 0]);
        assert_eq!(g.winner(), None);
        assert!(!g.next());
    }
    #[test]
    fn all_annotations_produce_one_marked_answer() {
        use std::collections::HashSet;
        let mut coverage = HashSet::new();
        assert_eq!(pool().len(), 540);
        assert_eq!(pool().iter().filter(|&&id| id >= 30).count(), 535);
        assert_eq!(pool().iter().collect::<HashSet<_>>().len(), pool().len());
        for &id in pool() {
            let g = Game::from_deck(1, 1, vec![id], Mode::Classic);
            let q = g.question();
            assert_eq!(q.text.chars().nth(q.position), Some(q.target));
            assert_eq!(q.marked().matches('【').count(), 1);
            assert!(q.category < 7);
            assert!(q.option_count() >= 4);
            assert!(
                coverage.insert((q.text.clone(), q.position)),
                "重复考点 {}",
                q.marked()
            );
            let opts = g.options();
            assert_eq!(opts[g.correct()], q.label(q.key()));
            assert_eq!(opts.into_iter().collect::<HashSet<_>>().len(), 4);
            assert!(!q.explain.trim().is_empty());
        }
        assert_eq!(
            WORDS
                .iter()
                .enumerate()
                .map(|(i, _)| word_total(i))
                .sum::<usize>(),
            pool().len()
        );
        assert!(WORDS.iter().enumerate().all(|(i, _)| word_total(i) > 0));
        let blue: Vec<_> = pool()
            .iter()
            .map(|&i| &bank()[i])
            .filter(|q| q.text == "青，取之于蓝，而青于蓝" && q.target == '于')
            .collect();
        assert_eq!(blue.len(), 2);
        assert_ne!(blue[0].position, blue[1].position);
        assert_ne!(blue[0].label(blue[0].key()), blue[1].label(blue[1].key()));
        let ambiguous = bank()
            .iter()
            .find(|q| q.text == "斯亦伐根以求木茂")
            .unwrap();
        assert_eq!(ambiguous.prompt, "词性");
        assert_eq!(ambiguous.label(ambiguous.key()), "连词");
    }

    #[test]
    fn bridge_example_powers_and_undo() {
        let mut g = Game::new(1, 1, 9, &[]);
        for (i, roll) in [2, 0, 1].into_iter().enumerate() {
            g.cards[i].roll = roll;
        }
        g.ready();
        for (team, kind) in [(0, 0), (1, 2)] {
            assert!(g.answer(team, g.correct()));
            assert!(!g.answer(1 - team, g.correct()));
            assert!(!g.seat(team, None));
            assert!(!g.answer(team, g.correct()));
            assert!(!g.next());
            assert!(g.forge(kind));
            assert!(!g.forge(kind));
            assert!(g.next());
        }
        assert_eq!(g.score, [10, 10]);
        assert!(g.answer(0, g.correct()));
        assert_eq!(g.preview(0), [8, 6]);
        assert_eq!(g.preview(1), [6, 6]);
        assert!(g.forge(0));
        assert_eq!(g.power(), [8, 6]);
        assert_eq!(g.flags, [1, 0]);
        assert_eq!(g.score, [20, 10]);
        assert!(g.next());
        assert!(g.armies[0].is_empty());
        assert!(g.undo());
        assert_eq!(g.score, [10, 10]);
        assert_eq!(g.flags, [0, 0]);
        assert_eq!(g.roll, 1);
        assert!(g.answer(0, g.correct()));
        assert!(g.forge(1));
        assert_eq!(g.flags, [0, 0]);
        assert_eq!(g.power(), [6, 6]);
        assert_eq!(g.winner(), Some(0));
    }
    #[test]
    fn review_tail_filled_for_both_teams_without_extra_answers() {
        for length in 1..=8 {
            let mut g = Game::new(1, 1, 0, &(0..length).collect::<Vec<_>>());
            for _ in 1..length {
                g.skip();
                g.next();
            }
            assert!(g.answer(1, g.correct()));
            let projected = g.preview(2);
            assert!(g.forge(2));
            assert_eq!(g.phase, Phase::Battle);
            assert_eq!(g.power(), projected);
            assert_eq!(g.armies[0].len(), 3);
            assert_eq!(g.armies[1].len(), 3);
            assert_eq!(g.score, [0, 10]);
            assert_eq!(g.turns.len(), length);
            assert!(g.next());
            assert_eq!(g.phase, Phase::End);
            assert!(g.undo());
            assert_eq!(g.idx, length - 1);
            assert_eq!(g.score, [0, 0]);
        }
    }
    #[test]
    fn first_valid_press_only_and_skip_is_neutral() {
        let mut g = Game::new(1, 1, 9, &[]);
        assert!(!g.answer(2, g.correct()));
        assert!(!g.answer(1, 4));
        assert!(!g.undo());
        assert_eq!(g.phase, Phase::Ready);
        assert_eq!((g.team, g.choice), (None, None));
        assert!(g.answer(0, (g.correct() + 1) % 4));
        assert!(!g.answer(1, g.correct()));
        assert!(!g.skip());
        assert_eq!(g.score, [-5, 0]);
        assert_eq!(g.winner(), Some(1));
        assert!(g.next());
        assert!(g.skip());
        assert!(!g.answer(1, g.correct()));
        assert_eq!((g.team, g.choice), (None, None));
        assert_eq!(g.wrong.len(), 2);
        assert_eq!(g.score, [-5, 0]);
        assert_eq!(g.armies[0], g.armies[1]);
    }

    #[test]
    fn first_submission_settles_immediately_for_either_team() {
        for team in 0..2 {
            for option in 0..4 {
                let mut g = Game::new(1, 1, 9, &[]);
                let good = option == g.correct();
                let delta = if good { 10 } else { -5 };
                assert!(g.answer(team, option));
                assert_eq!(g.phase, if good { Phase::Forge } else { Phase::Reveal });
                assert_eq!(g.score[team], delta);
                assert_eq!(g.score[1 - team], 0);
                assert_eq!(g.wrong.len(), usize::from(!good));
                assert_eq!(g.turns.len(), 1);
                let t = &g.turns[0];
                assert_eq!(
                    (t.team, t.choice, t.delta),
                    (Some(team), Some(option), delta)
                );
                let settled = serde_json::to_value(&g).unwrap();
                for side in [1 - team, team] {
                    for retry in 0..4 {
                        assert!(!g.answer(side, retry));
                    }
                }
                assert_eq!(settled, serde_json::to_value(&g).unwrap());
                assert!(g.undo());
                assert_eq!(g.score, [0, 0]);
                assert!(g.wrong.is_empty());
                assert!(g.answer(1 - team, g.correct()));
                assert_eq!(g.score[1 - team], 10);
            }
        }
    }

    #[test]
    fn restored_results_ignore_replayed_answers_in_every_resolved_phase() {
        let mut g = Game::from_deck(1, 1, vec![0, 1, 2], Mode::Classic);
        fn replay(g: &Game) {
            let snapshot = serde_json::to_value(g).unwrap();
            let mut loaded: Game = serde_json::from_value(snapshot.clone()).unwrap();
            loaded.restore().unwrap();
            assert!(!loaded.answer(0, loaded.correct()));
            assert!(!loaded.answer(1, loaded.correct()));
            assert!(!loaded.skip());
            assert_eq!(serde_json::to_value(loaded).unwrap(), snapshot);
        }
        assert!(g.answer(1, g.correct()));
        replay(&g);
        assert!(g.forge(2));
        replay(&g);
        assert!(g.next());
        assert!(g.answer(0, (g.correct() + 1) % 4));
        replay(&g);
        assert!(g.next());
        assert!(g.skip());
        replay(&g);
        assert!(g.next());
        replay(&g);
    }

    #[test]
    fn old_unanswered_lock_resumes_same_card_with_both_sides_eligible() {
        let mut g = Game::new(1, 1, 9, &[]);
        assert!(g.answer(0, g.correct()));
        assert!(g.forge(2));
        assert!(g.next());
        let mut old = serde_json::to_value(&g).unwrap();
        old["phase"] = serde_json::json!("Answer");
        old["team"] = serde_json::json!(0);
        let mut loaded: Game = serde_json::from_value(old).unwrap();
        loaded.restore().unwrap();
        assert_eq!(
            serde_json::to_value(&loaded).unwrap(),
            serde_json::to_value(&g).unwrap()
        );
        assert!(loaded.answer(1, loaded.correct()));
        assert_eq!(loaded.score, [10, 10]);
        assert_eq!(loaded.turns.len(), 2);
    }
}
