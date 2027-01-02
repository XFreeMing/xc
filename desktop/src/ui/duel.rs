//! The question and explanation share a stable arena. Only HP, accuracy
//! and the consequence of this submission appear on the play surface.
use super::*;
use crate::game::Duel;

const BRIGHT: [u32; 2] = [0xff9984, 0x94d4ff];
const FILL: [u32; 2] = [0xec5047, 0x398beb];

impl Layout {
    fn captain_bar(&mut self, s: &State, side: usize) {
        let g = &s.g;
        let flip = |x: i32, w: i32| if side == 0 { x } else { 1600 - x - w };
        let hp = s.displayed_hp(side);
        let target = g.duel.last.filter(|h| h.attacker != side);
        let active = target.is_some() && s.duel_landed() && s.duel_progress() < 0.72;
        let edge = if active { WHITE } else { BRIGHT[side] };
        // Two compact team banners with mirrored health bars. Keep an
        // adequate target for the optional loadout and portrait actions.
        for (w, h, paint) in [(616, 103, INK), (613, 100, edge), (610, 97, 0x211f35)] {
            self.block([flip(0, w), 0, w, h], paint, 0);
            self.block([flip(w, 8), 0, 8, h - 8], paint, 0);
        }
        self.panel([flip(11, 82), 6, 82, 84], DEEP[side], edge, 7);
        self.sprite([flip(16, 72), 10, 72, 72], &s.team_avatar(side), 2);
        if let Some(id) = g.players[side].filter(|_| g.pending.is_none()) {
            self.hit([flip(5, 94), 0, 94, 97], "打开主将装扮阁", Outfit(id));
        }
        self.txt([flip(102, 86), 2, 86, 49], TEAM[side], 32, BRIGHT[side]);
        self.txt([flip(189, 167), 4, 167, 47], s.player_name(side), 25, WHITE);
        self.label(
            [flip(357, 124), 2, 124, 49],
            &format!("{hp} / {}", Duel::MAX_HP),
            30,
            WHITE,
            800,
            SANS,
        );
        let left = flip(108, 365);
        self.block([left - 3, 53, 371, 33], 0x0f1020, 5);
        let len = |n: usize| (365 * n / Duel::MAX_HP) as i32;
        if let Some(hit) = target
            && s.duel_progress() < 0.94
        {
            let lag = if s.duel_progress() <= 0.66 {
                hit.before
            } else {
                g.duel.hp[side]
                    + (hit.damage as f32 * ((0.94 - s.duel_progress()) / 0.28)).round() as usize
            };
            if lag > hp {
                self.block([flip(108, len(lag)), 56, len(lag), 27], GOLD, 2);
            }
        }
        if hp > 0 {
            let w = len(hp);
            self.block([flip(108, w), 56, w, 27], FILL[side], 2);
            self.block(
                [flip(108, w), 56, w, 5],
                if active { WHITE } else { BRIGHT[side] },
                1,
            );
        }
        for n in 1..10 {
            self.block([left + len(n * 10) - 1, 56, 2, 27], INK, 0);
        }
        // Keep both streaks visible between questions and throughout the attack.
        let run = g.streak(side);
        let lit = run >= 2;
        let x = flip(105, 172);
        self.panel([x, 93, 172, 50], NAV, if lit { GOLD } else { edge }, 8);
        self.label(
            [x + 4, 95, 164, 46],
            &format!("{run} 连击"),
            30,
            if lit { GOLD } else { BRIGHT[side] },
            800,
            SANS,
        );
        let x = flip(490, 111);
        if let Some(p) = g.pending {
            self.txt(
                [x, 8, 111, 80],
                if p.team == side {
                    "已锁定"
                } else {
                    "请作答"
                },
                25,
                BRIGHT[side],
            );
        } else if g.phase == Phase::Ready {
            let kit = s.captain(side);
            self.panel([x, 8, 111, 80], NAV, SELECT, 7);
            self.sprite(
                [x + 32, 9, 47, 47],
                &s.coated_gear_icon(kit.weapon, kit.tier, s.styles()[side][0][0]),
                0,
            );
            self.txt([x, 54, 111, 31], "武器库", 21, GOLD);
            self.hit(
                [x, 4, 111, 91],
                &format!("{}武器库", TEAM[side]),
                CaptainArmory(side),
            );
        } else if g.duel.attempts[side] == 0 {
            self.txt([x, 8, 111, 80], "未作答", 24, BRIGHT[side]);
        } else {
            self.txt([x, 6, 111, 39], "累计答对", 21, BRIGHT[side]);
            self.txt(
                [x, 41, 111, 47],
                format!("{}/{}", g.duel.correct[side], g.duel.attempts[side]),
                29,
                WHITE,
            );
        }
        let x = flip(0, 424);
        self.block([flip(0, 8), 354, 8, 84], TEAM_BG[side], 0);
        let rate = accuracy_text(g.duel.correct[side], g.duel.attempts[side]);
        self.txt([x + 13, 357, 200, 75], format!("正确率 {rate}"), 26, WHITE);
        self.block([x + 217, 375, 2, 40], 0x5b546e, 0);
        self.txt(
            [x + 225, 355, 184, 78],
            format!("攻击力 {}", g.duel.power(side)),
            29,
            BRIGHT[side],
        );
    }

