//! Personal records come from the answer ledger. Team streaks and points stay separate.
use crate::game::{Game, bank};
use crate::store::{Player, Rank};
use rusqlite::Connection;
use std::collections::{HashMap, HashSet, VecDeque};

pub const BOARD_NAMES: [&str; 6] = [
    "勇于尝试",
    "字海探索",
    "错题攻克",
    "越战越勇",
    "连对纪录",
    "稳步精进",
];
pub const BOARD_RULES: [&str; 6] = [
    "本人尝试过的不同题目数，答错也算",
    "本人尝试过的虚词种类，同一个字只计一次",
    "本人把上次答错的原题改对，含旧错题，每题只计一次",
    "本人答错后下一次答对另一题，按答对的题去重",
    "本人连对时按不同题目数取最高值，他人作答不中断",
    "本人连续六题不重复，取后三题相对前三题的答对数最大增量",
];
pub const BOARD_UNITS: [&str; 6] = ["题", "字", "题", "题", "题", "题"];

const CORRECTIONS: usize = 2;

// Keep only the state for the selected board, even when the class has years of answers.
enum Counter {
    Tried(HashSet<usize>),
    Words(HashSet<char>),
    Corrections {
        missed: HashSet<usize>,
        fixed: HashSet<usize>,
    },
    Rebound {
        last_miss: Option<usize>,
        recovered: HashSet<usize>,
    },
    Streak {
        current: HashSet<usize>,
        best: usize,
    },
    Gain {
        recent: VecDeque<(usize, bool)>,
        best: usize,
    },
}

impl Counter {
    fn new(kind: usize) -> Self {
        match kind {
            0 => Self::Tried(HashSet::new()),
            1 => Self::Words(HashSet::new()),
            CORRECTIONS => Self::Corrections {
                missed: HashSet::new(),
                fixed: HashSet::new(),
            },
            3 => Self::Rebound {
                last_miss: None,
                recovered: HashSet::new(),
            },
            4 => Self::Streak {
                current: HashSet::new(),
                best: 0,
            },
            5 => Self::Gain {
                recent: VecDeque::with_capacity(6),
                best: 0,
            },
            _ => unreachable!("board checked before scanning answers"),
        }
    }

    fn observe(&mut self, question: usize, right: bool, in_scope: bool) {
        match self {
            Self::Tried(seen) => {
                seen.insert(question);
            }
            Self::Words(seen) => {
                seen.insert(bank()[question].target);
            }
            Self::Corrections { missed, fixed } => {
                // Previous games can open or clear a mistake. Only a correction in
                // the requested period earns credit, including in a resumed campaign.
                if !right {
                    missed.insert(question);
                } else if missed.remove(&question) && in_scope {
                    fixed.insert(question);
                }
            }
            Self::Rebound {
                last_miss,
                recovered,
            } => {
                if !right {
                    *last_miss = Some(question);
                } else if last_miss.take().is_some_and(|q| q != question) {
                    recovered.insert(question);
                }
            }
            Self::Streak { current, best } => {
                if right {
                    current.insert(question);
                    *best = (*best).max(current.len());
                } else {
                    current.clear();
                }
            }
            Self::Gain { recent, best } => {
                // Keep the longest suffix with no repeated questions, up to six.
                if let Some(i) = recent.iter().position(|&(q, _)| q == question) {
                    recent.drain(..=i);
                }
                if recent.len() == 6 {
                    recent.pop_front();
                }
                recent.push_back((question, right));
                if recent.len() == 6 {
                    let points =
                        |start| recent.range(start..start + 3).filter(|(_, ok)| *ok).count();
                    *best = (*best).max(points(3).saturating_sub(points(0)));
                }
            }
        }
    }

    fn score(&self) -> usize {
        match self {
            Self::Tried(set)
            | Self::Corrections { fixed: set, .. }
            | Self::Rebound { recovered: set, .. } => set.len(),
            Self::Words(set) => set.len(),
            Self::Streak { best, .. } | Self::Gain { best, .. } => *best,
        }
    }
}

