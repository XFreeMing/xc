use super::*;
use crate::app::{MEDALS_PER_PAGE, PracticeCard};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Medal {
    id: usize,
    name: String,
    chapter: String,
}

// Share the mobile album's stable numbering, titles and artwork. Decode once,
// only if a teacher actually visits the album.
static ALBUM: LazyLock<Vec<(Medal, Pixels)>> = LazyLock::new(|| {
    let raw = include_str!("../../../wechat/medals.js");
    let items: Vec<Medal> = serde_json::from_str(raw.trim_start_matches("module.exports = "))
        .expect("勋章目录格式错误");
    let (width, height, rgba) =
        rune::image::png_rgba_bytes(include_bytes!("../../../wechat/medals.png"))
            .expect("勋章图集损坏");
    assert_eq!((width, height, items.len()), (800, 800, 100));
    items
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            assert_eq!(m.id, i + 1);
            let mut image = Vec::with_capacity(80 * 80 * 4);
            for y in 0..80 {
                let offset = ((i / 10 * 80 + y) * 800 + i % 10 * 80) * 4;
                image.extend_from_slice(&rgba[offset..offset + 80 * 4]);
            }
            (m, Pixels::from_rgba(80, 80, image))
        })
        .collect()
});

impl Layout {
    pub(super) fn practice(&mut self, s: &State, card: &PracticeCard) {
        self.title(
            "微信练习",
            format!("{}  ·  仅限教师与学生本人查看", s.class_label()),
        );
        self.button([1195, 23, 154, 68], "刷新", 27, LIGHT, RefreshPractice);
        self.button([1365, 23, 186, 68], "返回选手", 27, INK, ClosePractice);
        let h = &card.history;
        let Some(p) = s.members.iter().find(|p| p.id == h.id) else {
            return;
        };

        self.panel([48, 146, 540, 208], INK, BORDER, 17);
        self.sprite([73, 176, 145, 145], &s.portrait(p.avatar), 12);
        self.book([232, 160, 329, 68], &p.name, 43, GOLD);
        self.txt(
            [228, 231, 337, 44],
            format!(
                "{}  ·  {}",
                armory::weapon(p.loadout.weapon).name,
                armory::TIERS[p.loadout.tier]
            ),
            26,
            WHITE,
        );
        if s.public {
            self.txt(
                [225, 282, 343, 43],
                format!("单人练习 {} 题  ·  答对 {}", h.attempts, h.correct),
                23,
                GOLD,
            );
        }
        self.panel([48, 378, 540, 476], LIGHT, BORDER, 17);
        self.book(
            [66, 410, 505, 61],
            if h.bound {
                "已绑定微信"
            } else if h.pending {
                "等待学生绑定"
            } else {
                "绑定微信小游戏"
            },
            40,
            if h.bound { GREEN } else { INK },
        );
        if s.volatile {
            self.lines(
                [91, 520, 452, 164],
                "临时演练无法绑定。请使用正式课堂档案，并启动配套的同步服务。",
                28,
                DIM,
            );
        } else if h.bound {
            self.lines(
                [91, 493, 452, 153],
                "练习与课堂共用成长、错题和装扮。练习积分可兑换装扮，不计入对战积分榜。",
                27,
                DIM,
            );
            self.button(
                [134, 715, 367, 74],
                "解除绑定",
                29,
                PAPER,
                Confirm(Ask::Revoke(true)),
            );
        } else {
            if let Some(code) = &card.code {
                self.label(
                    [66, 486, 505, 72],
                    &format!("{} {} {}", &code[..4], &code[4..8], &code[8..]),
                    48,
                    GREEN,
                    700,
                    MONO,
                );
                self.txt(
                    [70, 569, 497, 45],
                    "10 分钟内使用一次，展示 45 秒后隐藏",
                    23,
                    DIM,
                );
                self.button([72, 715, 205, 74], "隐藏", 27, INK, RefreshPractice);
            } else {
                self.lines(
                    [91, 492, 452, 163],
                    if h.pending {
                        "请学生在小游戏中输入绑定码。每个码仅可使用一次，重新生成后旧码立即失效。"
                    } else {
                        "请先启动同步服务并关闭投屏。核对学生档案后，私下将一次性绑定码交给本人。"
                    },
                    27,
                    DIM,
                );
                if h.pending {
                    self.button(
                        [72, 715, 205, 74],
                        "重新生成",
                        27,
                        INK,
                        Confirm(Ask::Invite),
                    );
                } else {
                    self.button(
                        [134, 715, 367, 74],
                        "生成绑定码",
                        29,
                        GREEN,
                        Confirm(Ask::Invite),
                    );
                }
            }
            if h.pending {
                self.button(
                    [302, 715, 260, 74],
                    "作废绑定码",
                    27,
                    PAPER,
                    Confirm(Ask::Revoke(false)),
                );
            }
        }

        self.panel([616, 146, 935, 708], LIGHT, BORDER, 17);
        self.book([660, 164, 846, 61], "成长勋章", 40, INK);
        if !s.public {
            self.txt(
                [670, 445, 820, 68],
                "已按教师设置隐藏练习成绩与勋章",
                31,
                DIM,
            );
            return;
        }
        self.txt(
            [656, 225, 854, 43],
            format!(
                "已收集 {} 枚  ·  自动勋章以小游戏最近同步为准",
                h.medals.len()
            ),
            24,
            DIM,
        );
        if h.medals.is_empty() {
            self.sprite([1003, 348, 160, 160], &ALBUM[0].1, 0);
            self.book([670, 544, 820, 74], "第一枚勋章 · 破土而出", 40, SEAL);
            self.txt(
                [670, 634, 820, 50],
                "在本班答一道题，再用小游戏同步，答错也算。",
                26,
                DIM,
            );
            return;
        }
        for (i, &id) in h
            .medals
            .iter()
            .skip(card.page * MEDALS_PER_PAGE)
            .take(MEDALS_PER_PAGE)
            .enumerate()
        {
            let (m, icon) = &ALBUM[id - 1];
            let x = 652 + i as i32 % 4 * 218;
            let y = 277 + i as i32 / 4 * 158;
            self.panel([x, y, 207, 149], PAPER, 0xe1c295, 9);
            self.sprite([x + 63, y + 2, 80, 80], icon, 0);
            self.txt([x + 4, y + 80, 199, 38], &m.name, 26, INK);
            self.txt([x + 4, y + 117, 199, 27], &m.chapter, 19, DIM);
        }
        if card.pages() > 1 {
            if card.page > 0 {
                self.button(
                    [803, 764, 157, 60],
                    "上一页",
                    24,
                    PAPER,
                    PracticePage(card.page - 1),
                );
            }
            self.txt(
                [975, 764, 206, 60],
                format!("{} / {}", card.page + 1, card.pages()),
                25,
                DIM,
            );
            if card.page + 1 < card.pages() {
                self.button(
                    [1197, 764, 157, 60],
                    "下一页",
                    24,
                    PAPER,
                    PracticePage(card.page + 1),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn album_ids_and_icons_match_the_practice_catalog() {
        assert_eq!(ALBUM.len(), 100);
        assert_eq!(ALBUM[0].0.name, "破土而出");
        assert_eq!(ALBUM[99].0.name, "此卷未完");
        assert!(ALBUM.iter().all(|(_, img)| img.size() == (80, 80)));
    }
}
