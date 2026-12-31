#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod art;
mod camera;
mod game;
mod store;
mod ui;
mod wardrobe;
use app::{Screen, State};
use rune::{App, AppSpec};

// A second copy on a USB drive must not overwrite a class still open locally.
fn classroom_lock() -> Result<std::fs::File, std::fs::TryLockError> {
    let dir = app::base_dir();
    std::fs::create_dir_all(&dir).map_err(std::fs::TryLockError::Error)?;
    let file = std::fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("classroom.lock"))
        .map_err(std::fs::TryLockError::Error)?;
    file.try_lock()?;
    Ok(file)
}

fn main() {
    let _guard = if app::demo() {
        None
    } else {
        match classroom_lock() {
            Ok(lock) => Some(lock),
            Err(std::fs::TryLockError::WouldBlock) => {
                use windows::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MessageBoxW};
                use windows::core::w;
                // SAFETY: no parent window, static UTF-16 strings.
                unsafe {
                    let _ = MessageBoxW(
                        None,
                        w!("课堂已在运行，请切换到已打开的「一字成军」窗口。"),
                        w!("一字成军"),
                        MB_ICONINFORMATION,
                    );
                }
                return;
            }
            // State::init reports storage errors and can still offer a temporary game.
            Err(std::fs::TryLockError::Error(_)) => None,
        }
    };
    let spec = AppSpec {
        min_size: Some((840., 520.)),
        poll: Some(app::poll),
        on_key: Some(app::key),
        families: (
            "Microsoft YaHei, Microsoft YaHei UI, SimHei, SimSun, Inter",
            "Consolas",
        ),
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
                demo_costumes(s, true);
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
                s.g.forge(0);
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
                demo_costumes(s, true);
                s.g.forge(0);
                s.show = Some((app::Show::Battle, s.now - art::BEAT * 0.35));
            }),
            ("players", |s| {
                demo_ranked(s);
                s.screen = Screen::Players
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
                    s.g.answer(side, s.g.correct());
                    s.g.forge(side * 2);
                    s.g.next();
                }
            }),
            ("formation", |s| {
                demo_ranked(s);
                for i in 0..3 {
                    s.g.answer(i % 2, s.g.correct());
                    s.g.forge(i);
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
            ("longforge", |s| demo_long(s, game::Phase::Forge)),
            ("longbattle", |s| demo_long(s, game::Phase::Battle)),
            ("review", |s| {
                demo_long(s, game::Phase::Battle);
                s.screen = Screen::Review;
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
                s.g.answer(0, (s.g.correct() + 1) % 4);
                s.db.save(&mut s.g).unwrap();
                s.configure(game::Mode::Mistakes).unwrap();
            }),
            ("help", |s| s.screen = Screen::Help),
            ("ready", |s| demo_players(s)),
            ("answer", |s| {
                demo_players(s);
                s.g.answer(1, (s.g.correct() + 1) % 4);
            }),
            ("forge", |s| {
                demo_players(s);
                s.g.answer(0, s.g.correct());
            }),
            ("battle", |s| {
                demo_players(s);
                s.g.answer(0, s.g.correct());
                s.g.forge(0);
            }),
            ("clash", |s| {
                demo_players(s);
                s.g.answer(0, s.g.correct());
                s.g.forge(0);
                s.show = Some((app::Show::Battle, s.now - art::BEAT * 2.49));
            }),
            ("end", |s| {
                demo_players(s);
                while s.g.phase != game::Phase::End {
                    s.g.skip();
                    s.g.next();
                }
            }),
        ],
        ..AppSpec::new(
            "一字成军  ·  文言虚词对战",
            (1280., 720.),
            State::init,
            ui::view,
        )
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
    let app = App::new(spec)
        .args(args)
        .font_smoothing(rune::FontSmoothing::DirectWrite)
        .pointer_dispatch(rune::PointerDispatch::Immediate)
        .full_screen(full);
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
        let id = s.db.add_player(s.g.class_id, name, avatar).unwrap().id;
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
            s.g.answer(side, s.g.correct());
            s.g.forge(i % 3);
            s.g.next();
        }
        s.db.save(&mut s.g).unwrap();
    }
    for side in 0..2 {
        s.g.seat(side, Some(ids[8 + side]));
        s.g.answer(side, (s.g.correct() + 1) % 4);
        s.g.next();
        s.g.seat(side, Some(ids[side]));
    }
    s.db.restart(&mut s.g, 9).unwrap();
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
        s.db.update_player(s.g.class_id, player, "小满", avatars[(id - 9) as usize])
            .unwrap();
    }
    s.db.restart(&mut s.g, 30).unwrap();
    for _ in 0..22 {
        s.g.answer(side, s.g.correct());
        s.g.forge(0);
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
fn demo_costumes(s: &mut State, forging: bool) {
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
            s.g.answer(side, s.g.correct());
            s.g.forge(i % 3);
            s.g.next();
        }
        s.db.save(&mut s.g).unwrap();
        if i == 0 {
            s.db.restart(&mut s.g, 9).unwrap();
            for _ in 0..8 {
                s.g.answer(0, s.g.correct());
                s.g.forge(0);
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
    for i in 0..if forging { 3 } else { 2 } {
        s.g.answer(i % 2, s.g.correct());
        if i < 2 {
            s.g.forge(i);
            s.g.next();
        }
    }
    s.refresh().unwrap();
}

fn demo_players(s: &mut State) {
    if !app::demo() {
        return;
    }
    demo_class(s);
    for i in 0..2 {
        s.g.answer(i, s.g.correct());
        s.g.forge(i * 2);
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
    demo_players(s);
    s.g.answer(0, s.g.correct());
    if phase == game::Phase::Battle {
        s.g.forge(0);
    }
}
