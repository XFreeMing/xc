use super::*;
use game::Phase;
use rune::{Env, Runtime, TouchPhase};

mod correction;
mod practice;

fn classroom(w: f32, h: f32) -> Runtime<State> {
    let (path, guard) = classroom_files().unwrap();
    assert!(guard.is_none());
    classroom_at(path, w, h)
}

fn classroom_at(path: PathBuf, w: f32, h: f32) -> Runtime<State> {
    let mut s = State::init(Ok(path));
    s.quiet = true;
    let mut rt = Runtime::new(s, ui::view, (w, h), Env::new(false, 1.));
    rt.poll = Some(app::poll);
    rt.on_key = Some(app::key);
    rt.frame(0.);
    rt
}

#[test]
fn classroom_lock_protects_saves_and_releases_on_exit() {
    let root = std::env::temp_dir().join(format!("word-army-{}", rand::random::<u64>()));
    let dirs = AppDirs::rooted(&root, "WordArmy");
    {
        let (path, _guard) = lock_classroom(dirs.state()).unwrap();
        let state = State::init(Ok(path));
        assert!(!state.volatile);
        state.db.create_class("高一实验班").unwrap();
        assert!(matches!(
            lock_classroom(dirs.state()),
            Err(TryLockError::WouldBlock)
        ));
    }
    {
        let (path, _guard) = lock_classroom(dirs.state()).unwrap();
        assert_eq!(State::init(Ok(path)).class_label(), "高一实验班");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn unavailable_storage_warns_and_uses_a_temporary_classroom() {
    let state = State::init(Err("档案目录无法写入".into()));
    assert!(state.volatile);
    assert!(state.message.as_deref().unwrap().contains("关闭后不保存"));
    state.db.create_class("临时班").unwrap();
    let (path, guard) = classroom_files().unwrap();
    assert!(guard.is_none());
    assert_eq!(path, Path::new(":memory:"));
    assert_ne!(State::init(Ok(path)).class_label(), "临时班");
}

#[cfg(target_os = "macos")]
#[test]
fn mac_shortcuts_toggle_full_screen_without_answering() {
    use rune::{Key, KeyEvent, Mods};
    let mut rt = classroom(1280., 800.);
    rt.key(KeyEvent {
        key: Key::Command('f'),
        mods: Mods::CTRL | Mods::CMD,
    });
    rt.frame(0.017);
    assert!(rt.take_full_screen_request().is_some());
    assert_eq!(rt.state.g.phase, Phase::Ready);
    assert!(rt.state.g.pending.is_none());
    rt.key(text_key('q'));
    rt.frame(0.017);
    let first = rt.state.g.pending.as_ref().unwrap();
    assert_eq!((first.team, first.choice), (0, 0));
}

fn wait(rt: &mut Runtime<State>) {
    for _ in 0..9 {
        rt.frame(0.04);
    }
}
fn tap(rt: &mut Runtime<State>, x: f32, y: f32) {
    rt.touch(11, TouchPhase::Started, x, y, 0.);
    rt.frame(0.017);
    rt.touch(11, TouchPhase::Ended, x, y, 0.);
    rt.frame(0.017);
    wait(rt);
}

fn text_key(c: char) -> rune::KeyEvent {
    rune::KeyEvent::from(rune::Key::Text(c.to_string()))
}

#[test]
fn fresh_preview_starts_with_an_empty_classroom_and_full_health() {
    let rt = classroom(1280., 720.);
    let s = &rt.state;
    assert!(s.volatile && s.message.is_none());
    assert!(s.members.is_empty() && s.g.turns.is_empty());
    assert_eq!(s.g.players, [None; 2]);
    assert_eq!(
        (s.screen, s.g.phase, s.g.idx),
        (Screen::Play, Phase::Ready, 0)
    );
    assert_eq!(s.g.score, [0; 2]);
    assert_eq!(s.g.duel.hp, [100; 2]);
    assert_eq!(s.g.duel.wins, [0; 2]);
    assert_eq!(s.answer_keys(), ["QWER", "UIOP"]);
}

#[test]
fn shared_keyboard_locks_one_choice_per_team_even_in_the_same_frame() {
    use rune::{KeyEvent, Mods};
    for (keys, mods) in [("qweruiop", Mods::NONE), ("QWERUIOP", Mods::SHIFT)] {
        let mut rt = classroom(1600., 900.);
        for (i, c) in keys.chars().enumerate() {
            let team = i / 4;
            rt.key(KeyEvent {
                mods,
                key: rune::Key::Text(c.to_string()),
            });
            rt.key(text_key(keys.chars().nth(team * 4 + (i + 1) % 4).unwrap()));
            rt.key(text_key(if team == 0 { 'u' } else { 'q' }));
            wait(&mut rt);
            assert_eq!(rt.state.g.turns.len(), i + 1);
            let turn = &rt.state.g.turns[i];
            assert_eq!(turn.answer_for(team).unwrap().choice, Some(i % 4), "{c}");
            assert_eq!(turn.answer_for(1 - team).unwrap().choice, Some(0));

            rt.repeat_key(text_key(' '));
            rt.frame(0.017);
            assert_eq!(rt.state.g.idx, i);
            rt.key(text_key(' '));
            wait(&mut rt);
            rt.repeat_key(text_key(c));
            rt.frame(0.017);
            assert_eq!((rt.state.g.phase, rt.state.g.idx), (Phase::Ready, i + 1));
            assert!(rt.state.g.pending.is_none());
        }
    }
}

#[test]
fn only_the_selected_keyboard_layout_answers_in_play() {
    use rune::{KeyEvent, Mods};
    let mut rt = classroom(1600., 900.);
    for mods in [Mods::CMD, Mods::CTRL, Mods::ALT, Mods::LOGO] {
        rt.key(KeyEvent {
            mods,
            key: rune::Key::Text("w".into()),
        });
    }
    for c in "abcd1234".chars() {
        rt.key(text_key(c));
    }
    rt.frame(0.017);
    assert!(rt.state.g.turns.is_empty());
    assert!(rt.state.g.pending.is_none());

    for (inactive, active) in [("qweruiop", "ABCD1234"), ("abcd1234", "q")] {
        tap(&mut rt, 1040., 850.);
        assert_eq!(rt.state.screen, Screen::Teacher);
        rt.key(text_key('q'));
        rt.key(text_key('a'));
        rt.frame(0.017);
        assert_eq!(rt.state.g.phase, Phase::Ready);
        tap(&mut rt, 1300., 545.);
        tap(&mut rt, 1400., 55.);
        assert_eq!(rt.state.screen, Screen::Play);
        for c in inactive.chars() {
            rt.key(text_key(c));
        }
        rt.frame(0.017);
        assert_eq!(rt.state.g.phase, Phase::Ready);
        assert!(rt.state.g.pending.is_none());
        for (i, c) in active.chars().enumerate() {
            rt.key(text_key(c));
            wait(&mut rt);
            let first = rt.state.g.pending.as_ref().unwrap();
            assert_eq!((first.team, first.choice), (i / 4, i % 4), "{c}");
            let key = rt.state.answer_keys()[1 - i / 4].chars().next().unwrap();
            rt.key(text_key(key));
            wait(&mut rt);
            assert!(matches!(rt.state.g.phase, Phase::Reveal | Phase::Battle));
            rt.key(text_key(' '));
            wait(&mut rt);
        }
    }
}

#[test]
fn simultaneous_touches_grade_both_answers_regardless_of_release_order() {
    for first in 0..2 {
        for correct in [false, true] {
            let mut rt = classroom(1600., 900.);
            let answer = rt.state.g.correct();
            let choice = if correct { answer } else { (answer + 1) % 4 };
            let (x, y) = option_xy(first, choice);
            let (a, b) = option_xy(1 - first, answer);
            // Both touches land before the next render. The second lifts first.
            rt.touch(4, TouchPhase::Started, x, y, 0.);
            rt.touch(5, TouchPhase::Started, a, b, 0.);
            rt.frame(0.017);
            assert_eq!(rt.state.g.phase, Phase::Reveal);
            let turn = &rt.state.g.turns[0];
            assert_eq!(turn.answer_for(first).unwrap().choice, Some(choice));
            assert_eq!(turn.answer_for(1 - first).unwrap().choice, Some(answer));
            rt.touch(5, TouchPhase::Ended, a, b, 0.);
            wait(&mut rt);
            rt.touch(4, TouchPhase::Ended, x, y, 0.);
            wait(&mut rt);
            assert_eq!(rt.state.g.phase, Phase::Reveal);
            assert_eq!(rt.state.g.score[first], if correct { 10 } else { -5 });
            assert_eq!(rt.state.g.score[1 - first], 10);
            assert_eq!(rt.state.g.turns.len(), 1);
            let d = rt.state.g.duel;
            assert_eq!(d.attempts, [1, 1]);
            assert_eq!(d.last.map(|h| h.attacker), (!correct).then_some(1 - first));
            assert_eq!(d.hp[first], if correct { 100 } else { 65 });
            assert_eq!(d.hp[1 - first], 100);
            assert!(rt.state.ask.is_none());
        }
    }
}

fn option_xy(team: usize, option: usize) -> (f32, f32) {
    (
        195. + 854. * team as f32 + 356. * (option % 2) as f32,
        653. + 92. * (option / 2) as f32,
    )
}

fn tap_answer(rt: &mut Runtime<State>, side: usize, correct: bool) {
    let choice = (rt.state.g.correct() + usize::from(!correct)) % 4;
    let (x, y) = option_xy(side, choice);
    tap(rt, x, y);
}

#[test]
fn correct_answers_in_the_same_frame_draw_even_on_the_final_question() {
    for first in 0..2 {
        let mut rt = classroom(1600., 900.);
        let g = &mut rt.state.g;
        *g = game::Game::from_deck(g.class_id, g.match_id, vec![g.deck[0]], g.mode);
        rt.state.quiet = false;
        rt.frame(0.);
        let key = rt.state.g.correct();
        for side in [first, 1 - first] {
            rt.key(text_key(
                rt.state.answer_keys()[side].chars().nth(key).unwrap(),
            ));
        }
        wait(&mut rt);
        assert_eq!(rt.state.g.phase, Phase::Battle);
        assert!(rt.state.show.is_none());
        assert!(rt.state.g.attack().is_none());
        let saved = rt.state.db.load().unwrap();
        for g in [&rt.state.g, &saved] {
            assert_eq!(g.duel.last, None);
            assert_eq!(g.duel.correct, [1, 1]);
            assert_eq!(g.duel.hp, [100, 100]);
            assert_eq!(g.score, [10, 10]);
            assert!(g.wrong.is_empty());
        }
        rt.key(text_key(' '));
        wait(&mut rt);
        assert_eq!(rt.state.g.phase, Phase::End);
        assert_eq!(rt.state.g.winner(), None);
    }
}

#[test]
fn center_taps_clicks_and_space_cannot_bypass_an_unanswered_question() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 800., 744.);
    assert_eq!(rt.state.g.phase, Phase::Ready);
    rt.pointer_down(800., 744.);
    rt.frame(0.017);
    rt.pointer_up(800., 744.);
    wait(&mut rt);
    assert_eq!(rt.state.g.phase, Phase::Ready);
    rt.key(text_key(' '));
    rt.frame(10.);
    let saved = rt.state.db.load().unwrap();
    for g in [&rt.state.g, &saved] {
        assert_eq!((g.phase, g.idx), (Phase::Ready, 0));
        assert!(g.turns.is_empty());
        assert!(g.wrong.is_empty());
        assert_eq!(g.score, [0, 0]);
    }
    tap_answer(&mut rt, 1, true);
    let elapsed = rt.state.g.pending.as_ref().unwrap().elapsed_ms;
    tap_answer(&mut rt, 1, false);
    rt.key(text_key(' '));
    rt.frame(10.);
    let saved = rt.state.db.load().unwrap();
    for g in [&rt.state.g, &saved] {
        let first = g.pending.as_ref().unwrap();
        assert_eq!(
            (first.team, first.choice, first.elapsed_ms),
            (1, g.correct(), elapsed)
        );
        assert_eq!((g.phase, g.idx), (Phase::Ready, 0));
        assert!(g.turns.is_empty() && g.wrong.is_empty());
        assert_eq!(g.duel, game::Duel::default());
        assert_eq!(g.score, [0, 0]);
    }
    tap_answer(&mut rt, 0, true);
    assert_eq!((rt.state.g.phase, rt.state.g.idx), (Phase::Reveal, 0));
    assert_eq!(rt.state.g.score, [10, 10]);
    assert_eq!(rt.state.g.duel.last.unwrap().attacker, 1);
    rt.key(text_key(' '));
    wait(&mut rt);
    assert_eq!((rt.state.g.phase, rt.state.g.idx), (Phase::Ready, 1));
    assert_eq!(rt.state.g.turns.len(), 1);
}

