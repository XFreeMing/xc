use super::*;
use crate::game::{Attack, Mode};

fn change(answer: &str) -> Correction {
    Correction {
        answer: answer.into(),
        explain: "课堂补充说明".into(),
    }
}

fn reopen(g: &Game) -> Game {
    let mut saved: Game = serde_json::from_value(serde_json::to_value(g).unwrap()).unwrap();
    saved.restore().unwrap();
    saved
}

#[test]
fn custom_answer_replaces_only_the_targeted_words_key() {
    let ids: Vec<_> = bank()
        .iter()
        .enumerate()
        .filter(|(_, q)| q.text == "青，取之于蓝，而青于蓝" && q.target == '于')
        .map(|(i, _)| i)
        .collect();
    assert_eq!(ids.len(), 2);
    let mut g = Game::from_deck(1, 1, ids, Mode::Classic);
    let original = g.options().map(str::to_owned);
    let other = g.options_at(1).map(str::to_owned);
    let slot = g.correct();
    let mut expected = original.clone();
    expected[slot] = "教师自填".into();
    g.revise_answer(0, Some(change("教师自填"))).unwrap();
    assert_eq!(g.options(), expected);
    assert_eq!(g.correct(), slot);
    assert_eq!(g.options_at(1), other);
    assert!(g.legacy_answer(1, slot));
    let mut g = reopen(&g);
    assert_eq!(g.options(), expected);
    assert_eq!(g.score, [0, 10]);

    let alternate = (slot + 1) % 4;
    g.revise_answer(0, Some(change(&original[alternate])))
        .unwrap();
    assert_eq!(g.options(), original);
    assert_eq!(g.correct(), alternate);
    assert_eq!(g.score, [0, -5]);
    g.revise_answer(0, None).unwrap();
    assert_eq!(g.options(), original);
    assert_eq!(g.correct(), slot);
    assert_eq!(g.score, [0, 10]);
}

#[test]
fn regrading_a_knockout_recomputes_later_rounds_and_final_awards() {
    let mut g = Game::from_deck(1, 1, (0..5).collect(), Mode::Classic);
    let gear = Attack {
        weapon: 17,
        combo: 3,
    };
    g.seat(0, Some(7));
    for _ in 0..2 {
        assert!(g.legacy_answer(0, g.correct()) && g.next());
    }
    let choice = g.correct();
    let edit = change(g.options()[(choice + 1) % 4]);
    assert!(g.legacy_answer_with(0, choice, gear));
    assert_eq!((g.phase, g.score), (Phase::Battle, [40, 0]));
    g.revise_answer(2, Some(edit)).unwrap();
    let mut g = reopen(&g);
    assert_eq!((g.phase, g.score), (Phase::Reveal, [15, 0]));
    assert_eq!(g.duel.hp, [80, 30]);
    assert_eq!((g.team, g.choice), (Some(0), Some(choice)));
    assert_eq!(g.turns[2].first.weapon(), Some(gear.weapon));
    assert!(g.attack().is_none());

    for _ in 0..2 {
        assert!(g.next() && g.legacy_answer(0, g.correct()));
    }
    assert!(g.next());
    assert_eq!(g.turns[3].first.bonus.knockout, 5);
    assert_eq!(g.turns[4].first.bonus.accuracy, 0);
    g.revise_answer(2, None).unwrap();
    let g = reopen(&g);
    assert_eq!((g.phase, g.score), (Phase::End, [90, 0]));
    assert_eq!(g.duel.hp, [100, 30]);
    assert_eq!(g.duel.attempts, [5, 0]);
    assert_eq!(g.turns[2].first.attack, Some(gear));
    assert_eq!(g.turns[2].first.bonus.knockout, 5);
    assert_eq!(g.turns[3].first.bonus.knockout, 0);
    assert_eq!(g.turns[4].first.bonus.streak(), 10);
    assert_eq!(g.turns[4].first.bonus.accuracy, 20);
}

#[test]
fn old_formations_replay_without_inventing_answers_for_skips() {
    let mut g = Game::from_deck(1, 1, vec![0, 1, 2], Mode::Classic);
    g.hp_mode = false;
    g.bonus_mode = false;
    assert!(g.legacy_answer(0, g.correct()) && g.next());
    let miss = (g.correct() + 1) % 4;
    let edit = change(g.options()[miss]);
    assert!(g.legacy_answer(0, miss) && g.next());
    assert!(g.legacy_answer(1, g.correct()));
    let mut old = serde_json::to_value(&g).unwrap();
    old.as_object_mut().unwrap().remove("hp_mode");
    old["team"] = serde_json::Value::Null;
    old["choice"] = serde_json::Value::Null;
    old["turns"][2] = serde_json::json!({"players":[null,null],"delta":0});
    let mut g: Game = serde_json::from_value(old).unwrap();
    g.restore().unwrap();
    g.revise_answer(1, Some(edit)).unwrap();
    g.revise_answer(2, Some(change("课堂订正"))).unwrap();
    let g = reopen(&g);
    assert!(!g.hp_mode);
    assert!(g.armies[0][1].elite);
    assert_eq!(g.armies[0][1].bonus, 1);
    assert_eq!((g.score, g.turns[2].first.delta), ([20, 0], 0));
    assert_eq!(g.wrong, [2]);
}

#[test]
fn invalid_edits_do_not_replace_a_previous_correction() {
    let mut g = Game::from_deck(1, 1, vec![0, 1], Mode::Classic);
    g.revise_answer(0, Some(change("已订正"))).unwrap();
    let mut long = change("新答案");
    long.explain = "长".repeat(Correction::EXPLAIN_LIMIT + 1);
    for c in [
        change(""),
        change("  "),
        change("甲\n乙"),
        change(&"字".repeat(Correction::ANSWER_LIMIT + 1)),
        long,
    ] {
        assert!(g.revise_answer(0, Some(c)).is_err());
    }
    assert!(g.revise_answer(1, Some(change("未来题目"))).is_err());
    assert!(g.revise_answer(usize::MAX, None).is_err());
    assert_eq!(g.answer_at(0), "已订正");
    assert!(g.turns.is_empty());
}
