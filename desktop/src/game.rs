//! Deterministic quiz and combat state. Visual effects never decide the outcome.
use rand::{Rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[path = "game/corrections.rs"]
mod corrections;
#[path = "questions.rs"]
mod questions;
#[path = "game/scoring.rs"]
mod scoring;
pub use corrections::Correction;
pub use questions::{Question, WORDS, bank, pool};
use scoring::{Bonus, Scorebook};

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
pub const TROOPS: [&str; 3] = ["弓", "刀", "盾"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    #[serde(alias = "Answer")]
    Ready,
    #[serde(alias = "Forge")]
    Reveal,
    Battle,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Soldier {
    pub kind: usize,
    pub elite: bool,
    #[serde(default)]
    pub bonus: usize,
}

/// Freeze the attacking loadout when the answer lands. Changing players, gear
/// or the leaderboard later must not change the history of this turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attack {
    pub weapon: u8,
    pub combo: usize,
}

impl Attack {
    fn valid(self) -> bool {
        (self.weapon as usize) < crate::armory::WEAPONS.len()
            && self.combo < crate::armory::COMBOS.len()
    }
}

pub use crate::armory::milestone as stage;

/// Keep the original five-answer power cycle independent of visual milestones.
/// Restoring or undoing a saved match must reproduce the same flags.
pub fn streak_bonus(streak: usize) -> usize {
    match streak % 5 {
        2 => 1,
        3 => 2,
        0 if streak != 0 => 3,
        _ => 0,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Card {
    options: [usize; 4],
    roll: usize,
}

/// Only an ungraded selection is saved while waiting for the other team.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub team: usize,
    pub choice: usize,
    pub elapsed_ms: u64,
    attack: Attack,
}

impl Pending {
    fn grade(self, key: usize) -> Submission {
        Submission {
            team: Some(self.team),
            choice: Some(self.choice),
            elapsed_ms: self.elapsed_ms,
            delta: if self.choice == key { 10 } else { -5 },
            bonus: Bonus::default(),
            retired: None,
            // Retain both loadouts so regrading can change the attacker.
            attack: Some(self.attack),
            carried: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Submission {
    pub team: Option<usize>,
    pub choice: Option<usize>,
    #[serde(default)]
    pub elapsed_ms: u64,
    pub delta: i32,
    #[serde(skip)]
    pub bonus: Bonus,
    // First response index of a former player, without keeping their ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retired: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<Attack>,
    // A miss in an older save recorded just the weapon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<u8>,
}

impl Submission {
    pub fn weapon(&self) -> Option<u8> {
        self.attack.map(|a| a.weapon).or(self.carried)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Turn {
    pub players: [Option<i64>; 2],
    // A historical single answer keeps its original JSON layout.
    #[serde(flatten)]
    pub first: Submission,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<Submission>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    correction: Option<Correction>,
    #[serde(default, rename = "forged", skip_serializing_if = "Option::is_none")]
    legacy_kind: Option<usize>,
}

impl Turn {
    pub fn answers(&self) -> impl Iterator<Item = &Submission> {
        std::iter::once(&self.first).chain(self.second.as_ref())
    }

    fn answers_mut(&mut self) -> impl Iterator<Item = &mut Submission> {
        std::iter::once(&mut self.first).chain(self.second.as_mut())
    }

    pub fn answer_for(&self, team: usize) -> Option<&Submission> {
        self.answers().find(|a| a.team == Some(team))
    }

    /// Only correct answers compete on time. Event order never breaks a tie.
    pub fn winning_answer(&self) -> Option<&Submission> {
        let mut right = self.answers().filter(|a| a.delta > 0);
        let first = right.next()?;
        let Some(second) = right.next() else {
            return Some(first);
        };
        match first.elapsed_ms.cmp(&second.elapsed_ms) {
            std::cmp::Ordering::Less => Some(first),
            std::cmp::Ordering::Greater => Some(second),
            std::cmp::Ordering::Equal => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub attacker: usize,
    pub counter: bool,
    pub damage: usize,
    pub before: usize,
    pub knocked_out: bool,
}

/// Count every submitted answer, but apply at most one hit per question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duel {
    pub hp: [usize; 2],
    pub wins: [usize; 2],
    pub attempts: [usize; 2],
    pub correct: [usize; 2],
    pub round: usize,
    pub last: Option<Hit>,
}

impl Default for Duel {
    fn default() -> Self {
        Self {
            hp: [Self::MAX_HP; 2],
            wins: [0; 2],
            attempts: [0; 2],
            correct: [0; 2],
            round: 1,
            last: None,
        }
    }
}

impl Duel {
    pub const MAX_HP: usize = 100;

    // Round the original ratio once. Rounding the percentage before computing
    // damage would give the wrong result at thresholds such as 1/30.
    fn scaled_accuracy(&self, side: usize, scale: usize) -> Option<usize> {
        let n = self.attempts[side];
        (self.correct[side] * scale + n / 2).checked_div(n)
    }

    #[cfg(test)]
    pub fn accuracy(&self, side: usize) -> Option<usize> {
        self.scaled_accuracy(side, 100)
    }

    pub fn power(&self, side: usize) -> usize {
        20 + self.scaled_accuracy(side, 15).unwrap_or(0)
    }

    fn begin_question(&mut self) {
        if self.last.take().is_some_and(|hit| hit.knocked_out) {
            self.round += 1;
            self.hp = [Self::MAX_HP; 2];
        }
    }

    fn resolve(&mut self, turn: &Turn) {
        for a in turn.answers() {
            if let Some(side) = a.team.filter(|_| a.choice.is_some() && a.delta != 0) {
                self.attempts[side] += 1;
                self.correct[side] += usize::from(a.delta > 0);
            }
        }
        let (attacker, counter) = if let Some(side) = turn.winning_answer().and_then(|a| a.team) {
            (side, false)
        } else if turn.second.is_none()
            && turn.first.delta < 0
            && turn.first.choice.is_some()
            && let Some(side) = turn.first.team
        {
            // Only replay counters that occurred under the old first-answer rules.
            (1 - side, true)
        } else {
            return;
        };
        let target = 1 - attacker;
        let before = self.hp[target];
        let damage = self.power(attacker).min(before);
        self.hp[target] -= damage;
        let knocked_out = self.hp[target] == 0;
        self.wins[attacker] += usize::from(knocked_out);
        self.last = Some(Hit {
            attacker,
            counter,
            damage,
            before,
            knocked_out,
        });
    }

    fn winner(&self) -> Option<usize> {
        // A finished round already contributed its win. Only an unfinished
        // round may break a tie, including when the deck ends mid-round.
        let hp = if self.hp.contains(&0) {
            [0; 2]
        } else {
            self.hp
        };
        let red = (self.wins[0], hp[0]);
        let blue = (self.wins[1], hp[1]);
        (red != blue).then_some(usize::from(blue > red))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(default)]
    pub mode: Mode,
    pub class_id: i64,
    pub match_id: i64,
    pub players: [Option<i64>; 2],
    pub phase: Phase,
    // A missing marker means the saved game used formations and flags.
    #[serde(default)]
    pub hp_mode: bool,
    // Old matches keep the rules with which they started.
    #[serde(default)]
    pub bonus_mode: bool,
    #[serde(skip)]
    pub duel: Duel,
    pub deck: Vec<usize>,
    pub idx: usize,
    pub score: [i32; 2],
    pub flags: [usize; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Pending>,
    // Display fields for old, single-answer results only.
    pub team: Option<usize>,
    pub choice: Option<usize>,
    pub roll: usize,
    pub armies: [Vec<Soldier>; 2],
    pub wrong: Vec<usize>,
    pub(crate) turns: Vec<Turn>,
    cards: Vec<Card>,
    #[serde(skip)]
    corrections: HashMap<usize, Correction>,
    padding: [usize; 2],
}

fn formation(soldiers: &[Soldier]) -> (usize, Option<usize>) {
    let mut count = [0; 3];
    let mut points = soldiers.len();
    for soldier in soldiers {
        count[soldier.kind] += 1;
        points += usize::from(soldier.elite) + soldier.bonus;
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
            hp_mode: true,
            bonus_mode: true,
            duel: Duel::default(),
            deck,
            idx: 0,
            score: [0; 2],
            flags: [0; 2],
            pending: None,
            team: None,
            choice: None,
            roll: cards[0].roll,
            armies: Default::default(),
            wrong: vec![],
            turns: vec![],
            cards,
            corrections: HashMap::new(),
            padding: std::array::from_fn(|_| rng.gen_range(0..3)),
        }
    }

    pub fn question(&self) -> &'static Question {
        &bank()[self.deck[self.idx]]
    }
    pub fn winner(&self) -> Option<usize> {
        if self.hp_mode {
            return self.duel.winner();
        }
        let a = (self.score[0], self.flags[0]);
        let b = (self.score[1], self.flags[1]);
        (a != b).then_some(usize::from(b > a))
    }
    pub fn power(&self) -> [usize; 2] {
        if self.hp_mode {
            std::array::from_fn(|i| self.duel.power(i))
        } else {
            compare(&self.armies)
        }
    }
    pub fn streak(&self, team: usize) -> usize {
        self.turns
            .iter()
            .rev()
            .take_while(|t| t.answer_for(team).is_some_and(|a| a.delta > 0))
            .count()
    }
    pub fn attack(&self) -> Option<(usize, Attack, u16)> {
        let answer = self.turns.get(self.idx)?.winning_answer()?;
        let team = answer.team?;
        Some((team, answer.attack?, stage(self.streak(team))))
    }
    pub fn seat(&mut self, team: usize, player: Option<i64>) -> bool {
        if team >= 2 || self.pending.is_some() {
            return false;
        }
        if player.is_some() && player == self.players[1 - team] {
            self.players.swap(0, 1);
        } else {
            self.players[team] = player;
        }
        true
    }
    /// Accept exactly one answer per team. The first selection is not graded.
    pub fn answer_at_ms(
        &mut self,
        team: usize,
        choice: usize,
        attack: Attack,
        elapsed_ms: u64,
    ) -> bool {
        if self.phase != Phase::Ready
            || team >= 2
            || choice >= 4
            || self.pending.is_some_and(|p| p.team == team)
        {
            return false;
        }
        let pick = Pending {
            team,
            choice,
            elapsed_ms,
            attack,
        };
        let Some(first) = self.pending.take() else {
            self.pending = Some(pick);
            return true;
        };
        let key = self.correct();
        self.settle(first.grade(key), Some(pick.grade(key)));
        true
    }

    fn settle(&mut self, first: Submission, second: Option<Submission>) {
        self.turns.push(Turn {
            players: self.players,
            first,
            second,
            correction: self.corrections.get(&self.deck[self.idx]).cloned(),
            legacy_kind: None,
        });
        self.rebuild();
        self.phase = self.settled_phase();
    }

    #[cfg(test)]
    pub fn answer(&mut self, team: usize, choice: usize) -> bool {
        team < 2 && self.answer_with(team, choice, Self::guest_attack(team))
    }

    #[cfg(test)]
    pub fn answer_with(&mut self, team: usize, choice: usize, attack: Attack) -> bool {
        self.answer_at_ms(team, choice, attack, 0)
    }

    fn guest_attack(team: usize) -> Attack {
        use crate::armory::{Loadout, fusion};
        let mut gear = [Loadout::EMPTY; 4];
        gear[0] = Loadout::guest(team);
        Attack {
            weapon: gear[0].weapon,
            combo: fusion(gear, [0; 4]),
        }
    }

    // Seed pre-existing classroom histories in the preview scenes and migration tests.
    pub(crate) fn legacy_answer(&mut self, team: usize, choice: usize) -> bool {
        team < 2 && self.legacy_answer_with(team, choice, Self::guest_attack(team))
    }

    pub(crate) fn legacy_answer_with(
        &mut self,
        team: usize,
        choice: usize,
        attack: Attack,
    ) -> bool {
        if self.phase != Phase::Ready || self.pending.is_some() || team >= 2 || choice >= 4 {
            return false;
        }
        let mut first = Pending {
            team,
            choice,
            attack,
            elapsed_ms: 0,
        }
        .grade(self.correct());
        if first.delta < 0 {
            first.attack = None;
            first.carried = Some(attack.weapon);
        }
        self.team = first.team;
        self.choice = first.choice;
        self.settle(first, None);
        true
    }

    fn settled_phase(&self) -> Phase {
        let round_over = if self.hp_mode {
            self.duel.last.is_some_and(|hit| hit.knocked_out)
        } else {
            self.idx % 3 == 2
        };
        if round_over || self.idx + 1 == self.deck.len() {
            Phase::Battle
        } else {
            Phase::Reveal
        }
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
        if self.pending.take().is_none() && self.turns.pop().is_none() {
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
    fn recruit(&self, index: usize, streak: usize, armies: &mut [Vec<Soldier>; 2]) {
        for (team, army) in armies.iter_mut().enumerate() {
            let turn = &self.turns[index];
            let winner = turn.winning_answer();
            let elite = winner.is_some_and(|a| a.team == Some(team));
            let kind = self.cards[index].roll;
            army.push(Soldier {
                kind: if elite {
                    turn.legacy_kind.unwrap_or(kind)
                } else {
                    kind
                },
                elite,
                bonus: if elite && winner.and_then(Submission::weapon).is_some() {
                    streak_bonus(streak)
                } else {
                    0
                },
            });
            // A short review still ends with a full formation. Both sides get the same fillers.
            if index + 1 == self.deck.len() {
                for &kind in self.padding.iter().take(3 - army.len()) {
                    army.push(Soldier {
                        kind,
                        elite: false,
                        bonus: 0,
                    });
                }
            }
        }
    }
    // Replay the current deck so undo, animation skips and restored matches stay identical.
    fn rebuild(&mut self) {
        self.score = [0; 2];
        self.flags = [0; 2];
        self.duel = Duel::default();
        self.wrong.clear();
        let mut armies: [Vec<Soldier>; 2] = Default::default();
        let mut chain = [0; 2];
        let mut rewards = Scorebook::default();
        for i in 0..=self.idx {
            if self.hp_mode {
                self.duel.begin_question();
            } else if i % 3 == 0 {
                armies.iter_mut().for_each(Vec::clear);
            }
            let Some(t) = self.turns.get_mut(i) else {
                break;
            };
            for answer in t.answers_mut() {
                answer.bonus = Bonus::default();
                if let Some(side) = answer.team {
                    self.score[side] += answer.delta;
                }
            }
            if t.answers().any(|a| a.delta <= 0) {
                self.wrong.push(self.deck[i]);
            }
            if self.hp_mode {
                self.duel.resolve(t);
                if self.bonus_mode {
                    rewards.record(i, t, self.duel.last);
                }
                continue;
            }
            for (team, run) in chain.iter_mut().enumerate() {
                if t.answer_for(team).is_some_and(|a| a.delta > 0) {
                    *run += 1;
                } else {
                    *run = 0;
                }
            }
            let streak = t
                .winning_answer()
                .and_then(|a| a.team)
                .map_or(0, |team| chain[team]);
            self.recruit(i, streak, &mut armies);
            if armies[0].len() == 3 {
                let [a, b] = compare(&armies);
                if a != b {
                    self.flags[usize::from(b > a)] += 1;
                }
            }
        }
        if self.hp_mode {
            self.flags = self.duel.wins;
            if self.bonus_mode {
                if self.turns.len() == self.deck.len() {
                    rewards.settle(&mut self.turns);
                }
                for a in self.turns.iter().flat_map(Turn::answers) {
                    if let Some(side) = a.team {
                        self.score[side] += a.bonus.total();
                    }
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
            || self
                .pending
                .is_some_and(|p| resolved || p.team >= 2 || p.choice >= 4 || !p.attack.valid())
            || self.turns.iter().any(|t| {
                t.legacy_kind.is_some_and(|x| x >= 3)
                    || t.correction.as_ref().is_some_and(|c| c.validate().is_err())
                    || t.second.as_ref().is_some_and(|b| {
                        t.first.team == b.team
                            || t.answers().any(|a| {
                                a.team.is_none()
                                    || a.choice.is_none()
                                    || !matches!(a.delta, 10 | -5)
                            })
                    })
                    || t.answers().any(|a| {
                        a.team.is_some_and(|x| x >= 2)
                            || a.choice.is_some_and(|x| x >= 4)
                            || a.carried.is_some_and(|weapon| {
                                a.attack.is_some()
                                    || a.team.is_none()
                                    || a.choice.is_none()
                                    || weapon as usize >= crate::armory::WEAPONS.len()
                            })
                            || a.attack
                                .is_some_and(|attack| a.team.is_none() || !attack.valid())
                    })
            })
        {
            return Err("存档内容与题包不符".into());
        }
        // Upgrade untouched classrooms, never rescore a match already in play.
        if self.turns.is_empty() {
            self.hp_mode = true;
            self.bonus_mode = true;
        }
        self.roll = self.cards[self.idx].roll;
        self.rebuild();
        if matches!(self.phase, Phase::Reveal | Phase::Battle) {
            self.phase = self.settled_phase();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_packet_and_only_one_valid_choice() {
        let mut g = Game::from_deck(1, 1, (0..30).collect(), Mode::Classic);
        g.hp_mode = false;
        let mut seen = [false; 30];
        let mut categories = [0; 7];
        for i in 0..30 {
            let q = g.question();
            assert!(q.text.contains(q.target));
            assert!(!seen[g.deck[i]]);
            seen[g.deck[i]] = true;
            let category = if q.target == '何' { 6 } else { q.key() };
            categories[category] += 1;
            let options = g.options();
            assert_eq!(
                options[g.correct()],
                if q.target == '何' {
                    "为什么"
                } else {
                    questions::CATEGORIES[category]
                }
            );
            for k in 0..4 {
                assert!(!options[..k].contains(&options[k]));
            }
            assert!(!g.next());
            assert!(g.legacy_answer(i % 2, (g.correct() + 1) % 4));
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

    fn hp_turn(g: &mut Game, side: usize, right: bool) -> Hit {
        let choice = (g.correct() + usize::from(!right)) % 4;
        assert!(g.legacy_answer(side, choice));
        let duel = g.duel;
        assert!(!g.legacy_answer(1 - side, g.correct()));
        assert_eq!(g.duel, duel);
        assert_eq!(g.flags, duel.wins);
        let json = serde_json::to_value(&*g).unwrap();
        assert!(json.get("duel").is_none());
        let mut saved: Game = serde_json::from_value(json).unwrap();
        saved.restore().unwrap();
        assert_eq!((saved.duel, saved.phase), (duel, g.phase));
        duel.last.unwrap()
    }

    #[test]
    fn hp_damage_rounds_the_ratio_once() {
        let d = Duel {
            attempts: [30, 3],
            correct: [1, 2],
            ..Duel::default()
        };
        assert_eq!((d.accuracy(0), d.power(0)), (Some(3), 21));
        assert_eq!((d.accuracy(1), d.power(1)), (Some(67), 30));
    }

    #[test]
    fn counters_use_the_attackers_accuracy_without_a_second_submission() {
        let mut g = Game::new(1, 1, 9, &[]);
        assert!(g.hp_mode && g.seat(0, Some(17)));
        assert_eq!(g.duel.hp, [100, 100]);
        assert_eq!(g.power(), [20, 20]);
        let first = hp_turn(&mut g, 0, false);
        assert!(first.counter && g.attack().is_none());
        assert_eq!((first.attacker, first.before, first.damage), (1, 100, 20));
        assert_eq!(g.score, [-5, 0]);
        assert_eq!(g.duel.accuracy(0), Some(0));
        assert_eq!(g.duel.accuracy(1), None);
        assert!(g.next());
        assert_eq!(g.duel.last, None);
        assert_eq!(hp_turn(&mut g, 1, true).damage, 35);
        assert!(g.next());
        assert_eq!(hp_turn(&mut g, 0, true).damage, 28);
        assert_eq!(g.duel.accuracy(0), Some(50));
        assert_eq!(g.phase, Phase::Reveal);
        assert!(g.next());
        assert_eq!(hp_turn(&mut g, 0, false).damage, 35);
        assert!(g.next());
        let before_ko = g.duel;
        let ko = hp_turn(&mut g, 0, false);
        assert!(ko.counter && ko.knocked_out);
        assert_eq!((ko.before, ko.damage), (10, 10));
        assert_eq!((g.phase, g.duel.round), (Phase::Battle, 1));
        assert_eq!(g.duel.hp, [0, 72]);
        assert_eq!(g.duel.wins, [0, 1]);
        assert_eq!(g.duel.attempts, [4, 1]);
        assert_eq!(g.duel.correct, [1, 1]);
        assert_eq!(g.score, [-5, 10]);
        assert!(g.next() && g.seat(0, Some(18)));
        assert_eq!((g.duel.round, g.duel.hp), (2, [100, 100]));
        assert_eq!(g.duel.last, None);
        assert_eq!(g.power(), [24, 35]);
        assert!(g.undo());
        assert_eq!(g.duel, before_ko);
        assert_eq!(g.flags, [0, 0]);
        assert_eq!(hp_turn(&mut g, 0, true).damage, 28);
        assert_eq!(g.duel.hp, [10, 44]);
    }

    #[test]
    fn wins_take_priority_and_only_unfinished_rounds_break_ties() {
        for (len, winner, hp) in [
            (5, Some(0), [30, 100]),
            (6, None, [0, 100]),
            (7, Some(0), [100, 65]),
        ] {
            let mut g = Game::new(1, 1, len, &[]);
            for i in 0..len {
                let hit = hp_turn(&mut g, (i / 3) % 2, true);
                assert_eq!(hit.knocked_out, i % 3 == 2);
                assert_eq!(g.phase == Phase::Battle, hit.knocked_out || i + 1 == len);
                assert!(g.next());
            }
            assert_eq!(g.phase, Phase::End);
            assert!(g.duel.last.is_some());
            assert_eq!(g.duel.hp, hp);
            assert_eq!(g.winner(), winner);
            let end = g.duel;
            assert!(g.undo());
            assert_eq!(g.duel.last, None);
            hp_turn(&mut g, ((len - 1) / 3) % 2, true);
            assert_eq!(g.duel, end);
        }
    }

    #[test]
    fn team_streaks_cross_battles_and_replay_after_undo() {
        let mut g = Game::new(1, 1, 12, &[]);
        g.hp_mode = false;
        for (index, expected) in [0, 2, 3, 0, 5, 0, 0, 8, 0, 0].into_iter().enumerate() {
            assert!(g.seat(0, Some(index as i64)));
            let attack = Attack {
                weapon: 4,
                combo: 3,
            };
            assert!(g.legacy_answer_with(0, g.correct(), attack));
            assert!(!g.legacy_answer(1, g.correct()));
            assert_eq!(g.streak(0), index + 1);
            assert_eq!(g.attack(), Some((0, attack, expected)));
            assert!(g.armies[0][index % 3].elite);
            assert_eq!(g.armies[0][index % 3].bonus, [0, 1, 2, 0, 3][index % 5]);
            if index == 2 {
                assert_eq!(g.flags, [1, 0]);
                assert_eq!(g.power()[0], g.power()[1] + 6);
            }
            let before = (g.score, g.flags, g.power(), g.attack());
            let mut restored: Game =
                serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            restored.restore().unwrap();
            assert_eq!(
                before,
                (
                    restored.score,
                    restored.flags,
                    restored.power(),
                    restored.attack()
                )
            );
            assert!(g.next());
            assert!(g.attack().is_none());
            assert!(g.undo());
            assert_eq!(g.streak(0), index);
            assert!(g.legacy_answer_with(0, g.correct(), attack));
            assert_eq!(before, (g.score, g.flags, g.power(), g.attack()));
            assert!(g.next());
        }
    }
    #[test]
    fn full_question_pool_reaches_every_finisher_without_changing_the_power_cycle() {
        let mut g = Game::from_deck(1, 1, pool().to_vec(), Mode::Mistakes);
        g.hp_mode = false;
        let mut milestones = vec![];
        for n in 1..=g.deck.len() {
            assert!(g.legacy_answer(1, g.correct()));
            let (_, _, level) = g.attack().unwrap();
            if level > 0 {
                assert_eq!(usize::from(level), n);
                assert_eq!(crate::armory::next_milestone(n - 1), n);
                milestones.push(level);
                let mut saved: Game =
                    serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
                saved.restore().unwrap();
                assert_eq!(saved.attack(), g.attack());
                assert!(saved.undo());
                assert_eq!(saved.streak(1), n - 1);
                assert!(saved.legacy_answer(1, saved.correct()));
                assert_eq!(saved.attack(), g.attack());
                assert_eq!(saved.flags, g.flags);
            }
            assert_eq!(g.score, [0, n as i32 * 10]);
            assert_eq!(g.armies[1][(n - 1) % 3].bonus, [0, 1, 2, 0, 3][(n - 1) % 5]);
            assert!(g.next());
        }
        assert_eq!(milestones, [2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377]);
        assert_eq!(milestones, crate::armory::MILESTONES);
    }

    #[test]
    fn misses_preserve_the_weapon_without_triggering_an_attack() {
        let mut game = Game::new(1, 1, 9, &[]);
        let gear = Attack {
            weapon: 27,
            combo: 0,
        };
        assert!(game.legacy_answer_with(1, (game.correct() + 1) % 4, gear));
        let mut saved: Game = serde_json::from_value(serde_json::to_value(&game).unwrap()).unwrap();
        saved.restore().unwrap();
        assert!(saved.attack().is_none());
        assert_eq!(saved.turns[0].first.weapon(), Some(27));
        saved.turns[0].first.carried = Some(255);
        assert!(saved.restore().is_err());
        saved.turns[0].first.carried = None;
        saved.restore().unwrap();
        assert_eq!(saved.turns[0].first.weapon(), None);
        assert!(game.undo());
        assert!(game.legacy_answer_with(1, game.correct(), gear));
        assert_eq!(game.turns[0].first.weapon(), Some(27));
        assert!(game.turns[0].first.carried.is_none());
    }
    #[test]
    fn wrong_answer_and_opponent_break_a_chain() {
        let mut g = Game::new(1, 1, 9, &[]);
        for _ in 0..2 {
            assert!(g.legacy_answer(1, g.correct()));
            assert!(g.next());
        }
        assert!(!g.next());
        assert_eq!(g.streak(1), 2);
        assert!(g.legacy_answer(1, (g.correct() + 1) % 4));
        assert_eq!(g.streak(1), 0);
        assert!(g.attack().is_none());
        assert!(g.undo());
        assert!(g.legacy_answer(0, g.correct()));
        assert_eq!([g.streak(0), g.streak(1)], [1, 0]);
        assert_eq!(g.score, [10, 20]);
    }
    #[test]
    fn legacy_picks_keep_their_formation_without_retroactive_bonus() {
        let mut g = Game::new(1, 1, 9, &[]);
        g.hp_mode = false;
        for i in 0..3 {
            g.cards[i].roll = i;
            if i > 0 {
                assert!(g.next());
            }
            assert!(g.legacy_answer(0, g.correct()));
            g.turns[i].legacy_kind = Some(0);
            g.turns[i].first.attack = None;
        }
        g.restore().unwrap();
        assert_eq!(g.power(), [9, 3]);
        assert_eq!(g.flags, [1, 0]);
        g.turns[2].legacy_kind = None;
        let mut old = serde_json::to_value(&g).unwrap();
        old.as_object_mut().unwrap().remove("hp_mode");
        old["phase"] = serde_json::json!("Forge");
        let mut g: Game = serde_json::from_value(old).unwrap();
        g.restore().unwrap();
        assert!(!g.hp_mode);
        assert_eq!(g.phase, Phase::Battle);
        assert_eq!(g.score, [30, 0]);
        assert_eq!(g.power(), [7, 3]);
        assert!(g.next());
    }
    #[test]
    fn review_tail_filled_for_both_teams_without_extra_answers() {
        for length in 1..=8 {
            let mut g = Game::new(1, 1, 0, &(0..length).collect::<Vec<_>>());
            g.hp_mode = false;
            for _ in 1..length {
                assert!(g.legacy_answer(0, (g.correct() + 1) % 4));
                assert!(g.next());
            }
            assert!(g.legacy_answer(1, g.correct()));
            assert_eq!(g.phase, Phase::Battle);
            assert_eq!(g.power()[1], g.power()[0] + 1);
            assert_eq!(g.armies[0].len(), 3);
            assert_eq!(g.armies[1].len(), 3);
            let red = -5 * (length as i32 - 1);
            assert_eq!(g.score, [red, 10]);
            assert_eq!(g.turns.len(), length);
            assert!(g.next());
            assert_eq!(g.phase, Phase::End);
            assert!(g.undo());
            assert_eq!(g.idx, length - 1);
            assert_eq!(g.score, [red, 0]);
        }
    }
    #[test]
    fn only_the_other_team_can_complete_a_locked_question() {
        for first in 0..2 {
            let mut g = Game::new(1, 1, 9, &[]);
            assert!(!g.answer(2, g.correct()));
            assert!(!g.answer(first, 4));
            assert!(!g.undo());
            assert!(g.answer(first, g.correct()));
            let snapshot = serde_json::to_value(&g).unwrap();
            for k in 0..4 {
                assert!(!g.answer(first, k));
            }
            assert!(!g.answer(1 - first, 4));
            assert!(!g.seat(first, Some(1)));
            assert!(!g.next());
            assert_eq!(serde_json::to_value(&g).unwrap(), snapshot);
            assert!(g.undo());
            assert!(g.pending.is_none());
            assert!(g.answer(1 - first, g.correct()));
            assert!(g.answer(first, g.correct()));
            assert!(g.next());
            assert!(!g.next());
            assert!(g.pending.is_none());
            assert_eq!((g.idx, g.turns.len()), (1, 1));
        }
    }

    #[test]
    fn both_teams_are_graded_once_and_only_correct_answers_compete_on_time() {
        for first in 0..2 {
            for (correct, times, winner) in [
                ([true, false], [1500, 200], Some(0)),
                ([false, true], [200, 1500], Some(1)),
                ([false, false], [200, 1500], None),
                ([true, true], [1499, 1500], Some(0)),
                ([true, true], [1500, 1499], Some(1)),
                ([true, true], [1500, 1500], None),
            ] {
                let mut g = Game::new(1, 1, 9, &[]);
                for side in [first, 1 - first] {
                    let option = (g.correct() + usize::from(!correct[side])) % 4;
                    assert!(g.answer_at_ms(side, option, Game::guest_attack(side), times[side]));
                    if side == first {
                        assert_eq!(g.phase, Phase::Ready);
                        assert_eq!(g.duel, Duel::default());
                        assert_eq!(g.score, [0, 0]);
                        assert!(g.turns.is_empty() && g.wrong.is_empty());
                        assert!(g.attack().is_none());
                    }
                }
                assert_eq!(g.phase, Phase::Reveal);
                assert!(g.pending.is_none());
                assert_eq!(g.turns.len(), 1);
                assert_eq!(g.wrong.len(), usize::from(correct.contains(&false)));
                assert_eq!(g.score, correct.map(|ok| if ok { 10 } else { -5 }));
                assert_eq!(g.duel.attempts, [1, 1]);
                assert_eq!(g.duel.correct, correct.map(usize::from));
                assert_eq!(g.duel.last.map(|h| h.attacker), winner);
                assert_eq!(g.attack().map(|a| a.0), winner);
                assert_eq!(g.winner(), winner);
                assert_eq!(
                    g.duel.hp,
                    [0, 1].map(|i| if Some(1 - i) == winner { 65 } else { 100 })
                );
                let settled = serde_json::to_value(&g).unwrap();
                for side in 0..2 {
                    for retry in 0..4 {
                        assert!(!g.answer(side, retry));
                    }
                }
                assert_eq!(serde_json::to_value(&g).unwrap(), settled);
                assert!(g.undo());
                assert_eq!(g.duel, Duel::default());
                assert_eq!(g.score, [0, 0]);
                assert!(g.wrong.is_empty());
            }
        }
    }

    #[test]
    fn a_slower_correct_team_keeps_its_combo_and_can_use_it_on_the_next_hit() {
        let mut g = Game::new(1, 1, 9, &[]);
        for (index, times) in [[100, 200], [300, 300], [400, 350]].into_iter().enumerate() {
            for side in 0..2 {
                assert!(g.answer_at_ms(side, g.correct(), Game::guest_attack(side), times[side]));
            }
            assert_eq!([g.streak(0), g.streak(1)], [index + 1; 2]);
            if index < 2 {
                assert!(g.next());
            }
        }
        assert_eq!(g.attack(), Some((1, Game::guest_attack(1), 3)));
        assert_eq!(g.score, [35, 35]);
        assert!(g.next());
        assert!(g.answer(0, g.correct()));
        assert!(g.answer(1, (g.correct() + 1) % 4));
        assert_eq!([g.streak(0), g.streak(1)], [4, 0]);
        assert!(g.undo());
        assert_eq!([g.streak(0), g.streak(1)], [3, 3]);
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
            assert_eq!(serde_json::to_value(loaded).unwrap(), snapshot);
        }
        assert!(g.answer(1, g.correct()));
        assert!(g.answer(1 - g.pending.unwrap().team, g.correct()));
        replay(&g);
        assert!(g.next());
        assert!(g.answer(0, (g.correct() + 1) % 4));
        assert!(g.answer(1 - g.pending.unwrap().team, g.correct()));
        replay(&g);
        assert!(g.next());
        assert!(g.answer(0, g.correct()));
        assert!(g.answer(1 - g.pending.unwrap().team, g.correct()));
        replay(&g);
        assert!(g.next());
        replay(&g);
    }

    #[test]
    fn untouched_legacy_games_upgrade_on_restore() {
        let g = Game::new(1, 1, 9, &[]);
        let mut old = serde_json::to_value(&g).unwrap();
        old.as_object_mut().unwrap().remove("hp_mode");
        let mut saved: Game = serde_json::from_value(old).unwrap();
        saved.restore().unwrap();
        assert!(saved.hp_mode);
        assert_eq!(saved.duel, Duel::default());
    }

    #[test]
    fn old_unanswered_lock_resumes_same_card_with_both_sides_eligible() {
        let mut g = Game::new(1, 1, 9, &[]);
        assert!(g.legacy_answer(0, g.correct()));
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
        assert!(loaded.answer(0, (loaded.correct() + 1) % 4));
        assert_eq!(loaded.score, [5, 10]);
        assert_eq!(loaded.turns.len(), 2);
    }
}