#[test]
fn resuming_a_locked_answer_keeps_the_clock_and_undo_spares_completed_questions() {
    let path = std::env::temp_dir().join(format!("word-army-{}.db", rand::random::<u64>()));
    let first = {
        let mut rt = classroom_at(path.clone(), 1600., 900.);
        for _ in 0..3 {
            wait(&mut rt);
        }
        tap_answer(&mut rt, 1, true);
        rt.state.g.pending.unwrap()
    };
    let mut rt = classroom_at(path.clone(), 1600., 900.);
    assert_eq!(rt.state.g.pending, Some(first));
    wait(&mut rt);
    tap_answer(&mut rt, 0, true);
    let turn = &rt.state.g.turns[0];
    assert_eq!(turn.answer_for(1).unwrap().elapsed_ms, first.elapsed_ms);
    assert!(turn.answer_for(0).unwrap().elapsed_ms > first.elapsed_ms);
    assert_eq!(rt.state.g.duel.last.unwrap().attacker, 1);
    let settled = rt.state.g.duel;
    tap(&mut rt, 940., 740.);
    tap_answer(&mut rt, 0, false);
    assert!(rt.state.g.pending.unwrap().elapsed_ms < first.elapsed_ms);
    tap(&mut rt, 520., 850.);
    assert_eq!(rt.state.screen, Screen::Play);
    tap(&mut rt, 125., 850.);
    assert_eq!(rt.state.ask, Some(app::Ask::Undo));
    tap(&mut rt, 1012., 583.);
    let saved = rt.state.db.load().unwrap();
    for g in [&rt.state.g, &saved] {
        assert!(g.pending.is_none());
        assert_eq!((g.idx, g.phase), (1, Phase::Ready));
        assert_eq!(g.turns.len(), 1);
        assert_eq!(g.duel.hp, settled.hp);
        assert_eq!(g.duel.attempts, [1, 1]);
        assert_eq!(g.score, [10, 10]);
    }
    drop(rt);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn all_eight_buttons_lock_immediately_with_mouse_or_touch() {
    for side in 0..2 {
        for option in 0..4 {
            let mut rt = classroom(1600., 900.);
            let (x, y) = option_xy(side, option);
            if option % 2 == 0 {
                rt.pointer_down(x, y);
            } else {
                rt.touch(6, TouchPhase::Started, x, y, 0.);
            }
            rt.frame(0.017);
            let first = rt.state.g.pending.as_ref().unwrap();
            assert_eq!((first.team, first.choice), (side, option));
            assert_eq!(rt.state.g.phase, Phase::Ready);
            rt.key(text_key(if side == 0 { 'u' } else { 'q' }));
            rt.frame(0.017);
            let phase = rt.state.g.phase;
            assert_eq!(phase, Phase::Reveal);
            // A late tap on a newly drawn control must not leak into the next phase.
            rt.touch(9, TouchPhase::Started, 935., 745., 0.);
            rt.frame(0.017);
            wait(&mut rt);
            rt.touch(9, TouchPhase::Ended, 935., 745., 0.);
            if option % 2 == 0 {
                rt.pointer_up(x, y);
            } else {
                rt.touch(6, TouchPhase::Ended, x, y, 0.);
            }
            wait(&mut rt);
            assert_eq!(rt.state.g.phase, phase);
            assert_eq!(rt.state.g.idx, 0);
        }
    }
}

#[test]
fn random_players_then_answer_and_stack_a_streak_with_a_knockout() {
    let mut rt = classroom(1600., 900.);
    for i in 0..2 {
        tap(&mut rt, 700., 849.);
        assert_eq!(rt.state.screen, Screen::New);
        tap(&mut rt, if i == 0 { 340. } else { 1170. }, 722.);
        assert_eq!(rt.state.screen, Screen::Play);
        assert!(rt.state.g.players[i].is_some());
    }
    assert_ne!(rt.state.g.players[0], rt.state.g.players[1]);
    for n in 0..3 {
        assert_eq!(rt.state.g.idx, n);
        tap_answer(&mut rt, 0, true);
        assert_eq!(rt.state.member(0).unwrap().correct, n);
        assert_eq!(rt.state.member(1).unwrap().correct, n);
        tap_answer(&mut rt, 1, true);
        assert_eq!(rt.state.g.duel.last.unwrap().attacker, 0);
        assert_eq!(rt.state.g.duel.correct, [n + 1; 2]);
        for side in 0..2 {
            assert_eq!(rt.state.member(side).unwrap().effort, 2 * (n + 1));
        }
        if n == 1 {
            assert_eq!(rt.state.promotion, [Some(1), Some(1)]);
            for (side, y) in [715., 757.].into_iter().enumerate() {
                tap(&mut rt, 260., y);
                let card = rt.state.journey.as_ref().unwrap();
                assert_eq!(Some(card.owner.id), rt.state.g.players[side]);
                tap(&mut rt, 1410., 50.);
            }
        }
        if n < 2 {
            assert_eq!(rt.state.g.phase, Phase::Reveal);
            tap(&mut rt, 823., 742.)
        }
    }
    assert_eq!(rt.state.g.phase, Phase::Battle);
    let bonus = rt.state.g.turns[2].answer_for(0).unwrap().bonus;
    assert_eq!((bonus.streak(), bonus.knockout), (5, 5));
    let bonus = rt.state.g.turns[2].answer_for(1).unwrap().bonus;
    assert_eq!((bonus.streak(), bonus.knockout), (5, 0));
    assert_eq!(rt.state.g.score, [40, 35]);
    assert_eq!(rt.state.g.flags, [1, 0]);
    tap(&mut rt, 873., 844.);
    assert_eq!(rt.state.screen, Screen::Board);
    assert_eq!(rt.state.ranks[0].score, 40);
    assert_eq!(rt.state.ranks[0].total, 3);
    assert_eq!(rt.state.ranks[1].score, 35);
    assert_eq!(rt.state.ranks[1].total, 3);
}

#[test]
fn mouse_opens_editor_then_touch_edits_and_joins() {
    let mut rt = classroom(1280., 720.);
    for (x, y) in [(551., 678.), (261., 462.)] {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        wait(&mut rt);
    }
    assert_eq!(rt.state.screen, Screen::Dress);
    let before = rt.state.draft;
    tap(&mut rt, 832., 171.);
    assert_eq!(rt.state.draft[0], (before[0] + 1) % 16);
    tap(&mut rt, 609., 595.);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.members.len(), 1);
}

#[test]
fn teacher_touch_controls_work_without_a_keyboard() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 1040., 850.);
    tap(&mut rt, 796., 627.);
    assert!(!rt.state.public);
    tap(&mut rt, 880., 850.);
    assert_eq!(rt.state.screen, Screen::Teacher);
    tap(&mut rt, 773., 293.);
    assert_eq!(rt.state.screen, Screen::Classes);
    tap(&mut rt, 1090., 313.);
    tap(&mut rt, 1401., 421.);
    tap(&mut rt, 1050., 673.);
    assert_eq!(rt.state.class_label(), "高二（2）班");
    tap(&mut rt, 1040., 850.);
    tap(&mut rt, 232., 460.);
    assert_eq!(rt.state.screen, Screen::Setup);
    tap(&mut rt, 1170., 514.);
    tap(&mut rt, 900., 690.);
    assert_eq!(rt.state.ask, Some(app::Ask::Begin(game::Mode::Classic, 30)));
    tap(&mut rt, 549., 571.);
    assert_eq!(rt.state.g.deck.len(), 9);
    tap(&mut rt, 900., 690.);
    tap(&mut rt, 991., 579.);
    assert_eq!(rt.state.g.deck.len(), 30);
    assert_eq!(rt.state.screen, Screen::Play);
}

#[test]
fn play_full_thirty_on_scaled_screen() {
    let mut rt = classroom(800., 450.);
    rt.state.db.restart(&mut rt.state.g, 30).unwrap();
    rt.frame(0.);
    for i in 0..30 {
        assert_eq!(rt.state.g.idx, i);
        let wrong = (rt.state.g.correct() + 1) % 4;
        for side in [i % 2, 1 - i % 2] {
            let (x, y) = option_xy(side, wrong);
            tap(&mut rt, x / 2., y / 2.);
        }
        assert!(
            rt.state.g.turns[i]
                .answers()
                .all(|a| a.choice == Some(wrong))
        );
        assert!(rt.state.g.duel.last.is_none());
        assert!(matches!(rt.state.g.phase, Phase::Battle | Phase::Reveal));
        tap(&mut rt, 477., 373.);
    }
    assert_eq!(rt.state.g.phase, Phase::End);
    assert_eq!(rt.state.g.wrong.len(), 30);
    assert_eq!(rt.state.g.score, [-150, -150]);
    assert_eq!(rt.state.g.duel.attempts, [30, 30]);
    assert_eq!(rt.state.g.duel.wins, [0, 0]);
    assert_eq!(rt.state.g.duel.hp, [100, 100]);
    assert_eq!(rt.state.g.winner(), None);
}

