//! What acts.rs holds of a done owed its session (sends.rs): owed as he
//! gives it, his word no longer once it is late, said so on its record,
//! owed anew by a done there, and ended by a put-off, by its session
//! saying the to-do anew, or never begun for a session that is gone.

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
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    let given = stood.given.lock().expect("the given").clone();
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
        (
            far(&acts, &none, &afar()),
            &owed["machine"],
            owed["since"].as_str().map(str::len)
        ),
        (Value::Null, &json!("harbour"), Some(24)),
        "a minute unsent it is his word no longer, and its record says it is owed, \
         since when and on which machine: {owed}"
    );
    asked(&acts, "done", "Q:far", skiffs);
    stood.turned_after(0);
    assert_eq!(
        (
            &far(&acts, &none, &afar())["said"],
            record(&acts).get("owed"),
            stood.counted().0
        ),
        (&json!("done"), None, 3),
        "a done on the row that came back sends it anew and is his word again"
    );
}

#[test]
fn a_done_is_owed_no_longer_once_put_off_or_said_anew_and_never_to_a_session_gone() {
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
    tell(&acts, &afar_as(saying(SKIFF, 2)));
    assert_eq!(
        (stood.turned_after(600), stood.counted().0),
        (Vec::new(), 2),
        "its session saying the to-do anew is owed nothing of the saying before"
    );
    let gone = Sayer {
        gone: true,
        ..saying(SKIFF, 1)
    };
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
            &far(&acts, &Settled::default(), &afar_as(gone))["said"]
        ),
        (Vec::new(), 2, &json!("done")),
        "and kept as his word, sent nowhere and never said late"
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
