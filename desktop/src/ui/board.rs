use super::*;
use crate::{
    app::AWARD_SECONDS,
    art::honors,
    growth::{BOARD_NAMES, BOARD_RULES, BOARD_UNITS},
    store::Rank,
};
use std::sync::OnceLock;

const PAGE_SIZE: usize = 6;
const STAGE_WIDTH: i32 = 1420;
const STAGE_HEIGHT: i32 = 296;
const NIGHT: u32 = 0x191932;
const MUTED: u32 = 0xc7c8e0;
const AMBER: u32 = 0xffcd65;
const METAL: [u32; 3] = [0xffda70, 0xcce6ff, 0xffb280];
const TEAM_TEXT: [u32; 2] = [0xff9585, 0x8dc8ff];
const FIRST_STEP: [&str; BOARD_NAMES.len()] = [
    "下一题，试着给出自己的判断。每一次尝试都值得记下来。",
    "从一个想弄懂的字开始，今天就能点亮它。",
    "再遇上次的难题时，看看这次能不能找出关键线索。",
    "一时失手也没关系，下一次作答就能重新出发。",
    "专心读好眼前这一句，答对第一题就有了自己的纪录。",
    "试过六道不同的题，看看后半程能不能多读懂一道。",
];
const COLUMNS: [(i32, i32); 6] = [
    (64, 150),
    (312, 222),
    (599, 250),
    (885, 156),
    (1067, 200),
    (1305, 198),
];

struct Awards {
    sky: Pixels,
    cup: Pixels,
    crests: [Pixels; 3],
    ribbons: [Pixels; 3],
    medals: [Pixels; 3],
}

fn awards() -> &'static Awards {
    static ART: OnceLock<Awards> = OnceLock::new();
    ART.get_or_init(|| Awards {
        sky: Pixels::from_rgba(480, 100, honors::backdrop()),
        cup: Pixels::from_rgba(30, 30, honors::cup()),
        crests: std::array::from_fn(|i| Pixels::from_rgba(120, 60, honors::crest(i + 1))),
        ribbons: std::array::from_fn(|i| Pixels::from_rgba(120, 22, honors::ribbon(i + 1))),
        medals: std::array::from_fn(|i| Pixels::from_rgba(23, 21, honors::medal(i + 1))),
    })
}

// Keep the winners above later pages. If a tie spans pages, give each new
// group its own turn on stage. Competition ranks can skip a medal entirely.
fn podium(ranks: &[Rank], page: usize) -> Vec<(i32, &Rank)> {
    let winners = ranks.partition_point(|r| r.rank <= 3);
    let start = page * PAGE_SIZE;
    let first = if start < winners { start } else { 0 };
    let group = &ranks[first..winners.min(first + PAGE_SIZE)];
    let n = group.len() as i32;
    let spacing = (STAGE_WIDTH / n.max(1)).min(414);
    // Assign the slots nearest the middle first, so equal champions flank center.
    let mut centers: Vec<_> = (0..n)
        .map(|i| 800 + (2 * i + 1 - n) * spacing / 2)
        .collect();
    centers.sort_by_key(|&x| (x - 800).abs());
    centers.into_iter().zip(group).collect()
}

impl Layout {
    fn award_art(&mut self, r: Rect, img: &Pixels) {
        self.put(
            self.item(r)
                .pixels_fit(img, SurfaceFit::Stretch)
                .image_filter(ImageFilter::Nearest),
        );
    }