#[test]
fn results_wait_for_manual_input_even_after_the_last_battle() {
    let mut rt = classroom(1600., 900.);
    for i in 0..9 {
        let faster = (i / 3) % 2;
        tap_answer(&mut rt, faster, true);
        tap_answer(&mut rt, 1 - faster, true);
        let phase = if i % 3 == 2 {
            Phase::Battle
        } else {
            Phase::Reveal
        };
        rt.frame(60.);
        let saved = rt.state.db.load().unwrap();
        for g in [&rt.state.g, &saved] {
            assert_eq!((g.phase, g.idx), (phase, i));
            assert_eq!(g.turns.len(), i + 1);
            assert_eq!(g.duel.last.unwrap().attacker, faster);
            assert_eq!(g.duel.attempts, [i + 1; 2]);
        }
        tap(&mut rt, 940., 740.);
        assert_eq!(
            rt.state.g.phase,
            if i == 8 { Phase::End } else { Phase::Ready }
        );
    }
    assert_eq!(rt.state.db.load().unwrap().phase, Phase::End);
    assert_eq!(rt.state.g.score, [135, 130]);
    assert_eq!(rt.state.g.duel.wins, [2, 1]);
    assert!(rt.state.g.wrong.is_empty());
}

#[test]
fn legacy_finishing_or_skipping_combat_keeps_the_result_visible_until_next() {
    for skip in [false, true] {
        let mut rt = classroom(1600., 900.);
        rt.state.g.hp_mode = false;
        rt.state.quiet = false;
        demo_players(&mut rt.state);
        tap_answer(&mut rt, 0, true);
        tap_answer(&mut rt, 1, false);
        assert!(rt.state.show.is_some());
        let flags = rt.state.g.flags;
        if skip {
            tap(&mut rt, 900., 740.);
        }
        rt.frame(12.);
        assert!(rt.state.show.is_none());
        assert_eq!((rt.state.g.idx, rt.state.g.phase), (2, Phase::Battle));
        tap(&mut rt, 900., 740.);
        assert_eq!((rt.state.g.idx, rt.state.g.phase), (3, Phase::Ready));
        assert_eq!(rt.state.g.flags, flags);
    }
}

#[test]
fn all_five_modes_from_teacher_touchscreen() {
    use game::Mode;
    let mut rt = classroom(1600., 900.);
    for (row, mode, count) in [
        (0, Mode::Word(11), game::word_total(11)),
        (1, Mode::Mixed, 60),
        (2, Mode::Classic, 15),
        (3, Mode::Mistakes, 1),
        (4, Mode::Campaign, game::word_total(0)),
    ] {
        if mode == Mode::Mistakes {
            tap(&mut rt, 700., 849.);
            tap(&mut rt, 340., 722.);
            tap_answer(&mut rt, 0, false);
            tap_answer(&mut rt, 1, true);
            assert_eq!(rt.state.g.score, [-5, 10]);
        }
        tap(&mut rt, 1040., 850.);
        tap(&mut rt, 243., 291. + 84. * row as f32);
        assert_eq!(rt.state.screen, Screen::Setup);
        match mode {
            Mode::Word(_) => {
                tap(&mut rt, 735., 392.);
                tap(&mut rt, 1420., 510.);
            }
            Mode::Mixed => tap(&mut rt, 1358., 513.),
            Mode::Classic => tap(&mut rt, 961., 512.),
            _ => {}
        }
        assert_eq!(rt.state.selected_mode, mode);
        assert_eq!(rt.state.round_size(), count);
        tap(&mut rt, 923., 690.);
        tap(&mut rt, 991., 579.);
        assert_eq!(rt.state.screen, Screen::Play);
        assert_eq!(rt.state.g.mode, mode);
        assert_eq!(rt.state.g.deck.len(), count);
        if mode == Mode::Word(11) {
            assert!(
                rt.state
                    .g
                    .deck
                    .iter()
                    .all(|&i| game::bank()[i].target == '以')
            )
        }
    }
}

#[test]
fn legacy_deciding_blow_and_skip_leave_the_same_score_and_flags() {
    for skip in [false, true] {
        let mut rt = classroom(1600., 900.);
        rt.state.g.hp_mode = false;
        // Re-enable animation through the teacher controls, including the frame timer.
        tap(&mut rt, 1040., 850.);
        tap(&mut rt, 1260., 290.);
        assert!(!rt.state.quiet);
        tap(&mut rt, 350., 850.);
        assert_eq!(rt.state.screen, Screen::Play);
        demo_players(&mut rt.state);
        tap_answer(&mut rt, 0, true);
        tap_answer(&mut rt, 1, false);
        assert_eq!(rt.state.g.phase, Phase::Battle);
        let result = (rt.state.g.score, rt.state.g.flags, rt.state.g.idx);
        let (show, start) = rt.state.show.unwrap();
        assert_eq!(show, app::Show::Skill);
        let start = start + armory::duration(rt.state.g.attack().unwrap().2);
        let hands = std::array::from_fn(|i| {
            rt.state.g.armies[i]
                .iter()
                .map(|s| s.kind)
                .collect::<Vec<_>>()
        });
        for beat in 0..3 {
            for _ in 0..115 {
                if rt.state.now - start >= (beat as f64 + 0.49) * art::BEAT {
                    break;
                }
                rt.frame(0.02);
            }
            let (actor, kind, _) = rt.state.effect(&hands).expect("battle is still running");
            assert_eq!(actor, beat);
            if beat == 2 {
                assert_eq!(kind, rt.state.battle_win().unwrap_or(2));
            }
        }
        if skip {
            tap(&mut rt, 830., 740.);
        } else {
            for _ in 0..88 {
                rt.frame(0.02);
            }
        }
        assert!(rt.state.show.is_none());
        assert_eq!(rt.state.g.phase, Phase::Battle);
        assert_eq!((rt.state.g.score, rt.state.g.flags, rt.state.g.idx), result);
    }
}

fn bench(s: &State, team: usize) -> Vec<&str> {
    s.teammates(team).map(|p| p.name.as_str()).collect()
}

#[test]
fn teammates_follow_selected_leaderboard_and_respect_hidden_scores() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    let by_rank = ["青禾", "南星", "知夏", "行舟"];
    let by_name = ["南星", "知夏", "行舟", "青禾"];
    assert_eq!(bench(&rt.state, 0), by_rank);
    assert_eq!(bench(&rt.state, 1), ["听竹", "清泉", "云雀", "松果"]);
    for (i, row) in rt.state.lineup().iter().enumerate() {
        assert_eq!(row[0], rt.state.member(i).map(|p| p.avatar));
        let avatars: Vec<_> = rt
            .state
            .teammates(i)
            .take(3)
            .map(|p| Some(p.avatar))
            .collect();
        assert_eq!(&row[1..], avatars.as_slice());
    }
    tap(&mut rt, 873., 844.);
    tap(&mut rt, 965., 730.);
    assert_eq!(rt.state.page, 1);
    assert_eq!(rt.state.role(&rt.state.ranks[6].player), "蓝队候补");
    tap(&mut rt, 1450., 52.);
    assert!(!rt.state.cumulative && rt.state.ranks.is_empty());
    assert_eq!(rt.state.page, 0);
    assert_eq!(bench(&rt.state, 0), by_name);
    tap(&mut rt, 1240., 52.);
    assert_eq!(bench(&rt.state, 0), by_rank);
    tap(&mut rt, 1048., 850.);
    tap(&mut rt, 798., 627.);
    assert!(!rt.state.available(Screen::Board));
    assert_eq!(bench(&rt.state, 0), by_name);
    tap(&mut rt, 798., 627.);
    assert_eq!(bench(&rt.state, 0), by_rank);
}

#[test]
fn transfer_and_change_captain_reuse_player_avatars_without_duplication() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    let before = rt.state.lineup();
    let old_seats = rt.state.g.players;
    let first = rt.state.members[0].id;
    tap(&mut rt, 520., 850.);
    tap(&mut rt, 1450., 55.);
    tap(&mut rt, 145., 262.);
    assert_eq!(rt.state.g.players, old_seats);
    assert_eq!(bench(&rt.state, 0), ["南星", "知夏", "行舟"]);
    assert_eq!(
        bench(&rt.state, 1),
        ["青禾", "听竹", "清泉", "云雀", "松果"]
    );
    assert_eq!(rt.state.lineup()[1][1], before[0][1]);
    tap(&mut rt, 100., 185.);
    assert_eq!(rt.state.g.players, [old_seats[0], Some(first)]);
    assert_eq!(rt.state.db.load().unwrap().players, rt.state.g.players);
    assert_eq!(rt.state.lineup()[1][0], before[0][1]);
    assert_eq!(
        bench(&rt.state, 1),
        ["听竹", "清泉", "云雀", "松果", "小满"]
    );
    assert_eq!(rt.state.ranks[0].score, 50);
    assert_eq!(rt.state.g.score, [0, 0]);
    assert_eq!(rt.state.g.flags, [0, 0]);
    tap(&mut rt, 350., 850.);
    assert_eq!(rt.state.screen, Screen::Play);
}

#[test]
fn a_new_score_reorders_the_back_row_when_the_captain_rotates_out() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    tap(&mut rt, 873., 844.);
    tap(&mut rt, 1450., 52.);
    tap(&mut rt, 350., 850.);
    tap_answer(&mut rt, 0, true);
    tap_answer(&mut rt, 1, false);
    let power = rt.state.g.power();
    let original = rt.state.lineup()[0][0];
    tap(&mut rt, 520., 850.);
    assert_eq!(rt.state.members[0].name, "长风");
    tap(&mut rt, 1250., 55.);
    tap(&mut rt, 140., 730.);
    assert_eq!(rt.state.g.players[0], None);
    assert_eq!(rt.state.lineup()[0][1], original);
    assert_eq!(rt.state.g.power(), power);
    assert_eq!(rt.state.g.score, [10, -5]);
}

#[test]
fn try_every_skin_without_charging_then_buy_a_fairy_and_keep_the_rank() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    let p = rt.state.members[0].id;
    let class = rt.state.g.class_id;
    let original = rt.state.lineup();
    tap(&mut rt, 520., 850.);
    tap(&mut rt, 230., 262.);
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    assert_eq!(rt.state.fitting.as_ref().unwrap().player, p);
    for tab in 0..3 {
        tap(&mut rt, 708. + 192. * tab as f32, 146.);
        for tile in 0..9 {
            tap(
                &mut rt,
                770. + 320. * (tile % 3) as f32,
                275. + 151. * (tile / 3) as f32,
            );
            let f = rt.state.fitting.as_ref().unwrap();
            let id = if tab == 2 && tile > 0 { tile + 8 } else { tile };
            assert_eq!((f.tab, f.id()), (tab, id));
            assert_eq!(f.model.size(), (96, 72));
            assert_eq!(f.stage.size(), (140, 164));
            assert_eq!(f.items.balance, 50);
            assert_eq!(f.items.style, [0, 0, 0]);
        }
    }
    tap(&mut rt, 1370., 727.);
    assert!(rt.state.ask.is_none(), "insufficient balance");
    tap(&mut rt, 1083., 280.);
    assert!(!rt.state.fitting.as_ref().unwrap().sheathed);
    tap(&mut rt, 1083., 720.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().trial, [4, 9, 0]);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.ask, Some(app::Ask::Buy(p, 1, 9)));
    tap(&mut rt, 562., 575.);
    assert_eq!(rt.state.db.closet(class, p).unwrap().balance, 50);
    tap(&mut rt, 1370., 727.);
    tap(&mut rt, 1035., 575.);
    tap(&mut rt, 1035., 575.);
    let owned = rt.state.db.closet(class, p).unwrap();
    assert_eq!((owned.style, owned.balance), ([0, 9, 0], 40));
    assert!(!owned.owned[0][4]);
    assert_eq!(rt.state.styles()[0][1], [0, 9, 0]);
    assert_eq!(rt.state.lineup(), original);
    assert_eq!(
        (rt.state.ranks[0].player.id, rt.state.ranks[0].score),
        (p, 50)
    );
    tap(&mut rt, 1450., 50.);
    assert_eq!(rt.state.screen, Screen::Players);
    assert!(rt.state.fitting.is_none());
    tap(&mut rt, 1240., 56.);
    tap(&mut rt, 100., 180.);
    assert_eq!(rt.state.styles()[0][0], [0, 9, 0]);
    tap(&mut rt, 350., 850.);
    tap(&mut rt, 60., 50.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().trial, [0, 9, 0]);
    tap(&mut rt, 1083., 280.);
    tap(&mut rt, 1370., 727.);
    tap(&mut rt, 1035., 575.);
    assert_eq!(rt.state.styles()[0][0], [1, 9, 0]);
    tap(&mut rt, 1450., 50.);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.db.closet(class, p).unwrap().balance, 30);
    assert_eq!(rt.state.g.score, [0, 0]);
}

