#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod app;
mod armory;
mod art;
mod camera;
mod game;
mod growth;
mod store;
mod ui;
mod wardrobe;
use app::{Screen, State};
use rune::{AppSpec, MessageDialog, dirs::AppDirs};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

// A second copy on a USB drive must not overwrite a class still open locally.
fn lock_classroom(dir: &Path) -> Result<(PathBuf, File), TryLockError> {
    std::fs::create_dir_all(dir).map_err(TryLockError::Error)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("classroom.lock"))
        .map_err(TryLockError::Error)?;
    file.try_lock()?;
    Ok((dir.join("classroom.sqlite3"), file))
}

fn classroom_files() -> Result<(PathBuf, Option<File>), TryLockError> {
    if app::demo() {
        return Ok((":memory:".into(), None));
    }
    let dirs = AppDirs::new("WordArmy")
        .ok_or_else(|| TryLockError::Error(std::io::Error::other("无法定位用户档案目录。")))?;
    let (path, guard) = lock_classroom(dirs.state())?;
    Ok((path, Some(guard)))
}

fn main() {
    let (path, _guard) = match classroom_files() {
        Ok((path, guard)) => (Ok(path), guard),
        Err(TryLockError::WouldBlock) => {
            let _ = MessageDialog::info("课堂已在运行，请切换到已打开的「一字成军」窗口。")
                .title("一字成军")
                .button("确定")
                .show();
            return;
        }
        // Never write to an unlocked classroom. State::init shows a temporary session warning.
        Err(TryLockError::Error(e)) => (Err(e.to_string()), None),
    };
    let spec = AppSpec {
        min_size: Some((840., 520.)),
        poll: Some(app::poll),
        on_key: Some(app::key),
        families: (ui::SANS, ui::MONO),
        scenes: &[
            ("dragon", |s| demo_shop(s, 4, 9)),
            ("awaken", |s| demo_form(s, 9, 1, 2)),
            ("myth", |s| demo_form(s, 9, 2, 3)),
            ("myth-fox", |s| demo_form(s, 2, 3, 3)),
            ("myth-tiger", |s| demo_form(s, 10, 3, 3)),
            ("myth-phoenix", |s| demo_form(s, 11, 3, 3)),
            ("myth-shell", |s| demo_form(s, 12, 3, 3)),
            ("myth-flower", |s| demo_form(s, 1, 3, 3)),
            ("myth-spar", |s| {
                demo_form(s, 2, 3, 3);
                let f = s.fitting.as_mut().unwrap();
                let age = 0.25 + art::BEAT * 0.44;
                f.duel = Some(s.now - age);
                f.demonstration(age);
            }),
            ("evolve", |s| {
                demo_form(s, 9, 2, 3);
                let f = s.fitting.as_ref().unwrap();
                s.ask = Some(app::Ask::Evolve(f.player, f.id(), f.form));
            }),
            ("myth-assist", |s| {
                demo_outfits(s, true, false);
                if !app::demo() {
                    return;
                }
                let class = s.g.class_id;
                for stage in 2..=3 {
                    for side in 0..=1 {
                        s.db.change_form(
                            class,
                            s.g.players[side].unwrap(),
                            [9, 11][side],
                            stage,
                            true,
                        )
                        .unwrap();
                    }
                }
                s.refresh().unwrap();
                s.show = Some((app::Show::Battle, s.now - art::BEAT * 0.43));
            }),
            ("tiger", |s| demo_shop(s, 4, 10)),
            ("phoenix", |s| demo_shop(s, 4, 11)),
            ("tortoise", |s| demo_shop(s, 4, 12)),
            ("pet", |s| demo_shop(s, 3, 2)),
            ("travel", |s| {
                demo_shop(s, 4, 9);
                let f = s.fitting.as_mut().unwrap();
                f.closeup = false;
                f.draw(0.);
            }),
            ("sparring", |s| {
                demo_shop(s, 4, 9);
                let f = s.fitting.as_mut().unwrap();
                f.duel = Some(s.now - 0.25 - art::BEAT * 0.56);
                f.demonstration(0.25 + art::BEAT * 0.56);
            }),
            ("weapons", |s| demo_shop(s, 0, 8)),
            ("armor", |s| demo_shop(s, 1, 3)),
            ("fairy", |s| demo_shop(s, 2, 9)),
            ("fox", |s| demo_shop(s, 2, 10)),
            ("star", |s| demo_shop(s, 2, 11)),
            ("jade", |s| demo_shop(s, 2, 12)),
            ("bunny", |s| demo_shop(s, 2, 13)),
            ("flower", |s| demo_shop(s, 2, 14)),
            ("mermaid", |s| demo_shop(s, 2, 15)),
            ("butterfly", |s| demo_shop(s, 2, 16)),
            ("exchange", |s| {
                demo_shop(s, 2, 9);
                s.ask = Some(app::Ask::Buy(s.g.players[1].unwrap(), 1, 9));
            }),
            ("costumes", |s| demo_costumes(s, false)),
            ("dressed", |s| demo_costumes(s, true)),
            ("assist", |s| {
                demo_outfits(s, true, false);
                s.show = Some((app::Show::Battle, s.now - art::BEAT * 0.35));
            }),
            ("players", |s| {
                demo_ranked(s);
                s.screen = Screen::Players
            }),
            ("wechat", |s| {
                if app::demo() {
                    demo_ranked(s);
                    s.screen = Screen::Players;
                    s.open_practice(s.members[0].id).unwrap();
                    let sample = &mut s.practice.as_mut().unwrap().history;
                    sample.attempts = 15;
                    sample.correct = 11;
                    sample.medals = vec![1, 2, 3, 5, 9, 11, 14, 21, 24, 31, 61, 85, 92];
                }
            }),
            ("editor", |s| {
                s.screen = Screen::Dress;
                s.nickname = rune::TextEdit::new("小满");
                s.draft = [2, 1, 3, 0, 1, 2, 0, 0]
            }),
            ("rank", |s| {
                demo_ranked(s);
                s.screen = Screen::Board
            }),
            ("rank-ties", demo_rank_ties),
            ("growth", |s| {
                demo_rank_ties(s);
                s.board_kind = Some(0);
                s.refresh().unwrap();
            }),
            ("rank2", |s| {
                demo_ranked(s);
                s.page = 1;
                s.screen = Screen::Board;
            }),
            ("squad", |s| demo_ranked(s)),
            ("lineup", |s| {
                demo_ranked(s);
                let mut deck = s.g.deck.clone();
                let students = s.g.players;
                deck[2] = second_yu();
                s.g = game::Game::from_deck(s.g.class_id, s.g.match_id, deck, s.g.mode);
                s.g.players = students;
                for side in 0..2 {
                    demo_turn(s, side, true, false);
                    s.g.next();
                }
            }),
            ("formation", |s| {
                demo_ranked(s);
                s.g.hp_mode = false;
                for i in 0..3 {
                    demo_turn(s, i % 2, true, false);
                    if i < 2 {
                        s.g.next();
                    }
                }
            }),
            ("new", |s| s.screen = Screen::New),
            ("teacher", |s| s.screen = Screen::Teacher),
            ("classes", |s| s.screen = Screen::Classes),
            ("special", |s| s.configure(game::Mode::Word(13)).unwrap()),
            ("campaign", |s| s.configure(game::Mode::Campaign).unwrap()),
            ("mixed", |s| s.configure(game::Mode::Mixed).unwrap()),
            ("long", |s| demo_long(s, game::Phase::Ready)),
            ("longanswer", |s| demo_long(s, game::Phase::Reveal)),
            ("longbattle", |s| demo_long(s, game::Phase::Battle)),
            ("review", |s| {
                demo_long(s, game::Phase::Battle);
                s.screen = Screen::Review;
            }),
            ("correction", |s| {
                s.g = game::Game::from_deck(
                    s.g.class_id,
                    s.g.match_id,
                    vec![second_yu()],
                    game::Mode::Word(13),
                );
                demo_turn(s, 1, false, true);
                s.open_answer_editor(0);
            }),
            ("big", |s| {
                s.big = true;
                demo_long(s, game::Phase::Ready)
            }),
            ("two", |s| {
                s.g = game::Game::from_deck(
                    s.g.class_id,
                    s.g.match_id,
                    vec![second_yu()],
                    game::Mode::Word(13),
                );
            }),
            ("mistakes", |s| {
                demo_players(s);
                demo_turn(s, 0, false, true);
                s.db.save(&mut s.g).unwrap();
                s.configure(game::Mode::Mistakes).unwrap();
            }),
            ("help", |s| s.screen = Screen::Help),
            ("ready", demo_players),
            ("waiting", |s| {
                demo_players(s);
                s.g.answer_at_ms(0, s.g.correct(), s.attack(0), 1860);
            }),
            ("draw", |s| {
                demo_players(s);
                for side in 0..2 {
                    s.g.answer_at_ms(side, s.g.correct(), s.attack(side), 2160);
                }
            }),
            ("speed", |s| {
                demo_players(s);
                demo_turn(s, 1, true, true);
            }),
            ("answer", |s| {
                demo_players(s);
                demo_turn(s, 1, false, true);
            }),
            ("counter", |s| {
                demo_players(s);
                demo_turn(s, 1, false, true);
                s.show = Some((app::Show::Skill, s.now - s.duel_seconds() * 0.65));
            }),
            ("rewards", |s| demo_rewards(s, Screen::Play)),
            ("reward-review", |s| demo_rewards(s, Screen::Review)),
            ("reward-rank", |s| demo_rewards(s, Screen::Board)),
            ("knockout", |s| {
                demo_chain(s, 3, 0.);
                s.show = None;
            }),
            ("armory", |s| demo_armory(s, 0)),
            ("careers", |s| demo_career(s, 6)),
            ("motion", |s| {
                demo_career(s, 0);
                s.browse(app::Action::ViewMotion(Some(app::Motion::Idle)));
            }),
            ("story", |s| {
                demo_career(s, 6);
                s.browse(app::Action::ReadStory(Some(0)));
            }),
            ("arts", |s| demo_career(s, 32)),
            ("nature", |s| demo_career(s, 16)),
            ("career-trial", |s| {
                demo_career(s, 11);
                s.browse(app::Action::ExpandTrial(true));
                s.armory.as_mut().unwrap().start -=
                    armory::duration(0) * f64::from(armory::preview_phase(0));
            }),
            ("trial", |s| {
                demo_armory(s, 37);
                s.browse(app::Action::ExpandTrial(true));
                s.armory.as_mut().unwrap().start -= armory::duration(0) * 0.635;
            }),
            ("chicks", |s| {
                demo_armory(s, 37);
                s.browse(app::Action::ExpandTrial(true));
                s.browse(app::Action::TryFall(2));
                s.armory.as_mut().unwrap().start -= art::BEAT * 0.66 + art::FALL * 0.92;
            }),
            ("ranged", |s| {
                demo_armory(s, 0);
                s.browse(app::Action::ArmPage(1));
            }),
            ("recipes", |s| {
                demo_armory(s, 0);
                s.browse(app::Action::Recipe(Some(12)));
                s.armory.as_mut().unwrap().start -= armory::duration(5) * 0.69;
            }),
            ("types", |s| {
                demo_armory(s, 0);
                s.browse(app::Action::Browse(app::Filter::Types));
            }),
            ("blade", |s| demo_armory(s, 36)),
            ("fun", |s| demo_armory(s, 37)),
            ("journey", |s| {
                demo_paper_plane(s, 40);
                s.open_armory(s.g.players[0], 0).unwrap();
                s.open_journey().unwrap();
            }),
            ("first-steps", |s| {
                demo_paper_plane(s, 3);
                s.open_armory(s.g.players[0], 0).unwrap();
                s.open_journey().unwrap();
            }),
            ("artifact", |s| {
                demo_paper_plane(s, 40);
                s.open_armory(s.g.players[0], 0).unwrap();
                s.armory.as_mut().unwrap().start -= armory::duration(0) * 0.43;
            }),
            ("combo2", |s| demo_chain(s, 2, 0.51)),
            ("combo3", |s| demo_chain(s, 3, 0.62)),
            ("combo5", |s| demo_chain(s, 5, 0.62)),
            ("combo8", |s| demo_finisher(s, 8)),
            ("combo13", |s| demo_finisher(s, 13)),
            ("combo21", |s| demo_finisher(s, 21)),
            ("combo34", |s| demo_finisher(s, 34)),
            ("combo55", |s| demo_finisher(s, 55)),
            ("combo89", |s| demo_finisher(s, 89)),
            ("combo144", |s| demo_finisher(s, 144)),
            ("combo233", |s| demo_finisher(s, 233)),
            ("combo377", |s| demo_finisher(s, 377)),
            ("fall", |s| {
                demo_chain(s, 3, 0.);
                s.show = Some((app::Show::Skill, s.now - s.duel_seconds() - 0.35));
            }),
            ("battle", |s| {
                demo_players(s);
                demo_turn(s, 0, true, true);
            }),
            ("clash", |s| {
                s.g.hp_mode = false;
                demo_players(s);
                demo_turn(s, 0, true, false);
                s.show = Some((app::Show::Battle, s.now - art::BEAT * 2.49));
            }),
            ("end", |s| {
                demo_players(s);
                while s.g.phase != game::Phase::End {
                    let i = s.g.idx;
                    let choice = (s.g.correct() + usize::from(i % 3 == 2)) % 4;
                    demo_turn(s, i % 2, choice == s.g.correct(), true);
                    s.g.next();
                }
            }),
        ],
        ..AppSpec::without_init("一字成军  ·  文言虚词对战", (1280., 720.), ui::view)
    };
    let mut cpu = false;
    let mut full = !app::demo() && std::env::var_os("WORD_ARMY_WINDOWED").is_none();
    let mut args = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--cpu" => cpu = true,
            "--windowed" => full = false,
            _ => args.push(arg),
        }
    }
    // Decide on the first down event, without waiting for a frame or a release.
    let app = spec
        .with_init(move || State::init(path))
        .args(args)
        .font_smoothing(rune::FontSmoothing::classic())
        .pointer_dispatch(rune::PointerDispatch::Immediate)
        .full_screen(full);
    // Rune's Metal shaders require macOS 13. Earlier versions can still use CPU rendering.
    #[cfg(target_os = "macos")]
    let cpu = cpu || rune::gpu::backend::current() != rune::GpuBackend::Metal;
    if cpu {
        app.cpu_first(rune::CpuFirst::Only).run()
    } else {
        app.run()
    }
}
#[cfg(test)]
mod classroom_tests;

