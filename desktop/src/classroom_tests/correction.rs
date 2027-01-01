use super::*;

fn choose(rt: &mut Runtime<State>, k: usize) {
    tap(rt, 222. + 375. * k as f32, 340.);
}

#[test]
fn teacher_can_pause_change_and_restore_without_submitting_a_key() {
    let mut rt = classroom(1600., 900.);
    let original = rt.state.g.correct();
    let new = (original + 1) % 4;
    let labels = rt.state.g.options().map(str::to_owned);

    tap(&mut rt, 125., 850.);
    assert_eq!(rt.state.ask, Some(app::Ask::RevealAnswer));
    rt.key(text_key('q'));
    wait(&mut rt);
    assert!(rt.state.answer_editor.is_none());
    assert!(rt.state.g.turns.is_empty());
    assert!(rt.state.g.pending.is_none());
    tap(&mut rt, 1020., 575.);
    assert_eq!(rt.state.answer_editor.as_ref().unwrap().index, 0);
    choose(&mut rt, new);
    rt.key(text_key('u'));
    rt.key(rune::KeyEvent::from(rune::Key::Escape));
    wait(&mut rt);
    assert!(rt.state.answer_editor.is_none());
    assert_eq!(rt.state.g.correct(), original);
    assert!(rt.state.g.turns.is_empty());
    assert!(rt.state.g.pending.is_none());

    tap(&mut rt, 125., 850.);
    tap(&mut rt, 1020., 575.);
    choose(&mut rt, new);
    tap(&mut rt, 450., 551.);
    rt.paste("课堂");
    rt.key(text_key('q'));
    rt.key(text_key(' '));
    rt.key(text_key('p'));
    wait(&mut rt);
    tap(&mut rt, 1340., 830.);
    assert!(rt.state.answer_editor.is_none());
    assert_eq!(rt.state.g.options(), labels);
    assert_eq!(rt.state.g.correct(), new);
    assert_eq!(rt.state.g.explanation_at(0), "课堂q p");
    assert!(rt.state.g.turns.is_empty());
    assert!(rt.state.g.pending.is_none());
    assert_eq!(rt.state.db.load().unwrap().correct(), new);

    let (x, y) = option_xy(1, new);
    tap(&mut rt, x, y);
    assert_eq!(rt.state.g.score, [0, 0]);
    let (x, y) = option_xy(0, original);
    tap(&mut rt, x, y);
    assert_eq!(rt.state.g.score, [-5, 10]);
    assert_eq!(rt.state.g.duel.hp, [65, 100]);
    tap(&mut rt, 125., 850.);
    assert!(rt.state.answer_editor.is_some());
    rt.key(text_key(' '));
    wait(&mut rt);
    tap(&mut rt, 1410., 50.);
    assert_eq!(rt.state.g.score, [-5, 10]);
    tap(&mut rt, 1340., 830.);
    assert_eq!(rt.state.g.phase, Phase::Reveal);
    let turn = &rt.state.g.turns[0];
    assert_eq!(turn.answer_for(1).unwrap().choice, Some(new));
    assert_eq!(turn.answer_for(0).unwrap().choice, Some(original));
    assert_eq!(rt.state.g.correct(), original);
    assert_eq!(rt.state.g.score, [10, -5]);
    assert_eq!(rt.state.g.duel.hp, [100, 65]);
    assert_eq!(rt.state.g.wrong, [rt.state.g.deck[0]]);
    assert_eq!(rt.state.db.load().unwrap().score, [10, -5]);
}

#[test]
fn teacher_regrades_the_right_review_row_and_keeps_the_page() {
    let mut rt = classroom(1600., 900.);
    tap(&mut rt, 700., 849.);
    tap(&mut rt, 340., 722.);
    let mut missed = 0;
    for i in 0..6 {
        let mut k = rt.state.g.correct();
        if i == 4 {
            k = (k + 1) % 4;
            missed = k;
        }
        for side in 0..2 {
            let (x, y) = option_xy(side, k);
            tap(&mut rt, x, y);
        }
        tap(&mut rt, 940., 740.);
    }
    let first = rt.state.g.answer_at(0).to_owned();
    let score = rt.state.ranks[0].score;
    tap(&mut rt, 1040., 850.);
    tap(&mut rt, 803., 455.);
    tap(&mut rt, 1150., 730.);
    assert_eq!((rt.state.screen, rt.state.page), (Screen::Review, 1));
    tap(&mut rt, 1440., 228.);
    assert_eq!(rt.state.answer_editor.as_ref().unwrap().index, 4);
    choose(&mut rt, missed);
    tap(&mut rt, 1340., 830.);
    assert_eq!((rt.state.screen, rt.state.page), (Screen::Review, 1));
    assert!(rt.state.answer_editor.is_none());
    assert_eq!(rt.state.g.answer_at(0), first);
    assert!(rt.state.g.turns[4].answers().all(|a| a.delta == 10));
    assert_eq!(rt.state.g.duel.correct, [6, 6]);
    assert_eq!(rt.state.g.duel.wins, [2, 0]);
    assert_eq!(rt.state.g.idx, 6);
    assert_eq!(rt.state.g.phase, Phase::Ready);
    assert_eq!(rt.state.ranks[0].correct, 6);
    assert!(rt.state.g.wrong.is_empty());
    assert!(rt.state.ranks[0].score > score);
    assert_eq!(rt.state.db.mistake_count(&rt.state.g).unwrap(), 0);
}

