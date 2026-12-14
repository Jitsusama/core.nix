//! What acts.rs holds of a done owed its session (sends.rs): owed as he
//! gives it, his word no longer once it is late, said so on its record,
//! owed anew by a done there, and ended by a put-off, by its session
//! saying the to-do anew or in other words or ending, never begun for a
//! session that is gone, and his word no longer where it ends unsent.

use super::*;
use crate::sends::tests::Stood;

/// The acts told the three to-dos, with `stood` sending their dones.
fn sending(stood: &Stood) -> Arc<Acts> {
    let acts = Acts::new(None, None, unwoken());
    acts.sending(Arc::clone(&stood.sends));
    tell(&acts, &afar());
    acts
}

/// The far to-do's record as `acts` tells it, its session on the
/// machine harbour.
fn record(acts: &Acts) -> Value {
    let mut told = vec![told_as(&both()[0])];
    told[0]["item"]["owner"]["machine"] = json!("harbour");
    acts.tell(&mut told, &afar());
    told.remove(0)
}

#[test]
fn his_done_is_owed_its_session_and_a_minute_unsent_its_row_is_back_saying_so() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = sending(&stood);
    let none = Settled::default();
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    let before = crate::acts::now_ms();
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    let given = stood.given.lock().expect("the given").clone();
    let gave = given.first().map_or(0, |done| done.at);
    assert!(
        (before..=crate::acts::now_ms()).contains(&gave),
        "the done says when he gave it: {gave}, asked at or after {before}"
    );
    let sent = |done: &Done| (done.key.clone(), done.of.clone(), done.address.clone());
    assert_eq!(
        given.iter().map(sent).collect::<Vec<_>>(),
        [("Q:far".to_owned(), SKIFF.to_owned(), "SKIFF1".to_owned())],
        "his done is sent its session at once, by the address it goes by"
    );
    assert_eq!(
        (
            &far(&acts, &none, &afar())["said"],
            record(&acts).get("owed"),
            given[0].raised
        ),
        (&json!("done"), None, 1),
        "of the saying he answered, and is his word meanwhile with nothing said owed"
    );
    stood.turned_after(60);
    let owed = record(&acts)["owed"].clone();
    assert_eq!(
        (far(&acts, &none, &afar()), &owed["machine"], &owed["since"]),
        (
            Value::Null,
            &json!("harbour"),
            &json!(crate::looked::iso(i64::try_from(gave).unwrap_or(0)))
        ),
        "a minute unsent it is his word no longer, and its record says it is owed, \
         since when and on which machine: {owed}"
    );
    asked(&acts, "done", "Q:far", skiffs);
    assert_eq!(
        (
            &far(&acts, &none, &afar())["said"],
            record(&acts).get("owed")
        ),
        (&json!("done"), None),
        "a done on the row that came back is his word again at once, with no send yet made"
    );
    stood.turned_after(0);
    assert_eq!(stood.counted().0, 3, "and it is sent anew");
}

#[test]
fn a_done_unsent_whose_to_do_leaves_one_telling_is_his_word_no_longer_as_it_returns() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = sending(&stood);
    let shown = shown();
    asked(&acts, "done", "Q:far", Some((SKIFF, shown.as_str())));
    stood.turned_after(0);
    acts.tell(&mut Vec::new(), &Afar::new());
    tell(&acts, &afar());
    assert_eq!(
        (
            far(&acts, &Settled::default(), &afar()),
            stood.turned_after(600),
            stood.counted().0
        ),
        (Value::Null, Vec::new(), 1),
        "left out of one telling, as when the node starts again, its done is owed no \
         longer, so it isn't told done either with nothing sent: its row waits on him"
    );
}

#[test]
fn a_done_is_owed_no_longer_once_put_off_or_its_to_do_is_said_anew_or_otherwise() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = sending(&stood);
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    asked(&acts, "notNow", "Q:far", skiffs);
    assert_eq!(
        (stood.turned_after(600), stood.counted().0),
        (Vec::new(), 1),
        "a put-off after his done ends what was owed: nothing is sent again"
    );
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    let reworded = Sayer {
        said: r#"["Said otherwise"]"#.to_owned(),
        ..saying(SKIFF, 1)
    };
    tell(&acts, &afar_as(reworded));
    assert_eq!(
        far(&acts, &Settled::default(), &afar()),
        Value::Null,
        "ended unsent, it is his word no longer once the words he answered are back"
    );
    assert_eq!(
        (stood.turned_after(600), stood.counted().0),
        (Vec::new(), 2),
        "its session wording the to-do otherwise under the same count is owed nothing: \
         those aren't the words he pressed done on"
    );
    tell(&acts, &afar());
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    tell(&acts, &afar_as(saying(SKIFF, 2)));
    assert_eq!(
        far(&acts, &Settled::default(), &afar()),
        Value::Null,
        "nor once its session said the to-do anew, should the first saying come back"
    );
    assert_eq!(
        (stood.turned_after(600), stood.counted().0),
        (Vec::new(), 3),
        "its session saying the to-do anew is owed nothing of the saying before"
    );
}

