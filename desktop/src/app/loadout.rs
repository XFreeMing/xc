use super::*;
use crate::armory::{FAMILIES, WEAPONS};
use rand::Rng;

pub const GRID: usize = 18;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Filter {
    Types,
    Family(usize),
    All,
}

impl Filter {
    pub fn items(self) -> Vec<u8> {
        WEAPONS
            .iter()
            .enumerate()
            .filter(|(_, w)| match self {
                Self::Family(f) => w.pattern.family() == f,
                Self::All | Self::Types => true,
            })
            .map(|(i, _)| i as u8)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Stance,
    Idle,
    Strike,
}

pub struct Armory {
    pub motion: Option<Motion>,
    pub origin: Screen,
    pub selected: Loadout,
    // A preview only affects the staged squad. The draft always belongs to the student.
    pub trial_tier: usize,
    pub finish: u8,
    pub saved_finish: u8,
    pub owned_finishes: [bool; 9],
    pub filter: Filter,
    pub page: usize,
    pub preview: u16,
    pub recipe: Option<usize>,
    // The gallery is a nested preview. Back out to the exact draft and strike.
    before_roles: Option<(u8, u16)>,
    pub story: Option<usize>,
    pub last_story: usize,
    pub story_choice: Option<&'static str>,
    pub large: bool,
    pub fall: Option<usize>,
    pub arena: Pixels,
    pub combo: usize,
    pub start: f64,
    team: usize,
    squad: art::Squad,
}

impl Armory {
    pub fn exploring(&self) -> bool {
        self.before_roles.is_some()
    }

    fn gallery_order() -> impl Iterator<Item = u8> {
        (0..armory::INTERESTS.len()).flat_map(armory::group_roles)
    }

    pub fn sample_position(&self) -> (usize, usize) {
        if self.exploring() {
            let index = Self::gallery_order()
                .position(|id| id == self.selected.role)
                .unwrap_or(0);
            return (index, armory::ROLES.len());
        }
        if let Some(index) = self.recipe {
            return (index, armory::COMBOS.len());
        }
        let items = self.filter.items();
        let index = items
            .iter()
            .position(|&id| id == self.selected.weapon)
            .unwrap_or(0);
        (index, items.len())
    }
    fn step_sample(&mut self, step: Action) {
        let (index, len) = self.sample_position();
        if len < 2 {
            return;
        }
        let offset = match step {
            Action::PrevSample => len - 1,
            Action::NextSample => 1,
            Action::RandomSample => rand::thread_rng().gen_range(1..len),
            _ => return,
        };
        let next = (index + offset) % len;
        if self.exploring() {
            self.story_choice = None;
            if let Some(role) = Self::gallery_order().nth(next) {
                self.selected.role = role;
            }
        } else if self.recipe.is_some() {
            self.recipe = Some(next);
        } else {
            if self.filter == Filter::Types {
                self.filter = Filter::All;
            }
            self.page = next / GRID;
            self.selected.weapon = self.filter.items()[next];
        }
    }
    pub fn elements(&self) -> [u8; 6] {
        armory::affinities(
            self.squad.kits[self.team],
            self.squad.styles[self.team].map(|s| s[2]),
        )
    }
    pub fn current_combo(&self) -> usize {
        self.squad.fusion(self.team)
    }
    pub fn choreography(&self) -> armory::Choreography {
        let level = if self.preview < 2 { 5 } else { self.preview };
        armory::choreography(self.squad.kits[self.team], self.combo, level)
    }
    // The gallery demonstrates the coordinated set without replacing a
    // hand-picked weapon until the student explicitly takes both.
    pub fn trial_weapon(&self) -> u8 {
        if self.exploring() {
            armory::signature_weapon(self.selected.role)
        } else {
            self.selected.weapon
        }
    }