// --scene always uses a separate ephemeral SQLite database.
fn second_yu() -> usize {
    *game::pool()
        .iter()
        .find(|&&id| {
            let q = &game::bank()[id];
            q.target == '于' && q.text == "青，取之于蓝，而青于蓝" && q.position > 6
        })
        .unwrap()
}

fn demo_class(s: &mut State) -> Vec<i64> {
    let sample = [
        ("长风", [0, 0, 0, 0, 1, 0, 0, 0]),
        ("小满", [2, 1, 2, 1, 3, 1, 3, 1]),
        ("青禾", [3, 4, 1, 1, 0, 4, 3, 1]),
        ("听竹", [5, 0, 0, 4, 2, 1, 2, 0]),
        ("南星", [1, 3, 2, 3, 3, 0, 2, 0]),
        ("清泉", [7, 8, 4, 0, 0, 5, 4, 2]),
        ("知夏", [8, 1, 3, 0, 4, 0, 1, 2]),
        ("云雀", [6, 3, 3, 3, 0, 1, 1, 1]),
        ("行舟", [9, 6, 4, 5, 2, 1, 1, 0]),
        ("松果", [13, 6, 1, 0, 1, 3, 3, 0]),
        ("云帆", [15, 1, 2, 7, 4, 2, 0, 2]),
        ("小鱼", [11, 5, 5, 3, 0, 5, 3, 0]),
    ];
    let mut ids = Vec::new();
    for (i, (name, avatar)) in sample.into_iter().enumerate() {
        let id =
            s.db.add_armed_player(
                s.g.class_id,
                name,
                avatar,
                armory::Loadout::new(
                    [0, 3, 49, 10, 2, 53, 8, 7, 4, 58, 13, 17][i],
                    [0, 2, 3, 1, 4, 5][i % 6],
                ),
            )
            .unwrap()
            .id;
        if i < 2 {
            s.g.seat(i, Some(id));
        } else if i < 10 {
            s.db.assign_team(&s.g, id, Some(i % 2)).unwrap();
        }
        ids.push(id);
    }
    ids
}