#[test]
fn a_done_for_a_session_that_ended_is_kept_and_sent_once_it_runs_again() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = sending(&stood);
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    let gone = Sayer {
        gone: true,
        ..saying(SKIFF, 1)
    };
    let his = |told: &Afar| far(&acts, &Settled::default(), told)["said"].clone();
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    tell(&acts, &afar_as(gone.clone()));
    assert_eq!(
        (
            stood.turned_after(600),
            stood.counted().0,
            his(&afar_as(gone.clone()))
        ),
        (Vec::new(), 1, json!("done")),
        "its session ending while a done is owed it is sent no more, the done his word still"
    );
    tell(&acts, &afar());
    stood.turned_after(0);
    assert_eq!(
        stood.counted().0,
        2,
        "that session running again under the saying he answered is sent the done it \
         was owed as it ended"
    );
    asked(&acts, "notNow", "Q:far", skiffs);
    tell(&acts, &afar_as(gone.clone()));
    assert_eq!(
        asked(&acts, "done", "Q:far", skiffs),
        (json!(true), Value::Null),
        "his done on the to-do of a session that has ended is taken"
    );
    assert_eq!(
        (
            stood.turned_after(600),
            stood.counted().0,
            his(&afar_as(gone.clone()))
        ),
        (Vec::new(), 2, json!("done")),
        "and kept as his word, sent nowhere and never said late"
    );
    tell(&acts, &afar());
    stood.turned_after(0);
    assert_eq!(
        stood.counted().0,
        3,
        "and is sent once that session runs again, though it was never owed before"
    );
    asked(&acts, "notNow", "Q:far", skiffs);
    tell(&acts, &afar_as(gone));
    asked(&acts, "done", "Q:far", skiffs);
    tell(&acts, &afar_as(saying(SKIFF, 2)));
    assert_eq!(
        (stood.turned_after(600), stood.counted().0),
        (Vec::new(), 3),
        "a session that runs again saying the to-do anew is sent nothing of the saying \
         he answered"
    );
}

#[test]
fn past_the_most_owed_the_longest_owed_is_his_word_no_longer() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = Acts::new(None, None, unwoken());
    acts.sending(Arc::clone(&stood.sends));
    let keys: Vec<String> = (0..=crate::owed::MOST)
        .map(|at| format!("Q:{at:02}"))
        .collect();
    let item = &both()[0].item;
    let told = keys
        .iter()
        .map(|key| json!({"key": format!("to-do:{key}"), "item": item}));
    let told: Vec<Value> = told.collect();
    let afar: Afar = (keys.iter().cloned().map(|key| (key, saying(SKIFF, 1)))).collect();
    acts.told(&told, &afar);
    let shown = shown();
    for key in &keys {
        assert_eq!(
            asked(&acts, "done", key, Some((SKIFF, &shown))),
            (json!(true), Value::Null),
            "his done on {key}"
        );
    }
    let far = acts.far.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = |key: &str| far.contains_key(&(key.to_owned(), SKIFF.to_owned()));
    assert_eq!(
        (
            far.len(),
            kept("Q:00"),
            kept("Q:01"),
            kept(&keys[crate::owed::MOST])
        ),
        (crate::owed::MOST, false, true, true),
        "one more than the most owed lets the first go, his word on it with it"
    );
}

#[test]
fn a_done_let_go_while_its_send_is_awaited_is_his_word_no_longer_whatever_the_send_made() {
    let stood = Stood::refusing("harbour is out of reach");
    *stood.hands.lock().expect("the answer") = Ok(());
    let acts = sending(&stood);
    let shown = shown();
    asked(&acts, "done", "Q:far", Some((SKIFF, shown.as_str())));
    let telling = Arc::clone(&acts);
    let reworded: Box<dyn FnOnce() + Send> = Box::new(move || {
        let reworded = Sayer {
            said: r#"["Said otherwise"]"#.to_owned(),
            ..saying(SKIFF, 1)
        };
        tell(&telling, &afar_as(reworded));
    });
    (stood.during.lock().expect("what is done meanwhile")).push(reworded);
    assert_eq!(
        (
            stood.turned_after(0),
            stood.counted().0,
            far(&acts, &Settled::default(), &afar())
        ),
        (Vec::new(), 1, Value::Null),
        "its to-do worded otherwise while the node was asked, the send that was under \
         way isn't called back and may have put it, but it is his word no longer and \
         nothing says it reached"
    );
    assert_eq!(
        (stood.turned_after(600), stood.counted().0),
        (Vec::new(), 1),
        "and it is sent no more"
    );
}