    fn try_out(&mut self, now: f64, quiet: bool) {
        self.squad.kits[self.team][0] = Loadout {
            weapon: self.trial_weapon(),
            tier: self.trial_tier,
            ..self.selected
        };
        self.squad.styles[self.team][0][0] = self.finish;
        self.combo = self.recipe.unwrap_or_else(|| self.current_combo());
        self.start = now;
        self.draw(now, quiet);
    }
    pub fn draw(&self, now: f64, quiet: bool) -> bool {
        let age = (now - self.start).max(0.);
        if let Some(mode) = self.motion {
            let role = self.selected.role;
            let script = art::movement(role);
            let (clock, phase) = match mode {
                Motion::Stance => (0., 0.),
                Motion::Idle if quiet => (f32::from(script.millis) * 0.00032, 0.),
                Motion::Idle => (age as f32, 0.),
                Motion::Strike if quiet => (0., 0.48),
                Motion::Strike => {
                    let duration = armory::duration(0);
                    let u = (age % (duration + 0.55) / duration).min(1.) as f32;
                    (0., u)
                }
            };
            self.arena
                .set(112, 88, art::role_motion(role, clock, phase));
            return !quiet && mode != Motion::Stance && self.story.is_none();
        }
        let (cue, active) = if let Some(variant) = self.fall {
            let release = art::FALL_AT - 2. * art::BEAT;
            if !quiet && age < release {
                (
                    art::Cue::Battle(2, self.team, (age / art::BEAT) as f32),
                    true,
                )
            } else {
                let u = if quiet {
                    0.93
                } else {
                    ((age - release) / art::FALL).min(1.) as f32
                };
                (
                    art::Cue::Fall {
                        loser: 1 - self.team,
                        variant,
                        u,
                    },
                    u < 1.,
                )
            }
        } else {
            let done = age >= armory::duration(self.preview);
            let u = if quiet || (done && self.exploring() && self.preview == 0) {
                armory::preview_phase(self.preview)
            } else {
                (age / armory::duration(self.preview)).min(1.) as f32
            };
            (
                art::Cue::Volley {
                    team: self.team,
                    level: self.preview,
                    combo: self.combo,
                    u,
                },
                !done,
            )
        };
        let time = if quiet { 0. } else { now as f32 };
        let empty = [vec![], vec![]];
        let data = art::armed_scene(time, &empty, &Default::default(), &self.squad, Some(cue));
        self.arena.set(480, 132, data);
        !quiet && active
    }
}

impl State {
    pub fn coated_gear_icon(&self, id: u8, tier: usize, finish: u8) -> Pixels {
        let finish = if finish <= 8 { finish } else { 0 };
        self.icons
            .borrow_mut()
            .entry((3, id, tier * 16 + usize::from(finish)))
            .or_insert_with(|| Pixels::from_rgba(40, 40, art::coated_icon(id, tier, finish)))
            .clone()
    }
    pub fn gear_icon(&self, id: u8, tier: usize) -> Pixels {
        self.coated_gear_icon(id, tier, 0)
    }
    pub fn story_scene(&self, id: u8) -> Pixels {
        self.icons
            .borrow_mut()
            .entry((5, id, 0))
            .or_insert_with(|| Pixels::from_rgba(240, 88, art::story_scene(id)))
            .clone()
    }
    pub fn figure(&self, id: u8) -> Pixels {
        self.icons
            .borrow_mut()
            .entry((6, id, 0))
            .or_insert_with(|| Pixels::from_rgba(72, 64, art::role_figure(id)))
            .clone()
    }
    pub fn role_icon(&self, id: u8) -> Pixels {
        self.icons
            .borrow_mut()
            .entry((4, id, 0))
            .or_insert_with(|| Pixels::from_rgba(40, 40, art::role_icon(id)))
            .clone()
    }
    pub fn captain(&self, team: usize) -> Loadout {
        self.member(team).map_or(self.guests[team], |p| p.loadout)
    }
    pub(crate) fn squad(&self) -> art::Squad {
        let kits = std::array::from_fn(|side| {
            let mut kits = [Loadout::EMPTY; 4];
            kits[0] = self.captain(side);
            for (slot, p) in kits[1..].iter_mut().zip(self.teammates(side)) {
                *slot = p.loadout;
            }
            kits
        });
        art::Squad {
            lineup: self.lineup(),
            styles: self.styles(),
            kits,
        }
    }
    // Stage the chosen student exactly once, even when they normally stand
    // behind the captain. Wardrobe and equipment trials share the same squad.
    pub(super) fn preview_squad(
        &self,
        id: Option<i64>,
        mut team: usize,
        avatar: [u8; 8],
    ) -> (art::Squad, usize) {
        let mut squad = self.squad();
        let mut style = [0; 3];
        if let Some(p) = self.members.iter().find(|p| Some(p.id) == id) {
            if let Some(side) = self
                .g
                .players
                .iter()
                .position(|&id| id == Some(p.id))
                .or(p.team)
            {
                team = side;
            }
            style = p.style;
            style[2] = art::companion_form(p.style[2], p.form);
            // Put the student in front for the demo. Swap the captain into their
            // old slot to avoid counting the same teammate twice.
            if let Some(n) = self.teammates(team).take(3).position(|m| m.id == p.id) {
                squad.kits[team].swap(0, n + 1);
                squad.lineup[team].swap(0, n + 1);
                squad.styles[team].swap(0, n + 1);
            }
            squad.kits[team][0] = p.loadout;
        }
        squad.lineup[team][0] = Some(avatar);
        squad.styles[team][0] = style;
        (squad, team)
    }
    pub fn open_armory(&mut self, id: Option<i64>, side: usize) -> Result<(), String> {
        let origin = self.screen;
        let team = side;
        if !matches!(
            origin,
            Screen::Play | Screen::Players | Screen::New | Screen::Dress | Screen::Wardrobe
        ) || team >= 2
        {
            return Ok(());
        }
        if matches!(origin, Screen::Players | Screen::Play | Screen::Wardrobe) {
            if origin == Screen::Wardrobe
                && !self
                    .fitting
                    .as_ref()
                    .is_some_and(|f| Some(f.player) == id && f.duel.is_none())
            {
                return Ok(());
            }
            if origin == Screen::Play
                && (self.g.phase != Phase::Ready || self.g.players[side] != id)
            {
                return Ok(());
            }
            if let Some(id) = id {
                let p = self
                    .members
                    .iter()
                    .find(|p| p.id == id)
                    .ok_or("找不到本班玩家")?;
                self.loadout = p.loadout;
                self.draft = p.avatar;
            } else if origin == Screen::Play {
                self.loadout = self.guests[side];
                self.draft = self.team_parts(side);
            } else {
                return Ok(());
            }
            self.editing = id;
        }
        let (mut squad, team) = self.preview_squad(self.editing, team, self.draft);
        let (finish, saved_finish, owned_finishes) = if origin == Screen::Wardrobe
            && let Some(f) = &self.fitting
        {
            squad.styles[team][0] = f.display_style();
            let owned = std::array::from_fn(|i| f.items.owned[0][i]);
            (f.trial[0], f.items.style[0], owned)
        } else if let Some(id) = self.editing {
            let closet = self.db.closet(self.g.class_id, id)?;
            let owned = std::array::from_fn(|i| closet.owned[0][i]);
            (closet.style[0], closet.style[0], owned)
        } else {
            (
                0,
                0,
                [true, false, false, false, false, false, false, false, false],
            )
        };
        squad.styles[team][0][0] = finish;
        let filter = Filter::All;
        let page = filter
            .items()
            .iter()
            .position(|&id| id == self.loadout.weapon)
            .unwrap_or(0)
            / GRID;
        let mut armory = Armory {
            motion: None,
            origin,
            selected: self.loadout,
            trial_tier: self.loadout.tier,
            finish,
            saved_finish,
            owned_finishes,
            team,
            squad,
            filter,
            page,
            preview: 0,
            recipe: None,
            before_roles: None,
            story: None,
            last_story: 0,
            story_choice: None,
            large: false,
            fall: None,
            combo: 0,
            start: self.now,
            arena: Pixels::new(),
        };
        armory.try_out(self.now, self.quiet);
        self.armory = Some(armory);
        self.screen = Screen::Armory;
        self.notice_until = 0.;
        self.scene_due = 0.;
        Ok(())
    }