fn demo_ranked(s: &mut State) {
    if !app::demo() {
        return;
    }
    let ids = demo_class(s);
    s.db.start(&mut s.g, game::Mode::Classic, 30).unwrap();
    for (i, points) in [4, 3, 3, 2, 1, 1].into_iter().enumerate() {
        let side = i % 2;
        s.g.seat(side, Some(ids[i + 2]));
        for _ in 0..points {
            s.g.legacy_answer(side, s.g.correct());
            s.g.next();
        }
        s.db.save(&mut s.g).unwrap();
    }
    for side in 0..2 {
        s.g.seat(side, Some(ids[8 + side]));
        s.g.legacy_answer(side, (s.g.correct() + 1) % 4);
        s.g.next();
        s.g.seat(side, Some(ids[side]));
    }
    s.db.restart(&mut s.g, 9).unwrap();
    s.refresh().unwrap();
}

// Both captains score in the current round. The class totals give two
// champions and two bronze medalists. Sixth place spans both pages.
fn demo_rank_ties(s: &mut State) {
    if !app::demo() {
        return;
    }
    demo_ranked(s);
    s.db.restart(&mut s.g, 30).unwrap();
    for (side, correct, wrong) in [(0, 6, 7), (1, 1, 0)] {
        for i in 0..correct + wrong {
            let option = (s.g.correct() + usize::from(i >= correct)) % 4;
            s.g.legacy_answer(side, option);
            s.g.next();
        }
    }
    s.db.save(&mut s.g).unwrap();
    s.screen = Screen::Board;
    s.refresh().unwrap();
}