#[test]
fn preview_pose_is_cosmetic_and_hidden_scores_stay_hidden() {
    let mut rt = classroom(1280., 720.);
    demo_ranked(&mut rt.state);
    rt.state.public = false;
    rt.state.refresh().unwrap();
    rt.frame(0.);
    let saved = rt.state.g.players;
    let power = rt.state.g.power();
    tap(&mut rt, 1230., 41.);
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    let shop = rt.state.fitting.as_ref().unwrap();
    assert_eq!(Some(shop.player), saved[1]);
    let kit = rt.state.captain(1);
    assert_eq!(shop.kit(), kit);
    assert!(!shop.sheathed);
    // Window is 1280×720 with 1600×810 Wardrobe logical canvas => scale 0.8.
    // Buttons: 手持武器 [65,682,156,61], 收起武器 [237,682,156,61], 更换武器 [409,682,157,61].
    tap(&mut rt, 252., 570.); // 收起武器
    assert!(rt.state.fitting.as_ref().unwrap().sheathed);
    assert_eq!(rt.state.fitting.as_ref().unwrap().kit(), kit);
    tap(&mut rt, 114., 570.); // 手持武器
    assert!(!rt.state.fitting.as_ref().unwrap().sheathed);
    tap(&mut rt, 252., 570.); // 收起武器
    assert!(rt.state.fitting.as_ref().unwrap().sheathed);
    tap(&mut rt, 720., 119.); // 战甲 tab resets sheathed
    let shop = rt.state.fitting.as_ref().unwrap();
    assert_eq!((shop.tab, shop.sheathed, shop.kit()), (1, false, kit));
    tap(&mut rt, 390., 570.); // 更换武器 opens Armory
    assert_eq!(rt.state.screen, Screen::Armory);
    tap(&mut rt, 840., 650.); // 取消 / 返回装扮 (at 0.8× scale)
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    tap(&mut rt, 1150., 41.);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.g.power(), power);
    assert_eq!(rt.state.g.players, saved);
    assert_eq!(rt.state.styles(), [[[0; 3]; 4]; 2]);
    assert!(!rt.state.public);
}

#[test]
fn wardrobe_career_set_needs_confirmation_and_keeps_the_unpurchased_trial() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    // Put the first ranked player on stage so an accidental purchase could succeed.
    let player = rt.state.members[0].clone();
    let class = rt.state.g.class_id;
    let original = rt.state.db.closet(class, player.id).unwrap();
    assert_eq!(original.balance, 50);
    tap(&mut rt, 520., 850.);
    tap(&mut rt, 1240., 56.);
    tap(&mut rt, 100., 180.);
    tap(&mut rt, 350., 850.);
    assert_eq!(rt.state.g.players[0], Some(player.id));
    tap(&mut rt, 60., 50.);
    tap(&mut rt, 900., 146.);
    tap(&mut rt, 1083., 280.);
    let shop = rt.state.fitting.as_ref().unwrap();
    let trial = shop.trial;
    assert_eq!(trial, [0, 1, 0]);
    assert!(!shop.owned());
    let expected =
        armory::Loadout::new(armory::signature_weapon(32), 32).with_effort(player.effort);
    for apply in [false, true] {
        tap(&mut rt, 750., 48.);
        assert_eq!(rt.state.screen, Screen::Armory);
        assert_eq!(rt.state.editing, Some(player.id));
        let a = rt.state.armory.as_ref().unwrap();
        assert!(a.exploring());
        assert_eq!(a.selected, player.loadout);
        tap(&mut rt, 1140., 46.);
        tap(&mut rt, 1186., 523.); // 月背来信 → 谱曲
        tap(&mut rt, 1424., 840.);
        assert_eq!(rt.state.screen, Screen::Armory);
        let a = rt.state.armory.as_ref().unwrap();
        assert!(!a.exploring());
        assert_eq!(a.selected, expected);
        assert_eq!(rt.state.captain(0), player.loadout);
        tap(&mut rt, if apply { 1340. } else { 1052. }, 813.);
        assert_eq!(rt.state.screen, Screen::Wardrobe);
        assert!(rt.state.armory.is_none() && rt.state.editing.is_none());
        let shop = rt.state.fitting.as_ref().unwrap();
        assert_eq!((shop.player, shop.tab, shop.trial), (player.id, 1, trial));
        let kit = if apply { expected } else { player.loadout };
        assert_eq!(shop.kit(), kit);
        assert_eq!(rt.state.captain(0), kit);
        let saved = rt
            .state
            .db
            .players(class)
            .unwrap()
            .into_iter()
            .find(|p| p.id == player.id)
            .unwrap();
        assert_eq!(saved.loadout, kit);
        let closet = rt.state.db.closet(class, player.id).unwrap();
        assert_eq!(closet.balance, original.balance);
        assert_eq!(closet.owned, original.owned);
        assert_eq!(closet.style, original.style);
    }
    tap(&mut rt, 1450., 50.);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.squad().kits[0][0], expected);
    assert_eq!(rt.state.styles()[0][0], original.style);
    assert_eq!(rt.state.ranks[0].score, 50);
    assert!(rt.state.g.turns.is_empty());
}

#[test]
fn wardrobe_weapon_changes_only_the_selected_player_and_returns_to_the_same_roster_page() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    let class = rt.state.g.class_id;
    let player = rt.state.db.add_player(class, "龙飞", [0; 8]).unwrap();
    let captains = rt.state.g.players;
    let lineup = rt.state.squad().kits;
    rt.frame(0.);
    tap(&mut rt, 520., 850.);
    tap(&mut rt, 1150., 735.);
    assert_eq!(rt.state.page, 1);
    assert_eq!(rt.state.members[12].id, player.id);
    tap(&mut rt, 230., 262.);
    tap(&mut rt, 1083., 280.);
    let shop = rt.state.fitting.as_ref().unwrap();
    assert_eq!((shop.player, shop.trial), (player.id, [1, 0, 0]));
    tap(&mut rt, 973., 46.);
    assert_eq!(rt.state.screen, Screen::Armory);
    assert_eq!(rt.state.editing, Some(player.id));
    let a = rt.state.armory.as_ref().unwrap();
    assert!(!a.exploring());
    assert_eq!(a.selected, player.loadout);
    tap(&mut rt, 235., 453.);
    let selected = rt.state.armory.as_ref().unwrap().selected;
    assert_eq!(selected, armory::Loadout::new(1, player.loadout.role));
    tap(&mut rt, 1340., 813.);
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    let shop = rt.state.fitting.as_ref().unwrap();
    assert_eq!(shop.kit(), selected);
    assert_eq!(shop.trial, [1, 0, 0]);
    assert!(!shop.owned());
    tap(&mut rt, 1450., 50.);
    assert_eq!((rt.state.screen, rt.state.page), (Screen::Players, 1));
    assert_eq!(rt.state.members[12].loadout, selected);
    assert_eq!(rt.state.g.players, captains);
    assert_eq!(rt.state.squad().kits, lineup);
}

#[test]
fn wardrobe_and_armory_sync_weapon_coatings() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    let class = rt.state.g.class_id;
    let p = rt.state.members[0].id;
    // Buy coating #2 so the player owns 0 and 2, while 3 remains unowned.
    rt.state.db.wear(class, p, 0, 2, true).unwrap();
    rt.state.db.wear(class, p, 0, 0, false).unwrap();
    rt.state.refresh().unwrap();
    rt.frame(0.);
    tap(&mut rt, 520., 850.);
    tap(&mut rt, 230., 262.);
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    // Select coating #1 (unowned trial) and open Armory via 更换武器.
    tap(&mut rt, 1083., 280.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().trial[0], 1);
    tap(&mut rt, 487., 712.);
    assert_eq!(rt.state.screen, Screen::Armory);
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!((a.finish, a.saved_finish), (1, 0));
    assert!(a.owned_finishes[2] && !a.owned_finishes[3]);
    // Preview unowned coating #3 and confirm: DB stays unchanged, trial carries back.
    tap(&mut rt, 1082. + 3. * 54. + 25., 358.);
    assert_eq!(rt.state.armory.as_ref().unwrap().finish, 3);
    tap(&mut rt, 1340., 813.);
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    assert_eq!(rt.state.fitting.as_ref().unwrap().trial[0], 3);
    assert_eq!(rt.state.db.closet(class, p).unwrap().style[0], 0);
    // Re-enter Armory, select owned coating #2, and confirm: DB & Wardrobe both equip #2.
    tap(&mut rt, 973., 46.);
    assert_eq!(rt.state.armory.as_ref().unwrap().finish, 3);
    tap(&mut rt, 1082. + 2. * 54. + 25., 358.);
    assert_eq!(rt.state.armory.as_ref().unwrap().finish, 2);
    tap(&mut rt, 1340., 813.);
    assert_eq!(rt.state.screen, Screen::Wardrobe);
    let shop = rt.state.fitting.as_ref().unwrap();
    assert_eq!((shop.trial[0], shop.items.style[0]), (2, 2));
    assert_eq!(rt.state.db.closet(class, p).unwrap().style[0], 2);
}

