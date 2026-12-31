//! One local SQLite database, one resumable game per class.
use crate::game::{Game, Mode, Phase, WORDS, bank, pool};
use rand::{Rng, seq::SliceRandom};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use std::{collections::HashSet, path::Path};

type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: i64,
    pub name: String,
    pub avatar: [u8; 8],
    pub team: Option<usize>,
    pub style: [u8; 3],
    pub form: u8,
}

#[derive(Clone, Debug)]
pub struct Closet {
    pub balance: i64,
    pub owned: [[bool; 17]; 3],
    pub style: [u8; 3],
    // Indexed by the permanent companion ID, not by its rendering variant.
    pub levels: [u8; 13],
    pub forms: [u8; 13],
}
impl Default for Closet {
    fn default() -> Self {
        let mut owned = [[false; 17]; 3];
        for items in &mut owned {
            items[0] = true;
        }
        Self {
            balance: 0,
            owned,
            style: [0; 3],
            levels: [0; 13],
            forms: [1; 13],
        }
    }
}
fn valid_style(slot: usize, id: u8) -> bool {
    matches!((slot, id), (0, 0..=8) | (1, 0..=16) | (2, 0..=12))
}

#[derive(Debug, Clone)]
pub struct Rank {
    pub player: Player,
    pub correct: usize,
    pub total: usize,
    pub score: i32,
    pub rank: usize,
}
pub struct Store(Connection);

const PARTS: [u8; 8] = [16, 10, 6, 8, 5, 6, 5, 4];
pub fn random_avatar() -> [u8; 8] {
    let mut rng = rand::thread_rng();
    PARTS.map(|n| rng.gen_range(0..n))
}
fn read_player(r: &Row<'_>) -> rusqlite::Result<Player> {
    let mut avatar: [u8; 8] = r.get(2)?;
    for (v, n) in avatar.iter_mut().zip(PARTS) {
        *v %= n;
    }
    Ok(Player {
        id: r.get(0)?,
        name: r.get(1)?,
        avatar,
        team: r.get::<_, Option<u8>>(3)?.map(usize::from),
        style: [r.get(4)?, r.get(5)?, r.get(6)?],
        form: r.get(7)?,
    })
}
fn valid_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().any(char::is_control) {
        return Err("请输入有效名称".into());
    }
    if name.chars().count() > 24 {
        return Err("名称请控制在 24 个字以内".into());
    }
    Ok(name)
}

fn word_deck(index: usize) -> Result<Vec<usize>> {
    let target = *WORDS.get(index).ok_or("请选择有效的虚词")?;
    Ok(pool()
        .iter()
        .copied()
        .filter(|&i| bank()[i].target == target)
        .collect())
}

// Deal one question per word in shuffled rounds. Depleted groups leave the rotation.
fn mixed_deck(count: usize) -> Vec<usize> {
    let mut rng = rand::thread_rng();
    let mut groups: [Vec<usize>; WORDS.len()] = Default::default();
    for &id in pool() {
        if let Some(i) = WORDS.iter().position(|&w| w == bank()[id].target) {
            groups[i].push(id);
        }
    }
    for group in &mut groups {
        group.shuffle(&mut rng);
    }
    let mut deck = Vec::with_capacity(count);
    while deck.len() < count {
        let before = deck.len();
        groups.shuffle(&mut rng);
        for group in &mut groups {
            if let Some(id) = group.pop() {
                deck.push(id);
                if deck.len() == count {
                    break;
                }
            }
        }
        if deck.len() == before {
            break;
        }
    }
    deck
}

fn restore(class_id: i64, id: i64, json: &str) -> Result<Game> {
    let mut game: Game = serde_json::from_str(json).map_err(err)?;
    if (game.class_id, game.match_id) != (class_id, id) {
        return Err("存档与班级不一致".into());
    }
    game.restore()?;
    Ok(game)
}

fn forget_player(g: &mut Game, id: i64) {
    for seat in g
        .players
        .iter_mut()
        .chain(g.turns.iter_mut().flat_map(|t| t.players.iter_mut()))
    {
        if *seat == Some(id) {
            *seat = None;
        }
    }
}