#[test]
fn invalid_answer_keeps_the_draft_and_cancel_does_not_change_the_match() {
    let mut rt = classroom(1600., 900.);
    tap_answer(&mut rt, 1, true);
    tap_answer(&mut rt, 0, true);
    let before = serde_json::to_value(&rt.state.g).unwrap();
    tap(&mut rt, 125., 850.);
    tap(&mut rt, 572., 464.);
    rt.paste("字".repeat(game::Correction::ANSWER_LIMIT + 1));
    wait(&mut rt);
    tap(&mut rt, 1340., 830.);
    assert!(rt.state.message.is_some());
    assert!(rt.state.answer_editor.is_some());
    tap(&mut rt, 800., 570.);
    tap(&mut rt, 1020., 830.);
    assert!(rt.state.answer_editor.is_none());
    assert_eq!(serde_json::to_value(&rt.state.g).unwrap(), before);
    assert_eq!(
        serde_json::to_value(rt.state.db.load().unwrap()).unwrap(),
        before
    );
}

#[test]
fn custom_text_keeps_the_submitted_letter_and_resets_with_the_builtin_explanation() {
    let mut rt = classroom(1600., 900.);
    let key = rt.state.g.correct();
    let original = rt.state.g.answer_at(0).to_owned();
    let explanation = rt.state.g.explanation_at(0).to_owned();
    tap_answer(&mut rt, 0, true);
    tap_answer(&mut rt, 1, false);
    tap(&mut rt, 125., 850.);
    rt.state.answer_editor.as_mut().unwrap().answer = rune::TextEdit::new("新用法");
    wait(&mut rt);
    tap(&mut rt, 1340., 830.);
    let saved = rt.state.db.load().unwrap();
    assert_eq!(saved.turns[0].answer_for(0).unwrap().choice, Some(key));
    assert_eq!(saved.options()[key], "新用法");
    assert!(saved.explanation_at(0).contains("新用法"));
    assert_eq!(saved.score, [10, -5]);
    tap(&mut rt, 125., 850.);
    tap(&mut rt, 1410., 50.);
    let editor = rt.state.answer_editor.as_ref().unwrap();
    assert_eq!(editor.draft(&rt.state.g).explain, explanation);
    choose(&mut rt, (key + 1) % 4);
    let editor = rt.state.answer_editor.as_ref().unwrap();
    assert_ne!(editor.draft(&rt.state.g).explain, explanation);
    tap(&mut rt, 1410., 50.);
    tap(&mut rt, 1340., 830.);
    let saved = rt.state.db.load().unwrap();
    assert_eq!(saved.options()[key], original);
    assert_eq!(saved.explanation_at(0), explanation);
}

#[test]
fn saving_an_unchanged_old_review_does_not_overwrite_a_newer_class_key() {
    let mut rt = classroom(1600., 900.);
    let class = rt.state.g.class_id;
    let question = rt.state.g.deck[0];
    tap_answer(&mut rt, 0, true);
    tap_answer(&mut rt, 1, true);
    let db = &rt.state.db;
    let other = db.create_class("二班").unwrap();
    let mut g = game::Game::from_deck(
        other.class_id,
        other.match_id,
        vec![question],
        game::Mode::Classic,
    );
    let change = game::Correction {
        answer: "新用法".into(),
        explain: "二班订正".into(),
    };
    db.correct_answer(&mut g, 0, Some(change)).unwrap();
    rt.state.g = db.switch(class).unwrap();
    tap(&mut rt, 125., 850.);
    tap(&mut rt, 1340., 830.);
    let mut g = rt.state.db.load().unwrap();
    assert_ne!(g.answer_at(0), "新用法");
    assert!(g.undo());
    assert_eq!(g.answer_at(0), "新用法");
}