#[test]
fn beasts_use_a_single_separate_slot_and_sparring_never_spends_or_scores() {
    let mut rt = classroom(1600., 900.);
    demo_shop(&mut rt.state, 4, 9);
    let p = rt.state.g.players[0].unwrap();
    let class = rt.state.g.class_id;
    let original = rt.state.db.closet(class, p).unwrap();
    let score = rt.state.g.score;
    let power = rt.state.g.power();
    rt.state.quiet = false;
    rt.frame(0.);
    tap(&mut rt, 1280., 150.);
    for i in 1u8..9 {
        tap(
            &mut rt,
            770. + 320. * (i % 3) as f32,
            255. + 115. * (i / 3) as f32,
        );
        let f = rt.state.fitting.as_ref().unwrap();
        assert_eq!((f.slot, f.id(), f.model.size()), (2, i, (40, 40)));
    }
    tap(&mut rt, 1475., 151.);
    for i in 0..4 {
        tap(
            &mut rt,
            830. + 480. * (i % 2) as f32,
            283. + 173. * (i / 2) as f32,
        );
        let f = rt.state.fitting.as_ref().unwrap();
        assert_eq!(
            (f.slot, f.id(), f.cost(), f.model.size()),
            (2, i + 9, 60, (40, 40))
        );
        tap(&mut rt, 1160., 50.);
        assert!(rt.state.fitting.as_ref().unwrap().duel.is_some());
        wait(&mut rt);
        assert_eq!(rt.state.fitting.as_ref().unwrap().arena.size(), (480, 132));
        tap(&mut rt, 550., 720.);
        assert!(rt.state.fitting.as_ref().unwrap().duel.is_none());
        assert_eq!(
            rt.state.db.closet(class, p).unwrap().balance,
            original.balance
        );
    }
    tap(&mut rt, 430., 716.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().model.size(), (96, 72));
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.ask, Some(app::Ask::Buy(p, 2, 12)));
    tap(&mut rt, 1035., 575.);
    assert_eq!(rt.state.styles()[0][0], [1, 2, 12]);
    tap(&mut rt, 1092., 150.);
    tap(&mut rt, 1083., 275.);
    tap(&mut rt, 1370., 727.);
    tap(&mut rt, 1035., 575.);
    assert_eq!(rt.state.styles()[0][0], [1, 9, 12]);
    // Turn a regular fairy into a travel companion while remaining in the same gown.
    tap(&mut rt, 1280., 150.);
    tap(&mut rt, 1083., 275.);
    tap(&mut rt, 1370., 727.);
    tap(&mut rt, 1035., 575.);
    assert_eq!(rt.state.styles()[0][0], [1, 9, 1]);
    tap(&mut rt, 770., 275.);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.styles()[0][0], [1, 9, 0]);
    tap(&mut rt, 1475., 150.);
    tap(&mut rt, 1290., 460.);
    tap(&mut rt, 1370., 727.);
    let latest = rt.state.db.closet(class, p).unwrap();
    assert_eq!(latest.style, [1, 9, 12]);
    assert_eq!(latest.balance, original.balance - 80);
    assert_eq!((rt.state.g.power(), rt.state.g.score), (power, score));
    // 22 straight answers, all three milestones and seven knockouts.
    assert_eq!(rt.state.ranks[0].score, 290);
    rt.state.quiet = true;
    tap(&mut rt, 1160., 50.);
    assert!(rt.state.fitting.as_ref().unwrap().duel.is_none());
}

#[test]
fn evolution_preview_cannot_spend_skip_or_escape_the_wardrobe() {
    let mut rt = classroom(1600., 900.);
    demo_shop(&mut rt.state, 4, 9);
    rt.state.quiet = false;
    rt.frame(0.);
    let player = rt.state.g.players[0].unwrap();
    let class = rt.state.g.class_id;
    let power = rt.state.g.power();
    let saved = rt.state.styles();
    let balance = rt.state.db.closet(class, player).unwrap().balance;
    tap(&mut rt, 1410., 600.);
    let f = rt.state.fitting.as_ref().unwrap();
    assert_eq!(
        (f.id(), f.form, f.name(), f.prerequisite()),
        (9, 3, "金霄苍龙", Some(1))
    );
    assert_eq!(f.display_style()[2], 33);
    tap(&mut rt, 1160., 50.);
    assert!(rt.state.fitting.as_ref().unwrap().duel.is_some());
    tap(&mut rt, 550., 723.);
    assert_eq!(rt.state.styles(), saved);
    tap(&mut rt, 1370., 727.);
    assert!(rt.state.ask.is_none());
    assert_eq!(rt.state.fitting.as_ref().unwrap().form, 1);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.ask, Some(app::Ask::Buy(player, 2, 9)));
    tap(&mut rt, 1035., 575.);
    let mut left = balance - 60;
    assert_eq!(rt.state.db.closet(class, player).unwrap().balance, left);
    tap(&mut rt, 1410., 600.);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().form, 2);
    assert!(rt.state.ask.is_none());
    for (stage, cost) in [(2, 30), (3, 60)] {
        if stage == 3 {
            tap(&mut rt, 1410., 600.);
        }
        tap(&mut rt, 1370., 727.);
        assert_eq!(rt.state.ask, Some(app::Ask::Evolve(player, 9, stage)));
        tap(&mut rt, 562., 575.);
        let old = rt.state.db.closet(class, player).unwrap();
        assert_eq!(
            (old.levels[9], old.forms[9], old.balance),
            (stage - 1, stage - 1, left)
        );
        tap(&mut rt, 1370., 727.);
        tap(&mut rt, 1035., 575.);
        left -= cost;
        let new = rt.state.db.closet(class, player).unwrap();
        assert_eq!(
            (new.levels[9], new.forms[9], new.balance),
            (stage, stage, left)
        );
        assert_eq!(
            rt.state.styles()[0][0],
            [1, 2, art::companion_form(9, stage)]
        );
        assert_eq!((rt.state.g.power(), rt.state.ranks[0].score), (power, 290));
    }
    tap(&mut rt, 770., 600.);
    assert_eq!(rt.state.styles()[0][0], [1, 2, 33]);
    tap(&mut rt, 1370., 727.);
    assert!(rt.state.ask.is_none());
    assert_eq!(rt.state.styles()[0][0], [1, 2, 9]);
    tap(&mut rt, 1410., 600.);
    tap(&mut rt, 1370., 727.);
    tap(&mut rt, 1280., 150.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().form, 1);
    tap(&mut rt, 1410., 600.);
    tap(&mut rt, 1450., 50.);
    assert_eq!(rt.state.styles()[0][0], [1, 2, 33]);
    let final_closet = rt.state.db.closet(class, player).unwrap();
    assert_eq!(
        (
            final_closet.balance,
            final_closet.levels[1],
            final_closet.forms[9]
        ),
        (left, 0, 3)
    );
}

#[test]
fn every_form_has_its_own_name_and_skill_and_free_preview() {
    use std::collections::HashSet;
    let mut names = HashSet::new();
    let mut skills = HashSet::new();
    let mut rt = classroom(1600., 900.);
    demo_shop(&mut rt.state, 3, 1);
    rt.frame(0.);
    let f = rt.state.fitting.as_mut().unwrap();
    let before = f.items.balance;
    for id in 1..=12 {
        if id == 9 {
            f.select_tab(4);
        }
        f.select_item(id);
        assert_eq!(f.form, 1);
        for stage in 1..=3 {
            f.form = stage;
            assert!(names.insert(f.name()));
            assert!(skills.insert(wardrobe::move_name(id, stage)));
            assert_eq!(f.display_style()[2], id + (stage - 1) * 12);
            assert_eq!(f.prerequisite(), (stage > 1).then_some(1));
            assert!(!f.owned());
            assert_eq!(f.items.balance, before);
            f.draw(0.);
            f.demonstration(0.66);
        }
    }
    assert_eq!((names.len(), skills.len()), (36, 36));
}

#[test]
fn hidden_balance_and_quiet_mode_still_allow_earned_free_switches() {
    let mut rt = classroom(1600., 900.);
    demo_form(&mut rt.state, 2, 2, 2);
    rt.state.public = false;
    rt.state.refresh().unwrap();
    rt.frame(0.);
    tap(&mut rt, 770., 600.);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.styles()[0][0][2], 2);
    tap(&mut rt, 1083., 600.);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.styles()[0][0][2], 14);
    let f = rt.state.fitting.as_ref().unwrap();
    assert_eq!(f.items.balance, 210);
    assert_eq!(f.sparkle_until, 0.);
    assert!(!rt.state.public);
    assert!(rt.state.ask.is_none());
}

#[test]
fn new_player_can_equip_any_weapon_but_cannot_save_a_previewed_tier() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 700., 849.);
    tap(&mut rt, 873., 55.);
    assert_eq!(rt.state.screen, Screen::Armory);
    // Jump to the last page, choose a formerly restricted weapon and
    // try the whole progression. The unsaved draft has no earned points.
    tap(&mut rt, 604., 338.);
    tap(&mut rt, 851., 770.);
    let last = (armory::WEAPONS.len() - 1) as u8;
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!(a.selected.weapon, last);
    for i in 0..armory::TIERS.len() {
        tap(&mut rt, 233. + i as f32 * 126., 253.);
        let a = rt.state.armory.as_ref().unwrap();
        assert_eq!(a.trial_tier, i);
        assert_eq!(a.choreography().lead().kit.tier, i);
        assert_eq!(a.selected.tier, 0);
    }
    tap(&mut rt, 1175., 490.);
    assert!(rt.state.armory.as_ref().unwrap().large);
    for i in 0..6 {
        tap(&mut rt, 335. + i as f32 * 220., 697.);
        assert_eq!(rt.state.armory.as_ref().unwrap().fall, Some(i));
        assert_eq!(rt.state.g.score, [0; 2]);
        assert!(rt.state.g.turns.is_empty());
    }
    for (i, lv) in [0, 2, 3, 5].into_iter().enumerate() {
        tap(&mut rt, 379. + i as f32 * 330., 590.);
        let trial = rt.state.armory.as_ref().unwrap();
        assert_eq!(trial.fall, None);
        assert_eq!(trial.preview, lv);
    }
    for (i, &level) in armory::MILESTONES[3..].iter().enumerate() {
        tap(&mut rt, 311. + i as f32 * 146., 648.);
        assert_eq!(rt.state.armory.as_ref().unwrap().preview, level);
        assert!(rt.state.g.turns.is_empty());
    }
    tap(&mut rt, 1342., 62.);
    tap(&mut rt, 539., 168.);
    let selected = armory::Loadout::new(last, 3);
    assert_eq!(rt.state.armory.as_ref().unwrap().selected, selected);
    tap(&mut rt, 1300., 730.);
    tap(&mut rt, 842., 762.);
    assert_eq!(rt.state.armory.as_ref().unwrap().recipe, Some(20));
    tap(&mut rt, 1300., 812.);
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!(a.selected, selected);
    assert_eq!(a.recipe, None);
    assert_eq!(a.combo, a.current_combo());
    tap(&mut rt, 1288., 823.);
    assert_eq!(rt.state.screen, Screen::New);
    assert!(rt.state.members.is_empty());
    tap(&mut rt, 1212., 725.);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.member(1).unwrap().loadout, selected);
    assert_eq!(
        rt.state.db.players(rt.state.g.class_id).unwrap()[0].loadout,
        selected
    );
    tap_answer(&mut rt, 1, true);
    tap_answer(&mut rt, 0, false);
    assert_eq!(rt.state.g.phase, Phase::Reveal);
    assert_eq!(rt.state.g.attack().unwrap().1.weapon, last);
    assert_eq!(rt.state.g.score, [-5, 10]);
    assert!(rt.state.show.is_none());
}