    fn board_title(&mut self, s: &State) {
        self.award_art([0, 0, 1600, STAGE_HEIGHT], &awards().sky);
        let (title, rule, hint) = if let Some(kind) = s.board_kind {
            (
                format!("{}榜", BOARD_NAMES[kind]),
                BOARD_RULES[kind],
                if s.cumulative {
                    "含单人练习 · 不影响出战顺序"
                } else {
                    "同分并列 · 成长榜不影响出战顺序"
                },
            )
        } else {
            (
                "答题荣誉榜".to_owned(),
                if s.g.hp_mode && s.g.bonus_mode {
                    "答对 +10　答错 −5　含连对、击破和正确率奖励"
                } else {
                    "本人答对加 10 分，答错扣 5 分"
                },
                "课堂积分 · 队内前 3 位随主将出战",
            )
        };
        self.book([565, 2, 470, 56], &title, 46, 0x763646);
        self.book([565, -1, 470, 56], &title, 46, 0xffe28d);
        self.txt([444, 53, 712, 31], rule, 22, WHITE);
        self.txt([30, 9, 408, 40], s.class_label(), 29, GOLD);
        self.txt([28, 50, 412, 33], hint, 22, MUTED);

        for (i, label) in ["班级累计", "本局"].into_iter().enumerate() {
            let r = [1170 + i as i32 * 188, 20, 177, 62];
            let active = s.cumulative == (i == 0);
            let (bg, edge, fg) = if active {
                (AMBER, 0xffe7a3, INK)
            } else {
                (0x292941, 0x77789c, WHITE)
            };
            self.panel(r, bg, edge, 10);
            self.txt(r, label, 27, fg);
            self.hit(r, label, RankMode(i == 0));
        }

        let tabs = std::iter::once("答题积分").chain(BOARD_NAMES);
        for (i, label) in tabs.enumerate() {
            let kind = i.checked_sub(1);
            let r = [48 + i as i32 * 216, 302, 208, 54];
            let (bg, edge, fg) = if s.board_kind == kind {
                (AMBER, 0xffe7a3, INK)
            } else {
                (0x292941, 0x515177, MUTED)
            };
            self.panel(r, bg, edge, 9);
            self.txt(r, label, 26, fg);
            self.hit(r, label, BoardKind(kind));
        }
    }

    fn confetti(&mut self, s: &State) {
        if s.awards_until <= s.now || s.quiet {
            return;
        }
        // The burst settles behind the portraits, clear of names and scores.
        let t = (AWARD_SECONDS - (s.awards_until - s.now)) as f32;
        let mut layer = self.item([0, 0, 1600, STAGE_HEIGHT]).key("award-confetti");
        for i in 0..50 {
            let phase = i as f32 * 2.4;
            let drop = (t * 0.55 - (i % 11) as f32 * 0.035).max(0.);
            if !(0.0..1.).contains(&drop) {
                continue;
            }
            let x = 55 + (i * 271 % 1490) + (24. * (phase + t * 3.).sin()) as i32;
            let y = 89 + ((126 + i * 29 % 55) as f32 * drop) as i32;
            let w = 2 + (6. * (phase + t * 6.).sin().abs()) as i32;
            let h = (10. * (drop * std::f32::consts::PI).sin()) as i32;
            if h > 0 {
                let col = [AMBER, 0xff917b, 0xffea99, 0x9ae5ff][i as usize % 4];
                layer.push_child(
                    el().absolute(self.snap(x as f32 * self.x), self.snap(y as f32 * self.y))
                        .size(self.thickness(w as f32), self.thickness(h as f32))
                        .fill(color(col)),
                );
            }
        }
        self.put(layer);
    }

    fn winners(&mut self, s: &State) {
        self.confetti(s);
        let winners = podium(s.board_rows(), s.page);
        let width = STAGE_WIDTH / winners.len().max(1) as i32;
        for (center, entry) in winners {
            let metal = entry.rank - 1;
            let w = [284, 246, 246][metal].min(width - 4);
            let y = if metal == 0 { 230 } else { 237 };
            // Keep the portrait square even on a tall classroom display.
            let h = (0.5 * w as f32 * self.x / self.y).round() as i32;
            let face = w * 36 / 120;
            self.award_art([center - w / 2, y - h, w, h], &awards().crests[metal]);
            self.put(
                self.item([center - face / 2, y - 41 * h / 60, face, h * 36 / 60])
                    .pixels_fit(&s.portrait(entry.player.avatar), SurfaceFit::Stretch)
                    .image_filter(ImageFilter::Nearest)
                    .radius(self.k * face as f32 / 8.),
            );

            let rw = [366, 330, 330][metal].min(width - 10);
            let rh = if metal == 0 { 67 } else { 60 };
            self.award_art([center - rw / 2, y - 7, rw, rh], &awards().ribbons[metal]);
            self.txt(
                [center - rw * 39 / 100, y - 7, rw * 78 / 100, rh * 18 / 22],
                format!(
                    "{} · {}",
                    ["冠军", "亚军", "季军"][metal],
                    entry.player.name
                ),
                if metal == 0 { 35 } else { 31 },
                [0x592515, 0x16254c, 0x572133][metal],
            );
        }
    }

