use super::*;
use game::Phase;
use rune::{Env, Runtime, TouchPhase};

fn classroom(w: f32, h: f32) -> Runtime<State> {
    let mut s = State::init();
    s.quiet = true;
    let mut rt = Runtime::new(s, ui::view, (w, h), Env::new(false, 1.));
    rt.poll = Some(app::poll);
    rt.frame(0.);
    rt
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

#[test]
fn first_finger_wins_even_if_released_last() {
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
            let expected = if correct { Phase::Forge } else { Phase::Reveal };
            assert_eq!(rt.state.g.phase, expected);
            assert_eq!(rt.state.g.team, Some(first));
            assert_eq!(rt.state.g.choice, Some(choice));
            rt.touch(5, TouchPhase::Ended, a, b, 0.);
            wait(&mut rt);
            rt.touch(4, TouchPhase::Ended, x, y, 0.);
            wait(&mut rt);
            assert_eq!(rt.state.g.phase, expected);
            assert_eq!(rt.state.g.score[first], if correct { 10 } else { -5 });
            assert_eq!(rt.state.g.score[1 - first], 0);
            assert_eq!(rt.state.g.turns.len(), 1);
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

#[test]
fn all_eight_buttons_submit_immediately_with_mouse_or_touch() {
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
            assert_eq!(rt.state.g.team, Some(side));
            assert_eq!(rt.state.g.choice, Some(option));
            let phase = rt.state.g.phase;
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
fn random_players_then_answer_and_earn_a_flag() {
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
        let (x, y) = option_xy(0, rt.state.g.correct());
        tap(&mut rt, x, y);
        assert_eq!(rt.state.g.phase, Phase::Forge);
        tap(&mut rt, 159., 630.);
        if n < 2 {
            assert_eq!(rt.state.g.phase, Phase::Reveal);
            tap(&mut rt, 823., 742.)
        }
    }
    assert_eq!(rt.state.g.phase, Phase::Battle);
    assert_eq!(rt.state.g.score, [30, 0]);
    assert_eq!(rt.state.g.flags, [1, 0]);
    tap(&mut rt, 873., 844.);
    assert_eq!(rt.state.screen, Screen::Board);
    assert_eq!(rt.state.ranks[0].score, 30);
    assert_eq!(rt.state.ranks[0].total, 3);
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
        tap(&mut rt, 400., 370.);
        assert!(matches!(rt.state.g.phase, Phase::Battle | Phase::Reveal));
        tap(&mut rt, 477., 373.);
    }
    assert_eq!(rt.state.g.phase, Phase::End);
    assert_eq!(rt.state.g.wrong.len(), 30);
    assert_eq!(rt.state.g.score, [0, 0]);
    assert_eq!(rt.state.g.flags, [0, 0]);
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
            let (x, y) = option_xy(0, (rt.state.g.correct() + 1) % 4);
            tap(&mut rt, x, y);
            assert_eq!(rt.state.g.score, [-5, 0]);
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
fn deciding_blow_and_skip_leave_the_same_score_and_flags() {
    for skip in [false, true] {
        let mut rt = classroom(1600., 900.);
        // Re-enable animation through the teacher controls, including the frame timer.
        tap(&mut rt, 1040., 850.);
        tap(&mut rt, 1260., 290.);
        assert!(!rt.state.quiet);
        tap(&mut rt, 350., 850.);
        assert_eq!(rt.state.screen, Screen::Play);
        demo_players(&mut rt.state);
        let (x, y) = option_xy(0, rt.state.g.correct());
        tap(&mut rt, x, y);
        tap(&mut rt, 159., 630.);
        assert_eq!(rt.state.g.phase, Phase::Battle);
        let result = (rt.state.g.score, rt.state.g.flags, rt.state.g.idx);
        let start = rt.state.show.unwrap().1;
        let hands = std::array::from_fn(|i| {
            rt.state.g.armies[i]
                .iter()
                .map(|s| s.kind)
                .collect::<Vec<_>>()
        });
        for beat in 0..3 {
            for _ in 0..65 {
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
            for _ in 0..34 {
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
    assert_eq!(rt.state.ranks[0].score, 40);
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
    let (x, y) = option_xy(0, rt.state.g.correct());
    tap(&mut rt, x, y);
    tap(&mut rt, 159., 630.);
    let power = rt.state.g.power();
    let original = rt.state.lineup()[0][0];
    tap(&mut rt, 520., 850.);
    assert_eq!(rt.state.members[0].name, "长风");
    tap(&mut rt, 1250., 55.);
    tap(&mut rt, 140., 730.);
    assert_eq!(rt.state.g.players[0], None);
    assert_eq!(rt.state.lineup()[0][1], original);
    assert_eq!(rt.state.g.power(), power);
    assert_eq!(rt.state.g.score, [10, 0]);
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
            assert_eq!(f.model.size(), (80, 64));
            assert_eq!(f.stage.size(), (140, 164));
            assert_eq!(f.items.balance, 40);
            assert_eq!(f.items.style, [0, 0, 0]);
        }
    }
    tap(&mut rt, 1370., 727.);
    assert!(rt.state.ask.is_none(), "insufficient balance");
    tap(&mut rt, 1083., 280.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().weapon, 3);
    tap(&mut rt, 1083., 720.);
    assert_eq!(rt.state.fitting.as_ref().unwrap().trial, [4, 9, 0]);
    tap(&mut rt, 1370., 727.);
    assert_eq!(rt.state.ask, Some(app::Ask::Buy(p, 1, 9)));
    tap(&mut rt, 562., 575.);
    assert_eq!(rt.state.db.closet(class, p).unwrap().balance, 40);
    tap(&mut rt, 1370., 727.);
    tap(&mut rt, 1035., 575.);
    tap(&mut rt, 1035., 575.);
    let owned = rt.state.db.closet(class, p).unwrap();
    assert_eq!((owned.style, owned.balance), ([0, 9, 0], 30));
    assert!(!owned.owned[0][4]);
    assert_eq!(rt.state.styles()[0][1], [0, 9, 0]);
    assert_eq!(rt.state.lineup(), original);
    assert_eq!(
        (rt.state.ranks[0].player.id, rt.state.ranks[0].score),
        (p, 40)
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
    assert_eq!(rt.state.db.closet(class, p).unwrap().balance, 20);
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
    for i in 0..4 {
        tap(&mut rt, 97. + i as f32 * 102., 570.);
        assert_eq!(rt.state.fitting.as_ref().unwrap().weapon, i);
    }
    tap(&mut rt, 1150., 41.);
    assert_eq!(rt.state.screen, Screen::Play);
    assert_eq!(rt.state.g.power(), power);
    assert_eq!(rt.state.g.players, saved);
    assert_eq!(rt.state.styles(), [[[0; 3]; 4]; 2]);
    assert!(!rt.state.public);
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
    assert_eq!(rt.state.fitting.as_ref().unwrap().model.size(), (80, 64));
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
    assert_eq!(rt.state.ranks[0].score, 220);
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
        assert_eq!((rt.state.g.power(), rt.state.ranks[0].score), (power, 220));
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
    assert_eq!(f.items.balance, 140);
    assert_eq!(f.sparkle_until, 0.);
    assert!(!rt.state.public);
    assert!(rt.state.ask.is_none());
}