#[test]
fn roster_gear_is_transactional_and_draft_back_navigation_preserves_the_avatar() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    tap(&mut rt, 520., 850.);
    let player = rt.state.members[0].clone();
    assert_eq!(player.correct, 4);
    tap(&mut rt, 366., 168.);
    assert_eq!(player.effort, 8);
    assert_eq!(rt.state.armory.as_ref().unwrap().page, 2);
    tap(&mut rt, 608., 340.);
    tap(&mut rt, 100., 442.);
    tap(&mut rt, 867., 156.);
    let chosen = armory::Loadout::new(18, 5).with_effort(8);
    assert_eq!(rt.state.armory.as_ref().unwrap().selected, chosen);
    tap(&mut rt, 1399., 810.);
    assert_eq!(rt.state.screen, Screen::Players);
    assert_eq!(rt.state.members[0].loadout, chosen);
    assert_eq!(rt.state.ranks[0].score, 50);
    tap(&mut rt, 366., 168.);
    tap(&mut rt, 148., 337.);
    assert_eq!(rt.state.armory.as_ref().unwrap().filter, app::Filter::Types);
    // The first family is melee.
    tap(&mut rt, 119., 450.);
    tap(&mut rt, 235., 453.);
    assert_eq!(rt.state.armory.as_ref().unwrap().selected.weapon, 1);
    tap(&mut rt, 1052., 803.);
    assert_eq!(rt.state.members[0].loadout, chosen);
    // Editing a profile has a separate, unsaved draft.
    tap(&mut rt, 357., 260.);
    assert_eq!(rt.state.screen, Screen::Dress);
    let draft = rt.state.draft;
    let nickname = rt.state.nickname.text.clone();
    tap(&mut rt, 1000., 45.);
    tap(&mut rt, 620., 336.);
    tap(&mut rt, 383., 454.);
    tap(&mut rt, 107., 159.);
    tap(&mut rt, 1273., 813.);
    assert_eq!(rt.state.screen, Screen::Dress);
    assert_eq!(rt.state.draft, draft);
    assert_eq!(rt.state.nickname.text, nickname);
    assert_eq!(rt.state.members[0].loadout, chosen);
    tap(&mut rt, 246., 740.);
    assert_eq!(rt.state.screen, Screen::Players);
    assert_eq!(
        rt.state.members[0].loadout,
        armory::Loadout::new(2, 0).with_effort(8)
    );
    assert_eq!(rt.state.members[0].id, player.id);
}

#[test]
fn two_three_and_five_chain_through_knockout_and_undo_without_any_picker() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 700., 849.);
    tap(&mut rt, 340., 722.);
    tap(&mut rt, 1040., 850.);
    tap(&mut rt, 1260., 290.);
    tap(&mut rt, 350., 850.);
    assert!(!rt.state.quiet);
    for (i, level) in [0, 2, 3, 0, 5].into_iter().enumerate() {
        tap_answer(&mut rt, 0, true);
        tap_answer(&mut rt, 1, false);
        let (team, _, lv) = rt.state.g.attack().unwrap();
        assert_eq!((team, lv), (0, level));
        assert_eq!(rt.state.screen, Screen::Play);
        assert_eq!(rt.state.show.unwrap().0, app::Show::Skill);
        assert_eq!(
            rt.state.g.score,
            [[10, 20, 40, 50, 70][i], -5 * (i as i32 + 1)]
        );
        assert_eq!(
            rt.state.g.turns[i].answer_for(0).unwrap().bonus.total(),
            [0, 0, 10, 0, 10][i]
        );
        assert_eq!(rt.state.ranks[0].score, rt.state.g.score[0]);
        assert_eq!(rt.state.member(0).unwrap().correct, i + 1);
        assert_eq!(rt.state.visible_flags(), [usize::from(i > 2), 0]);
        assert_eq!(
            rt.state.promotion[0],
            match i {
                1 => Some(1),
                4 => Some(2),
                _ => None,
            }
        );
        if i == 2 {
            assert_eq!(rt.state.g.phase, Phase::Battle);
            assert_eq!(rt.state.g.flags, [1, 0]);
            for _ in 0..40 {
                rt.frame(0.04);
            }
            rt.frame(1.);
            assert!(rt.state.show.is_none());
            assert_eq!(rt.state.g.duel.hp, [100, 0]);
            assert_eq!(rt.state.visible_flags(), [1, 0]);
            assert!(rt.state.fall().is_some());
        } else {
            assert_eq!(rt.state.g.phase, Phase::Reveal);
        }
        let restored = rt.state.db.load().unwrap();
        assert_eq!(restored.attack(), rt.state.g.attack());
        assert_eq!(restored.streak(0), i + 1);
        if i < 4 {
            tap(&mut rt, 858., 735.);
        }
        if i == 1 {
            tap(&mut rt, 550., 44.);
            assert_eq!(rt.state.screen, Screen::Armory);
            tap(&mut rt, 867., 338.);
            tap(&mut rt, 110., 450.);
            tap(&mut rt, 875., 253.); // Simulate an artifact, then equip.
            tap(&mut rt, 1410., 815.);
            assert_eq!(rt.state.captain(0).weapon, 18);
            assert_eq!(rt.state.captain(0).tier, 1);
            assert_eq!(rt.state.g.streak(0), 2);
        }
    }
    tap(&mut rt, 1390., 747.);
    assert_eq!(rt.state.ask, Some(app::Ask::Undo));
    tap(&mut rt, 1012., 583.);
    assert_eq!(rt.state.g.phase, Phase::Ready);
    assert_eq!(rt.state.g.streak(0), 4);
    assert_eq!(rt.state.g.flags, [1, 0]);
    assert_eq!(rt.state.g.score, [50, -20]);
    assert_eq!(rt.state.ranks[0].score, 50);
    assert_eq!(rt.state.db.load().unwrap().score, [50, -20]);
    assert_eq!(rt.state.member(0).unwrap().correct, 4);
    assert_eq!(rt.state.promotion, [None, None]);
    assert_eq!(rt.state.captain(0).tier, 1);
    assert_eq!(rt.state.captain(0).weapon, 18);
    assert!(rt.state.growth_message(0).is_none());
    tap_answer(&mut rt, 1, true);
    tap_answer(&mut rt, 0, false);
    assert_eq!(rt.state.g.streak(0), 0);
    assert_eq!(rt.state.g.streak(1), 1);
}

#[test]
fn attempts_progress_on_misses_and_crossing_a_milestone_can_be_undone() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 700., 849.);
    tap(&mut rt, 340., 722.);
    let attempt = |rt: &mut Runtime<State>, correct: bool| {
        tap_answer(rt, 0, correct);
        tap_answer(rt, 1, false);
    };
    attempt(&mut rt, false);
    assert!(rt.state.growth_message(0).unwrap().contains("成长 +1"));
    assert_eq!(rt.state.g.score[0], -5);
    tap(&mut rt, 858., 735.);
    attempt(&mut rt, true);
    assert!(rt.state.growth_message(0).unwrap().contains("成长 +2"));
    assert_eq!(rt.state.member(0).unwrap().effort, 3);
    tap(&mut rt, 858., 735.);
    attempt(&mut rt, false);
    assert_eq!(rt.state.member(0).unwrap().effort, 4);
    assert_eq!(rt.state.promotion[0], Some(1));
    assert!(rt.state.growth_message(0).unwrap().contains("萌芽"));
    assert_eq!(rt.state.g.score, [0, -15]);
    tap(&mut rt, 1390., 747.);
    tap(&mut rt, 1012., 583.);
    assert_eq!(rt.state.member(0).unwrap().effort, 3);
    assert_eq!(rt.state.captain(0).tier, 0);
    attempt(&mut rt, true);
    assert_eq!(rt.state.member(0).unwrap().effort, 5);
    assert_eq!(rt.state.promotion[0], Some(1));
    assert_eq!(rt.state.captain(0).tier, 1);
    rt.state.public = false;
    assert!(rt.state.growth_message(0).is_none());
}

#[test]
fn same_paper_plane_two_students_and_an_artifact_that_survives_a_weapon_change() {
    let mut rt = classroom(1600., 900.);
    demo_paper_plane(&mut rt.state, 39);
    rt.frame(0.);
    assert_eq!(rt.state.member(0).unwrap().effort, 68);
    tap_answer(&mut rt, 0, true);
    tap_answer(&mut rt, 1, false);
    let student = rt.state.member(0).unwrap();
    assert_eq!((student.effort, student.correct), (70, 30));
    assert_eq!(
        rt.state.growth_message(0).as_deref(),
        Some("小满把纸飞机练成了神器！")
    );
    tap(&mut rt, 260., 715.);
    let card = rt.state.journey.as_ref().unwrap();
    assert_eq!(card.history.first_artifact, Some(57));
    assert_eq!(card.history.milestone_attempt, Some(40));
    assert_eq!(card.history.weapons[57], 40);
    assert_eq!(card.scene.size(), (400, 160));
    rt.key(rune::KeyEvent::from(rune::Key::Text(" ".into())));
    wait(&mut rt);
    assert_eq!(rt.state.g.phase, Phase::Reveal);
    tap(&mut rt, 1410., 50.);
    assert!(rt.state.journey.is_none());
    let kits = rt.state.squad().kits;
    assert_eq!(kits[0][0].weapon, kits[1][0].weapon);
    assert_eq!((kits[0][0].tier, kits[1][0].tier), (5, 0));
    tap(&mut rt, 858., 735.);
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 240., 248.); // Preview the initial stage.
    tap(&mut rt, 100., 442.);
    tap(&mut rt, 1410., 815.);
    assert_eq!(rt.state.captain(0).weapon, 54);
    assert_eq!(rt.state.captain(0).tier, 5);
    assert_eq!(rt.state.captain(1).tier, 0);
    tap_answer(&mut rt, 0, false);
    tap_answer(&mut rt, 1, false);
    tap(&mut rt, 260., 715.);
    let card = rt.state.journey.as_ref().unwrap();
    assert_eq!(card.weapon(), 57);
    assert_eq!(card.position(), (1, 2));
    assert_eq!(card.history.weapons[54], 1);
    tap(&mut rt, 1450., 631.);
    assert_eq!(rt.state.journey.as_ref().unwrap().weapon(), 54);
    rt.key(rune::KeyEvent::from(rune::Key::Escape));
    wait(&mut rt);
    tap(&mut rt, 1390., 747.);
    tap(&mut rt, 1012., 583.);
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 240., 248.);
    tap(&mut rt, 785., 44.);
    let card = rt.state.journey.as_ref().unwrap();
    assert_eq!(card.position(), (1, 1));
    assert_eq!(card.owner.loadout.tier, 5);
    assert_eq!(card.history.first_artifact, Some(57));
    assert_eq!(card.history.weapons[54], 0);
    tap(&mut rt, 1410., 50.);
    assert_eq!(rt.state.armory.as_ref().unwrap().trial_tier, 0);
    assert_eq!(rt.state.captain(0).weapon, 54);
    // Each miss starts a fresh three-answer streak. Seven rounds were won.
    assert_eq!(rt.state.g.score, [250 + 10 * 5 + 7 * 5, -5]);
}