    pub(super) fn duel_hud(&mut self, s: &State) {
        let g = &s.g;
        self.put(
            self.item([0, 0, 1600, 351])
                .pixels_fit(&s.scenery, SurfaceFit::Fill)
                .image_filter(ImageFilter::Nearest),
        );
        for side in 0..2 {
            self.captain_bar(s, side);
        }
        let wins = s.visible_flags();
        self.panel([638, -10, 324, 111], NAV, GOLD, 12);
        self.txt(
            [645, 2, 310, 50],
            if g.phase == Phase::End {
                "全场结束".to_string()
            } else {
                format!("第 {} 回合", g.duel.round)
            },
            32,
            GOLD,
        );
        self.txt([736, 51, 128, 40], "胜场", 23, WHITE);
        for side in 0..2 {
            self.label(
                [650 + side as i32 * 198, 46, 102, 49],
                &wins[side].to_string(),
                36,
                BRIGHT[side],
                800,
                SANS,
            );
        }
        if g.phase == Phase::End {
            self.txt(
                [425, 355, 750, 78],
                format!("共 {} 题　·　待复习 {} 题", g.deck.len(), g.wrong.len()),
                31,
                GOLD,
            );
            return;
        }
        if let Some(h) = g.duel.last {
            let target = 1 - h.attacker;
            let team = TEAM[h.attacker];
            let turn = &g.turns[g.idx];
            let reason = if h.counter {
                "反击"
            } else if turn.answers().all(|a| a.delta > 0) && turn.second.is_some() {
                "更快"
            } else {
                "答对"
            };
            let caption = if !s.duel_landed() {
                format!("{team}{reason}　发动进攻")
            } else if h.knocked_out {
                format!("{team}{reason}　赢下第 {} 回合", g.duel.round)
            } else {
                format!("{team}{reason}　{} −{} 血", TEAM[target], h.damage)
            };
            self.txt([432, 352, 736, 50], caption, 34, GOLD);
            let run = g.streak(h.attacker);
            let level = crate::game::stage(run);
            let skill = if level > 0 {
                armory::strike_name(level)
            } else {
                armory::career(s.captain(h.attacker).role).skill
            };
            let detail = if h.counter {
                format!("{}血量  {} → {}", TEAM[target], h.before, g.duel.hp[target])
            } else {
                format!("{team} {run} 连击　·　{skill}")
            };
            self.txt(
                [432, 399, 736, 37],
                format!("{detail}　·　第 {} / {} 题", g.idx + 1, g.deck.len()),
                23,
                WHITE,
            );
            let u = s.duel_progress();
            if s.duel_landed() && u < 0.96 {
                let x = if target == 0 { 453 } else { 1033 };
                let y = 147 - ((u - crate::art::volley_hit_time(0)) * 70.) as i32;
                self.panel([x, y, 114, 61], DEEP[target], GOLD, 8);
                self.label(
                    [x, y, 114, 61],
                    &format!("−{}", h.damage),
                    39,
                    WHITE,
                    850,
                    SANS,
                );
            }
        } else {
            let (title, hint) = if let Some(p) = g.pending {
                (
                    format!("{}已锁定　等待{}作答", TEAM[p.team], TEAM[1 - p.team]),
                    format!(
                        "第 {} / {} 题　·　双方选完后一起揭晓",
                        g.idx + 1,
                        g.deck.len()
                    ),
                )
            } else if g.phase == Phase::Ready {
                (
                    format!("第 {} / {} 题　·　两队各选一次", g.idx + 1, g.deck.len()),
                    "都答对比用时　同速或都答错则平局".into(),
                )
            } else {
                let reason = if g.turns[g.idx].second.is_none() {
                    "旧局未作答"
                } else if g.turns[g.idx].first.delta > 0 {
                    "双方答对，用时相同"
                } else {
                    "双方都答错了"
                };
                (
                    format!("本题平局　·　{reason}"),
                    format!("双方不扣血　·　第 {} / {} 题", g.idx + 1, g.deck.len()),
                )
            };
            self.txt([429, 354, 742, 46], title, 32, GOLD);
            self.txt([429, 397, 742, 39], hint, 24, WHITE);
        }
    }

