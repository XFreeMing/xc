//! The practice service redeems invitations. Desktop never needs to read a
//! student's OpenID or session token, nor redisplay an existing invitation.
use super::{Result, Store, err};
use rand::{RngCore, rngs::OsRng};
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior};

pub struct Practice {
    pub id: i64,
    pub bound: bool,
    pub pending: bool,
    pub attempts: usize,
    pub correct: usize,
    pub medals: Vec<usize>,
}

impl Store {
    // This counter changes on commits by other connections, not local saves.
    pub fn data_version(&self) -> Result<i64> {
        self.0
            .query_row("PRAGMA data_version", [], |r| r.get(0))
            .map_err(err)
    }

    pub fn practice(&self, class: i64, id: i64) -> Result<Practice> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        let mut history = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM practice_bindings WHERE player_id=p.id),
                        EXISTS(SELECT 1 FROM practice_codes WHERE player_id=p.id AND expires>unixepoch()),
                        (SELECT count(*) FROM practice_answers WHERE player_id=p.id),
                        (SELECT count(*) FROM practice_answers WHERE player_id=p.id AND delta>0)
                   FROM players p WHERE p.class_id=? AND p.id=?",
                (class, id),
                |r| Ok(Practice {
                    id,
                    bound: r.get(0)?,
                    pending: r.get(1)?,
                    attempts: r.get::<_, i64>(2)? as usize,
                    correct: r.get::<_, i64>(3)? as usize,
                    medals: vec![],
                }),
            )
            .optional()
            .map_err(err)?
            .ok_or("找不到本班选手")?;
        history.medals = tx
            .prepare(
                "SELECT medal FROM practice_medals WHERE player_id=?1
                 UNION SELECT medal FROM practice_auto_medals WHERE player_id=?1 ORDER BY medal",
            )
            .map_err(err)?
            .query_map([id], |r| Ok(r.get::<_, u8>(0)? as usize))
            .map_err(err)?
            .collect::<rusqlite::Result<_>>()
            .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(history)
    }

    pub fn issue_code(&self, class: i64, id: i64) -> Result<String> {
        // 12 independent base-32 characters. Exclude visually similar 0/O, 1/I.
        const DIGITS: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
        let mut bytes = [0; 12];
        OsRng.try_fill_bytes(&mut bytes).map_err(err)?;
        let code: String = bytes
            .iter()
            .map(|b| DIGITS[(b & 31) as usize] as char)
            .collect();
        let count = self
            .0
            .execute(
                "INSERT INTO practice_codes(player_id,code,expires)
             SELECT id,?1,unixepoch()+600 FROM players WHERE class_id=?2 AND id=?3
                AND NOT EXISTS(SELECT 1 FROM practice_bindings WHERE player_id=?3)
             ON CONFLICT(player_id) DO UPDATE SET code=excluded.code,expires=excluded.expires",
                (&code, class, id),
            )
            .map_err(err)?;
        if count == 0 {
            return Err("选手已绑定或档案已变更，请刷新后查看".into());
        }
        Ok(code)
    }

    pub fn revoke_practice(&self, class: i64, id: i64, unlink: bool) -> Result<()> {
        let tx =
            Transaction::new_unchecked(&self.0, TransactionBehavior::Immediate).map_err(err)?;
        tx.execute(
            "DELETE FROM practice_codes WHERE player_id IN (SELECT id FROM players WHERE class_id=? AND id=?)",
            (class, id),
        ).map_err(err)?;
        // Cancelling an invitation that was just redeemed must not silently
        // disconnect the phone. Unlinking is a separate confirmed operation.
        if unlink {
            tx.execute(
                "DELETE FROM practice_bindings WHERE player_id IN (SELECT id FROM players WHERE class_id=? AND id=?)",
                (class, id),
            ).map_err(err)?;
        }
        tx.commit().map_err(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Attack, Game, Mode};

    fn practice_answer(db: &Store, pid: i64, q: i64, delta: i64, bonus: i64) -> Result<()> {
        db.0.execute(
            "INSERT INTO practice_answers(player_id,question,choice,delta,bonus,weapon,played)
             VALUES(?,?,0,?,?,37,(SELECT played FROM next_answer_order))",
            (pid, q, delta, bonus),
        )
        .map_err(err)?;
        Ok(())
    }

    #[test]
    fn mobile_growth_and_purchases_leave_classroom_outcomes_alone() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let c = g.class_id;
        let p = db.add_player(c, "小满", [0; 8])?.id;
        g.seat(0, Some(p));
        db.save(&mut g)?;
        for (i, q) in [0, 1, 2, 3, 4, 12, 0].into_iter().enumerate() {
            practice_answer(
                &db,
                p,
                q,
                if i < 3 { -5 } else { 10 },
                if i == 5 { 5 } else { 0 },
            )?;
        }
        let members = db.players(c)?;
        assert_eq!((members[0].effort, members[0].correct), (11, 4));
        assert_eq!(db.mistakes(&g)?, [1, 2]);
        assert_eq!(db.journey(c, p)?.corrected, 1);
        assert_eq!(db.journey(c, p)?.weapons[37], 7);
        assert!(db.ranks(&g, true)?.is_empty());
        assert_eq!(db.load()?.score, [0; 2]);
        for (kind, expected) in [6, 2, 1, 1, 4, 3].into_iter().enumerate() {
            let cumulative = db.growth_ranks(&g, true, kind, &members)?;
            assert_eq!(
                (cumulative[0].player.id, cumulative[0].score),
                (p, expected)
            );
            assert!(db.growth_ranks(&g, false, kind, &members)?.is_empty());
        }
        let closet = db.wear(c, p, 0, 3, true)?;
        assert_eq!((closet.points, closet.spent, closet.balance), (30, 30, 0));
        assert_eq!(db.players(c)?[0].style, [3, 0, 0]);
        assert!(db.wear(c, p, 1, 1, true).is_err());
        let other = db.create_class("另一班")?;
        db.add_player(other.class_id, "小满", [0; 8])?;
        assert_eq!(db.players(other.class_id)?[0].effort, 0);
        assert!(db.practice(other.class_id, p).is_err());
        assert!(db.closet(other.class_id, p).is_err());
        Ok(())
    }

    #[test]
    fn mobile_and_classroom_attempts_interleave_through_save_and_undo() -> Result<()> {
        let db = Store::open(":memory:")?;
        let old = db.load()?;
        let c = old.class_id;
        let p = db.add_player(c, "小满", [0; 8])?.id;
        let mut g = Game::from_deck(c, old.match_id, vec![35, 36], Mode::Classic);
        g.seat(0, Some(p));
        for q in 0..34 {
            practice_answer(&db, p, q, 10, 0)?;
        }
        practice_answer(&db, p, 35, -5, 0)?;
        assert_eq!(db.mistakes(&g)?, [35]);
        assert_eq!(db.players(c)?[0].effort, 69);
        assert!(g.legacy_answer_with(
            0,
            g.correct(),
            Attack {
                weapon: 12,
                combo: 0
            }
        ));
        db.save(&mut g)?;
        assert!(db.mistakes(&g)?.is_empty());
        assert_eq!(db.journey(c, p)?.first_artifact, Some(12));
        assert_eq!(db.growth_ranks(&g, false, 2, &db.players(c)?)?[0].score, 1);
        practice_answer(&db, p, 35, -5, 0)?;
        db.save(&mut g)?;
        assert_eq!(db.mistakes(&g)?, [35]);
        assert_eq!(db.journey(c, p)?.first_artifact, Some(12));
        assert_eq!(db.ranks(&g, true)?[0].score, 10);
        assert_eq!(db.practice(c, p)?.attempts, 36);
        assert!(g.undo());
        db.save(&mut g)?;
        let history = db.journey(c, p)?;
        assert_eq!(
            (history.first_artifact, history.milestone_attempt),
            (Some(37), Some(36))
        );
        assert_eq!(history.corrected, 0);
        assert_eq!(db.closet(c, p)?.points, 330);
        assert!(db.ranks(&g, true)?.is_empty());
        Ok(())
    }

    #[test]
    fn binding_is_unique_scoped_revocable_and_independent_of_awards() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let c = g.class_id;
        let id = db.add_player(c, "小满", [0; 8])?.id;
        assert!(db.issue_code(c + 1, id).is_err());
        let first = db.issue_code(c, id)?;
        let replacement = db.issue_code(c, id)?;
        assert_eq!(replacement.len(), 12);
        assert_ne!(first, replacement);
        let (code, seconds): (String, i64) =
            db.0.query_row(
                "SELECT code,expires-unixepoch() FROM practice_codes WHERE player_id=?",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(err)?;
        assert_eq!(code, replacement);
        assert!((598..=600).contains(&seconds));
        db.revoke_practice(c + 1, id, false)?;
        assert!(db.practice(c, id)?.pending);
        db.revoke_practice(c, id, false)?;
        assert!(!db.practice(c, id)?.pending);
        db.0.execute("INSERT INTO practice_bindings VALUES(?,'student')", [id])
            .map_err(err)?;
        db.0.execute("INSERT INTO practice_medals VALUES(?1,3),(?1,100)", [id])
            .map_err(err)?;
        db.0.execute("INSERT INTO practice_auto_medals VALUES(?1,1),(?1,3)", [id])
            .map_err(err)?;
        practice_answer(&db, id, 1, 10, 0)?;
        assert!(db.issue_code(c, id).is_err());
        db.revoke_practice(c, id, false)?;
        db.revoke_practice(c + 1, id, true)?;
        assert!(db.practice(c, id)?.bound);
        db.revoke_practice(c, id, true)?;
        let history = db.practice(c, id)?;
        assert!(!history.bound);
        assert_eq!(history.medals, [1, 3, 100]);
        assert_eq!(history.correct, 1);
        db.issue_code(c, id)?;
        db.delete_player(&mut g, id)?;
        let remaining: i64 = db.0.query_row(
            "SELECT (SELECT count(*) FROM practice_codes)+(SELECT count(*) FROM practice_answers)+
             (SELECT count(*) FROM practice_medals)+(SELECT count(*) FROM practice_auto_medals)",
            [],|r|r.get(0),
        ).map_err(err)?;
        assert_eq!(remaining, 0);
        Ok(())
    }
}
