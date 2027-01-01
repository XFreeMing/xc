//! The keepsake is an independent view. No rank, competition score or trial
//! settings from the underlying screen enter the student's story.
use super::*;
use crate::app::JourneyCard;
use armory::{COLORS, REQUIRED, TIERS};

const SKY: u32 = 0x17162e;
const GOLD_INK: u32 = 0xffda89;
const MUTED: u32 = 0xbebad6;
const LINE: u32 = 0x504364;

impl Layout {
    pub(super) fn journey_link(&mut self, rect: Rect, growth: &str, promoted: bool, side: usize) {
        let (bg, ink) = if promoted {
            (SEAL, LIGHT)
        } else {
            (0xe8edd7, GREEN)
        };
        self.block(rect, bg, 8);
        self.txt(rect, format!("{growth}　·　成长纪念  ›"), 25, ink);
        self.hit(rect, "查看我的成神之路", AnswerJourney(side));
    }

    fn spark(&mut self, x: i32, y: i32, c: u32) {
        for (w, h) in [(2, 20), (6, 8), (12, 4), (18, 2)] {
            self.block([x - w / 2, y - h / 2, w, h], c, 0);
        }
    }

    pub(super) fn journey(&mut self, s: &State, card: &JourneyCard) {
        let p = &card.owner;
        let id = card.weapon();
        let history = &card.history;
        let times = history.weapons[id as usize];
        let name = armory::weapon(id).name;
        let tier = p.loadout.tier;
        let complete = tier == TIERS.len() - 1;
        let first = history.first_artifact == Some(id);
        let total = p.effort - p.correct;
        let (n, count) = card.position();
        self.block([0, 0, 1600, 900], SKY, 0);
        self.block([0, 0, 1600, 5], 0xd99857, 0);
        self.book([43, 12, 387, 91], "我的成神之路", 55, GOLD_INK);
        self.block([455, 34, 2, 45], LINE, 0);
        self.txt(
            [473, 25, 645, 63],
            "每位同学都能亲手创造一件神器",
            27,
            MUTED,
        );
        let back = if s.screen == Screen::Play {
            "返回课堂"
        } else {
            "返回武器库"
        };
        self.button([1310, 23, 240, 63], back, 26, SELECT, CloseJourney);

        self.panel([44, 111, 1008, 408], SKY, 0xd3a168, 4);
        self.put(
            self.item([48, 115, 1000, 400])
                .pixels_fit(&card.scene, SurfaceFit::Fill)
                .image_filter(ImageFilter::Nearest),
        );

        // The same weapon spans the full route. Only light the stages earned
        // by this person, even if a different stage is being tried underneath.
        let ribbon = |i: usize| 133 + 166 * i as i32;
        self.block([ribbon(0), 591, 830, 3], LINE, 0);
        if tier > 0 {
            self.block([ribbon(0), 591, 166 * tier as i32, 3], 0xcd9d62, 0);
        }
        for (i, stage) in TIERS.iter().enumerate() {
            let x = ribbon(i);
            let done = i <= tier;
            let ink = if done { COLORS[i] } else { 0x918aa8 };
            self.block([x - 49, 544, 98, 96], SKY, 0);
            if done {
                if i == tier {
                    self.panel([x - 47, 545, 94, 94], 0x302640, ink, 12);
                }
                self.sprite([x - 45, 547, 90, 90], &s.gear_icon(id, i), 0);
            } else {
                self.panel([x - 16, 576, 32, 32], NAV, LINE, 16);
                self.spark(x, 592, ink);
            }
            self.txt([x - 72, 643, 144, 41], stage, 26, ink);
            if s.public {
                self.txt(
                    [x - 72, 683, 144, 30],
                    format!("{} 点", REQUIRED[i]),
                    20,
                    MUTED,
                );
            }
        }

        // A paper dedication beside the pixel scene.
        self.block([1074, 118, 480, 598], 0x7a4738, 12);
        self.panel([1074, 111, 480, 598], PAPER, 0xc5905d, 12);
        self.panel([1085, 122, 458, 576], LIGHT, 0xdfbb8d, 7);
        let heading = if first {
            "我的第一件神器"
        } else if complete {
            "我的神器"
        } else {
            "陪我成长的武器"
        };
        for x in [1150, 1478] {
            self.spark(x, 167, 0xc98948);
        }
        self.txt([1165, 141, 298, 52], heading, 27, SEAL);
        self.book([1101, 193, 426, 97], name, 66, INK);
        let signature = if complete { "创造者" } else { "同行者" };
        self.txt(
            [1105, 292, 418, 52],
            format!("{signature}　{}", p.name),
            30,
            SEAL,
        );
        self.block([1121, 358, 386, 2], 0xdfbb8d, 0);

        if s.public {
            let shared = if times > 0 {
                format!("带着{name}作答  {times} 次")
            } else if history.unknown > 0 {
                "从下一次作答起，记录你们的故事".to_owned()
            } else {
                "准备好，和它一起出发吧".to_owned()
            };
            self.txt([1100, 379, 428, 60], shared, 28, INK);
            self.txt(
                [1100, 447, 428, 44],
                format!("累计作答 {total} 次，答对 {} 次", p.correct),
                24,
                DIM,
            );
            let growth = if history.corrected > 0 {
                format!("有 {} 道曾答错的题，你后来答对了", history.corrected)
            } else if let Some(attempt) = history.milestone_attempt {
                format!("第 {attempt} 次作答，达到神器阶段")
            } else {
                format!(
                    "再积累 {} 点，就到「{}」",
                    REQUIRED[tier + 1] - p.effort,
                    TIERS[tier + 1]
                )
            };
            self.txt([1100, 494, 428, 44], growth, 24, DIM);
            if history.unknown > 0 {
                self.txt(
                    [1097, 542, 434, 38],
                    "旧题未记武器的部分只计入个人成长",
                    20,
                    SEAL,
                );
            }
        } else {
            self.book([1108, 391, 412, 60], "每个人都有自己的步子。", 31, INK);
            self.txt(
                [1108, 470, 412, 50],
                "今天愿意再试一次，就又往前走了一步。",
                24,
                DIM,
            );
        }
        if count > 1 {
            self.button(
                [1108, 601, 137, 64],
                "上一件",
                23,
                PAPER,
                JourneyStep(false),
            );
            self.txt([1247, 601, 134, 64], format!("{n} / {count}"), 26, INK);
            self.button([1383, 601, 137, 64], "下一件", 23, PAPER, JourneyStep(true));
        } else {
            self.block([1121, 591, 386, 2], 0xdfbb8d, 0);
            self.book(
                [1100, 604, 428, 67],
                if complete {
                    "高三 · 成长留念"
                } else {
                    "每一次尝试都算数"
                },
                34,
                SEAL,
            );
        }

        self.block([49, 741, 1502, 2], LINE, 0);
        let (letter, reply) = dedication(
            tier,
            id,
            history.corrected > 0 && s.public,
            total > p.correct && s.public,
        );
        self.book(
            [65, 755, 1470, 70],
            format!("{}，{letter}", p.name),
            41,
            GOLD_INK,
        );
        self.txt(
            [68, 830, 1464, 45],
            format!("{reply}　　—— {name}"),
            26,
            WHITE,
        );
    }
}