#[test]
fn free_slots_choose_independently_and_cancel_does_not_change_the_loadout() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 1056., 42.);
    assert_eq!(rt.state.screen, Screen::Armory);
    tap(&mut rt, 254., 431.);
    tap(&mut rt, 678., 149.);
    tap(&mut rt, 1380., 802.);
    assert_eq!(rt.state.captain(0), armory::Loadout::guest(0));
    assert_eq!(rt.state.captain(1), armory::Loadout::new(1, 4));
    assert_eq!(rt.state.attack(1).combo, 1);
    tap(&mut rt, 1056., 42.);
    tap(&mut rt, 527., 440.);
    rt.key(rune::KeyEvent {
        key: rune::Key::Escape,
        mods: rune::Mods::NONE,
    });
    wait(&mut rt);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.captain(1), armory::Loadout::new(1, 4));
    assert!(rt.state.members.is_empty());
    assert!(rt.state.g.turns.is_empty());
}

#[test]
fn full_armory_wraps_in_both_directions_and_random_trial_never_equips() {
    use rune::{Key, KeyEvent};
    let mut rt = classroom(1600., 900.);
    let key = |rt: &mut Runtime<State>, value: Key| {
        rt.key(KeyEvent::from(value));
        rt.frame(0.04);
    };
    let weapons = app::Filter::All.items();
    let original = rt.state.captain(0);
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 137., 338.);
    tap(&mut rt, 841., 778.);
    assert_eq!(rt.state.armory.as_ref().unwrap().filter, app::Filter::All);
    tap(&mut rt, 1140., 491.);
    // Compare both roles and weapons without losing the chosen milestone.
    tap(&mut rt, 1477., 648.);
    let initial = rt.state.armory.as_ref().unwrap().choreography();
    tap(&mut rt, 479., 790.);
    let switched = rt.state.armory.as_ref().unwrap().choreography();
    assert_eq!(switched.level, 377);
    assert_ne!(switched.formation, initial.formation);
    tap(&mut rt, 105., 790.);
    assert_eq!(rt.state.armory.as_ref().unwrap().choreography(), initial);
    tap(&mut rt, 705., 790.);
    let changed = rt.state.armory.as_ref().unwrap().choreography();
    assert_eq!(changed.level, 377);
    assert_ne!(changed.lead().kit.weapon, initial.lead().kit.weapon);
    let a = rt.state.armory.as_ref().unwrap();
    let last = weapons.len() - 1;
    assert_eq!(a.selected.weapon, weapons[last]);
    assert_eq!(a.sample_position(), (last, weapons.len()));
    assert_eq!(a.page, last / app::GRID);
    let mut seen = std::collections::HashSet::new();
    for (i, &id) in weapons.iter().enumerate() {
        key(&mut rt, Key::Right);
        let a = rt.state.armory.as_ref().unwrap();
        assert!(a.large && a.recipe.is_none());
        assert_eq!(a.selected.weapon, id);
        assert!(seen.insert(id));
        assert_eq!(a.page, i / app::GRID);
        assert_eq!(a.sample_position(), (i, weapons.len()));
    }
    assert_eq!(seen.len(), armory::WEAPONS.len());
    tap(&mut rt, 1400., 790.);
    assert_eq!(rt.state.armory.as_ref().unwrap().selected, original);
    tap(&mut rt, 1056., 790.);
    let a = rt.state.armory.as_ref().unwrap();
    let random = a.selected;
    assert_ne!(random.weapon, original.weapon);
    let pos = a.sample_position();
    let started = a.start;
    key(&mut rt, Key::Text(" ".into()));
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!(a.sample_position(), pos);
    assert!(a.start > started);
    key(&mut rt, Key::Escape);
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!(a.selected, random);
    assert!(!a.large);
    tap(&mut rt, 1259., 738.);
    tap(&mut rt, 1140., 491.);
    let current = rt.state.armory.as_ref().unwrap().combo;
    for _ in 0..armory::COMBOS.len() {
        key(&mut rt, Key::Left);
    }
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!(
        (a.recipe, a.combo, a.selected),
        (Some(current), current, random)
    );
    tap(&mut rt, 1056., 790.);
    assert_ne!(rt.state.armory.as_ref().unwrap().combo, current);
    for _ in 0..3 {
        key(&mut rt, Key::Escape);
    }
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.captain(0), original);
    assert!(rt.state.g.turns.is_empty());
    assert_eq!(rt.state.db.load().unwrap().phase, Phase::Ready);
}

#[test]
fn growth_tabs_keep_points_and_lineup_and_refresh_the_selected_scope() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    let original = rt.state.lineup();
    let points = rt.state.ranks[0].score;
    tap(&mut rt, 873., 844.);
    tap(&mut rt, 965., 730.);
    assert_eq!(rt.state.page, 1);
    for kind in 0..growth::BOARD_NAMES.len() {
        tap(&mut rt, 368. + 216. * kind as f32, 329.);
        assert_eq!(rt.state.board_kind, Some(kind));
        assert_eq!(rt.state.page, 0);
        assert_eq!(rt.state.ranks[0].score, points);
        assert_eq!(rt.state.lineup(), original);
        let rows = rt.state.board_rows();
        assert!(rows.iter().all(|r| r.score > 0));
        if kind == 0 {
            assert_eq!(rows[0].score, 4);
            assert_eq!(rows.len(), 8);
        }
    }
    tap(&mut rt, 368., 329.);
    tap(&mut rt, 1450., 52.);
    assert!(rt.state.board_rows().is_empty());
    tap(&mut rt, 1240., 52.);
    assert_eq!(rt.state.board_rows().len(), 8);
    tap(&mut rt, 152., 329.);
    assert_eq!(rt.state.board_kind, None);
    assert_eq!(rt.state.board_rows()[0].score, points);
}

#[test]
fn awards_settle_and_respect_quiet_mode_and_touch_navigation() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    rt.frame(0.);
    tap(&mut rt, 873., 844.);
    assert_eq!(rt.state.screen, Screen::Board);
    assert_eq!(rt.state.awards_until, 0.);
    tap(&mut rt, 965., 730.);
    assert_eq!(rt.state.page, 1);
    tap(&mut rt, 633., 730.);
    assert_eq!(rt.state.page, 0);
    tap(&mut rt, 250., 740.);
    assert_eq!(rt.state.screen, Screen::Play);

    rt.state.quiet = false;
    tap(&mut rt, 873., 844.);
    assert!(rt.state.awards_until > rt.state.now);
    for _ in 0..70 {
        rt.frame(0.04);
    }
    assert_eq!(rt.state.awards_until, 0.);
    tap(&mut rt, 1450., 52.);
    assert!(rt.state.ranks.is_empty());
    assert_eq!(rt.state.awards_until, 0.);
    tap(&mut rt, 800., 590.);
    assert_eq!(rt.state.screen, Screen::New);
}

#[test]
fn story_picks_and_interest_filters_reach_every_hero_without_touching_the_game() {
    use rune::{Key, KeyEvent};
    use std::collections::HashSet;
    let mut rt = classroom(1600., 900.);
    let original = rt.state.captain(0);
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 1210., 660.); // preview 5-chain before opening the gallery
    let preview = rt.state.armory.as_ref().unwrap().preview;
    assert_eq!(preview, 5);
    tap(&mut rt, 405., 46.);
    let mut by_interest = HashSet::new();
    for group in 0..armory::INTERESTS.len() {
        tap(&mut rt, 120. + 193. * group as f32, 142.);
        for (i, id) in armory::group_roles(group).take(6).enumerate() {
            tap(
                &mut rt,
                145. + (i % 3) as f32 * 237.,
                310. + (i / 3) as f32 * 303.,
            );
            let a = rt.state.armory.as_ref().unwrap();
            assert_eq!(a.selected, armory::Loadout::new(original.weapon, id));
            assert_eq!(a.preview, 0);
            assert!(a.exploring() && by_interest.insert(id));
        }
    }
    tap(&mut rt, 1140., 46.);
    let mut by_action = HashSet::new();
    for (n, scene) in armory::STORIES.iter().enumerate() {
        tap(&mut rt, 120. + 193. * n as f32, 145.);
        for (i, &(id, _)) in scene.choices.iter().enumerate() {
            assert_eq!(rt.state.armory.as_ref().unwrap().story, Some(n));
            tap(
                &mut rt,
                390. + (i % 2) as f32 * 776.,
                526. + (i / 2) as f32 * 108.,
            );
            let a = rt.state.armory.as_ref().unwrap();
            assert_eq!(a.story, None);
            assert_eq!(a.selected.role, id);
            assert!(by_action.insert(id));
            tap(&mut rt, 1140., 46.);
        }
    }
    assert_eq!(by_interest, by_action);
    let key = |rt: &mut Runtime<State>, value| {
        rt.key(KeyEvent::from(value));
        rt.frame(0.04);
    };
    key(&mut rt, Key::Right);
    assert_eq!(rt.state.armory.as_ref().unwrap().story, Some(0));
    key(&mut rt, Key::Escape);
    let mut seen = HashSet::new();
    for _ in 0..armory::ROLES.len() {
        key(&mut rt, Key::Right);
        let a = rt.state.armory.as_ref().unwrap();
        assert!(a.exploring() && seen.insert(a.selected.role));
    }
    assert_eq!(seen.len(), armory::ROLES.len());
    key(&mut rt, Key::Escape);
    let a = rt.state.armory.as_ref().unwrap();
    assert_eq!((a.selected, a.preview), (original, preview));
    assert!(!a.exploring());
    key(&mut rt, Key::Escape);
    assert!(rt.state.g.turns.is_empty());
    assert_eq!(rt.state.g.score, [0; 2]);
    assert_eq!(rt.state.captain(0), original);
}

#[test]
fn role_trials_keep_the_weapon_and_only_final_confirmation_equips_a_new_career() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 700., 849.);
    tap(&mut rt, 340., 722.);
    let before = rt.state.captain(0);
    let class = rt.state.g.class_id;
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 430., 44.);
    tap(&mut rt, 1140., 46.);
    tap(&mut rt, 1186., 523.); // 月背来信 → 谱曲
    assert_eq!(rt.state.armory.as_ref().unwrap().selected.role, 32);
    tap(&mut rt, 1215., 365.);
    tap(&mut rt, 1400., 790.);
    let a = rt.state.armory.as_ref().unwrap();
    assert!(a.large && a.exploring());
    assert_eq!(a.selected.role, 33);
    assert_eq!(a.selected.weapon, before.weapon);
    tap(&mut rt, 670., 790.);
    tap(&mut rt, 1400., 44.);
    tap(&mut rt, 1240., 837.);
    assert!(!rt.state.armory.as_ref().unwrap().exploring());
    assert_eq!(rt.state.db.players(class).unwrap()[0].loadout, before);
    tap(&mut rt, 1340., 813.);
    let expected = armory::Loadout::new(before.weapon, 32);
    assert_eq!(rt.state.db.players(class).unwrap()[0].loadout, expected);
    assert_eq!(rt.state.squad().kits[0][0], expected);
    assert!(rt.state.g.turns.is_empty());
    tap_answer(&mut rt, 0, true);
    tap_answer(&mut rt, 1, false);
    assert_eq!(rt.state.g.attack().unwrap().2, 0);
    assert_eq!(rt.state.g.score, [10, -5]);
    assert_eq!(rt.state.member(0).unwrap().correct, 1);
}