pub fn standings(
    db: &Connection,
    game: &Game,
    cumulative: bool,
    kind: usize,
    members: &[Player],
) -> Result<Vec<Rank>, String> {
    if kind >= BOARD_NAMES.len() {
        return Err("未知的成长榜单".into());
    }
    // Students who only practiced can join the cumulative growth board even
    // though they have no classroom points or position on the score table.
    let mut records: HashMap<_, _> = members
        .iter()
        .map(|p| (p.id, (Counter::new(kind), 0, 0)))
        .collect();
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let mut statement = db
        .prepare(
            "SELECT player_id,question,delta,game_id FROM personal_answers
             WHERE class_id=? AND (? OR game_id=?)
             ORDER BY played,game_id,seq",
        )
        .map_err(|e| e.to_string())?;
    let history = cumulative || kind == CORRECTIONS;
    let rows = statement
        .query_map((game.class_id, history, game.match_id), |row| {
            Ok((
                row.get::<_, Option<i64>>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i32>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (id, question, delta, game_id) = row.map_err(|e| e.to_string())?;
        if let Some((counter, correct, total)) = id.and_then(|id| records.get_mut(&id))
            && let Ok(q) = usize::try_from(question)
            && q < bank().len()
        {
            let in_scope = cumulative || game_id == game.match_id;
            counter.observe(q, delta > 0, in_scope);
            if in_scope {
                *correct += usize::from(delta > 0);
                *total += 1;
            }
        }
    }
    let mut result = Vec::new();
    for player in members {
        let (counter, correct, total) = &records[&player.id];
        let value = counter.score();
        if value != 0 {
            result.push(Rank {
                player: player.clone(),
                correct: *correct,
                total: *total,
                score: value as i32,
                rank: 0,
            });
        }
    }
    result.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.player.name.cmp(&b.player.name))
    });
    let mut last = None;
    let mut place = 0;
    for (i, entry) in result.iter_mut().enumerate() {
        if last != Some(entry.score) {
            place = i + 1;
            last = Some(entry.score);
        }
        entry.rank = place;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Mode;
    use crate::store::Store;

    fn answer(game: &mut Game, side: usize, right: bool) {
        assert!(game.legacy_answer(side, (game.correct() + usize::from(!right)) % 4));
        assert!(game.next());
    }

    #[test]
    fn distinct_attempts_and_words_allow_ties_without_changing_points() -> Result<(), String> {
        let db = Store::open(":memory:")?;
        let old = db.load()?;
        let mut g = Game::from_deck(
            old.class_id,
            old.match_id,
            vec![0, 1, 0, 12, 1, 0],
            Mode::Classic,
        );
        let a = db.add_player(g.class_id, "A", [0; 8])?.id;
        let b = db.add_player(g.class_id, "B", [0; 8])?.id;
        let c = db.add_player(g.class_id, "C", [0; 8])?.id;
        g.seat(0, Some(a));
        g.seat(1, Some(b));
        for (side, ok) in [(0, false), (0, false), (1, true), (1, true), (0, false)] {
            answer(&mut g, side, ok);
        }
        g.seat(0, Some(c));
        answer(&mut g, 0, true);
        db.save(&mut g)?;
        let scores = db.ranks(&g, false)?;
        let members = db.players(g.class_id)?;
        let board = |kind| db.growth_ranks(&g, false, kind, &members);
        let rows = board(0)?;
        assert_eq!(
            rows.iter()
                .map(|r| (r.player.id, r.score, r.rank))
                .collect::<Vec<_>>(),
            [(a, 2, 1), (b, 2, 1), (c, 1, 3)]
        );
        let words = board(1)?;
        assert_eq!(
            words
                .iter()
                .map(|r| (r.player.id, r.score, r.rank))
                .collect::<Vec<_>>(),
            [(b, 2, 1), (a, 1, 2), (c, 1, 2)]
        );
        let tied = board(4)?;
        assert_eq!(tied.len(), 2);
        // B lands the knockout on the fourth question. Growth boards must
        // preserve the extra five points without adding an answer.
        assert_eq!(g.turns[3].first.bonus.knockout, 5);
        assert_eq!(scores[0].total, 2);
        assert_eq!(
            (scores[0].player.id, scores[0].score, scores[2].score),
            (b, 25, -15)
        );
        assert!(board(2)?.is_empty());
        assert!(board(6).is_err());
        Ok(())
    }

    #[test]
    fn a_resumed_campaign_can_correct_later_mistakes_and_undo() -> Result<(), String> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        g.seat(0, Some(db.add_player(g.class_id, "星", [0; 8])?.id));
        db.start(&mut g, Mode::Campaign, 0)?;
        let first = g.deck[0];
        let second = g.deck[1];
        answer(&mut g, 0, false);
        db.restart(&mut g, 9)?;
        let mut next = Game::from_deck(g.class_id, g.match_id, vec![second, first], Mode::Classic);
        next.players = g.players;
        answer(&mut next, 0, false);
        answer(&mut next, 0, true);
        db.start(&mut next, Mode::Campaign, 0)?;
        assert_eq!(next.deck[next.idx], second);
        answer(&mut next, 0, true);
        db.save(&mut next)?;
        db.save(&mut next)?;
        let totals = |g: &Game, cumulative| {
            db.growth_ranks(g, cumulative, CORRECTIONS, &db.players(g.class_id)?)
        };
        assert_eq!(totals(&next, false)?[0].score, 1);
        assert_eq!(totals(&next, true)?[0].score, 2);
        assert!(next.undo());
        db.save(&mut next)?;
        assert!(totals(&next, false)?.is_empty());
        assert_eq!(totals(&next, true)?[0].score, 1);
        let other = db.create_class("乙班")?;
        assert!(
            db.growth_ranks(&other, true, CORRECTIONS, &db.players(next.class_id)?)?
                .is_empty()
        );
        Ok(())
    }

    #[test]
    fn only_personal_turns_count_and_repeats_do_not_inflate_gains() -> Result<(), String> {
        let db = Store::open(":memory:")?;
        let old = db.load()?;
        let mut g = Game::from_deck(
            old.class_id,
            old.match_id,
            vec![0, 1, 2, 3, 12, 4, 5, 3, 1, 3],
            Mode::Classic,
        );
        let a = db.add_player(g.class_id, "A", [0; 8])?.id;
        g.seat(0, Some(a));
        g.seat(1, Some(db.add_player(g.class_id, "B", [0; 8])?.id));
        for i in 0..g.deck.len() {
            answer(&mut g, usize::from(i == 4), i >= 3 && i != 8);
        }
        db.save(&mut g)?;
        let members = db.players(g.class_id)?;
        for (kind, expected) in [6, 1, 0, 1, 3, 3].into_iter().enumerate() {
            let board = db.growth_ranks(&g, false, kind, &members)?;
            let value = board
                .iter()
                .find(|r| r.player.id == a)
                .map_or(0, |r| r.score);
            assert_eq!(value, expected, "{}", BOARD_NAMES[kind]);
        }
        let mut gain = Counter::new(5);
        for i in 0..6 {
            gain.observe(i % 3, i >= 3, true);
        }
        assert_eq!(gain.score(), 0);
        Ok(())
    }
}