fn dedication(tier: usize, id: u8, corrected: bool, retried: bool) -> (&'static str, &'static str) {
    if tier == TIERS.len() - 1 {
        use armory::Pattern::*;
        let reply = match armory::weapon(id).pattern {
            _ if id == 57 => "高三这一年，你一次次低头提笔，给了我飞起来的力量。",
            Bow(_) | Bolt(_) | FanBolt(_) => {
                "你曾把一道题读了又读。每一次，都像拉开弓，离心里的目标更近了一点。"
            }
            Blade | Thrust | Smash => "你在草稿纸上写过的每一笔，都曾悄悄磨亮我的锋芒。",
            Laser(_) | Beam | Rail(_) => "你低头读书的那些清晨，攒成了我今天的光。",
            Disc(_) | Ricochet(_) | Throw(_) => {
                "那些反复翻回去的书页，我都记得。你看，我们真的走到了这里。"
            }
            _ => "是你一次次提笔，让我发出了光。能陪你走过高三，是我的荣幸。",
        };
        return ("这件神器，是你亲手创造的。", reply);
    }
    if corrected {
        return (
            "上次难住你的题，这次你答对了。",
            "你愿意再翻开那一页的时候，我们就已经往前走了。",
        );
    }
    match tier {
        0 => (
            "高三这一路，我陪你走。",
            "第一次举手也许需要一点勇气。准备好了，我们就一起出发。",
        ),
        1 if retried => (
            "答错的那一天，我们也往前走了一步。",
            "我记得你每一次举手，也期待下一次。",
        ),
        1 => (
            "看，我们已经走过了最初的几步。",
            "每一次认真读题，都会让我多一点光。",
        ),
        2 => (
            "有些题要见上好几面，才会成为老朋友。",
            "把它再读一遍吧，我陪着你。",
        ),
        3 => (
            "那些看似平常的练习，正在改变我们。",
            "每当你弄懂一个字，我就再亮一点。",
        ),
        _ => (
            "走到这里，你已经提笔很多次了。",
            "别急着和谁比快慢。下一道题，我们一起想。",
        ),
    }
}