#[test]
fn career_set_preview_can_be_cancelled_or_equipped_as_a_pair() {
    let mut rt = classroom(1600., 900.);
    let before = rt.state.captain(0);
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 430., 44.);
    tap(&mut rt, 374., 311.);
    let a = rt.state.armory.as_ref().unwrap();
    assert!(a.exploring());
    let role = a.selected.role;
    assert_ne!(role, before.role);
    assert_eq!(a.trial_weapon(), armory::signature_weapon(role));
    tap(&mut rt, 1416., 44.);
    assert_eq!(rt.state.armory.as_ref().unwrap().selected, before);
    tap(&mut rt, 430., 44.);
    tap(&mut rt, 374., 311.);
    tap(&mut rt, 1424., 840.);
    let a = rt.state.armory.as_ref().unwrap();
    assert!(!a.exploring());
    assert_eq!(a.selected.role, role);
    assert!(a.selected.matching_set());
    assert_eq!(a.page, usize::from(a.selected.weapon) / app::GRID);
    assert_eq!(rt.state.captain(0), before);
    let expected = a.selected;
    tap(&mut rt, 1340., 813.);
    assert_eq!(rt.state.captain(0), expected);
    assert_eq!(rt.state.squad().kits[0][0], expected);
}

#[test]
fn motion_viewer_compares_roles_and_returns_to_the_unchanged_draft() {
    use app::Motion;
    use rune::{Key, KeyEvent};
    let mut rt = classroom(1600., 900.);
    let before = rt.state.captain(0);
    tap(&mut rt, 550., 44.);
    tap(&mut rt, 430., 44.);
    tap(&mut rt, 410., 44.);
    assert_eq!(rt.state.armory.as_ref().unwrap().motion, Some(Motion::Idle));
    for (y, m) in [
        (314., Motion::Stance),
        (389., Motion::Idle),
        (462., Motion::Strike),
    ] {
        tap(&mut rt, 1360., y);
        let a = rt.state.armory.as_ref().unwrap();
        assert_eq!(a.motion, Some(m));
        assert!(!a.draw(0., true));
        assert_eq!(a.draw(0., false), m != Motion::Stance);
        let role = a.selected.role;
        tap(&mut rt, 600., 840.);
        let a = rt.state.armory.as_ref().unwrap();
        assert_ne!(a.selected.role, role);
        assert_eq!(a.motion, Some(m));
    }
    tap(&mut rt, 1140., 46.);
    assert!(rt.state.armory.as_ref().unwrap().story.is_some());
    tap(&mut rt, 1416., 46.);
    assert_eq!(
        rt.state.armory.as_ref().unwrap().motion,
        Some(Motion::Strike)
    );
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.04);
    let a = rt.state.armory.as_ref().unwrap();
    assert!(a.motion.is_none() && a.exploring());
    tap(&mut rt, 1416., 46.);
    assert_eq!(rt.state.armory.as_ref().unwrap().selected, before);
    assert_eq!(rt.state.captain(0), before);
}

#[test]
fn slower_correct_answer_beats_a_fast_miss_and_lands_only_once() {
    for quiet in [false, true] {
        let mut rt = classroom(1600., 900.);
        rt.state.quiet = quiet;
        tap_answer(&mut rt, 0, false);
        assert_eq!(rt.state.g.duel, game::Duel::default());
        assert!(rt.state.g.wrong.is_empty() && rt.state.show.is_none());
        tap_answer(&mut rt, 1, true);
        let d = rt.state.g.duel;
        let hit = d.last.unwrap();
        assert!(!hit.counter);
        assert_eq!((hit.attacker, hit.damage), (1, 35));
        assert_eq!(rt.state.db.load().unwrap().duel, d);
        assert_eq!(rt.state.g.score, [-5, 10]);
        assert_eq!(d.hp, [65, 100]);
        assert_eq!(d.attempts, [1, 1]);
        assert_eq!(d.correct, [0, 1]);
        assert_eq!(rt.state.displayed_hp(0), if quiet { 65 } else { 100 });
        if !quiet {
            assert_eq!(rt.state.show.unwrap().0, app::Show::Skill);
        }
        for _ in 0..36 {
            rt.frame(0.04);
        }
        assert!(rt.state.show.is_none());
        assert_eq!(rt.state.displayed_hp(0), 65);
        assert_eq!(rt.state.g.duel, d);
        assert_eq!(rt.state.g.phase, Phase::Reveal);
        tap(&mut rt, 940., 740.);
        tap_answer(&mut rt, 1, true);
        tap_answer(&mut rt, 0, true);
        assert_eq!(rt.state.g.duel.hp, [30, 100]);
        tap(&mut rt, 940., 740.);
        tap_answer(&mut rt, 0, true);
        tap_answer(&mut rt, 1, false);
        assert_eq!(rt.state.g.duel.hp, [30, 70]);
        assert_eq!(rt.state.g.power(), [30, 30]);
        assert_eq!(rt.state.g.phase, Phase::Reveal);
        tap(&mut rt, 1390., 747.);
        tap(&mut rt, 1012., 583.);
        assert_eq!(rt.state.g.duel.hp, [30, 100]);
        assert_eq!(rt.state.g.power(), [28, 35]);
        assert_eq!(rt.state.db.load().unwrap().duel, rt.state.g.duel);
    }
}

#[test]
fn faster_correct_answer_can_end_round_and_continue_in_one_tap() {
    let mut rt = classroom(1600., 900.);
    rt.state.quiet = false;
    for _ in 0..2 {
        tap_answer(&mut rt, 1, true);
        tap_answer(&mut rt, 0, false);
        tap(&mut rt, 940., 740.);
    }
    assert_eq!(rt.state.g.duel.hp, [30, 100]);
    tap_answer(&mut rt, 1, true);
    assert_eq!(rt.state.g.duel.hp, [30, 100]);
    assert_eq!(rt.state.g.duel.wins, [0, 0]);
    tap_answer(&mut rt, 0, true);
    assert_eq!(rt.state.g.duel.wins, [0, 1]);
    assert_eq!(rt.state.g.duel.last.unwrap().damage, 30);
    assert_eq!(rt.state.g.score, [0, 40]);
    assert_eq!(rt.state.g.turns[2].answer_for(1).unwrap().bonus.total(), 10);
    assert_eq!(rt.state.visible_flags(), [0, 0]);
    // A third consecutive correct answer has a longer windup than a normal strike.
    for _ in 0..18 {
        rt.frame(0.04);
    }
    assert_eq!(rt.state.visible_flags(), [0, 1]);
    assert_eq!(rt.state.displayed_hp(0), 0);
    assert!(rt.state.show.is_some());
    tap(&mut rt, 940., 740.);
    assert!(rt.state.show.is_none());
    let d = rt.state.g.duel;
    assert_eq!(rt.state.g.phase, Phase::Ready);
    assert_eq!((d.round, d.hp, d.wins), (2, [100, 100], [0, 1]));
    assert_eq!(rt.state.g.power(), [25, 35]);
    assert_eq!(rt.state.db.load().unwrap().duel, d);
}

#[test]
fn last_tap_awards_both_students_and_undo_reopens_the_accuracy_decision() {
    let mut rt = classroom(1600., 900.);
    for x in [340., 1170.] {
        tap(&mut rt, 700., 849.);
        tap(&mut rt, x, 722.);
    }
    let g = &mut rt.state.g;
    let players = g.players;
    *g = game::Game::from_deck(g.class_id, g.match_id, (0..10).collect(), g.mode);
    g.players = players;
    rt.frame(0.);
    for _ in 0..9 {
        tap_answer(&mut rt, 0, true);
        tap_answer(&mut rt, 1, true);
        tap(&mut rt, 940., 740.);
    }
    let check = |s: &State, scores: [i32; 2]| {
        assert_eq!(s.g.score, scores);
        assert_eq!(s.db.load().unwrap().score, scores);
        assert_eq!(s.ranks.len(), 2);
        for (side, score) in scores.into_iter().enumerate() {
            let id = s.g.players[side].unwrap();
            let rank = s.ranks.iter().find(|r| r.player.id == id).unwrap();
            assert_eq!(rank.score, score);
            assert_eq!(
                s.db.closet(s.g.class_id, id).unwrap().balance,
                i64::from(score)
            );
        }
    };
    assert_eq!(rt.state.g.duel.wins, [3, 0]);
    check(&rt.state, [120, 105]);
    tap_answer(&mut rt, 1, true);
    check(&rt.state, [120, 105]);
    tap_answer(&mut rt, 0, true);
    let turn = &rt.state.g.turns[9];
    for side in 0..2 {
        let bonus = turn.answer_for(side).unwrap().bonus;
        assert_eq!((bonus.run, bonus.streak(), bonus.accuracy), (10, 20, 20));
    }
    check(&rt.state, [170, 155]);

    tap(&mut rt, 1390., 747.);
    tap(&mut rt, 1012., 583.);
    assert_eq!(rt.state.g.phase, Phase::Ready);
    assert_eq!(rt.state.g.duel.attempts, [9, 9]);
    assert!(rt.state.g.turns[8].answers().all(|a| a.bonus.accuracy == 0));
    check(&rt.state, [120, 105]);

    // A replacement miss on the tenth attempt is exactly 90%. Its end
    // bonus must not turn the miss into a hit or restore the tenth streak.
    tap_answer(&mut rt, 0, false);
    tap_answer(&mut rt, 1, true);
    let last = rt.state.g.turns[9].answer_for(0).unwrap();
    assert_eq!(
        (last.delta, last.bonus.streak(), last.bonus.accuracy),
        (-5, 0, 20)
    );
    assert_eq!(rt.state.g.wrong.len(), 1);
    assert_eq!(rt.state.g.duel.last.unwrap().attacker, 1);
    check(&rt.state, [135, 155]);
    tap(&mut rt, 940., 740.);
    assert_eq!(rt.state.g.phase, Phase::End);
    tap(&mut rt, 873., 844.);
    assert_eq!(rt.state.screen, Screen::Board);
    check(&rt.state, [135, 155]);
    assert_eq!(
        (rt.state.ranks[1].correct, rt.state.ranks[1].total),
        (9, 10)
    );
}

#[test]
fn guest_finishing_the_deck_refreshes_other_students_awards_before_opening_the_board() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 700., 849.);
    tap(&mut rt, 340., 722.);
    assert!(rt.state.g.players[0].is_some());
    assert!(rt.state.g.players[1].is_none());
    for _ in 0..8 {
        tap_answer(&mut rt, 0, true);
        tap_answer(&mut rt, 1, false);
        tap(&mut rt, 940., 740.);
    }
    assert_eq!(rt.state.ranks[0].score, 105);
    assert!(rt.state.g.seat(0, None));
    tap_answer(&mut rt, 1, true);
    tap_answer(&mut rt, 0, false);
    assert_eq!(rt.state.g.score, [120, -30]);
    assert_eq!(rt.state.ranks.len(), 1);
    assert_eq!(rt.state.ranks[0].score, 125);
    assert_eq!(rt.state.ranks[0].total, 8);
}