fn demo_shop(s: &mut State, tab: usize, id: u8) {
    if !app::demo() {
        return;
    }
    let ids = demo_class(s);
    let side = usize::from(tab == 2);
    let player = ids[side];
    if tab == 2 {
        let avatars = [
            [1, 4, 1, 1, 0, 3, 2, 1],
            [2, 0, 0, 0, 0, 0, 4, 1],
            [9, 5, 1, 1, 0, 1, 0, 0],
            [6, 1, 1, 0, 0, 3, 0, 0],
            [5, 0, 1, 1, 0, 2, 4, 0],
            [2, 3, 2, 3, 0, 0, 3, 1],
            [9, 4, 1, 0, 0, 1, 2, 1],
            [2, 8, 1, 1, 0, 3, 2, 1],
        ];
        s.db.update_player(
            s.g.class_id,
            player,
            "小满",
            avatars[(id - 9) as usize],
            armory::Loadout::guest(1),
        )
        .unwrap();
    }
    s.db.restart(&mut s.g, 30).unwrap();
    for _ in 0..22 {
        s.g.legacy_answer(side, s.g.correct());
        s.g.next();
    }
    s.db.restart(&mut s.g, 9).unwrap();
    s.db.wear(s.g.class_id, player, 0, 1, true).unwrap();
    s.db.wear(s.g.class_id, player, 1, 2, true).unwrap();
    s.refresh().unwrap();
    s.open_shop(player).unwrap();
    let f = s.fitting.as_mut().unwrap();
    f.select_tab(tab);
    f.select_item(id);
    if tab < 2 {
        f.try_set();
    }
    f.draw(0.);
}
fn demo_form(s: &mut State, id: u8, level: u8, form: u8) {
    if !app::demo() {
        return;
    }
    demo_shop(s, if id >= 9 { 4 } else { 3 }, id);
    let class = s.g.class_id;
    let f = s.fitting.as_mut().unwrap();
    f.items = s.db.wear(class, f.player, 2, id, true).unwrap();
    for stage in 2..=level {
        f.items = s.db.change_form(class, f.player, id, stage, true).unwrap();
    }
    f.form = form;
    f.draw(0.);
    s.refresh().unwrap();
}
fn demo_costumes(s: &mut State, full: bool) {
    demo_outfits(s, full, true)
}