    pub(crate) fn browse(&mut self, action: Action) {
        use Action::*;
        let Some(a) = self.armory.as_mut() else {
            return;
        };
        if a.recipe.is_some()
            && !matches!(
                action,
                Recipe(_)
                    | TryFinish(_)
                    | TestStrike(3..)
                    | ExpandTrial(_)
                    | TryFall(_)
                    | PrevSample
                    | NextSample
                    | RandomSample
            )
        {
            return;
        }
        if a.exploring()
            && !a.large
            && let ReadStory(page) = action
        {
            if page.is_none_or(|i| i < armory::STORIES.len()) {
                a.story = page;
                if let Some(i) = page {
                    a.last_story = i;
                } else {
                    a.try_out(self.now, self.quiet);
                    self.scene_due = 0.;
                }
            }
            return;
        }
        if let Some(i) = a.story {
            let count = armory::STORIES.len();
            match action {
                PrevSample | NextSample => {
                    let offset = if action == PrevSample { count - 1 } else { 1 };
                    a.last_story = (i + offset) % count;
                    a.story = Some(a.last_story);
                    return;
                }
                ChooseRole(role) if armory::STORIES[i].choices.iter().any(|c| c.0 == role) => {}
                _ => return,
            }
        }
        if a.exploring()
            && !matches!(
                action,
                CloseRoles(_)
                    | TakeSet
                    | ViewMotion(_)
                    | ChooseRole(_)
                    | TestStrike(_)
                    | ExpandTrial(_)
                    | TryFall(_)
                    | PrevSample
                    | NextSample
                    | RandomSample
            )
        {
            return;
        }
        a.fall = None;
        match action {
            OpenRoles if !a.large => {
                a.before_roles = Some((a.selected.role, a.preview));
                a.story_choice = None;
                a.preview = 0;
            }
            ViewMotion(mode) if a.exploring() && !a.large => {
                a.motion = mode;
                a.preview = 0;
            }
            TakeSet if !a.large && a.exploring() => {
                a.before_roles = None;
                a.selected.weapon = armory::signature_weapon(a.selected.role);
                a.filter = Filter::All;
                a.page = usize::from(a.selected.weapon) / GRID;
            }
            CloseRoles(take) if !a.large && a.exploring() => {
                let (role, preview) = a.before_roles.take().unwrap();
                if !take {
                    a.selected.role = role;
                    a.preview = preview;
                }
            }
            ExpandTrial(on) => {
                a.motion = None;
                a.large = on;
                if !on && a.exploring() {
                    a.preview = 0;
                }
            }
            PrevSample | NextSample | RandomSample if a.large || a.exploring() => {
                a.step_sample(action)
            }
            TryFall(variant) if a.large && variant < art::FALL_NAMES.len() => {
                a.fall = Some(variant)
            }
            Recipe(book) if book.is_none_or(|id| id < armory::COMBOS.len()) => {
                a.recipe = book;
                if book.is_some() && a.preview < 3 {
                    a.preview = 5;
                }
            }
            Browse(filter) => {
                if filter == Filter::Types {
                    a.filter = filter;
                    return;
                }
                if matches!(filter,Filter::Family(i) if i>=FAMILIES.len()) {
                    return;
                }
                let items = filter.items();
                let Some(&first) = items.first() else { return };
                a.filter = filter;
                if let Some(pos) = items.iter().position(|&id| id == a.selected.weapon) {
                    a.page = pos / GRID;
                } else {
                    a.page = 0;
                    a.selected.weapon = first;
                }
            }
            ArmPage(n) => {
                let Some(&id) = a.filter.items().get(n.saturating_mul(GRID)) else {
                    return;
                };
                if a.page != n {
                    a.page = n;
                    a.selected.weapon = id;
                }
            }
            ChooseRole(role) if (role as usize) < armory::ROLES.len() => {
                a.story_choice = a.story.take().and_then(|i| {
                    armory::STORIES[i]
                        .choices
                        .iter()
                        .find(|c| c.0 == role)
                        .map(|c| c.1)
                });
                a.selected.role = role;
                // Always show a new captain's signature on the picker.
                // The full trial can also compare the same milestone across roles.
                if !a.large {
                    a.preview = 0;
                }
            }
            TryWeapon(id) => {
                let Some(index) = a.filter.items().iter().position(|&w| w == id) else {
                    return;
                };
                a.page = index / GRID;
                a.selected.weapon = id;
            }
            TryFinish(id) if id <= 8 => {
                a.finish = id;
                a.squad.styles[a.team][0][0] = id;
            }
            TryMastery(tier) if tier < armory::TIERS.len() => {
                a.trial_tier = tier;
            }
            TestStrike(level) if level == 0 || armory::MILESTONES.contains(&level) => {
                a.preview = level;
            }
            _ => return,
        }
        if !a.exploring() || matches!(action, TestStrike(_)) {
            a.motion = None;
        }
        a.try_out(self.now, self.quiet);
        self.scene_due = 0.;
    }