    fn standings(&mut self, s: &State) {
        let rows = s.board_rows();
        let entries = rows.iter().skip(s.page * PAGE_SIZE).take(PAGE_SIZE);
        let count = entries.len() as i32;
        let step = (288 / count.max(1)).min(88);
        let top = 398 + (288 - step * count) / 2;
        let h = step - step / 16;
        let size = 27 + (h - 48) / 5;
        let heading = (step / 2 + 15).min(top - 356);
        let titles = if s.board_kind.is_some() {
            ["名次", "玩家", "队内位置", "", "", "本榜成绩"]
        } else {
            ["名次", "玩家", "队内位置", "答对", "正确率", "积分"]
        };
        for ((x, w), title) in COLUMNS.into_iter().zip(titles) {
            if !title.is_empty() {
                self.txt([x, top - heading, w, heading - 1], title, size - 4, MUTED);
            }
        }
        for (i, entry) in entries.enumerate() {
            let y = top + i as i32 * step;
            let row = |col: usize| [COLUMNS[col].0, y, COLUMNS[col].1, h];
            let rank = entry.rank;
            let bg = match rank {
                1 => 0x503841,
                2 => 0x303b5c,
                3 => 0x462e42,
                _ => 0x252541,
            };
            self.block([48, y, 1504, h], bg, 7);
            if rank <= 3 {
                let d = h.min(68);
                self.block([48, y + 6, 5, h - 12], METAL[rank - 1], 2);
                self.sprite(
                    [139 - d * 11 / 20, y + (h - d) / 2, d * 11 / 10, d],
                    &awards().medals[rank - 1],
                    0,
                );
                self.txt([105, y, 68, h - d / 9], rank.to_string(), d / 2, INK);
            } else {
                self.txt(row(0), rank.to_string(), size, MUTED);
            }
            let a = (h - 6).min(68);
            self.sprite(
                [309 - a, y + (h - a) / 2, a, a],
                &s.portrait(entry.player.avatar),
                5,
            );
            self.txt(row(1), &entry.player.name, size + 2, WHITE);
            let role_h = (h - 10).min(54);
            let role = [625, y + (h - role_h) / 2, 198, role_h];
            let role_color = match entry.player.team {
                Some(t) if s.g.players[t] == Some(entry.player.id) => {
                    self.block(role, DEEP[t], 6);
                    WHITE
                }
                Some(t) => TEAM_TEXT[t],
                None => MUTED,
            };
            self.txt(role, s.role(&entry.player), size - 3, role_color);
            if let Some(kind) = s.board_kind {
                // All pages use one scale; tied values always have equal bars.
                let width =
                    (380. * entry.score as f32 / rows[0].score.max(1) as f32).round() as i32;
                let fill = METAL.get(rank - 1).copied().unwrap_or(0xa7c8ec);
                let bar_y = y + h / 2 - 6;
                self.block([887, bar_y, 380, 12], NIGHT, 6);
                self.block([887, bar_y, width.max(3), 12], fill, 6);
                self.txt(
                    row(5),
                    format!("{} {}", entry.score, BOARD_UNITS[kind]),
                    size + 4,
                    AMBER,
                );
            } else {
                self.txt(row(3), entry.correct.to_string(), size, WHITE);
                self.txt(
                    row(4),
                    accuracy_text(entry.correct, entry.total),
                    size,
                    WHITE,
                );
                self.txt(row(5), entry.score.to_string(), size + 5, AMBER);
            }
        }
    }

