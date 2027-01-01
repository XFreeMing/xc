-- Run after the classroom migrations, with foreign_keys=ON on each connection.
-- Player IDs are unique across classes. No name or portrait is a binding key.
CREATE TABLE IF NOT EXISTS practice_codes (
    player_id INTEGER PRIMARY KEY REFERENCES players(id) ON DELETE CASCADE,
    code TEXT NOT NULL UNIQUE,
    expires INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS practice_bindings (
    player_id INTEGER PRIMARY KEY REFERENCES players(id) ON DELETE CASCADE,
    openid TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS practice_answers (
    id INTEGER PRIMARY KEY,
    player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE,
    question INTEGER NOT NULL CHECK(question>=0),
    choice INTEGER NOT NULL CHECK(choice BETWEEN 0 AND 3),
    delta INTEGER NOT NULL CHECK(delta IN (-5,10)),
    bonus INTEGER NOT NULL DEFAULT 0 CHECK(bonus>=0),
    weapon INTEGER NOT NULL CHECK(weapon BETWEEN 0 AND 254),
    played INTEGER NOT NULL UNIQUE,
    round TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS practice_by_player ON practice_answers(player_id,delta);
CREATE TABLE IF NOT EXISTS practice_medals (
    player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE,
    medal INTEGER NOT NULL CHECK(medal BETWEEN 1 AND 100),
    PRIMARY KEY(player_id,medal)
);
-- Latest automatic awards from the practice service, separate from teacher awards.
CREATE TABLE IF NOT EXISTS practice_auto_medals (
    player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE,
    medal INTEGER NOT NULL CHECK(medal BETWEEN 1 AND 100),
    PRIMARY KEY(player_id,medal)
);

-- Both writers allocate this sequence inside their write transaction. Existing
-- classroom saves may have played=0, ordered by (game_id,seq) for those ties.
CREATE TEMP VIEW IF NOT EXISTS next_answer_order AS
    SELECT max(coalesce((SELECT max(played) FROM answers),0),
               coalesce((SELECT max(played) FROM practice_answers),0))+1 AS played;

-- Personal history only. Keep the original match ledger for team and score tables.
CREATE TEMP VIEW IF NOT EXISTS personal_answers AS
    SELECT CAST(CASE a.team WHEN 0 THEN a.red WHEN 1 THEN a.blue END AS INTEGER) AS player_id,
           m.class_id,a.question,a.choice,a.delta,a.bonus,a.weapon,a.played,a.game_id,a.seq,'' AS round
      FROM answers a JOIN matches m ON m.id=a.game_id
     WHERE a.choice IS NOT NULL AND a.delta<>0
       AND CASE a.team WHEN 0 THEN a.red WHEN 1 THEN a.blue END IS NOT NULL
    UNION ALL
    SELECT a.player_id,p.class_id,a.question,a.choice,a.delta,a.bonus,a.weapon,a.played,0,a.id,a.round
      FROM practice_answers a JOIN players p ON p.id=a.player_id;