    pub(super) fn leave_armory(&mut self, apply: bool) -> Result<(), String> {
        let Some(a) = &self.armory else { return Ok(()) };
        if a.large {
            self.browse(Action::ExpandTrial(false));
            return Ok(());
        }
        if a.story.is_some() {
            self.browse(Action::ReadStory(None));
            return Ok(());
        }
        if a.motion.is_some() && !apply {
            self.browse(Action::ViewMotion(None));
            return Ok(());
        }
        if a.exploring() {
            self.browse(Action::CloseRoles(apply));
            return Ok(());
        }
        if a.recipe.is_some() {
            self.browse(Action::Recipe(None));
            return Ok(());
        }
        let (finish, saved_finish, can_wear) = (
            a.finish,
            a.saved_finish,
            a.owned_finishes[a.finish as usize],
        );
        if apply {
            if matches!(a.origin, Screen::Players | Screen::Play | Screen::Wardrobe) {
                if let Some(id) = self.editing {
                    self.db.set_loadout(self.g.class_id, id, a.selected)?;
                    if can_wear && finish != saved_finish {
                        self.db.wear(self.g.class_id, id, 0, finish, false)?;
                    }
                } else {
                    self.guests[a.team] = a.selected;
                }
            }
            self.loadout = a.selected;
        }
        let origin = a.origin;
        self.screen = origin;
        self.armory = None;
        self.scene_due = 0.;
        if matches!(origin, Screen::Players | Screen::Play | Screen::Wardrobe) {
            self.editing = None;
            if apply {
                self.refresh()?;
                if origin == Screen::Wardrobe
                    && let Some(f) = &mut self.fitting
                {
                    f.items = self.db.closet(self.g.class_id, f.player)?;
                    f.trial[0] = finish;
                    f.set_kit(self.loadout);
                    self.alert("已装备，返回战场即可使用");
                }
            }
        }
        Ok(())
    }
}