// v0.3.0 bundled a companion with each fairy costume. Upgrade only the pre-existing
// inventory, in the same transaction as the schema and version marker. Once independent,
// neither buying a costume nor changing clothes should equip or unlock a companion.
fn migrate_outfits(tx: &Transaction<'_>) -> Result<()> {
    const INDEPENDENT_COMPANIONS: i64 = 301;
    const COMPANION_FORMS: i64 = 302;
    let version: i64 = tx
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(err)?;
    let legacy = version < INDEPENDENT_COMPANIONS
        && tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='outfits')",
                [],
                |r| r.get::<_, bool>(0),
            )
            .map_err(err)?;
    if legacy {
        tx.execute_batch(
            "
            DROP INDEX IF EXISTS equipped_slot;
            ALTER TABLE outfits RENAME TO outfits_v030;
        ",
        )
        .map_err(err)?;
    }
    tx.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS outfits(
            player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE,
            slot INTEGER NOT NULL CHECK(slot IN (0,1,2)),
            skin INTEGER NOT NULL CHECK((slot=0 AND skin BETWEEN 1 AND 8)
                                      OR (slot=1 AND skin BETWEEN 1 AND 16)
                                      OR (slot=2 AND skin BETWEEN 1 AND 12)),
            paid INTEGER NOT NULL CHECK(paid >= 0),
            equipped INTEGER NOT NULL DEFAULT 0 CHECK(equipped IN (0,1)),
            PRIMARY KEY(player_id,slot,skin));
        CREATE UNIQUE INDEX IF NOT EXISTS equipped_slot ON outfits(player_id,slot) WHERE equipped=1;
    ",
    )
    .map_err(err)?;
    if legacy {
        tx.execute_batch(
            "
            INSERT INTO outfits(player_id,slot,skin,paid,equipped)
                SELECT player_id,slot,skin,paid,equipped FROM outfits_v030
                UNION ALL
                SELECT player_id,2,skin-8,0,equipped FROM outfits_v030
                WHERE slot=1 AND skin BETWEEN 9 AND 16;
            DROP TABLE outfits_v030;
        ",
        )
        .map_err(err)?;
    }
    // This also covers v0.3.0 gifts and new installations. Do not infer unlocks
    // from prices: a gifted companion can have a zero original purchase price.
    let has_forms: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('outfits') WHERE name='form')",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    if !has_forms {
        tx.execute_batch(
            "ALTER TABLE outfits ADD COLUMN level INTEGER NOT NULL DEFAULT 1
                CHECK(level IN (1,2,3) AND (slot=2 OR level=1));
             ALTER TABLE outfits ADD COLUMN form INTEGER NOT NULL DEFAULT 1
                CHECK(form IN (1,2,3) AND form<=level);",
        )
        .map_err(err)?;
    }
    if version < COMPANION_FORMS {
        tx.pragma_update(None, "user_version", COMPANION_FORMS)
            .map_err(err)?;
    }
    Ok(())
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let mut db = Connection::open(path).map_err(err)?;
        db.execute_batch("
            PRAGMA foreign_keys=ON;
            PRAGMA secure_delete=ON;
            CREATE TABLE IF NOT EXISTS classes(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE);
            CREATE TABLE IF NOT EXISTS active(id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes);
            CREATE TABLE IF NOT EXISTS players(
                id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes,
                name TEXT NOT NULL, avatar BLOB NOT NULL CHECK(length(avatar)=8),
                team INTEGER CHECK(team IN (0,1)), UNIQUE(class_id,name));
            CREATE TABLE IF NOT EXISTS matches(
                id INTEGER PRIMARY KEY AUTOINCREMENT, class_id INTEGER NOT NULL REFERENCES classes,
                started TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, state TEXT);
            CREATE UNIQUE INDEX IF NOT EXISTS in_progress ON matches(class_id) WHERE state IS NOT NULL;
            CREATE TABLE IF NOT EXISTS answers(
                game_id INTEGER NOT NULL REFERENCES matches ON DELETE CASCADE,
                seq INTEGER NOT NULL, question INTEGER NOT NULL,
                red INTEGER REFERENCES players ON DELETE SET NULL,
                blue INTEGER REFERENCES players ON DELETE SET NULL,
                team INTEGER, choice INTEGER, selected TEXT, delta INTEGER NOT NULL,
                played INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(game_id,seq));
            CREATE TABLE IF NOT EXISTS campaigns(
                class_id INTEGER PRIMARY KEY REFERENCES classes ON DELETE CASCADE,
                game_id INTEGER NOT NULL REFERENCES matches ON DELETE CASCADE,
                cleared INTEGER NOT NULL, checkpoint TEXT);
            INSERT INTO classes(name) SELECT '默认班级' WHERE NOT EXISTS(SELECT 1 FROM classes);
            INSERT OR IGNORE INTO active VALUES(1,(SELECT min(id) FROM classes));
        ").map_err(err)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(err)?;
        migrate_outfits(&tx)?;
        // Old matches were never interleaved, so (game_id,seq) still orders their played=0 rows.
        // A suspended campaign can resume *after* a newer game. Give each new answer its own order.
        let ordered: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('answers') WHERE name='played')",
                [],
                |r| r.get(0),
            )
            .map_err(err)?;
        if !ordered {
            tx.execute(
                "ALTER TABLE answers ADD COLUMN played INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(err)?;
        }
        tx.execute(
            "CREATE INDEX IF NOT EXISTS answer_order ON answers(played)",
            [],
        )
        .map_err(err)?;
        let has_team: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('players') WHERE name='team')",
                [],
                |r| r.get(0),
            )
            .map_err(err)?;
        if !has_team {
            // Both seats count, including skipped questions. Live seats take precedence because
            // the teacher can make a substitution before the next answer is recorded.
            tx.execute_batch("
                ALTER TABLE players ADD COLUMN team INTEGER CHECK(team IN (0,1));
                WITH seats AS (
                    SELECT m.class_id, a.red AS player, 0 AS side, 0 AS live,
                           a.played, a.game_id, a.seq
                    FROM answers a JOIN matches m ON m.id=a.game_id WHERE a.red IS NOT NULL
                    UNION ALL
                    SELECT m.class_id, a.blue, 1, 0, a.played, a.game_id, a.seq
                    FROM answers a JOIN matches m ON m.id=a.game_id WHERE a.blue IS NOT NULL
                    UNION ALL
                    SELECT m.class_id, seat.value, seat.key, 1, 0, m.id, 0
                    FROM matches m, json_each(CASE WHEN json_valid(m.state) THEN m.state END, '$.players') seat
                    WHERE m.state IS NOT NULL AND seat.type='integer' AND seat.key IN (0,1)
                ), latest AS (
                    SELECT class_id, player, side, row_number() OVER (
                        PARTITION BY class_id, player ORDER BY live DESC, played DESC, game_id DESC, seq DESC
                    ) AS position FROM seats
                )
                UPDATE players SET team=latest.side FROM latest
                WHERE latest.position=1 AND players.class_id=latest.class_id AND players.id=latest.player;
            ").map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(Self(db))
    }
    pub fn classes(&self) -> Result<Vec<(i64, String)>> {
        let mut stmt = self
            .0
            .prepare("SELECT id,name FROM classes ORDER BY id")
            .map_err(err)?;
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(err)?
            .collect::<rusqlite::Result<_>>()
            .map_err(err)
    }
    pub fn create_class(&self, name: &str) -> Result<Game> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        let n = tx
            .execute(
                "INSERT OR IGNORE INTO classes(name) VALUES(?)",
                [valid_name(name)?],
            )
            .map_err(err)?;
        if n == 0 {
            return Err("已有同名班级，可直接切换".into());
        }
        let id = tx.last_insert_rowid();
        let g = Self::initial(&tx, id)?;
        tx.execute("UPDATE active SET class_id=? WHERE id=1", [id])
            .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(g)
    }
    pub fn load(&self) -> Result<Game> {
        let id = self
            .0
            .query_row("SELECT class_id FROM active WHERE id=1", [], |r| r.get(0))
            .map_err(err)?;
        self.switch(id)
    }
    pub fn switch(&self, class_id: i64) -> Result<Game> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        let data: Option<(i64, String)> = tx
            .query_row(
                "SELECT id,state FROM matches WHERE class_id=? AND state IS NOT NULL",
                [class_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(err)?;
        let g = if let Some((id, json)) = data {
            restore(class_id, id, &json)?
        } else {
            Self::initial(&tx, class_id)?
        };
        tx.execute("UPDATE active SET class_id=? WHERE id=1", [class_id])
            .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(g)
    }
    fn activate(db: &Connection, class_id: i64, resume: Option<i64>) -> Result<i64> {
        db.execute(
            "UPDATE matches SET state=NULL WHERE class_id=? AND state IS NOT NULL",
            [class_id],
        )
        .map_err(err)?;
        if let Some(id) = resume {
            let changed = db
                .execute(
                    "UPDATE matches SET state='' WHERE class_id=? AND id=?",
                    (class_id, id),
                )
                .map_err(err)?;
            if changed != 1 {
                return Err("征战存档不存在".into());
            }
            return Ok(id);
        }
        db.execute(
            "INSERT INTO matches(class_id,state) VALUES(?,'')",
            [class_id],
        )
        .map_err(err)?;
        Ok(db.last_insert_rowid())
    }
    fn initial(db: &Connection, class_id: i64) -> Result<Game> {
        let g = Game::new(class_id, Self::activate(db, class_id, None)?, 9, &[]);
        Self::write(db, &g)?;
        Ok(g)
    }
    pub fn restart(&self, g: &mut Game, count: usize) -> Result<()> {
        self.start(
            g,
            if count == 0 {
                Mode::Review
            } else {
                Mode::Classic
            },
            count,
        )
    }

    fn mistakes(&self, g: &Game) -> Result<Vec<usize>> {
        if g.players == [None; 2] {
            return Ok(vec![]);
        }
        // Skips and the other player’s answers never clear a student's missed question.
        let mut stmt = self
            .0
            .prepare(
                "WITH attempts AS (
                SELECT a.question, a.delta, a.played, a.game_id, a.seq,
                       CASE a.team WHEN 0 THEN a.red WHEN 1 THEN a.blue END AS player
                FROM answers a JOIN matches m ON m.id=a.game_id
                WHERE m.class_id=? AND a.choice IS NOT NULL
             ), latest AS (
                SELECT question, delta, row_number() OVER (
                    PARTITION BY player, question ORDER BY played DESC,game_id DESC,seq DESC
                ) AS position FROM attempts WHERE player IN (?,?)
             )
             SELECT DISTINCT question FROM latest WHERE position=1 AND delta<0 ORDER BY question",
            )
            .map_err(err)?;
        let ids: Vec<i64> = stmt
            .query_map((g.class_id, g.players[0], g.players[1]), |r| r.get(0))
            .map_err(err)?
            .collect::<rusqlite::Result<_>>()
            .map_err(err)?;
        // Historical IDs 0..30 remain valid even when superseded by the new selection pool.
        Ok(ids
            .into_iter()
            .filter_map(|i| usize::try_from(i).ok())
            .filter(|&i| i < bank().len())
            .collect())
    }
    pub fn mistake_count(&self, g: &Game) -> Result<usize> {
        self.mistakes(g).map(|ids| ids.len())
    }
    pub fn campaign_progress(&self, class_id: i64) -> Result<usize> {
        let n: Option<i64> = self
            .0
            .query_row(
                "SELECT cleared FROM campaigns WHERE class_id=?",
                [class_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?;
        Ok(n.unwrap_or(0).clamp(0, WORDS.len() as i64) as usize)
    }
    pub fn campaign_checkpoint(&self, class_id: i64) -> Result<Option<Game>> {
        let row: Option<(i64, String)> = self.0.query_row(
            "SELECT game_id,checkpoint FROM campaigns WHERE class_id=? AND checkpoint IS NOT NULL",
            [class_id], |r| Ok((r.get(0)?, r.get(1)?)),
        ).optional().map_err(err)?;
        row.map(|(id, json)| restore(class_id, id, &json))
            .transpose()
    }
    pub fn start(&self, g: &mut Game, mode: Mode, count: usize) -> Result<()> {
        if !matches!(mode, Mode::Campaign | Mode::Review)
            && !matches!(count, 9 | 15 | 30 | 60)
            && !(matches!(mode, Mode::Mistakes | Mode::Word(_)) && count == 0)
        {
            return Err("请选择 9、15、30 或 60 题".into());
        }
        let tx = self.0.unchecked_transaction().map_err(err)?;
        Self::write(&tx, g)?;
        let class_id = g.class_id;
        let next = if matches!(mode, Mode::Campaign)
            && let Some(mut resume) = self.campaign_checkpoint(class_id)?
        {
            Self::activate(&tx, class_id, Some(resume.match_id))?;
            // A pending forge belongs to the original player, even across a mode switch.
            if resume.phase != Phase::Forge {
                resume.players = g.players;
            }
            resume
        } else {
            let mut deck = match mode {
                Mode::Classic => pool().to_vec(),
                Mode::Mixed => mixed_deck(count),
                Mode::Word(index) => word_deck(index)?,
                Mode::Mistakes => {
                    if g.players == [None; 2] {
                        return Err("请先让至少一名已建档选手上场".into());
                    }
                    let ids = self.mistakes(g)?;
                    if ids.is_empty() {
                        return Err("当前上场选手没有待订正的历史错题".into());
                    }
                    ids
                }
                Mode::Campaign => word_deck(self.campaign_progress(class_id)? % WORDS.len())?,
                Mode::Review => {
                    if g.wrong.is_empty() {
                        return Err("本局还没有错题或未答题".into());
                    }
                    g.wrong.clone()
                }
            };
            if deck.is_empty() {
                return Err("当前题包没有可用题目".into());
            }
            if !matches!(mode, Mode::Mixed) {
                deck.shuffle(&mut rand::thread_rng());
            }
            if count > 0 && !matches!(mode, Mode::Campaign | Mode::Review) {
                deck.truncate(count);
            }
            let id = Self::activate(&tx, class_id, None)?;
            let mut fresh = Game::from_deck(class_id, id, deck, mode);
            fresh.players = g.players;
            fresh
        };
        Self::write(&tx, &next)?;
        tx.commit().map_err(err)?;
        *g = next;
        Ok(())
    }
    pub fn players(&self, class_id: i64) -> Result<Vec<Player>> {
        let mut stmt = self
            .0
            .prepare(
                "SELECT p.id,p.name,p.avatar,p.team,coalesce(w.skin,0),coalesce(c.skin,0),coalesce(s.skin,0),coalesce(s.form,1)
                FROM players p
                LEFT JOIN outfits w ON w.player_id=p.id AND w.slot=0 AND w.equipped=1
                LEFT JOIN outfits c ON c.player_id=p.id AND c.slot=1 AND c.equipped=1
                LEFT JOIN outfits s ON s.player_id=p.id AND s.slot=2 AND s.equipped=1
                WHERE p.class_id=? ORDER BY p.name",
            )
            .map_err(err)?;
        stmt.query_map([class_id], read_player)
            .map_err(err)?
            .collect::<rusqlite::Result<_>>()
            .map_err(err)
    }
    pub fn add_player(&self, class_id: i64, name: &str, avatar: [u8; 8]) -> Result<Player> {
        let name = valid_name(name)?.to_owned();
        if avatar.iter().zip(PARTS).any(|(&v, n)| v >= n) {
            return Err("头像部件编号无效".into());
        }
        let id = rand::thread_rng().gen_range(1..=i64::MAX);
        let n = self
            .0
            .execute(
                "INSERT OR IGNORE INTO players(id,class_id,name,avatar) VALUES(?,?,?,?)",
                params![id, class_id, name, avatar.as_slice()],
            )
            .map_err(err)?;
        if n == 0 {
            return Err("班内已有这个昵称，请换一个或选择已有选手".into());
        }
        Ok(Player {
            id,
            name,
            avatar,
            team: None,
            style: [0; 3],
            form: 1,
        })
    }
    pub fn closet(&self, class_id: i64, player_id: i64) -> Result<Closet> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        let closet = Self::read_closet(&tx, class_id, player_id)?;
        tx.commit().map_err(err)?;
        Ok(closet)
    }
    fn read_closet(db: &Connection, class_id: i64, player_id: i64) -> Result<Closet> {
        // Keep the original ledger untouched. Undo or a later penalty can reduce available
        // points, but neither invalidates an earlier purchase nor changes its recorded price.
        let points: i64 = db
            .query_row(
                "SELECT coalesce((
                SELECT sum(a.delta) FROM answers a JOIN matches m ON m.id=a.game_id
                WHERE m.class_id=p.class_id AND
                    CASE a.team WHEN 0 THEN a.red WHEN 1 THEN a.blue END=p.id
            ),0) FROM players p WHERE p.class_id=? AND p.id=?",
                (class_id, player_id),
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?
            .ok_or("找不到本班选手")?;
        let mut closet = Closet {
            balance: points.max(0),
            ..Default::default()
        };
        let mut stmt = db
            .prepare("SELECT slot,skin,paid,equipped,level,form FROM outfits WHERE player_id=?")
            .map_err(err)?;
        let mut rows = stmt.query([player_id]).map_err(err)?;
        while let Some(row) = rows.next().map_err(err)? {
            let slot = usize::from(row.get::<_, u8>(0).map_err(err)?);
            let skin: u8 = row.get(1).map_err(err)?;
            let paid: i64 = row.get(2).map_err(err)?;
            if skin == 0 || !valid_style(slot, skin) || paid < 0 {
                return Err("衣橱数据无效".into());
            }
            closet.balance = (closet.balance - paid).max(0);
            closet.owned[slot][usize::from(skin)] = true;
            if slot == 2 {
                let level: u8 = row.get(4).map_err(err)?;
                let form: u8 = row.get(5).map_err(err)?;
                if !(1..=3).contains(&level) || !(1..=level).contains(&form) {
                    return Err("伙伴形态无效".into());
                }
                closet.levels[usize::from(skin)] = level;
                closet.forms[usize::from(skin)] = form;
            }
            if row.get::<_, bool>(3).map_err(err)? {
                closet.style[slot] = skin;
            }
        }
        Ok(closet)
    }
    pub fn wear(
        &self,
        class_id: i64,
        player_id: i64,
        slot: usize,
        id: u8,
        buy: bool,
    ) -> Result<Closet> {
        if !valid_style(slot, id) {
            return Err("装扮编号无效".into());
        }
        let price = crate::wardrobe::price(slot, id)
            .filter(|&n| n >= 0)
            .ok_or("装扮编号无效")?;
        // Take the writer lock before checking the balance. A second window must see the
        // first purchase before it can spend any points or change the equipped skin.
        let tx =
            Transaction::new_unchecked(&self.0, TransactionBehavior::Immediate).map_err(err)?;
        let mut closet = Self::read_closet(&tx, class_id, player_id)?;
        let owns = closet.owned[slot][usize::from(id)];
        if buy {
            if owns {
                return Err("已拥有这件装扮，可直接穿戴".into());
            }
            if price > closet.balance {
                return Err("可用积分不足".into());
            }
            tx.execute(
                "INSERT INTO outfits(player_id,slot,skin,paid) VALUES(?,?,?,?)",
                (player_id, slot as i64, id, price),
            )
            .map_err(err)?;
            closet.balance -= price;
            closet.owned[slot][usize::from(id)] = true;
            if slot == 2 {
                closet.levels[usize::from(id)] = 1;
            }
        } else if !owns {
            return Err("请先兑换这件装扮".into());
        }
        Self::equip(tx, closet, player_id, slot, id)
    }
    pub fn change_form(
        &self,
        class_id: i64,
        player_id: i64,
        id: u8,
        stage: u8,
        pay: bool,
    ) -> Result<Closet> {
        if id == 0 || !valid_style(2, id) || !(1..=3).contains(&stage) {
            return Err("伙伴或形态无效".into());
        }
        let tx =
            Transaction::new_unchecked(&self.0, TransactionBehavior::Immediate).map_err(err)?;
        let mut closet = Self::read_closet(&tx, class_id, player_id)?;
        let index = usize::from(id);
        let level = closet.levels[index];
        if level == 0 {
            return Err("请先兑换这只伙伴".into());
        }
        // A stale confirmation cannot charge twice or unlock a different stage.
        let price = if pay {
            if stage <= level {
                return Err("已拥有这个形态，可免费切换".into());
            }
            if stage != level + 1 {
                return Err("请按顺序进化".into());
            }
            let cost = crate::wardrobe::evolution_cost(stage)
                .filter(|&cost| cost > 0)
                .ok_or("进化阶段无效")?;
            if cost > closet.balance {
                return Err("可用积分不足".into());
            }
            cost
        } else {
            if stage > level {
                return Err("请先进化到这个阶段".into());
            }
            0
        };
        // Store actual expenditure so later price changes cannot alter the balance.
        let unlocked = level.max(stage);
        let changed = tx
            .execute(
                "UPDATE outfits SET paid=paid+?,level=?,form=?
                 WHERE player_id=? AND slot=2 AND skin=?",
                (price, unlocked, stage, player_id, id),
            )
            .map_err(err)?;
        if changed != 1 {
            return Err("没有找到这只伙伴".into());
        }
        closet.balance -= price;
        closet.levels[index] = unlocked;
        closet.forms[index] = stage;
        Self::equip(tx, closet, player_id, 2, id)
    }
    fn equip(
        tx: Transaction<'_>,
        mut closet: Closet,
        player_id: i64,
        slot: usize,
        id: u8,
    ) -> Result<Closet> {
        tx.execute(
            "UPDATE outfits SET equipped=0 WHERE player_id=? AND slot=? AND equipped=1",
            (player_id, slot as i64),
        )
        .map_err(err)?;
        if id != 0 {
            let n = tx
                .execute(
                    "UPDATE outfits SET equipped=1 WHERE player_id=? AND slot=? AND skin=?",
                    (player_id, slot as i64, id),
                )
                .map_err(err)?;
            if n != 1 {
                return Err("没有找到这件装扮".into());
            }
        }
        closet.style[slot] = id;
        tx.commit().map_err(err)?;
        Ok(closet)
    }
    pub fn assign_team(&self, g: &Game, id: i64, team: Option<usize>) -> Result<()> {
        if team.is_some_and(|i| i >= 2) {
            return Err("请选择红队、蓝队或离队".into());
        }
        if g.players.contains(&Some(id)) {
            return Err("主将正在上场，请先换下再调整队伍".into());
        }
        // Check the persisted seats too, so an outdated roster cannot move a current captain.
        let changed = self.0.execute(
            "UPDATE players SET team=? WHERE class_id=? AND id=? AND EXISTS (
                SELECT 1 FROM matches m
                WHERE m.id=? AND m.class_id=players.class_id AND m.state IS NOT NULL
                AND NOT EXISTS(SELECT 1 FROM json_each(m.state,'$.players') seat WHERE seat.value=players.id)
            )",
            params![team.map(|t|t as i64),g.class_id,id,g.match_id],
        ).map_err(err)?;
        if changed != 1 {
            return Err("请在本班选择未上场的学生".into());
        }
        Ok(())
    }
    pub fn update_player(&self, class_id: i64, id: i64, name: &str, avatar: [u8; 8]) -> Result<()> {
        let name = valid_name(name)?;
        if avatar.iter().zip(PARTS).any(|(&v, n)| v >= n) {
            return Err("头像部件编号无效".into());
        }
        let n = self
            .0
            .execute(
                "UPDATE OR IGNORE players SET name=?,avatar=? WHERE class_id=? AND id=?",
                params![name, avatar.as_slice(), class_id, id],
            )
            .map_err(err)?;
        if n == 0 {
            return Err("昵称重复或选手不在本班".into());
        }
        Ok(())
    }
    pub fn random_name(&self, class_id: i64) -> Result<String> {
        let names: HashSet<_> = self
            .players(class_id)?
            .into_iter()
            .map(|p| p.name)
            .collect();
        let mut rng = rand::thread_rng();
        let a = [
            "墨", "竹", "星", "晴", "云", "小", "白", "青", "金", "风", "春", "晨", "松", "晓",
            "月", "雪",
        ];
        let b = [
            "侠", "鹿", "雀", "燕", "舟", "羽", "石", "狐", "鲤", "鹤", "虎", "龙", "灵", "熊",
            "鹰", "鸿",
        ];
        let base = format!(
            "{}{}",
            a.choose(&mut rng).unwrap(),
            b.choose(&mut rng).unwrap()
        );
        if !names.contains(&base) {
            return Ok(base);
        }
        let mut i = 2;
        while names.contains(&format!("{base}{i}")) {
            i += 1;
        }
        Ok(format!("{base}{i}"))
    }
    // The snapshot and the per-question ledger always commit together. Replaying a save cannot add points.
    fn write(db: &Connection, g: &Game) -> Result<()> {
        if g.players[0].is_some() && g.players[0] == g.players[1] {
            return Err("同一名学生不能同时担任两队主将".into());
        }
        for (team, seat) in g.players.iter().enumerate() {
            let Some(id) = seat else {
                continue;
            };
            let changed = db
                .execute(
                    "UPDATE players SET team=? WHERE class_id=? AND id=?",
                    (team as i64, g.class_id, id),
                )
                .map_err(err)?;
            if changed != 1 {
                return Err("选手不在当前班级".into());
            }
        }
        let json = serde_json::to_string(g).map_err(err)?;
        let n = db
            .execute(
                "UPDATE matches SET state=? WHERE id=? AND class_id=? AND state IS NOT NULL",
                params![json, g.match_id, g.class_id],
            )
            .map_err(err)?;
        if n != 1 {
            return Err("该场比赛已结束，请重新进入班级".into());
        }
        if matches!(g.mode, Mode::Campaign) {
            let word = g.question().target;
            let stage = WORDS
                .iter()
                .position(|&w| w == word)
                .ok_or("征战存档中有未知虚词")?;
            let done = g.phase == Phase::End && g.turns.len() == g.deck.len();
            // Derive progress from the current stage every time. Repeated saves are neutral,
            // and undoing the last question makes this same stage resumable again.
            db.execute(
                "INSERT INTO campaigns(class_id,game_id,cleared,checkpoint) VALUES(?,?,?,?)
                 ON CONFLICT(class_id) DO UPDATE SET game_id=excluded.game_id,
                    cleared=excluded.cleared,checkpoint=excluded.checkpoint",
                params![
                    g.class_id,
                    g.match_id,
                    (stage + usize::from(done)) as i64,
                    (!done).then_some(&json)
                ],
            )
            .map_err(err)?;
        }
        db.execute(
            "DELETE FROM answers WHERE game_id=? AND seq>=?",
            (g.match_id, g.turns.len() as i64),
        )
        .map_err(err)?;
        let mut insert = db
            .prepare(
                "INSERT INTO answers(game_id,seq,question,red,blue,team,choice,selected,delta,played)
                 VALUES(?,?,?,?,?,?,?,?,?,(SELECT coalesce(max(played),0)+1 FROM answers))
                 ON CONFLICT(game_id,seq) DO UPDATE SET
                    question=excluded.question,red=excluded.red,blue=excluded.blue,team=excluded.team,
                    choice=excluded.choice,selected=excluded.selected,delta=excluded.delta,played=excluded.played
                 WHERE answers.question<>excluded.question OR answers.red IS NOT excluded.red
                    OR answers.blue IS NOT excluded.blue OR answers.team IS NOT excluded.team
                    OR answers.choice IS NOT excluded.choice OR answers.delta<>excluded.delta",
            )
            .map_err(err)?;
        for (seq, t) in g.turns.iter().enumerate() {
            let selected = t.choice.map(|c| g.label_at(seq, c));
            insert
                .execute(params![
                    g.match_id,
                    seq as i64,
                    g.deck[seq] as i64,
                    t.players[0],
                    t.players[1],
                    t.team.map(|x| x as i64),
                    t.choice.map(|x| x as i64),
                    selected,
                    t.delta
                ])
                .map_err(err)?;
        }
        Ok(())
    }
    pub fn save(&self, g: &mut Game) -> Result<()> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        Self::write(&tx, g)?;
        tx.commit().map_err(err)
    }
    pub fn ranks(&self, g: &Game, cumulative: bool) -> Result<Vec<Rank>> {
        let mut stmt = self
            .0
            .prepare(
                "SELECT p.id,p.name,p.avatar,p.team,coalesce(w.skin,0),coalesce(c.skin,0),coalesce(s.skin,0),coalesce(s.form,1),
                   sum(a.delta>0),count(*),sum(a.delta) AS score
            FROM matches m JOIN answers a ON a.game_id=m.id
            JOIN players p ON p.id=CASE a.team WHEN 0 THEN a.red WHEN 1 THEN a.blue END
            LEFT JOIN outfits w ON w.player_id=p.id AND w.slot=0 AND w.equipped=1
            LEFT JOIN outfits c ON c.player_id=p.id AND c.slot=1 AND c.equipped=1
            LEFT JOIN outfits s ON s.player_id=p.id AND s.slot=2 AND s.equipped=1
            WHERE m.class_id=? AND p.class_id=m.class_id AND (? OR m.id=?)
            GROUP BY p.id ORDER BY score DESC,p.name",
            )
            .map_err(err)?;
        let mut ranks: Vec<Rank> = stmt
            .query_map((g.class_id, cumulative, g.match_id), |r| {
                Ok(Rank {
                    player: read_player(r)?,
                    correct: r.get::<_, i64>(8)? as usize,
                    total: r.get::<_, i64>(9)? as usize,
                    score: r.get(10)?,
                    rank: 0,
                })
            })
            .map_err(err)?
            .collect::<rusqlite::Result<_>>()
            .map_err(err)?;
        for i in 0..ranks.len() {
            ranks[i].rank = if i > 0 && ranks[i].score == ranks[i - 1].score {
                ranks[i - 1].rank
            } else {
                i + 1
            };
        }
        Ok(ranks)
    }
    pub fn delete_player(&self, g: &mut Game, id: i64) -> Result<()> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        let n = tx
            .execute(
                "DELETE FROM players WHERE class_id=? AND id=?",
                (g.class_id, id),
            )
            .map_err(err)?;
        if n == 0 {
            return Err("找不到该选手".into());
        }
        let mut next = g.clone();
        forget_player(&mut next, id);
        if !matches!(next.mode, Mode::Campaign)
            && let Some(mut suspended) = self.campaign_checkpoint(g.class_id)?
        {
            forget_player(&mut suspended, id);
            tx.execute(
                "UPDATE campaigns SET checkpoint=? WHERE class_id=?",
                (serde_json::to_string(&suspended).map_err(err)?, g.class_id),
            )
            .map_err(err)?;
        }
        Self::write(&tx, &next)?;
        tx.commit().map_err(err)?;
        *g = next;
        Ok(())
    }
    pub fn clear(&self, g: &mut Game) -> Result<()> {
        let tx = self.0.unchecked_transaction().map_err(err)?;
        tx.execute("DELETE FROM matches WHERE class_id=?", [g.class_id])
            .map_err(err)?;
        tx.execute("DELETE FROM players WHERE class_id=?", [g.class_id])
            .map_err(err)?;
        let next = Self::initial(&tx, g.class_id)?;
        tx.commit().map_err(err)?;
        *g = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn team_of(db: &Store, class: i64, id: i64) -> Result<Option<usize>> {
        Ok(db
            .players(class)?
            .into_iter()
            .find(|p| p.id == id)
            .unwrap()
            .team)
    }

    fn earn(db: &Store, g: &mut Game, correct: usize) -> Result<()> {
        db.restart(g, 60)?;
        for _ in 0..correct {
            right(g, 0);
            assert!(g.next());
        }
        db.save(g)
    }

    #[test]
    fn all_companions_are_independent_purchases_and_clear_with_the_player() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let player = db.add_player(class, "青禾", random_avatar())?.id;
        g.seat(0, Some(player));
        earn(&db, &mut g, 60)?;
        earn(&db, &mut g, 3)?;
        let mut balance = 630;
        for (index, cost) in [10, 20, 30, 40, 50, 60, 80, 100, 60, 60, 60, 60]
            .into_iter()
            .enumerate()
        {
            let id = (index + 1) as u8;
            assert!(db.wear(class, player, 2, id, false).is_err());
            let now = db.wear(class, player, 2, id, true)?;
            balance -= cost;
            assert_eq!(now.balance, balance);
            assert_eq!(now.style, [0, 0, id]);
            assert!(now.owned[2][index + 1]);
            assert!(db.wear(class, player, 2, id, true).is_err());
        }
        assert_eq!(db.closet(class, player)?.balance, 0);
        assert_eq!(db.players(class)?[0].style, [0, 0, 12]);
        let ranks = db.ranks(&g, true)?;
        assert_eq!(
            (ranks[0].player.style, ranks[0].score, ranks[0].total),
            ([0, 0, 12], 630, 63)
        );
        assert_eq!(db.wear(class, player, 2, 0, false)?.style, [0, 0, 0]);
        assert_eq!(db.wear(class, player, 2, 9, false)?.style, [0, 0, 9]);
        db.delete_player(&mut g, player)?;
        assert_eq!(
            db.0.query_row("SELECT count(*) FROM outfits", [], |r| r.get::<_, i64>(0))
                .map_err(err)?,
            0
        );
        Ok(())
    }

    #[test]
    fn all_companions_remember_their_own_unlocked_and_selected_forms() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let p = db.add_player(class, "星澜", random_avatar())?.id;
        g.seat(0, Some(p));
        for _ in 0..3 {
            earn(&db, &mut g, 60)?;
        }
        let mut balance = 1800;
        for id in 1..=12 {
            let i = id as usize;
            let first = db.wear(class, p, 2, id, true)?;
            balance -= crate::wardrobe::price(2, id).unwrap();
            assert_eq!(
                (first.levels[i], first.forms[i], first.balance),
                (1, 1, balance)
            );
            for (stage, cost) in [(2, 30), (3, 60)] {
                let next = db.change_form(class, p, id, stage, true)?;
                balance -= cost;
                assert_eq!(
                    (next.levels[i], next.forms[i], next.balance),
                    (stage, stage, balance)
                );
                assert_eq!(next.style, [0, 0, id]);
                assert!(db.change_form(class, p, id, stage, true).is_err());
                let previous = db.change_form(class, p, id, 1, false)?;
                assert_eq!(
                    (previous.levels[i], previous.forms[i], previous.balance),
                    (stage, 1, balance)
                );
            }
            db.change_form(class, p, id, id % 3 + 1, false)?;
        }
        assert_eq!(balance, 90);
        db.wear(class, p, 2, 0, false)?;
        assert_eq!(db.players(class)?[0].form, 1);
        for id in 1..=12 {
            let now = db.wear(class, p, 2, id, false)?;
            assert_eq!(now.balance, balance);
            assert_eq!(now.levels[id as usize], 3);
            assert_eq!(db.players(class)?[0].form, id % 3 + 1);
            let rank = &db.ranks(&g, true)?[0];
            assert_eq!(
                (rank.player.style, rank.player.form),
                ([0, 0, id], id % 3 + 1)
            );
            assert_eq!((rank.score, rank.correct, rank.total), (1800, 180, 180));
        }
        assert_eq!(db.ranks(&g, false)?[0].score, 600);
        db.clear(&mut g)?;
        assert!(db.closet(class, p).is_err());
        assert_eq!(
            db.0.query_row("SELECT count(*) FROM outfits", [], |r| r.get::<_, i64>(0))
                .map_err(err)?,
            0
        );
        Ok(())
    }

    #[test]
    fn evolution_rejects_invalid_requests_and_rolls_back_if_equipping_fails() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let p = db.add_player(class, "小满", random_avatar())?.id;
        let other = db.add_player(class, "清泉", random_avatar())?.id;
        g.seat(0, Some(p));
        earn(&db, &mut g, 6)?;
        db.wear(class, p, 2, 1, true)?;
        db.wear(class, p, 2, 2, true)?;
        for (id, stage, pay) in [
            (0, 1, false),
            (13, 2, true),
            (255, 255, true),
            (1, 0, false),
            (1, 4, true),
            (1, 1, true),
            (1, 2, false),
            (1, 3, true),
            (1, 3, false),
            (3, 2, true),
            (3, 1, false),
        ] {
            assert!(db.change_form(class, p, id, stage, pay).is_err());
        }
        assert!(db.change_form(class, other, 1, 1, false).is_err());
        assert!(db.change_form(class + 1, p, 1, 2, true).is_err());
        db.0.execute_batch(
            "CREATE TRIGGER fail_equip BEFORE UPDATE OF equipped ON outfits
             WHEN NEW.equipped=1 BEGIN SELECT RAISE(ABORT, 'cannot equip'); END;",
        )
        .map_err(err)?;
        assert!(db.change_form(class, p, 1, 2, true).is_err());
        let unchanged = db.closet(class, p)?;
        assert_eq!(
            (unchanged.style, unchanged.balance, unchanged.levels[1]),
            ([0, 0, 2], 30, 1)
        );
        db.0.execute_batch("DROP TRIGGER fail_equip").map_err(err)?;
        let awakened = db.change_form(class, p, 1, 2, true)?;
        assert_eq!((awakened.style, awakened.balance), ([0, 0, 1], 0));
        assert!(db.change_form(class, p, 1, 3, true).is_err());
        assert!(db.change_form(class, p, 2, 2, true).is_err());
        assert!(g.undo());
        db.save(&mut g)?;
        let after = db.change_form(class, p, 1, 1, false)?;
        assert_eq!((after.balance, after.forms[1], after.levels[1]), (0, 1, 2));
        assert_eq!(db.change_form(class, p, 1, 2, false)?.balance, 0);
        assert_eq!(db.ranks(&g, true)?[0].score, 50);
        Ok(())
    }

    #[test]
    fn v031_upgrade_and_reopen_do_not_rebill_or_rebind() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-forms-{}.db", rand::random::<u64>()));
        let (class, p) = {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            let class = g.class_id;
            let p = db.add_player(class, "小满", random_avatar())?.id;
            g.seat(0, Some(p));
            earn(&db, &mut g, 16)?;
            db.wear(class, p, 1, 9, true)?;
            db.wear(class, p, 2, 12, true)?;
            db.0.execute_batch(
                "ALTER TABLE outfits DROP COLUMN form;
                 ALTER TABLE outfits DROP COLUMN level;
                 PRAGMA user_version=301;",
            )
            .map_err(err)?;
            (class, p)
        };
        {
            let db = Store::open(&path)?;
            let second = Store::open(&path)?;
            let old = db.closet(class, p)?;
            assert_eq!(
                (old.balance, old.style, old.levels[12], old.forms[12]),
                (90, [0, 9, 12], 1, 1)
            );
            assert_eq!(old.levels[1], 0);
            assert_eq!(db.change_form(class, p, 12, 2, true)?.balance, 60);
            assert!(second.change_form(class, p, 12, 2, true).is_err());
            assert_eq!(second.change_form(class, p, 12, 3, true)?.balance, 0);
            db.change_form(class, p, 12, 2, false)?;
            db.wear(class, p, 2, 0, false)?;
        }
        {
            let db = Store::open(&path)?;
            let now = db.closet(class, p)?;
            assert_eq!(
                (now.balance, now.style, now.levels[12], now.forms[12]),
                (0, [0, 9, 0], 3, 2)
            );
            assert_eq!(db.change_form(class, p, 12, 3, false)?.style, [0, 9, 12]);
            let mut g = db.load()?;
            assert_eq!(db.ranks(&g, true)?[0].score, 160);
            db.delete_player(&mut g, p)?;
            assert!(db.change_form(class, p, 12, 3, false).is_err());
            assert_eq!(
                db.0.query_row("SELECT count(*) FROM outfits", [], |r| r.get::<_, i64>(0))
                    .map_err(err)?,
                0
            );
        }
        std::fs::remove_file(path).map_err(err)
    }

    const LEGACY_OUTFITS:&str="
        PRAGMA user_version=0;
        DROP TABLE outfits;
        CREATE TABLE outfits(
            player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE,
            slot INTEGER NOT NULL CHECK(slot IN (0,1)),
            skin INTEGER NOT NULL CHECK((slot=0 AND skin BETWEEN 1 AND 8) OR (slot=1 AND skin BETWEEN 1 AND 16)),
            paid INTEGER NOT NULL CHECK(paid>=0),
            equipped INTEGER NOT NULL DEFAULT 0 CHECK(equipped IN (0,1)),
            PRIMARY KEY(player_id,slot,skin));
        CREATE UNIQUE INDEX equipped_slot ON outfits(player_id,slot) WHERE equipped=1;";

    #[test]
    fn old_fairy_outfits_grant_companions_once_across_all_classes() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-gifts-{}.db", rand::random::<u64>()));
        let (first, second, a, b) = {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            let mut h = db.create_class("另班")?;
            let a = db.add_player(g.class_id, "甲", random_avatar())?.id;
            let b = db.add_player(h.class_id, "乙", random_avatar())?.id;
            g.seat(0, Some(a));
            h.seat(0, Some(b));
            earn(&db, &mut g, 60)?;
            earn(&db, &mut h, 12)?;
            db.0.execute_batch(LEGACY_OUTFITS).map_err(err)?;
            for (i, cost) in [10, 20, 30, 40, 50, 60, 80, 100].into_iter().enumerate() {
                db.0.execute(
                    "INSERT INTO outfits VALUES(?,1,?,?,?)",
                    (a, 9 + i as i64, cost, i == 2),
                )
                .map_err(err)?;
            }
            db.0.execute(
                "INSERT INTO outfits VALUES(?,0,1,10,1),(?,1,16,100,0),(?,1,1,10,1)",
                (a, b, b),
            )
            .map_err(err)?;
            (g.class_id, h.class_id, a, b)
        };
        {
            let db = Store::open(&path)?;
            let mut closet = db.closet(first, a)?;
            assert_eq!((closet.balance, closet.style), (200, [1, 11, 3]));
            assert_eq!(&closet.levels[1..=8], &[1; 8]);
            assert_eq!(closet.forms, [1; 13]);
            assert!(closet.owned[2][1..=8].iter().all(|&yes| yes));
            assert!(!closet.owned[2][9..].iter().any(|&yes| yes));
            assert!(db.wear(first, a, 2, 3, true).is_err());
            assert!(db.wear(second, a, 2, 3, false).is_err());
            let rank = &db.ranks(&db.switch(first)?, true)?[0];
            assert_eq!(
                (rank.score, rank.total, rank.player.style),
                (600, 60, [1, 11, 3])
            );
            let other = db.closet(second, b)?;
            assert_eq!((other.balance, other.style), (10, [0, 1, 0]));
            assert!(other.owned[2][8]);
            assert!(!other.owned[2][1]);
            let gifts: i64 =
                db.0.query_row(
                    "SELECT count(*) FROM outfits WHERE slot=2 AND paid=0",
                    [],
                    |r| r.get(0),
                )
                .map_err(err)?;
            assert_eq!(gifts, 9);
            db.wear(first, a, 2, 0, false)?;
            closet = db.wear(first, a, 1, 9, false)?;
            assert_eq!(closet.style, [1, 9, 0]);
            let newly_bought = db.wear(second, b, 1, 9, true)?;
            assert_eq!(newly_bought.style, [0, 9, 0]);
            assert!(!newly_bought.owned[2][1]);
        }
        {
            let db = Store::open(&path)?;
            assert_eq!(db.closet(first, a)?.style, [1, 9, 0]);
            assert!(!db.closet(second, b)?.owned[2][1]);
            assert_eq!(db.wear(first, a, 2, 3, false)?.balance, 200);
            assert_eq!(db.wear(first, a, 1, 0, false)?.style, [1, 0, 3]);
            assert_eq!(db.wear(first, a, 2, 12, true)?.balance, 140);
            assert_eq!(db.wear(first, a, 1, 16, false)?.style, [1, 16, 12]);
        }
        {
            let db = Store::open(&path)?;
            assert_eq!(db.players(first)?[0].style, [1, 16, 12]);
            assert_eq!(db.closet(first, a)?.balance, 140);
            assert_eq!(db.change_form(first, a, 3, 2, true)?.balance, 110);
            assert_eq!(db.players(first)?[0].form, 2);
            let mut g = db.switch(first)?;
            db.clear(&mut g)?;
            assert!(db.closet(first, a).is_err());
            let other = db.closet(second, b)?;
            assert!(other.owned[2][8]);
            assert!(!other.owned[2][1]);
            assert_eq!(other.balance, 0);
            assert_eq!(db.ranks(&db.switch(second)?, true)?[0].score, 120);
            assert_eq!(
                db.0.query_row("SELECT count(*) FROM outfits WHERE slot=2", [], |r| r
                    .get::<_, i64>(0))
                    .map_err(err)?,
                1
            );
        }
        std::fs::remove_file(path).map_err(err)
    }

    #[test]
    fn failed_outfit_migration_leaves_the_old_table_and_version_intact() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-rollback-{}.db", rand::random::<u64>()));
        {
            let db = Store::open(&path)?;
            let g = db.load()?;
            let id = db.add_player(g.class_id, "甲", random_avatar())?.id;
            db.0.execute_batch(LEGACY_OUTFITS).map_err(err)?;
            // An orphaned record must make the migration roll back, never lose the inventory.
            db.0.execute_batch("PRAGMA foreign_keys=OFF;")
                .map_err(err)?;
            db.0.execute(
                "INSERT INTO outfits VALUES(?,1,9,10,1),(-1,1,10,20,1)",
                [id],
            )
            .map_err(err)?;
        }
        assert!(Store::open(&path).is_err());
        {
            let db = Connection::open(&path).map_err(err)?;
            assert_eq!(
                db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .map_err(err)?,
                0
            );
            assert_eq!(
                db.query_row("SELECT count(*) FROM outfits", [], |r| r.get::<_, i64>(0))
                    .map_err(err)?,
                2
            );
            assert_eq!(
                db.query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name='outfits_v030'",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .map_err(err)?,
                0
            );
        }
        std::fs::remove_file(path).map_err(err)
    }

    #[test]
    fn two_outfit_slots_do_not_change_points_or_award_an_opponent_credit() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let red = db.add_player(class, "甲", random_avatar())?;
        let blue = db.add_player(class, "乙", random_avatar())?;
        assert_eq!(red.style, [0, 0, 0]);
        g.seat(0, Some(red.id));
        g.seat(1, Some(blue.id));
        for _ in 0..4 {
            right(&mut g, 0);
            assert!(g.next());
        }
        db.save(&mut g)?;
        let initial = db.closet(class, red.id)?;
        assert!(initial.owned.iter().all(|items| items[0]));
        assert_eq!(initial.balance, 40);
        assert_eq!(db.closet(class, blue.id)?.balance, 0);
        assert!(db.wear(class, blue.id, 0, 1, true).is_err());
        assert!(db.wear(class, red.id, 0, 1, false).is_err());
        assert!(db.wear(class, red.id, 1, 0, true).is_err());
        assert!(db.wear(class, red.id, 3, 1, true).is_err());
        assert!(db.wear(class, red.id, 2, 0, true).is_err());
        assert!(db.wear(class, red.id, 0, 9, true).is_err());
        assert!(db.wear(class, red.id, usize::MAX, u8::MAX, false).is_err());
        assert_eq!(db.wear(class, red.id, 0, 1, true)?.balance, 30);
        assert!(db.wear(class, red.id, 0, 1, true).is_err());
        let both = db.wear(class, red.id, 1, 1, true)?;
        assert_eq!((both.balance, both.style), (20, [1, 1, 0]));
        let upgraded = db.wear(class, red.id, 0, 2, true)?;
        assert_eq!((upgraded.balance, upgraded.style), (0, [2, 1, 0]));
        assert!(upgraded.owned[0][1]);
        assert!(db.wear(class, red.id, 1, 2, true).is_err());
        assert_eq!(
            db.players(class)?
                .into_iter()
                .find(|p| p.id == red.id)
                .unwrap()
                .style,
            [2, 1, 0]
        );
        for cumulative in [false, true] {
            let ranks = db.ranks(&g, cumulative)?;
            assert_eq!(ranks.len(), 1);
            assert_eq!(ranks[0].player.style, [2, 1, 0]);
            assert_eq!(
                (ranks[0].score, ranks[0].correct, ranks[0].total),
                (40, 4, 4)
            );
        }
        assert_eq!(db.load()?.score, [40, 0]);
        assert_eq!(db.wear(class, red.id, 0, 1, false)?.style, [1, 1, 0]);
        assert_eq!(db.wear(class, red.id, 1, 0, false)?.style, [1, 0, 0]);
        assert_eq!(db.wear(class, red.id, 0, 0, false)?.style, [0, 0, 0]);
        assert_eq!(db.closet(class, red.id)?.balance, 0);
        Ok(())
    }

    #[test]
    fn fairy_costumes_have_independent_ownership_and_slot_specific_limits() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let player = db.add_player(class, "晴羽", random_avatar())?.id;
        g.seat(0, Some(player));
        db.restart(&mut g, 60)?;
        for _ in 0..49 {
            right(&mut g, 0);
            assert!(g.next());
        }
        db.save(&mut g)?;
        for (slot, skin) in [(0, 9), (0, 16), (1, 17), (2, 13), (2, 16), (3, 1)] {
            assert!(db.wear(class, player, slot, skin, true).is_err());
            assert!(db.wear(class, player, slot, skin, false).is_err());
            assert!(
                db.0.execute(
                    "INSERT INTO outfits(player_id,slot,skin,paid) VALUES(?,?,?,10)",
                    (player, slot as i64, skin)
                )
                .is_err()
            );
        }
        let mut funds = db.wear(class, player, 0, 8, true)?.balance;
        assert_eq!(funds, 390);
        for id in 9..=16u8 {
            let cost = crate::wardrobe::price(1, id - 8).unwrap();
            assert_eq!(crate::wardrobe::price(1, id), Some(cost));
            let now = db.wear(class, player, 1, id, true)?;
            funds -= cost;
            assert_eq!(now.balance, funds);
            assert_eq!(now.style, [8, id, 0]);
            assert!(now.owned[1][usize::from(id)]);
            assert!(!now.owned[1][usize::from(id - 8)]);
            assert!(!now.owned[0][usize::from(id)]);
        }
        let owned = db.closet(class, player)?;
        assert_eq!(owned.balance, 0);
        assert!(owned.owned[1][9..=16].iter().all(|&v| v));
        assert!(!owned.owned[2][1..].iter().any(|&v| v));
        assert_eq!(db.players(class)?[0].style, [8, 16, 0]);
        assert_eq!(db.ranks(&g, true)?[0].player.style, [8, 16, 0]);
        assert_eq!(db.wear(class, player, 1, 0, false)?.style, [8, 0, 0]);
        assert_eq!(db.wear(class, player, 1, 9, false)?.style, [8, 9, 0]);
        assert_eq!(db.ranks(&g, true)?[0].score, 490);
        Ok(())
    }

    #[test]
    fn purchases_survive_undo_and_penalties_until_points_are_earned_back() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let id = db.add_player(class, "甲", random_avatar())?.id;
        g.seat(1, Some(id));
        right(&mut g, 1);
        db.save(&mut g)?;
        db.wear(class, id, 1, 1, true)?;
        assert!(g.undo());
        db.save(&mut g)?;
        assert!(db.ranks(&g, true)?.is_empty());
        let after = db.closet(class, id)?;
        assert!(after.owned[1][1]);
        assert_eq!((after.balance, after.style), (0, [0, 1, 0]));
        wrong(&mut g, 1);
        db.save(&mut g)?;
        assert_eq!(db.closet(class, id)?.balance, 0);
        db.start(&mut g, Mode::Campaign, 0)?;
        for expected in [0, 5, 15] {
            right(&mut g, 1);
            db.save(&mut g)?;
            assert_eq!(db.closet(class, id)?.balance, expected);
            assert!(g.next());
        }
        assert_eq!(db.wear(class, id, 0, 1, true)?.balance, 5);
        assert_eq!(db.ranks(&g, true)?[0].score, 25);
        assert_eq!(db.ranks(&g, false)?[0].score, 30);
        Ok(())
    }

    #[test]
    fn outfit_upgrade_reopen_competing_windows_class_isolation_and_id_reuse() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-outfits-{}.db", rand::random::<u64>()));
        let (class, id) = {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            let id = db.add_player(g.class_id, "甲", random_avatar())?.id;
            g.seat(0, Some(id));
            right(&mut g, 0);
            db.save(&mut g)?;
            db.0.execute("DROP TABLE outfits", []).map_err(err)?;
            (g.class_id, id)
        };
        {
            let db = Store::open(&path)?;
            let other_window = Store::open(&path)?;
            assert_eq!(other_window.closet(class, id)?.balance, 10);
            assert_eq!(db.wear(class, id, 0, 1, true)?.balance, 0);
            assert!(other_window.wear(class, id, 0, 1, true).is_err());
            assert!(other_window.wear(class, id, 1, 1, true).is_err());
            assert_eq!(other_window.closet(class, id)?.style, [1, 0, 0]);
        }
        {
            let db = Store::open(&path)?;
            let other = db.create_class("二班")?;
            assert!(db.closet(other.class_id, id).is_err());
            assert!(db.wear(other.class_id, id, 0, 0, false).is_err());
            assert!(db.wear(other.class_id, id, 1, 1, true).is_err());
            let mut g = db.switch(class)?;
            assert_eq!(db.ranks(&g, true)?[0].player.style, [1, 0, 0]);
            db.delete_player(&mut g, id)?;
            assert!(db.closet(class, id).is_err());
            db.0.execute(
                "INSERT INTO players(id,class_id,name,avatar) VALUES(?,?,'新人',zeroblob(8))",
                (id, class),
            )
            .map_err(err)?;
            let replacement = db.closet(class, id)?;
            assert!(!replacement.owned[0][1]);
            assert_eq!((replacement.balance, replacement.style), (0, [0, 0, 0]));
            db.restart(&mut g, 9)?;
            g.seat(1, Some(id));
            right(&mut g, 1);
            db.save(&mut g)?;
            db.wear(class, id, 1, 1, true)?;
            db.clear(&mut g)?;
            assert!(db.closet(class, id).is_err());
            assert_eq!(
                db.0.query_row("SELECT count(*) FROM outfits", [], |r| r.get::<_, i64>(0))
                    .map_err(err)?,
                0
            );
        }
        std::fs::remove_file(path).map_err(err)
    }

    #[test]
    fn teams_follow_seats_while_bench_changes_preserve_scores() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let red = db.add_player(class, "甲", random_avatar())?;
        let blue = db.add_player(class, "乙", random_avatar())?;
        let sub = db.add_player(class, "丙", random_avatar())?;
        assert_eq!(red.team, None);
        assert_eq!(team_of(&db, class, red.id)?, None);
        assert!(db.assign_team(&g, sub.id, Some(2)).is_err());
        db.assign_team(&g, sub.id, Some(1))?;
        assert_eq!(team_of(&db, class, sub.id)?, Some(1));
        let stale = g.clone();
        g.seat(0, Some(red.id));
        g.seat(1, Some(blue.id));
        assert!(db.assign_team(&g, red.id, None).is_err());
        right(&mut g, 0);
        g.next();
        right(&mut g, 1);
        db.save(&mut g)?;
        assert!(db.assign_team(&stale, blue.id, None).is_err());
        assert_eq!(team_of(&db, class, red.id)?, Some(0));
        assert_eq!(team_of(&db, class, blue.id)?, Some(1));
        assert!(g.seat(0, Some(sub.id)));
        db.save(&mut g)?;
        assert_eq!(team_of(&db, class, red.id)?, Some(0));
        assert_eq!(team_of(&db, class, sub.id)?, Some(0));
        db.assign_team(&g, red.id, Some(1))?;
        for cumulative in [false, true] {
            let ranks = db.ranks(&g, cumulative)?;
            assert_eq!(ranks.len(), 2);
            assert!(ranks.iter().all(|r| r.player.team == Some(1)
                && r.score == 10
                && r.rank == 1
                && r.total == 1
                && r.correct == 1));
            assert!(ranks[0].player.name < ranks[1].player.name);
        }
        db.assign_team(&g, red.id, None)?;
        db.start(&mut g, Mode::Campaign, 0)?;
        assert!(db.ranks(&g, false)?.is_empty());
        assert_eq!(db.ranks(&g, true)?.len(), 2);
        assert_eq!(team_of(&db, class, red.id)?, None);
        assert!(g.seat(0, Some(blue.id)));
        db.save(&mut g)?;
        assert_eq!(team_of(&db, class, blue.id)?, Some(0));
        assert_eq!(team_of(&db, class, sub.id)?, Some(1));
        db.delete_player(&mut g, sub.id)?;
        assert_eq!(g.players, [Some(blue.id), None]);
        assert_eq!(db.ranks(&g, true)?.len(), 2);
        let other = db.create_class("另班")?;
        let outsider = db.add_player(other.class_id, "甲", random_avatar())?;
        assert!(db.assign_team(&other, red.id, Some(0)).is_err());
        assert!(db.assign_team(&g, outsider.id, Some(1)).is_err());
        assert_eq!(team_of(&db, other.class_id, outsider.id)?, None);
        assert!(db.ranks(&other, true)?.is_empty());
        g = db.switch(class)?;
        assert_eq!(db.ranks(&g, true)?.len(), 2);
        assert_eq!(team_of(&db, class, red.id)?, None);
        Ok(())
    }

    #[test]
    fn old_teams_migrate_once_from_both_seats_and_live_lineups() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-teams-{}.db", rand::random::<u64>()));
        let (class, a, b, c, d, other, other_id) = {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            let class = g.class_id;
            let a = db.add_player(class, "甲", random_avatar())?.id;
            let b = db.add_player(class, "乙", random_avatar())?.id;
            let c = db.add_player(class, "丙", random_avatar())?.id;
            let d = db.add_player(class, "丁", random_avatar())?.id;
            g.seat(0, Some(a));
            g.seat(1, Some(b));
            db.start(&mut g, Mode::Campaign, 0)?;
            right(&mut g, 0);
            g.next();
            db.start(&mut g, Mode::Mixed, 9)?;
            g.skip();
            g.next();
            db.start(&mut g, Mode::Campaign, 0)?;
            // A later skipped question in an earlier match supersedes both earlier seats.
            g.seat(0, Some(b));
            g.skip();
            g.next();
            // Only the live snapshot knows a returned to red and c became blue.
            g.seat(1, Some(c));
            g.seat(0, Some(a));
            db.save(&mut g)?;
            let mut other = db.create_class("另班")?;
            let other_id = db.add_player(other.class_id, "甲", random_avatar())?.id;
            other.seat(1, Some(other_id));
            db.save(&mut other)?;
            db.0.execute("ALTER TABLE players DROP COLUMN team", [])
                .map_err(err)?;
            (class, a, b, c, d, other.class_id, other_id)
        };
        {
            let db = Store::open(&path)?;
            assert_eq!(team_of(&db, class, a)?, Some(0));
            assert_eq!(team_of(&db, class, b)?, Some(0));
            assert_eq!(team_of(&db, class, c)?, Some(1));
            assert_eq!(team_of(&db, class, d)?, None);
            assert_eq!(team_of(&db, other, other_id)?, Some(1));
            let g = db.switch(class)?;
            let ranks = db.ranks(&g, true)?;
            assert_eq!(ranks.len(), 1);
            assert_eq!((ranks[0].player.id, ranks[0].score), (a, 10));
            db.assign_team(&g, b, None)?;
            db.assign_team(&g, d, Some(1))?;
        }
        {
            let db = Store::open(&path)?;
            assert_eq!(team_of(&db, class, b)?, None);
            assert_eq!(team_of(&db, class, d)?, Some(1));
        }
        std::fs::remove_file(path).map_err(err)
    }

    #[test]
    fn interrupted_forge_can_resume_and_undo_without_double_points() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-test-{}.db", rand::random::<u64>()));
        let (id, opts, roll) = {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            assert_eq!(g.players, [None, None]);
            assert!(db.ranks(&g, true)?.is_empty());
            let id = db.add_player(g.class_id, "青山", random_avatar())?.id;
            assert!(g.seat(0, Some(id)));
            assert!(g.answer(0, g.correct()));
            db.save(&mut g)?;
            db.save(&mut g)?;
            (id, g.options(), g.roll)
        };
        {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            assert_eq!(g.options(), opts);
            assert_eq!(g.roll, roll);
            assert_eq!(g.phase, Phase::Forge);
            assert_eq!(g.players, [Some(id), None]);
            assert_eq!(db.ranks(&g, true)?[0].score, 10);
            assert!(g.undo());
            db.save(&mut g)?;
            assert!(db.ranks(&g, true)?.is_empty());
            assert_eq!(g.score, [0, 0]);
        }
        std::fs::remove_file(path).map_err(err)
    }

    #[test]
    fn class_isolation_ranking_swaps_review_and_deletion() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let first = g.class_id;
        let a = db.add_player(first, "甲", random_avatar())?;
        let b = db.add_player(first, "乙", random_avatar())?;
        assert!(db.add_player(first, " 乙 ", random_avatar()).is_err());
        assert!(
            db.update_player(first, b.id, "甲", random_avatar())
                .is_err()
        );
        db.update_player(first, b.id, "丙", random_avatar())?;
        g.seat(0, Some(a.id));
        g.seat(1, Some(b.id));
        for _ in 0..2 {
            assert!(g.answer(0, g.correct()));
            g.forge(g.roll);
            g.next();
            g.seat(0, g.players[1]);
        }
        g.skip();
        g.next();
        db.save(&mut g)?;
        let tied = db.ranks(&g, false)?;
        assert_eq!(tied.len(), 2);
        assert!(
            tied.iter()
                .all(|r| r.rank == 1 && r.total == 1 && r.correct == 1 && r.score == 10)
        );
        let miss = g.wrong.clone();
        db.restart(&mut g, 0)?;
        assert_eq!(g.deck, miss);
        assert!(db.ranks(&g, false)?.is_empty());
        assert_eq!(db.ranks(&g, true)?.len(), 2);
        assert!(g.answer(1, (g.correct() + 1) % 4));
        db.save(&mut g)?;
        assert_eq!(db.ranks(&g, false)?[0].score, -5);
        assert_eq!(db.ranks(&g, true)?[1].score, 5);
        let other = db.create_class("第二班")?;
        assert_eq!(db.classes()?.len(), 2);
        let p = db.add_player(other.class_id, "甲", random_avatar())?;
        assert!(db.ranks(&other, true)?.is_empty());
        assert_eq!(db.load()?.class_id, other.class_id);
        let mut resumed = db.switch(first)?;
        assert_eq!(resumed.phase, Phase::Battle);
        assert!(db.delete_player(&mut resumed, p.id).is_err());
        db.delete_player(&mut resumed, b.id)?;
        assert_eq!(db.load()?.players, [Some(a.id), None]);
        assert_eq!(db.ranks(&resumed, true)?.len(), 1);
        assert_eq!(resumed.score, [0, -5]);
        db.clear(&mut resumed)?;
        assert!(db.players(first)?.is_empty());
        assert_eq!(db.players(other.class_id)?.len(), 1);
        assert!(db.ranks(&resumed, true)?.is_empty());
        assert_eq!(resumed.players, [None; 2]);
        Ok(())
    }

    #[test]
    fn mixed_rounds_and_word_limits_respect_the_question_pool() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        for count in [9, 15, 30, 60] {
            for mode in [Mode::Classic, Mode::Mixed] {
                db.start(&mut g, mode, count)?;
                assert_eq!(g.deck.len(), count.min(pool().len()));
                assert_eq!(g.deck.iter().collect::<HashSet<_>>().len(), g.deck.len());
                assert!(g.deck.iter().all(|id| pool().contains(id)));
                if matches!(mode, Mode::Mixed) {
                    let words = g
                        .deck
                        .iter()
                        .take(WORDS.len())
                        .map(|&id| bank()[id].target)
                        .collect::<HashSet<_>>();
                    assert_eq!(words.len(), count.min(WORDS.len()));
                }
            }
        }
        for (i, &word) in WORDS.iter().enumerate() {
            db.start(&mut g, Mode::Word(i), 60)?;
            assert_eq!(g.deck.len(), word_deck(i)?.len().min(60));
            assert!(g.deck.iter().all(|&id| bank()[id].target == word));
            db.start(&mut g, Mode::Word(i), 0)?;
            assert_eq!(g.deck.len(), word_deck(i)?.len());
        }
        let id = g.match_id;
        assert!(db.start(&mut g, Mode::Word(WORDS.len()), 9).is_err());
        assert_eq!(db.load()?.match_id, id);
        Ok(())
    }

    fn wrong(g: &mut Game, team: usize) {
        assert!(g.answer(team, (g.correct() + 1) % 4));
    }
    fn right(g: &mut Game, team: usize) {
        assert!(g.answer(team, g.correct()));
        assert!(g.forge(1));
    }

    #[test]
    fn old_locked_card_credits_only_the_first_submitter_after_resume() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let red = db.add_player(g.class_id, "甲", random_avatar())?;
        let blue = db.add_player(g.class_id, "乙", random_avatar())?;
        g.seat(0, Some(red.id));
        g.seat(1, Some(blue.id));
        let mut old = serde_json::to_value(&g).map_err(err)?;
        old["phase"] = serde_json::json!("Answer");
        old["team"] = serde_json::json!(0);
        db.0.execute(
            "UPDATE matches SET state=? WHERE id=?",
            (old.to_string(), g.match_id),
        )
        .map_err(err)?;
        g = db.load()?;
        assert_eq!(g.phase, Phase::Ready);
        assert_eq!((g.team, g.choice), (None, None));
        assert!(db.ranks(&g, true)?.is_empty());
        wrong(&mut g, 1);
        assert!(!g.answer(0, g.correct()));
        db.save(&mut g)?;
        g = db.load()?;
        assert!(!g.answer(0, g.correct()));
        db.save(&mut g)?;
        let ranks = db.ranks(&g, true)?;
        assert_eq!(ranks.len(), 1);
        assert_eq!(ranks[0].player.id, blue.id);
        assert_eq!((ranks[0].score, ranks[0].total), (-5, 1));
        assert_eq!(db.mistake_count(&g)?, 1);
        g.seat(1, None);
        assert_eq!(db.mistake_count(&g)?, 0);
        Ok(())
    }

    #[test]
    fn personal_mistakes_use_latest_attempt_for_each_seated_player() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        assert!(db.start(&mut g, Mode::Mistakes, 9).is_err());
        let a = db.add_player(g.class_id, "甲", random_avatar())?;
        let b = db.add_player(g.class_id, "乙", random_avatar())?;
        g.seat(0, Some(a.id));
        g.seat(1, Some(b.id));
        assert!(db.start(&mut g, Mode::Mistakes, 9).is_err());
        let q = g.deck[0];
        wrong(&mut g, 0);
        g.next();
        g.skip();
        db.save(&mut g)?;
        assert_eq!(db.mistake_count(&g)?, 1);
        db.start(&mut g, Mode::Mistakes, 9)?;
        assert_eq!(g.deck, [q]);
        wrong(&mut g, 1);
        db.save(&mut g)?;
        assert_eq!(db.mistake_count(&g)?, 1);
        db.start(&mut g, Mode::Mistakes, 0)?;
        right(&mut g, 0);
        db.save(&mut g)?;
        assert_eq!(db.mistake_count(&g)?, 1);
        g.seat(1, None);
        assert_eq!(db.mistake_count(&g)?, 0);
        g.seat(1, Some(b.id));
        db.start(&mut g, Mode::Mistakes, 15)?;
        right(&mut g, 1);
        db.save(&mut g)?;
        assert_eq!(db.mistake_count(&g)?, 0);
        g.undo();
        db.save(&mut g)?;
        assert_eq!(db.mistake_count(&g)?, 1);
        db.delete_player(&mut g, b.id)?;
        assert_eq!(db.mistake_count(&g)?, 0);
        Ok(())
    }

    #[test]
    fn campaign_restores_paused_game_without_reordering_personal_answers() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-campaign-{}.db", rand::random::<u64>()));
        let db = Store::open(&path)?;
        let mut g = db.load()?;
        let a = db.add_player(g.class_id, "甲", random_avatar())?;
        let b = db.add_player(g.class_id, "乙", random_avatar())?;
        g.seat(0, Some(a.id));
        g.seat(1, Some(b.id));
        db.start(&mut g, Mode::Campaign, 0)?;
        let stage = g.match_id;
        let deck = g.deck.clone();
        wrong(&mut g, 0);
        g.next();
        let options = g.options();
        db.start(&mut g, Mode::Mistakes, 9)?;
        assert_eq!(g.deck, [deck[0]]);
        right(&mut g, 0);
        db.save(&mut g)?;
        db.delete_player(&mut g, b.id)?;
        // Answer the next campaign question correctly in a newer game before resuming.
        db.start(&mut g, Mode::Word(0), 0)?;
        while g.deck[g.idx] != deck[1] {
            assert!(g.skip());
            assert!(g.next());
        }
        right(&mut g, 0);
        db.save(&mut g)?;
        drop(db);
        let db = Store::open(&path)?;
        g = db.load()?;
        assert!(matches!(g.mode, Mode::Word(0)));
        assert_eq!(db.campaign_checkpoint(g.class_id)?.unwrap().idx, 1);
        db.start(&mut g, Mode::Campaign, 0)?;
        assert_eq!(g.match_id, stage);
        assert_eq!(g.deck, deck);
        assert_eq!(g.idx, 1);
        assert_eq!(g.options(), options);
        assert_eq!(g.players, [Some(a.id), None]);
        assert_eq!(g.turns[0].players, [Some(a.id), None]);
        assert_eq!(db.mistake_count(&g)?, 0);
        assert_eq!(db.ranks(&g, true)?[0].total, 3);
        wrong(&mut g, 0);
        db.save(&mut g)?;
        assert_eq!(db.mistakes(&g)?, [deck[1]]);
        assert!(g.undo());
        db.save(&mut g)?;
        assert_eq!(db.mistake_count(&g)?, 0);
        drop(db);
        std::fs::remove_file(path).map_err(err)
    }

    #[test]
    fn campaign_advances_once_per_end_allows_undo_replay_and_reset() -> Result<()> {
        let db = Store::open(":memory:")?;
        let mut g = db.load()?;
        let class = g.class_id;
        let mut seen = HashSet::new();
        for (i, &word) in WORDS.iter().enumerate() {
            db.start(&mut g, Mode::Campaign, 0)?;
            assert_eq!(db.campaign_progress(class)?, i);
            assert_eq!(g.deck.len(), word_deck(i)?.len());
            for &id in &g.deck {
                assert!(seen.insert(id));
                assert_eq!(bank()[id].target, word);
            }
            for _ in 1..g.deck.len() {
                assert!(g.skip());
                assert!(g.next());
            }
            assert!(g.skip());
            db.save(&mut g)?;
            assert_eq!(db.campaign_progress(class)?, i);
            assert!(g.next());
            assert_eq!(g.phase, Phase::End);
            db.save(&mut g)?;
            db.save(&mut g)?;
            assert_eq!(db.campaign_progress(class)?, i + 1);
            assert!(g.undo());
            db.save(&mut g)?;
            assert_eq!(db.campaign_progress(class)?, i);
            g = db.load()?;
            assert!(g.skip());
            assert!(g.next());
            db.save(&mut g)?;
            assert_eq!(db.campaign_progress(class)?, i + 1);
        }
        assert_eq!(seen.len(), pool().len());
        let other = db.create_class("另一个班")?;
        assert_eq!(db.campaign_progress(other.class_id)?, 0);
        g = db.switch(class)?;
        db.start(&mut g, Mode::Mixed, 15)?;
        assert_eq!(db.campaign_progress(class)?, WORDS.len());
        db.start(&mut g, Mode::Campaign, 0)?;
        assert_eq!(g.question().target, WORDS[0]);
        assert_eq!(db.campaign_progress(class)?, 0);
        db.clear(&mut g)?;
        assert!(db.campaign_checkpoint(class)?.is_none());
        assert_eq!(db.campaign_progress(class)?, 0);
        Ok(())
    }

    #[test]
    fn old_schema_and_snapshot_keep_original_question_ids() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("word-army-migrate-{}.db", rand::random::<u64>()));
        {
            let db = Store::open(&path)?;
            let g = db.load()?;
            let p = db.add_player(g.class_id, "甲", random_avatar())?;
            let mut old = Game::from_deck(g.class_id, g.match_id, vec![0, 29], Mode::Classic);
            old.seat(0, Some(p.id));
            wrong(&mut old, 0);
            db.save(&mut old)?;
            let mut value = serde_json::to_value(&old).map_err(err)?;
            value.as_object_mut().unwrap().remove("mode");
            db.0.execute(
                "UPDATE matches SET state=? WHERE id=?",
                (value.to_string(), g.match_id),
            )
            .map_err(err)?;
            db.0.execute_batch(
                "DROP INDEX answer_order; ALTER TABLE answers DROP COLUMN played;
                                 ALTER TABLE players DROP COLUMN team;",
            )
            .map_err(err)?;
        }
        {
            let db = Store::open(&path)?;
            let mut g = db.load()?;
            assert!(matches!(g.mode, Mode::Classic));
            assert_eq!(g.deck, [0, 29]);
            assert_eq!(db.players(g.class_id)?[0].team, Some(0));
            assert_eq!(db.mistakes(&g)?, [0]);
            db.start(&mut g, Mode::Mistakes, 9)?;
            assert_eq!(g.deck, [0]);
            right(&mut g, 0);
            db.save(&mut g)?;
            assert_eq!(db.mistake_count(&g)?, 0);
        }
        std::fs::remove_file(path).map_err(err)
    }
}