    fn answer_results(&mut self, s: &State) {
        let g = &s.g;
        let turn = &g.turns[g.idx];
        let letters = ["A", "B", "C", "D"];
        for side in 0..2 {
            let x = 34 + side as i32 * 1012;
            self.panel([x, 448, 520, 75], LIGHT, TEAM_BG[side], 10);
            self.block([x + 2, 450, 94, 71], TEAM_BG[side], 8);
            self.txt([x + 2, 450, 94, 71], TEAM[side], 30, WHITE);
            let Some((a, choice)) = turn.answer_for(side).and_then(|a| Some((a, a.choice?))) else {
                self.txt([x + 99, 448, 414, 75], "旧局未作答", 26, DIM);
                continue;
            };
            let right = a.delta > 0;
            let verdict = if right { "答对" } else { "答错" };
            let choice = letters[choice];
            let mut parts = vec![format!("{choice} {verdict}")];
            if s.public {
                // The final accuracy award belongs in the match summary.
                let points = a.delta + a.bonus.streak() + a.bonus.knockout;
                parts.push(format!("{points:+} 分"));
            }
            let mut detail = Vec::new();
            if turn.second.is_some() {
                detail.push(format!(
                    "{}.{:03} 秒",
                    a.elapsed_ms / 1000,
                    a.elapsed_ms % 1000
                ));
            } else {
                detail.push("旧局记录".into());
            }
            if s.public && a.bonus.streak() > 0 {
                detail.push(format!("{} 连对 +{}", a.bonus.run, a.bonus.streak()));
            }
            if s.public && a.bonus.knockout > 0 {
                detail.push("击破 +5".into());
            }
            self.txt(
                [x + 99, 449, 414, 41],
                parts.join("　"),
                29,
                if right { GREEN } else { SEAL },
            );
            self.txt([x + 99, 489, 414, 31], detail.join("　"), 22, DIM);
        }
        self.txt([562, 447, 476, 31], "正确答案", 23, DIM);
        self.txt(
            [562, 475, 476, 51],
            format!("{}  {}", letters[g.correct()], g.answer_at(g.idx)),
            36,
            GREEN,
        );
    }