fn demo_outfits(s: &mut State, full: bool, hp_mode: bool) {
    if !app::demo() {
        return;
    }
    let ids = demo_class(s);
    for (i, pair) in [
        [8, 8],
        [4, 9],
        [3, 3],
        [5, 10],
        [1, 1],
        [6, 15],
        [7, 7],
        [2, 2],
    ]
    .into_iter()
    .enumerate()
    {
        let side = i % 2;
        s.g.seat(side, Some(ids[i]));
        s.db.restart(&mut s.g, 30).unwrap();
        for _ in 0..(28 - i) {
            s.g.legacy_answer(side, s.g.correct());
            s.g.next();
        }
        s.db.save(&mut s.g).unwrap();
        if i == 0 {
            s.db.restart(&mut s.g, 9).unwrap();
            for _ in 0..8 {
                s.g.legacy_answer(0, s.g.correct());
                s.g.next();
            }
            s.db.save(&mut s.g).unwrap();
        }
        for (slot, id) in pair.into_iter().enumerate() {
            s.db.wear(s.g.class_id, ids[i], slot, id, true).unwrap();
        }
        if i < 2 {
            s.db.wear(s.g.class_id, ids[i], 2, [9, 11][i], true)
                .unwrap();
        }
    }
    s.g.seat(0, Some(ids[0]));
    s.g.seat(1, Some(ids[1]));
    s.db.restart(&mut s.g, 9).unwrap();
    let mut deck = s.g.deck.clone();
    deck[2] = second_yu();
    let students = s.g.players;
    s.g = game::Game::from_deck(s.g.class_id, s.g.match_id, deck, s.g.mode);
    s.g.players = students;
    s.g.hp_mode = hp_mode;
    for i in 0..if full { 3 } else { 2 } {
        demo_turn(s, i % 2, true, false);
        if i < 2 {
            s.g.next();
        }
    }
    s.refresh().unwrap();
}