    fn board_footer(&mut self, s: &State) {
        let rows = s.board_rows();
        let pages = rows.len().div_ceil(PAGE_SIZE);
        if pages > 1 {
            for (x, label, page) in [
                (565, "上一页", s.page.checked_sub(1)),
                (897, "下一页", (s.page + 1 < pages).then_some(s.page + 1)),
            ] {
                let r = [x, 704, 138, 66];
                if let Some(page) = page {
                    self.panel(r, 0x373652, 0x95806a, 9);
                    self.txt(r, label, 25, GOLD);
                    self.hit(r, label, List(page));
                }
            }
            self.txt(
                [708, 704, 184, 66],
                format!("{} / {}", s.page + 1, pages),
                27,
                WHITE,
            );
        }
        for i in 0..2 {
            let label = if let Some(p) = s.member(i) {
                let unit = s.board_kind.map_or("分", |kind| BOARD_UNITS[kind]);
                rows.iter().find(|r| r.player.id == p.id).map_or_else(
                    || {
                        if s.board_kind.is_some() {
                            format!("{} · 继续挑战", p.name)
                        } else {
                            format!("{} · 待作答", p.name)
                        }
                    },
                    |r| format!("{} · 第 {} 名 · {} {}", p.name, r.rank, r.score, unit),
                )
            } else {
                format!("{} · 自由上场不记个人分", TEAM[i])
            };
            let w = if pages > 1 { 488 } else { 740 };
            let x = if i == 0 { 48 } else { 1552 - w };
            let r = [x, 699, w, 76];
            self.panel(r, DEEP[i], TEAM_BG[i], 10);
            self.sprite([x + 12, 706, 62, 62], &s.team_avatar(i), 6);
            self.txt([x + 81, 699, w - 94, 76], &label, 28, WHITE);
            self.hit(r, &label, Page(Screen::Play));
        }
    }

    pub(super) fn board(&mut self, s: &State) {
        self.block([0, 0, 1600, 804], NIGHT, 0);
        self.board_title(s);
        if s.board_rows().is_empty() {
            self.award_art([600, 90, 400, 200], &awards().crests[0]);
            self.sprite([748, 161, 104, 104], &awards().cup, 0);
            let (headline, prompt) = if let Some(kind) = s.board_kind {
                ("这一席，等你来", FIRST_STEP[kind])
            } else {
                ("等你拿下第一分", "新玩家入队后，完成一次作答即可上榜。")
            };
            self.book([50, 382, 1500, 95], headline, 58, GOLD);
            self.txt([80, 472, 1440, 64], prompt, 31, WHITE);
            if s.ranks.is_empty() && s.available(Screen::New) {
                self.button(
                    [570, 551, 460, 79],
                    "创建玩家",
                    32,
                    LIGHT,
                    Page(Screen::New),
                )
            }
        } else {
            self.winners(s);
            self.standings(s);
        }
        self.board_footer(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_titles_use_actual_ranks_and_continue_across_pages() {
        let mut s = State::init(Ok(":memory:".into()));
        assert!(podium(&s.ranks, 0).is_empty());
        crate::demo_rank_ties(&mut s);
        let mut winners = podium(&s.ranks, 0);
        winners.sort_by_key(|&(x, _)| x);
        let ranks = winners.iter().map(|(_, r)| r.rank).collect::<Vec<_>>();
        assert_eq!(ranks, [3, 1, 1, 3]);
        assert_eq!(winners[1].0 + winners[2].0, 1600);
        assert_eq!(podium(&s.ranks, 1).len(), 4);
        for entry in &mut s.ranks {
            entry.rank = 1;
        }
        for (page, rows) in s.ranks.chunks(PAGE_SIZE).enumerate() {
            let winners = podium(&s.ranks, page);
            assert_eq!(winners.len(), rows.len());
            for (i, (x, r)) in winners.iter().enumerate() {
                assert_eq!(r.player.id, rows[i].player.id);
                assert!(
                    winners[..i]
                        .iter()
                        .all(|(other, _)| (x - other).abs() >= 230)
                );
            }
        }
    }
}
