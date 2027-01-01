use crate::armory::{self, Loadout};
use crate::art;
#[path = "app/correction.rs"]
mod correction;
#[path = "app/duel.rs"]
mod duel;
#[path = "app/journey.rs"]
mod journey;
#[path = "app/loadout.rs"]
mod loadout;
#[path = "app/practice.rs"]
mod practice;
use crate::camera::Camera;
use crate::game::{Attack, Game, Mode, Phase, WORDS, pool, word_total};
use crate::store::{Player, Rank, Store, random_avatar};
use crate::wardrobe::{self, Fitting};
pub use correction::AnswerEditor;
pub use journey::JourneyCard;
pub use loadout::{Armory, Filter, GRID, Motion};
pub use practice::{MEDALS_PER_PAGE, PracticeCard};
use rune::{Key, KeyEvent, Mods, Pixels, TextEdit, Tx};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const TEAM: [&str; 2] = ["红队", "蓝队"];
pub const AWARD_SECONDS: f64 = 2.4;
pub const PARTS: [(&str, &[&str]); 8] = [
    (
        "发型",
        &[
            "短碎发",
            "齐刘海",
            "高马尾",
            "短卷",
            "斜分",
            "直发",
            "侧马尾",
            "蓬松卷",
            "短刺",
            "短波波",
            "双马尾",
            "细卷",
            "短寸",
            "长直发",
            "丸子头",
            "大波浪",
        ],
    ),
    (
        "眼睛",
        &[
            "圆眼",
            "杏眼",
            "细长眼",
            "笑眼",
            "大圆眼",
            "长睫毛",
            "平眼",
            "弯弯眼",
            "星眸",
            "眯眼",
        ],
    ),
    (
        "鼻子",
        &["小点", "短线", "微翘", "小三角", "一字", "小弧线"],
    ),
    (
        "嘴巴",
        &[
            "浅笑",
            "露齿笑",
            "抿嘴",
            "开怀",
            "微张",
            "短弧",
            "小口",
            "微翘",
        ],
    ),
    ("配饰", &["无", "圆眼镜", "方眼镜", "发卡", "头带"]),
    ("战袍", &["朱红", "青蓝", "竹绿", "藤紫", "金黄", "湖青"]),
    ("发色", &["墨黑", "深褐", "蓝黑", "栗棕", "银灰"]),
    ("肤色", &["自然", "亮白", "小麦", "深棕"]),
];

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Screen {
    Play,
    Players,
    New,
    Photo,
    Dress,
    Wardrobe,
    Armory,
    Board,
    Teacher,
    Setup,
    Classes,
    Help,
    Review,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Ask {
    RevealAnswer,
    Restart(usize),
    Begin(Mode, usize),
    Remove(i64),
    Invite,
    Revoke(bool),
    Buy(i64, usize, u8),
    Evolve(i64, u8, u8),
    Clear,
    Undo,
    Exit,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Page(Screen),
    Pick(usize, usize),
    EditAnswer(usize),
    ChooseAnswer(usize),
    ResetAnswer,
    SaveAnswer,
    OpenArmory,
    PlayerArmory(i64),
    OpenPractice(i64),
    PracticePage(usize),
    RefreshPractice,
    ClosePractice,
    WardrobeRoles,
    CaptainArmory(usize),
    Browse(Filter),
    Recipe(Option<usize>),
    ExpandTrial(bool),
    PrevSample,
    NextSample,
    RandomSample,
    TryFall(usize),
    ArmPage(usize),
    TryWeapon(u8),
    TryMastery(usize),
    OpenJourney,
    AnswerJourney(usize),
    CloseJourney,
    JourneyStep(bool),
    OpenRoles,
    ReadStory(Option<usize>),
    CloseRoles(bool),
    TakeSet,
    ViewMotion(Option<Motion>),
    ChooseRole(u8),
    TestStrike(u16),
    LeaveArmory(bool),
    Next,
    SelectSide(usize),
    Seat(Option<i64>),
    Assign(i64, Option<usize>),
    List(usize),
    NewRandom(usize),
    Roll,
    RandomName,
    Camera,
    Snap,
    Choose(usize),
    Part(usize, i8),
    Save(Option<usize>),
    Edit(i64),
    Outfit(i64),
    Category(usize),
    TryOn(u8),
    PreviewForm(u8),
    WholeSet,
    Pose(usize),
    CloseUp(bool),
    ShowDuel(bool),
    Wear,
    LeaveShop,
    RankMode(bool),
    BoardKind(Option<usize>),
    Configure(Mode),
    Amount(usize),
    Begin,
    Classroom(i64),
    AddClass,
    Grade(usize),
    ClassNo(i8),
    Big,
    Quiet,
    SwitchKeys,
    Full,
    Public,
    Confirm(Ask),
    Yes,
    Cancel,
    Dismiss,
    StopFx,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Show {
    Skill,
    Battle,
}
use crate::art::BEAT;
pub fn battle_beat(age: f64) -> (usize, f32) {
    let units = age.max(0.) / BEAT;
    let beat = (units as usize).min(2);
    (beat, (units - beat as f64).min(1.) as f32)
}
pub struct State {
    pub g: Game,
    pub db: Store,
    pub screen: Screen,
    pub members: Vec<Player>,
    pub ranks: Vec<Rank>,
    pub board_kind: Option<usize>,
    growth_rows: Vec<Rank>,
    pub awards_until: f64,
    pub class_list: Vec<(i64, String)>,
    pub cumulative: bool,
    pub selected_mode: Mode,
    pub amount: usize,
    pub mistakes: usize,
    pub cleared: usize,
    pub checkpoint: Option<usize>,
    pub side: usize,
    pub page: usize,
    pub grade: usize,
    pub class_no: usize,
    pub nickname: TextEdit,
    pub class_name: TextEdit,
    pub draft: [u8; 8],
    pub variants: Option<[[u8; 8]; 3]>,
    pub editing: Option<i64>,
    pub camera: Option<Camera>,
    pub video: Pixels,
    pub snapping: bool,
    pub scenery: Pixels,
    pub arms: [Pixels; 3],
    pub fitting: Option<Fitting>,
    pub loadout: Loadout,
    guests: [Loadout; 2],
    pub armory: Option<Armory>,
    pub journey: Option<JourneyCard>,
    pub practice: Option<PracticeCard>,
    sync_due: f64,
    sync_version: Option<i64>,
    pub answer_editor: Option<AnswerEditor>,
    icons: RefCell<HashMap<(usize, u8, usize), Pixels>>,
    pub message: Option<String>,
    pub ask: Option<Ask>,
    pub quiet: bool,
    pub big: bool,
    classic_keys: bool,
    pub public: bool,
    pub volatile: bool,
    pub show: Option<(Show, f64)>,
    pub promotion: [Option<usize>; 2],
    question_clock: duel::QuestionClock,
    pub now: f64,
    pub notice: String,
    pub notice_until: f64,
    portraits: RefCell<HashMap<[u8; 8], Pixels>>,
    scene_due: f64,
    video_due: f64,
    camera_started: f64,
    lock_until: f64,
}
pub fn demo() -> bool {
    cfg!(test)
        || std::env::args().any(|v| {
            matches!(
                v.as_str(),
                "--snap" | "--scene" | "--script" | "--dump-tree" | "--headless"
            )
        })
        || std::env::var_os("WORD_ARMY_TEST").is_some()
}
fn load(path: impl AsRef<Path>) -> Result<(Store, Game), String> {
    let db = Store::open(path)?;
    let g = db.load()?;
    Ok((db, g))
}
impl State {
    pub fn init(path: Result<PathBuf, String>) -> Self {
        let temporary = path.as_deref().is_ok_and(|p| p == Path::new(":memory:"));
        let (db, g, warning) = match path.and_then(load) {
            Ok((db, g)) => (db, g, None),
            Err(e) => {
                let (db, g) = load(":memory:").expect("启动本地课堂失败");
                (
                    db,
                    g,
                    Some(format!("无法打开档案，本次为临时演练，关闭后不保存。{e}")),
                )
            }
        };
        let resumed_ms = g.pending.map_or(0, |p| p.elapsed_ms);
        let mut s = Self {
            sync_due: 0.,
            sync_version: db.data_version().ok(),
            db,
            g,
            volatile: temporary || warning.is_some(),
            message: warning,
            screen: Screen::Play,
            members: vec![],
            ranks: vec![],
            board_kind: None,
            growth_rows: vec![],
            awards_until: 0.,
            class_list: vec![],
            cumulative: true,
            selected_mode: Mode::Classic,
            amount: 9,
            mistakes: 0,
            cleared: 0,
            checkpoint: None,
            side: 0,
            page: 0,
            grade: 1,
            class_no: 1,
            nickname: TextEdit::new(""),
            class_name: TextEdit::new(""),
            draft: random_avatar(),
            variants: None,
            editing: None,
            camera: None,
            video: Pixels::new(),
            snapping: false,
            scenery: Pixels::new(),
            arms: std::array::from_fn(|k| Pixels::from_rgba(16, 16, art::weapon(k))),
            fitting: None,
            loadout: Loadout::default(),
            guests: std::array::from_fn(Loadout::guest),
            armory: None,
            journey: None,
            practice: None,
            answer_editor: None,
            icons: RefCell::new(HashMap::new()),
            quiet: false,
            big: false,
            classic_keys: false,
            public: true,
            ask: None,
            show: None,
            promotion: [None; 2],
            question_clock: duel::QuestionClock::new(0., resumed_ms),
            now: 0.,
            notice: String::new(),
            notice_until: 0.,
            portraits: RefCell::new(HashMap::new()),
            scene_due: 0.,
            video_due: 0.,
            camera_started: 0.,
            lock_until: 0.,
        };
        if let Err(e) = s.refresh() {
            s.message = Some(e)
        }
        s.draw();
        s
    }
    // Only the original score table determines who joins the captain.
    pub fn board_rows(&self) -> &[Rank] {
        if self.board_kind.is_some() {
            &self.growth_rows
        } else {
            &self.ranks
        }
    }
    pub fn refresh(&mut self) -> Result<(), String> {
        let mut members = self.db.players(self.g.class_id)?;
        self.class_list = self.db.classes()?;
        let ranks = self.db.ranks(&self.g, self.cumulative)?;
        if self.public {
            // Preserve the leaderboard's order for tied scores. Unranked students
            // follow the ranked rows in the same name order as the class list.
            let positions: HashMap<i64, usize> = ranks
                .iter()
                .enumerate()
                .map(|(i, r)| (r.player.id, i))
                .collect();
            members.sort_by_key(|p| positions.get(&p.id).copied().unwrap_or(usize::MAX));
        }
        self.growth_rows.clear();
        if self.screen == Screen::Board
            && self.public
            && let Some(kind) = self.board_kind
        {
            self.growth_rows = self
                .db
                .growth_ranks(&self.g, self.cumulative, kind, &members)?;
        }
        self.members = members;
        self.ranks = ranks;
        if self.screen == Screen::Board && !self.quiet && !self.board_rows().is_empty() {
            self.awards_until = self.now + AWARD_SECONDS;
        } else {
            self.awards_until = 0.;
        }
        self.scene_due = 0.;
        Ok(())
    }
    pub fn teammates(&self, side: usize) -> impl Iterator<Item = &Player> {
        self.members
            .iter()
            .filter(move |p| p.team == Some(side) && !self.g.players.contains(&Some(p.id)))
    }
    pub fn role(&self, p: &Player) -> String {
        if let Some(team) = self.g.players.iter().position(|&id| id == Some(p.id)) {
            return format!("{}主将", TEAM[team]);
        }
        let Some(team) = p.team else {
            return "未分队".to_owned();
        };
        let pos = self.teammates(team).position(|m| m.id == p.id).unwrap_or(3);
        if pos < 3 {
            format!("{} · {}号位", TEAM[team], pos + 1)
        } else {
            format!("{}候补", TEAM[team])
        }
    }
    fn team_parts(&self, i: usize) -> [u8; 8] {
        self.member(i).map_or(
            [[0, 1, 2, 0, 0, 0, 0, 0], [2, 0, 0, 1, 3, 1, 2, 0]][i],
            |p| p.avatar,
        )
    }
    pub(crate) fn lineup(&self) -> art::Lineup {
        std::array::from_fn(|side| {
            let mut slots = [None; 4];
            slots[0] = Some(self.team_parts(side));
            for (slot, member) in slots[1..].iter_mut().zip(self.teammates(side)) {
                *slot = Some(member.avatar);
            }
            slots
        })
    }
    pub fn styles(&self) -> art::Styles {
        std::array::from_fn(|side| {
            let mut slots = [[0; 3]; 4];
            if let Some(player) = self.member(side) {
                slots[0] = player.style;
                slots[0][2] = art::companion_form(player.style[2], player.form);
            }
            for (slot, p) in slots[1..].iter_mut().zip(self.teammates(side)) {
                *slot = p.style;
                slot[2] = art::companion_form(p.style[2], p.form);
            }
            slots
        })
    }
    pub fn icon(&self, slot: usize, id: u8, weapon: usize) -> Pixels {
        let key = (slot, id, if slot == 0 { weapon } else { 0 });
        self.icons
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| Pixels::from_rgba(40, 40, art::item_icon(slot, id, weapon)))
            .clone()
    }
    pub fn arm(&self, id: u8, weapon: usize) -> Pixels {
        if id == 0 {
            self.arms[weapon].clone()
        } else {
            self.icon(0, id, weapon)
        }
    }
    pub fn open_shop(&mut self, id: i64) -> Result<(), String> {
        if !matches!(self.screen, Screen::Players | Screen::Play)
            || (self.screen == Screen::Play && !self.g.players.contains(&Some(id)))
        {
            return Ok(());
        }
        let p = self
            .members
            .iter()
            .find(|p| p.id == id)
            .ok_or("请先选择本班玩家")?;
        let items = self.db.closet(self.g.class_id, id)?;
        let (squad, side) = self.preview_squad(Some(id), self.side, p.avatar);
        let mut fitting = Fitting::new(p, (self.screen, self.page), items, squad, side);
        fitting.draw(if self.quiet { 0. } else { self.now as f32 });
        self.fitting = Some(fitting);
        self.navigate(Screen::Wardrobe)
    }
    fn apply_outfit(&mut self, player: i64, slot: usize, id: u8, buy: bool) -> Result<(), String> {
        let Some(f) = &mut self.fitting else {
            return Ok(());
        };
        if self.screen != Screen::Wardrobe
            || f.duel.is_some()
            || (player, slot, id) != (f.player, f.slot, f.id())
            || (f.partner_selected() && (!buy || f.form != 1))
        {
            return Ok(());
        }
        f.items = self.db.wear(self.g.class_id, player, slot, id, buy)?;
        f.sparkle_until = if self.quiet { 0. } else { self.now + 1.1 };
        self.refresh()
    }
    fn apply_form(&mut self, player: i64, id: u8, form: u8, pay: bool) -> Result<(), String> {
        let Some(f) = &mut self.fitting else {
            return Ok(());
        };
        if self.screen != Screen::Wardrobe
            || f.duel.is_some()
            || !f.partner_selected()
            || (player, id, form) != (f.player, f.id(), f.form)
        {
            return Ok(());
        }
        f.items = self
            .db
            .change_form(self.g.class_id, player, id, form, pay)?;
        f.sparkle_until = if self.quiet { 0. } else { self.now + 1.1 };
        if pay {
            f.closeup = true;
            let text = format!(
                "{}进化成功 · 解锁「{}」",
                f.name(),
                wardrobe::move_name(id, form)
            );
            self.alert(text);
        }
        self.refresh()
    }
    pub fn available_count(&self) -> usize {
        match self.selected_mode {
            Mode::Word(i) => word_total(i),
            Mode::Campaign => word_total(self.cleared % WORDS.len()),
            Mode::Mistakes => self.mistakes,
            Mode::Review => self.g.wrong.len(),
            _ => pool().len(),
        }
    }
    pub fn round_size(&self) -> usize {
        let count = self.available_count();
        if self.amount == 0 || self.selected_mode == Mode::Campaign {
            count
        } else {
            count.min(self.amount)
        }
    }
    pub fn configure(&mut self, mode: Mode) -> Result<(), String> {
        self.mistakes = self.db.mistake_count(&self.g)?;
        self.cleared = self.db.campaign_progress(self.g.class_id)?;
        self.checkpoint = self
            .db
            .campaign_checkpoint(self.g.class_id)?
            .map(|c| c.idx + 1);
        self.selected_mode = mode;
        if self.amount == 0 && !matches!(mode, Mode::Mistakes | Mode::Word(_)) {
            self.amount = 9
        }
        self.navigate(Screen::Setup)
    }
    pub fn class_label(&self) -> &str {
        self.class_list
            .iter()
            .find(|p| p.0 == self.g.class_id)
            .map(|p| p.1.as_str())
            .unwrap_or("本班")
    }
    pub fn member(&self, i: usize) -> Option<&Player> {
        let id = self.g.players[i]?;
        self.members.iter().find(|p| p.id == id)
    }
    pub fn player_name(&self, i: usize) -> &str {
        self.member(i).map_or("自由上场", |p| p.name.as_str())
    }
    pub fn answer_keys(&self) -> [&'static str; 2] {
        if self.classic_keys {
            ["ABCD", "1234"]
        } else {
            ["QWER", "UIOP"]
        }
    }
    fn play_key(&self, text: &str) -> Option<Action> {
        match (text.as_bytes(), self.g.phase) {
            ([key], Phase::Ready) => {
                let key = char::from(key.to_ascii_uppercase());
                self.answer_keys()
                    .into_iter()
                    .enumerate()
                    .find_map(|(side, keys)| {
                        keys.find(key).map(|option| Action::Pick(side, option))
                    })
            }
            (b" ", Phase::Battle) if !self.g.hp_mode && self.show.is_some() => Some(Action::StopFx),
            (b" ", Phase::Battle | Phase::Reveal) => Some(Action::Next),
            _ => None,
        }
    }
    pub fn portrait(&self, parts: [u8; 8]) -> Pixels {
        let mut cache = self.portraits.borrow_mut();
        if cache.len() > 128 {
            cache.clear()
        }
        cache
            .entry(parts)
            .or_insert_with(|| Pixels::from_rgba(36, 36, art::avatar(parts)))
            .clone()
    }
    pub fn team_avatar(&self, i: usize) -> Pixels {
        self.portrait(self.team_parts(i))
    }
    pub fn available(&self, target: Screen) -> bool {
        if self.g.pending.is_some() {
            return target == Screen::Play;
        }
        match target {
            Screen::Armory => self.armory.is_some(),
            Screen::Board => self.public,
            Screen::Wardrobe => self.fitting.is_some(),
            _ => true,
        }
    }
    fn alert(&mut self, t: impl Into<String>) {
        self.notice = t.into();
        self.notice_until = self.now + 1.9
    }
    fn navigate(&mut self, to: Screen) -> Result<(), String> {
        if !self.available(to) {
            self.alert("请先完成本题");
            return Ok(());
        }
        self.camera = None;
        self.video = Pixels::new();
        self.snapping = false;
        self.show = None;
        self.promotion = [None; 2];
        self.scene_due = 0.;
        self.page = 0;
        self.notice_until = 0.;
        let from = self.screen;
        self.screen = to;
        self.armory = None;
        if to != Screen::Wardrobe {
            self.fitting = None;
        }
        if to == Screen::Classes {
            self.class_name = TextEdit::new("");
        }
        if to == Screen::Board || to == Screen::Players || to == Screen::Classes {
            self.refresh()?
        }
        if to == Screen::New && from != Screen::Photo {
            self.loadout = Loadout::default();
            self.editing = None;
            self.variants = None;
            self.draft = random_avatar()
        }
        Ok(())
    }
    fn renew(&mut self) -> Result<(), String> {
        self.nickname = TextEdit::new(self.db.random_name(self.g.class_id)?);
        Ok(())
    }
    fn save(&mut self) -> Result<(), String> {
        if let Err(e) = self.db.save(&mut self.g) {
            if let Ok(previous) = self.db.load() {
                self.g = previous
            }
            self.show = None;
            self.scene_due = 0.;
            return Err(format!("保存未完成，请检查磁盘空间。{e}"));
        }
        self.scene_due = 0.;
        Ok(())
    }
    fn enroll(&mut self, seat: Option<usize>) -> Result<(), String> {
        let name = self.nickname.text.trim();
        if name.is_empty() || name.chars().count() > 6 || name.chars().any(char::is_control) {
            return Err("请填写 1 至 6 个字的昵称，或点击换昵称。".into());
        }
        let id = if let Some(id) = self.editing {
            self.db
                .update_player(self.g.class_id, id, name, self.draft, self.loadout)?;
            id
        } else {
            self.db
                .add_armed_player(self.g.class_id, name, self.draft, self.loadout)?
                .id
        };
        self.editing = None;
        if let Some(side) = seat {
            self.g.seat(side, Some(id));
            self.save()?;
            self.refresh()?;
            self.navigate(Screen::Play)?;
            self.alert(format!("{} 加入{}", self.player_name(side), TEAM[side]))
        } else {
            self.navigate(Screen::Players)?;
            self.page = self
                .members
                .iter()
                .position(|p| p.id == id)
                .unwrap_or_default()
                / 12;
            self.alert("玩家档案已保存")
        }
        Ok(())
    }
    pub fn auto_class(&self) -> String {
        format!(
            "高{}（{}）班",
            ["一", "二", "三"][self.grade - 1],
            self.class_no
        )
    }
    pub fn battle_win(&self) -> Option<usize> {
        if self.g.hp_mode {
            return self
                .g
                .duel
                .last
                .filter(|hit| hit.knocked_out)
                .map(|hit| hit.attacker);
        }
        let [a, b] = self.g.power();
        (a != b).then_some(usize::from(a < b))
    }
    pub fn attack(&self, team: usize) -> Attack {
        let squad = self.squad();
        Attack {
            weapon: squad.kits[team][0].weapon,
            combo: squad.fusion(team),
        }
    }
    fn answering(&self) -> bool {
        self.screen == Screen::Play
            && self.g.phase == Phase::Ready
            && self.answer_editor.is_none()
            && self.ask.is_none()
            && self.message.is_none()
    }

    fn after_answer(&mut self) -> Result<(), String> {
        self.lock_until = self.now + 0.30;
        self.show = if self.quiet {
            None
        } else if self.g.duel.last.is_some() || self.g.attack().is_some() {
            Some((Show::Skill, self.now))
        } else if !self.g.hp_mode && self.g.phase == Phase::Battle {
            Some((Show::Battle, self.now))
        } else {
            None
        };
        self.save()?;
        self.promotion = [None; 2];
        if self.g.players.iter().any(Option::is_some)
            || self.g.bonus_mode && self.g.turns.len() == self.g.deck.len()
        {
            // Either student can advance, including on a draw or a miss.
            let previous = [self.captain(0).tier, self.captain(1).tier];
            self.refresh()?;
            for (side, tier) in previous.into_iter().enumerate() {
                let current = self.captain(side).tier;
                if self.public && self.member(side).is_some() && current > tier {
                    self.promotion[side] = Some(current);
                }
            }
        }
        Ok(())
    }
    pub fn growth_message(&self, side: usize) -> Option<String> {
        if !self.public || !matches!(self.g.phase, Phase::Reveal | Phase::Battle) {
            return None;
        }
        let turn = self.g.turns.last()?;
        let answer = turn.answer_for(side)?;
        let id = turn.players[side]?;
        answer.choice?;
        let p = self.members.iter().find(|p| p.id == id)?;
        let weapon = armory::weapon(answer.weapon()?);
        let earned = if answer.delta > 0 { 2 } else { 1 };
        let progress = match self.promotion[side] {
            Some(tier) if tier == armory::TIERS.len() - 1 => {
                return Some(format!("{}把{}练成了神器！", p.name, weapon.name));
            }
            Some(tier) => format!("进阶「{}」", armory::TIERS[tier]),
            None => format!("成长 +{earned}"),
        };
        Some(format!("{}的{} · {progress}", p.name, weapon.name))
    }
    pub fn visible_flags(&self) -> [usize; 2] {
        if self.g.hp_mode {
            let mut wins = self.g.duel.wins;
            if !self.duel_landed()
                && let Some(side) = self.battle_win()
            {
                wins[side] -= 1;
            }
            return wins;
        }
        let mut flags = self.g.flags;
        let pending = match self.show {
            Some((Show::Skill, _)) => true,
            Some((Show::Battle, start)) => {
                let (beat, u) = battle_beat(self.now - start);
                beat < 2 || u < art::RELEASE
            }
            None => false,
        };
        if pending
            && self.g.phase == Phase::Battle
            && let Some(i) = self.battle_win()
        {
            flags[i] = flags[i].saturating_sub(1);
        }
        flags
    }
    fn duration(&self, show: Show) -> f64 {
        match show {
            Show::Skill if self.g.hp_mode => self.duel_duration(),
            Show::Skill => self
                .g
                .attack()
                .map_or(0., |(_, _, lv)| armory::duration(lv)),
            Show::Battle if self.battle_win().is_some() => art::FALL_AT + art::FALL,
            Show::Battle => 3. * BEAT,
        }
    }
    pub fn fall(&self) -> Option<(usize, usize, f32)> {
        if self.g.hp_mode {
            return self.duel_fall();
        }
        let age = match self.show {
            Some((Show::Battle, start)) => self.now - start - art::FALL_AT,
            // Keep the landing visible while the class reads the explanation.
            None if self.g.phase == Phase::Battle => art::FALL,
            _ => return None,
        };
        if age < 0. {
            return None;
        }
        let loser = 1 - self.battle_win()?;
        let variant =
            (self.g.match_id.unsigned_abs() as usize + self.g.idx / 3) % art::FALL_NAMES.len();
        Some((loser, variant, (age / art::FALL).min(1.) as f32))
    }
    fn request(&mut self, action: Action, tx: &mut Tx) -> Result<(), String> {
        use Action::*;
        if self.message.is_some() {
            if action == Dismiss {
                self.message = None;
            }
            return Ok(());
        }
        if self.ask.is_some() && !matches!(action, Yes | Cancel) {
            return Ok(());
        }
        if self.answer_editor.is_some() {
            return self.edit_answer(action, tx);
        }
        if self.practice.is_some() {
            return self.practice_action(action, tx);
        }
        if let Some(card) = &mut self.journey {
            match action {
                CloseJourney => self.journey = None,
                JourneyStep(forward) => card.step(forward),
                Full => tx.toggle_full_screen(),
                _ => {}
            }
            return Ok(());
        }
        // No changing players, loadouts or the answer key between submissions.
        if self.g.pending.is_some()
            && !matches!(
                action,
                Pick(..) | Confirm(Ask::Undo | Ask::Exit) | Full | Yes | Cancel
            )
        {
            return Ok(());
        }
        // Ignore stray taps on the result controls. Nothing delays either side's first answer.
        if self.now < self.lock_until && matches!(action, Next | StopFx | Confirm(Ask::Undo)) {
            return Ok(());
        }
        match action {
            Page(to) => self.navigate(to)?,
            OpenPractice(id) => self.open_practice(id)?,
            EditAnswer(index) => match self.screen {
                Screen::Play if index == self.g.idx && self.g.phase == Phase::Ready => {
                    self.ask = Some(Ask::RevealAnswer);
                }
                Screen::Play if index == self.g.idx && self.g.phase != Phase::End => {
                    self.open_answer_editor(index);
                }
                Screen::Review if index < self.g.turns.len() => self.open_answer_editor(index),
                _ => {}
            },
            OpenJourney => self.open_journey()?,
            AnswerJourney(side) if side < 2 && self.public => self.open_answer_journey(side)?,

            OpenArmory if matches!(self.screen, Screen::New | Screen::Dress) => {
                self.open_armory(self.editing, self.side)?
            }
            OpenArmory | WardrobeRoles if self.screen == Screen::Wardrobe => {
                if let Some(f) = self.fitting.as_ref()
                    && f.duel.is_none()
                {
                    self.open_armory(Some(f.player), self.side)?;
                    if action == WardrobeRoles && self.screen == Screen::Armory {
                        self.browse(OpenRoles);
                    }
                }
            }
            PlayerArmory(id) if self.screen == Screen::Players => {
                self.open_armory(Some(id), self.side)?
            }
            CaptainArmory(side) if self.screen == Screen::Play && side < 2 => {
                self.open_armory(self.g.players[side], side)?
            }
            ExpandTrial(_) | PrevSample | NextSample | RandomSample | TryFall(_) | Recipe(_)
            | Browse(_) | ArmPage(_) | TryWeapon(_) | TryMastery(_) | OpenRoles | ReadStory(_)
            | CloseRoles(_) | TakeSet | ViewMotion(_) | ChooseRole(_) | TestStrike(_) => {
                self.browse(action)
            }
            LeaveArmory(apply) => self.leave_armory(apply)?,
            Outfit(id) => self.open_shop(id)?,
            LeaveShop => {
                if let Some((to, page)) = self.fitting.as_ref().map(|f| f.origin) {
                    self.navigate(to)?;
                    self.page = page;
                }
            }
            ShowDuel(on) => {
                if let Some(f) = &mut self.fitting {
                    if on && self.quiet {
                        self.alert("教师台已关闭动效");
                    } else {
                        f.duel = on.then_some(self.now);
                        self.notice_until = 0.;
                        self.scene_due = 0.;
                    }
                }
            }
            Category(_) | TryOn(_) | PreviewForm(_) | Pose(_) | WholeSet | CloseUp(_) => {
                if let Some(f) = &mut self.fitting {
                    if f.duel.is_some() {
                        return Ok(());
                    }
                    match action {
                        Category(tab) if tab < wardrobe::TABS.len() => f.select_tab(tab),
                        TryOn(id) if wardrobe::price(f.slot, id).is_some() => f.select_item(id),
                        PreviewForm(form @ 1..=3) if f.partner_selected() => f.form = form,
                        CloseUp(on) => f.closeup = on,
                        Pose(k) if k < 4 => f.sample = Some(k),
                        Pose(4) => f.sample = None,
                        WholeSet => f.try_set(),
                        _ => return Ok(()),
                    }
                    f.sparkle_until = 0.;
                    self.notice_until = 0.;
                    self.scene_due = 0.;
                }
            }
            Wear => {
                if let Some(f) = &self.fitting
                    && !f.wearing()
                    && f.duel.is_none()
                    && f.prerequisite().is_none()
                {
                    if f.owned() {
                        if f.partner_selected() {
                            self.apply_form(f.player, f.id(), f.form, false)?;
                        } else {
                            self.apply_outfit(f.player, f.slot, f.id(), false)?;
                        }
                    } else if f.items.balance >= f.cost() {
                        self.ask = Some(if f.partner_selected() && f.form > 1 {
                            Ask::Evolve(f.player, f.id(), f.form)
                        } else {
                            Ask::Buy(f.player, f.slot, f.id())
                        });
                    }
                }
            }
            Pick(team, k) if self.screen == Screen::Play && team < 2 => {
                let elapsed_ms = self.question_clock.elapsed_ms(tx.input_time(), self.now);
                if self.g.answer_at_ms(team, k, self.attack(team), elapsed_ms) {
                    if self.g.pending.is_some() {
                        self.save()?;
                    } else {
                        self.after_answer()?;
                    }
                }
            }
            Next if self.screen == Screen::Play && self.g.next() => {
                self.show = None;
                self.lock_until = self.now + 0.18;
                self.promotion = [None; 2];
                self.save()?;
            }
            StopFx => {
                self.show = None;
                self.scene_due = 0.
            }
            SelectSide(i) => self.side = i,
            Seat(id) => {
                if self.g.seat(self.side, id) {
                    self.save()?;
                    self.refresh()?;
                    self.alert(format!("{}已上场", self.player_name(self.side)));
                    self.side = 1 - self.side
                }
            }
            Assign(id, team) if self.screen == Screen::Players => {
                self.db.assign_team(&self.g, id, team)?;
                self.refresh()?;
            }
            List(n) => self.page = n,
            NewRandom(i) => {
                self.editing = None;
                self.draft = random_avatar();
                self.renew()?;
                self.enroll(Some(i))?
            }
            Roll => {
                if self.screen != Screen::Dress {
                    self.renew()?;
                    self.editing = None
                }
                self.draft = random_avatar();
                self.variants = None;
                self.navigate(Screen::Dress)?
            }
            Camera => {
                self.renew()?;
                self.editing = None;
                self.navigate(Screen::Photo)?;
                self.camera_started = self.now;
                self.video_due = 0.;
                self.camera = Some(crate::camera::Camera::open());
            }
            Snap if !self.snapping && self.video.size().0 > 0 => {
                if let Some(cam) = &self.camera {
                    cam.snap();
                    self.snapping = true;
                    self.camera_started = self.now;
                }
            }
            Choose(i) => {
                if let Some(v) = self.variants {
                    self.draft = v[i]
                }
            }
            Edit(id) => {
                if let Some(p) = self.members.iter().find(|p| p.id == id) {
                    self.editing = Some(id);
                    self.variants = None;
                    self.draft = p.avatar;
                    self.loadout = p.loadout;
                    self.nickname = TextEdit::new(p.name.clone());
                    self.navigate(Screen::Dress)?
                }
            }
            RandomName => self.renew()?,
            Part(i, d) => {
                self.draft[i] = (self.draft[i] as i8 + d).rem_euclid(PARTS[i].1.len() as i8) as u8
            }
            Save(i) => self.enroll(i)?,
            BoardKind(kind) if self.screen == Screen::Board && self.public => {
                if kind.is_some_and(|i| i >= crate::growth::BOARD_NAMES.len()) {
                    return Ok(());
                }
                self.board_kind = kind;
                self.page = 0;
                self.refresh()?
            }
            RankMode(on) => {
                self.cumulative = on;
                self.page = 0;
                self.refresh()?
            }
            Configure(mode) => self.configure(mode)?,
            Amount(n) => self.amount = n,
            Begin => {
                if self.round_size() == 0 {
                    return Err("当前选手没有待订正的历史错题，请换选手或选择其他模式。".into());
                }
                if self.selected_mode == Mode::Campaign
                    && self.g.mode == Mode::Campaign
                    && self.g.phase != Phase::End
                {
                    self.navigate(Screen::Play)?;
                } else {
                    self.ask = Some(Ask::Begin(
                        self.selected_mode,
                        if self.selected_mode == Mode::Campaign {
                            0
                        } else {
                            self.amount
                        },
                    ));
                }
            }
            Classroom(id) => {
                self.g = self.db.switch(id)?;
                self.guests = std::array::from_fn(Loadout::guest);
                self.refresh()?;
                self.navigate(Screen::Play)?
            }
            AddClass => {
                let label = self.class_name.text.trim();
                let name = if label.is_empty() {
                    self.auto_class()
                } else {
                    label.to_owned()
                };
                if name.chars().count() > 14 {
                    return Err("班级名请控制在 14 个字内。".into());
                }
                self.g = self.db.create_class(&name)?;
                self.guests = std::array::from_fn(Loadout::guest);
                self.refresh()?;
                self.navigate(Screen::Play)?;
            }
            Grade(i) => self.grade = i,
            ClassNo(d) => {
                self.class_no = (self.class_no as i32 + d as i32 - 1).rem_euclid(99) as usize + 1
            }
            Big => self.big = !self.big,
            SwitchKeys => self.classic_keys = !self.classic_keys,
            Quiet => {
                self.quiet = !self.quiet;
                self.show = None;
                self.scene_due = 0.
            }
            Full => tx.toggle_full_screen(),
            Public => {
                self.public = !self.public;
                self.refresh()?;
            }
            Confirm(a) => self.ask = Some(a),
            Cancel => self.ask = None,
            Yes => match self.ask.take() {
                Some(Ask::RevealAnswer) => self.open_answer_editor(self.g.idx),
                Some(Ask::Buy(player, slot, id)) => self.apply_outfit(player, slot, id, true)?,
                Some(Ask::Evolve(player, id, form)) => self.apply_form(player, id, form, true)?,
                Some(Ask::Begin(mode, n)) => {
                    self.db.start(&mut self.g, mode, n)?;
                    self.refresh()?;
                    self.navigate(Screen::Play)?;
                }
                Some(Ask::Restart(n)) => {
                    self.db.restart(&mut self.g, n)?;
                    self.refresh()?;
                    self.navigate(Screen::Play)?
                }
                Some(Ask::Undo) => {
                    if self.g.undo() {
                        self.save()?;
                        self.refresh()?;
                        self.navigate(Screen::Play)?;
                        self.alert("已撤销，两队可重新选答")
                    } else {
                        self.alert("暂无可撤销的作答")
                    }
                }
                Some(Ask::Remove(id)) => {
                    self.db.delete_player(&mut self.g, id)?;
                    self.refresh()?;
                    self.navigate(Screen::Players)?
                }
                Some(Ask::Clear) => {
                    self.db.clear(&mut self.g)?;
                    self.refresh()?;
                    self.navigate(Screen::Play)?
                }
                Some(Ask::Exit) => tx.quit(),
                Some(Ask::Invite | Ask::Revoke(_)) | None => {}
            },
            _ => {}
        }
        Ok(())
    }
    pub fn act(&mut self, action: Action, tx: &mut Tx) {
        self.now = tx.clock();
        let answering = self.answering();
        if let Err(err) = self.request(action, tx) {
            self.message = Some(err)
        }
        if !answering && self.answering() && self.g.pending.is_none() {
            self.question_clock = duel::QuestionClock::new(self.now, 0);
        }
        tx.request_poll();
    }
    pub(crate) fn effect(&self, hands: &[Vec<usize>; 2]) -> Option<(usize, usize, f32)> {
        let (show, start) = self.show?;
        let age = (self.now - start).max(0.);
        Some(match show {
            Show::Skill => return None,
            Show::Battle => {
                let (beat, u) = battle_beat(age);
                let kind = if beat == 2 {
                    // Both commanders always meet. The previously scored result drives recoil.
                    self.battle_win().unwrap_or(2)
                } else {
                    formation(&hands[beat])
                        .0
                        .unwrap_or_else(|| hands[beat].last().copied().unwrap_or(1))
                };
                (beat, kind, u)
            }
        })
    }
    fn draw(&self) {
        if self.g.hp_mode {
            return self.draw_duel();
        }
        let hands =
            std::array::from_fn(|i| self.g.armies[i].iter().map(|p| p.kind).collect::<Vec<_>>());
        let elite =
            std::array::from_fn(|i| self.g.armies[i].iter().map(|p| p.elite).collect::<Vec<_>>());
        let mut squad = self.squad();
        let cue = if let Some((Show::Skill, start)) = self.show
            && let Some((team, attack, level)) = self.g.attack()
        {
            squad.kits[team][0].weapon = attack.weapon;
            let u = ((self.now - start) / armory::duration(level)).clamp(0., 1.) as f32;
            Some(art::Cue::Volley {
                team,
                level,
                combo: attack.combo,
                u,
            })
        } else if let Some((loser, variant, u)) = self.fall() {
            Some(art::Cue::Fall { loser, variant, u })
        } else {
            self.effect(&hands)
                .map(|(actor, kind, u)| art::Cue::Battle(actor, kind, u))
        };
        let data = art::armed_scene(
            if self.quiet { 0. } else { self.now as f32 },
            &hands,
            &elite,
            &squad,
            cue,
        );
        self.scenery.set(480, 132, data);
    }
}
pub fn formation(hand: &[usize]) -> (Option<usize>, &'static str) {
    for k in 0..3 {
        let count = hand.iter().filter(|&&v| v == k).count();
        if count >= 2 {
            return (
                Some(k),
                [
                    ["连弩阵", "箭雨阵"],
                    ["连斩阵", "破阵刀"],
                    ["铁壁阵", "反震阵"],
                ][k][count - 2],
            );
        }
    }
    (
        None,
        match hand.len() {
            0 => "待命",
            1 => "集结中",
            _ => "散阵",
        },
    )
}
pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    s.now = now;
    let mut changed = false;
    let mut wake = |d: f64| tx.wake_after(Duration::from_secs_f64(d.max(0.)));
    changed |= s.poll_practice(now, &mut wake);
    if s.notice_until > 0. {
        if now >= s.notice_until {
            s.notice_until = 0.;
            changed = true
        } else {
            wake(s.notice_until - now)
        }
    }
    if s.screen == Screen::Board && s.awards_until > 0. {
        if now >= s.awards_until {
            s.awards_until = 0.;
            changed = true;
        } else {
            if now >= s.scene_due {
                s.scene_due = (now + 0.04).min(s.awards_until);
                changed = true;
            }
            wake(s.scene_due - now);
        }
    }
    if s.screen == Screen::Photo && now >= s.video_due {
        let mut outcome = None;
        if let Some(camera) = &s.camera {
            if let Some(v) = camera.preview() {
                s.video.set(v.width, v.height, v.rgba);
                changed = true
            }
            outcome = camera.result();
            if outcome.is_none()
                && now - s.camera_started > 12.
                && (s.snapping || s.video.size().0 == 0)
            {
                outcome = Some(Err("相机响应超时，可改用随机头像。".into()))
            }
        }
        if let Some(result) = outcome {
            match result {
                Ok(v) => {
                    s.variants = Some(v);
                    s.draft = v[0];
                    let _ = s.navigate(Screen::Dress);
                }
                Err(e) => {
                    let _ = s.navigate(Screen::New);
                    s.message = Some(e);
                }
            }
            changed = true;
        }
        s.video_due = now + 0.05;
    }
    if s.screen == Screen::Photo {
        wake(s.video_due - now)
    }
    if s.screen == Screen::Wardrobe
        && let Some(f) = &mut s.fitting
    {
        if s.scene_due <= now {
            if let Some(start) = f.duel {
                let age = (now - start).max(0.);
                f.demonstration(age);
                s.scene_due = if age >= Fitting::TRIAL_SECONDS {
                    f64::INFINITY
                } else {
                    now + 0.02
                };
            } else {
                f.draw(if s.quiet { 0. } else { now as f32 });
                s.scene_due = if s.quiet {
                    f64::INFINITY
                } else if f.sparkle_until > now {
                    now + 0.025
                } else {
                    now + 0.05
                };
            }
            changed = true;
        }
        if s.scene_due.is_finite() {
            wake(s.scene_due - now);
        }
    }
    if s.screen == Screen::Armory
        && let Some(armory) = &s.armory
    {
        if s.scene_due <= now {
            s.scene_due = if armory.draw(now, s.quiet) {
                now + 0.025
            } else {
                f64::INFINITY
            };
            changed = true;
        }
        if s.scene_due.is_finite() {
            wake(s.scene_due - now);
        }
    }
    if s.screen == Screen::Play && s.answer_editor.is_none() {
        // Use the original release time so a delayed frame cannot extend a cutscene.
        while let Some((effect, start)) = s.show {
            let end = start + s.duration(effect);
            if now < end {
                break;
            }
            s.show = (!s.g.hp_mode && effect == Show::Skill && s.g.phase == Phase::Battle)
                .then_some((Show::Battle, end));
            s.scene_due = 0.;
            changed = true;
        }
        if s.scene_due <= now || (!s.quiet && !s.scene_due.is_finite()) {
            s.draw();
            s.scene_due = if s.quiet {
                f64::INFINITY
            } else {
                // Idle gestures include short wrist flicks and a blink.
                now + match s.show {
                    Some((Show::Battle, _)) => 1. / 50.,
                    Some((Show::Skill, _)) => 0.025,
                    None => 1. / 24.,
                }
            };
            changed = true;
        }
        if !s.quiet {
            wake(s.scene_due - now)
        }
    }
    changed
}
pub fn key(s: &mut State, e: &KeyEvent, tx: &mut Tx) -> bool {
    use Action::*;
    let action = match &e.key {
        Key::Escape if s.message.is_some() => Dismiss,
        Key::Escape if s.ask.is_some() || s.answer_editor.is_some() => Cancel,
        Key::Escape if s.practice.is_some() => ClosePractice,
        Key::Escape if s.journey.is_some() => CloseJourney,
        Key::Left if s.journey.is_some() => JourneyStep(false),
        Key::Right if s.journey.is_some() => JourneyStep(true),
        Key::Escape if s.fitting.as_ref().is_some_and(|f| f.duel.is_some()) => ShowDuel(false),
        Key::Escape if s.screen == Screen::Wardrobe => LeaveShop,
        Key::Escape if s.screen == Screen::Armory => LeaveArmory(false),
        Key::Escape if s.screen != Screen::Play => Page(Screen::Play),
        Key::Escape => {
            tx.set_full_screen(false);
            return true;
        }
        Key::Function(11) => Full,
        #[cfg(target_os = "macos")]
        Key::Command('f') if e.mods.ctrl && !e.mods.alt && !e.mods.shift => Full,
        _ if s.answer_editor.is_some() => return false,
        _ if s.screen == Screen::Armory && !e.mods.cmd && !e.mods.ctrl && !e.mods.alt => {
            let Some(a) = s.armory.as_ref().filter(|a| a.large || a.exploring()) else {
                return false;
            };
            match &e.key {
                Key::Left => PrevSample,
                Key::Right => NextSample,
                Key::Text(t) if t == " " && a.motion.is_some() => ViewMotion(a.motion),
                Key::Text(t) if t == " " => a.fall.map_or(TestStrike(a.preview), TryFall),
                _ => return false,
            }
        }
        Key::Text(t) if s.screen == Screen::Play && matches!(e.mods, Mods::NONE | Mods::SHIFT) => {
            let Some(action) = s.play_key(t) else {
                return false;
            };
            if tx.key_repeat() {
                return true;
            }
            action
        }
        _ => return false,
    };
    s.act(action, tx);
    true
}