    pub(super) fn duel_answer(&mut self, s: &State) {
        let g = &s.g;
        let q = g.question();
        self.answer_results(s);
        self.quotation([60, 524, 1480, 73], &q.marked(), 53);
        self.lines(
            [90, 599, 1420, 86],
            g.explanation_at(g.idx),
            if s.big { 37 } else { 32 },
            INK,
        );
        let growth = [s.growth_message(0), s.growth_message(1)];
        if let [Some(red), Some(blue)] = &growth {
            for (side, message) in [red, blue].into_iter().enumerate() {
                self.journey_link(
                    [65, 695 + side as i32 * 45, 608, 41],
                    message,
                    s.promotion[side].is_some(),
                    side,
                );
            }
        } else if let Some((side, message)) = growth
            .iter()
            .enumerate()
            .find_map(|(i, m)| m.as_ref().map(|message| (i, message)))
        {
            self.journey_link(
                [65, 699, 608, 76],
                message,
                s.promotion[side].is_some(),
                side,
            );
        } else {
            self.txt(
                [55, 696, 608, 84],
                if g.duel.last.is_some_and(|h| h.knocked_out) && g.idx + 1 < g.deck.len() {
                    "下一回合双方回满 100 血"
                } else {
                    "本局正确率越高，攻击力越强"
                },
                25,
                DIM,
            );
        }
        let go = if g.idx + 1 == g.deck.len() {
            "查看总成绩"
        } else if g.duel.last.is_some_and(|h| h.knocked_out) {
            "下一回合"
        } else {
            "下一题"
        };
        self.button([691, 701, 559, 75], go, 32, INK, Next);
        self.button(
            [1290, 701, 233, 75],
            "撤销本题",
            28,
            LIGHT,
            Confirm(Ask::Undo),
        );
    }

    pub(super) fn duel_summary(&mut self, s: &State) {
        let d = s.g.duel;
        let headline = match s.g.winner() {
            Some(i) if d.wins[0] == d.wins[1] => format!("{}凭剩余血量获胜", TEAM[i]),
            Some(i) => format!("{}获胜", TEAM[i]),
            None => "平分秋色".into(),
        };
        if s.g.bonus_mode && s.public {
            self.book([50, 444, 1500, 78], headline, 54, SEAL);
            for side in 0..2 {
                let x = 65 + side as i32 * 756;
                let mut base = 0;
                let mut streak = 0;
                let mut knockout = 0;
                let mut accuracy = 0;
                for t in s.g.turns.iter().filter_map(|t| t.answer_for(side)) {
                    base += t.delta;
                    streak += t.bonus.streak();
                    knockout += t.bonus.knockout;
                    accuracy += t.bonus.accuracy;
                }
                self.panel([x, 526, 714, 134], LIGHT, BORDER, 12);
                self.block([x + 1, 540, 7, 106], TEAM_BG[side], 3);
                self.txt([x + 22, 529, 130, 65], TEAM[side], 33, DEEP[side]);
                let answered = if d.attempts[side] == 0 {
                    "未作答".into()
                } else {
                    format!("答对 {} / {}", d.correct[side], d.attempts[side])
                };
                self.txt([x + 159, 530, 245, 64], answered, 28, INK);
                self.txt(
                    [x + 416, 528, 280, 66],
                    format!("{} 积分", s.g.score[side]),
                    35,
                    DEEP[side],
                );
                self.block([x + 28, 595, 660, 2], 0xead4b4, 0);
                let mut details = vec![format!("答题 {base}")];
                if streak > 0 {
                    details.push(format!("连对 +{streak}"));
                }
                if knockout > 0 {
                    details.push(format!("击破 +{knockout}"));
                }
                if accuracy > 0 {
                    details.push(format!("正确率奖 +{accuracy}"));
                }
                self.txt([x + 24, 597, 666, 58], details.join("　"), 25, DIM);
            }
            return;
        }
        self.book([50, 460, 1500, 90], headline, 60, SEAL);
        let result = |side: usize| {
            if d.attempts[side] > 0 {
                format!(
                    "{}答对 {} / {}",
                    TEAM[side], d.correct[side], d.attempts[side]
                )
            } else {
                format!("{}未作答", TEAM[side])
            }
        };
        self.txt(
            [55, 554, 1490, 78],
            format!(
                "胜场  {} 比 {}　　　{}　　　{}",
                d.wins[0],
                d.wins[1],
                result(0),
                result(1)
            ),
            34,
            INK,
        );
    }
}