fn demo_turn(s: &mut State, first: usize, right: bool, other_right: bool) {
    for (side, correct, ms) in [(first, right, 1860), (1 - first, other_right, 2410)] {
        let choice = (s.g.correct() + usize::from(!correct)) % 4;
        s.g.answer_at_ms(side, choice, s.attack(side), ms);
    }
}

fn demo_players(s: &mut State) {
    if !app::demo() {
        return;
    }
    demo_class(s);
    for i in 0..2 {
        demo_turn(s, i, true, false);
        s.g.next();
    }
    s.db.save(&mut s.g).unwrap();
    s.refresh().unwrap();
}

fn demo_long(s: &mut State, phase: game::Phase) {
    let index = *game::pool()
        .iter()
        .max_by_key(|&&id| game::bank()[id].text.chars().count())
        .unwrap();
    s.g = game::Game::from_deck(
        s.g.class_id,
        s.g.match_id,
        vec![index; 3],
        game::Mode::Classic,
    );
    if phase == game::Phase::Ready {
        return;
    }
    if phase == game::Phase::Battle {
        demo_players(s);
    }
    demo_turn(s, 0, true, true);
}

// Reproduce the teacher's example from actual submissions in the demo class.
// Both students hold the same plane. Only one has been answering questions.
fn demo_paper_plane(s: &mut State, attempts: usize) {
    if !app::demo() {
        return;
    }
    let ids = demo_class(s);
    s.g.seat(0, Some(ids[1]));
    for &id in &ids[..2] {
        s.db.set_loadout(s.g.class_id, id, armory::Loadout::new(57, 0))
            .unwrap();
    }
    s.db.restart(&mut s.g, 60).unwrap();
    s.refresh().unwrap();
    let attack = s.attack(0);
    for index in 0..attempts {
        let choice = (s.g.correct() + usize::from(index % 4 == 0)) % 4;
        s.g.legacy_answer_with(0, choice, attack);
        s.g.next();
    }
    s.db.save(&mut s.g).unwrap();
    s.refresh().unwrap();
}

fn demo_armory(s: &mut State, weapon: u8) {
    demo_ranked(s);
    s.open_armory(s.g.players[0], 0).unwrap();
    s.browse(app::Action::TryWeapon(weapon));
    s.armory.as_mut().unwrap().start -= armory::duration(0) * 0.5;
}

fn demo_career(s: &mut State, role: u8) {
    demo_armory(s, 0);
    s.browse(app::Action::OpenRoles);
    s.browse(app::Action::ChooseRole(role));
    s.armory.as_mut().unwrap().start -= armory::duration(0) * f64::from(armory::preview_phase(0));
}

fn demo_finisher(s: &mut State, level: u16) {
    demo_chain(s, level.into(), armory::preview_phase(level).into());
}

fn demo_chain(s: &mut State, n: usize, progress: f64) {
    demo_ranked(s);
    if n > s.g.deck.len() && app::demo() {
        // Screenshot scenes can use the entire pool without extending the
        // teacher's 60-question preset or writing a fabricated match.
        let mut demo = game::Game::new(
            s.g.class_id,
            s.g.match_id,
            if n > 60 { game::pool().len() } else { 60 },
            &[],
        );
        demo.players = s.g.players;
        s.g = demo;
    }
    for i in 1..=n {
        demo_turn(s, 0, true, false);
        if i < n {
            s.g.next();
        }
    }
    s.show = Some((app::Show::Skill, s.now - s.duel_seconds() * progress));
}

// A completed classroom game in which both captains earn an accuracy award.
fn demo_rewards(s: &mut State, screen: Screen) {
    if !app::demo() {
        return;
    }
    demo_class(s);
    s.db.restart(&mut s.g, 15).unwrap();
    for i in 0..15 {
        demo_turn(s, usize::from(i % 3 == 1), true, true);
        s.g.next();
    }
    s.db.save(&mut s.g).unwrap();
    s.screen = screen;
    s.refresh().unwrap();
}
