//! What acts.rs holds of its words: each refusal whole, a done held
//! through its to-do turning ready, and a record served with no acts
//! left without them.

use super::*;

/// What `acts` says in refusing `ask`.
fn refused(acts: &Arc<Acts>, ask: &Value) -> String {
    let answer = acts.own()(ask).unwrap_or_default();
    answer["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn each_refusal_says_what_was_not_kept_and_ends_on_what_mends_it() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    let shown = shown();
    let lost = sayer(&both()[2].item).shown();
    let ask = |act: &str, item: &str, of: &str, said: &str| {
        let mut ask = json!({"ask": "act", "act": act, "item": item});
        (ask["of"], ask["said"]) = (json!(of), json!(said));
        ask
    };
    assert_eq!(
        [
            refused(&acts, &ask("done", "Q:gone", SKIFF, &shown)),
            refused(
                &acts,
                &json!({"ask": "act", "act": "done", "item": "Q:far", "said": shown})
            ),
            refused(&acts, &ask("done", "Q:far", OTHER, &shown)),
            refused(&acts, &ask("sing", "Q:far", SKIFF, &shown)),
            refused(&acts, &ask("done", "Q:lost", LOST, &lost)),
        ],
        [
            "no to-do Q:gone is told here now, so nothing was kept: where its row still \
             stands once the list is read again, press it there",
            "the act on Q:far named who says the to-do, or what its row said, in no words, \
             or named one of the two and not the other, so nothing was kept: no press \
             mends it, and what sent it must send both as the to-do's record gives them, \
             and neither where it gives none",
            "Q:far is no longer the to-do that was shown, so nothing was kept: its row as \
             it reads now shows what can be done with it",
            "no act \"sing\" is taken on a to-do, so nothing was kept: ask with the act \
             done, notNow or clear",
            "no done is taken on Q:lost, whose session gives no address and name a done \
             could be told to, so nothing was kept: ask with the act notNow",
        ],
        "no such to-do, an act unread, a to-do changed, no such act, and a done nobody \
         could be told"
    );
}

#[test]
fn his_done_holds_while_its_to_do_turns_ready_under_one_saying() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    asked(&acts, "done", "Q:far", Some((SKIFF, &shown())));
    let mut item = both()[0].item.clone();
    item["ready"] = json!(false);
    let unready = Sayer {
        said: said(&item),
        ..saying(SKIFF, 1)
    };
    assert_ne!(
        unready.said,
        saying(SKIFF, 1).said,
        "the words read otherwise"
    );
    assert_eq!(
        far(&acts, &Settled::default(), &afar_as(unready))["said"],
        "done",
        "and his done is still told: its harness turns ready under the one saying"
    );
}

#[test]
fn a_far_record_served_with_no_acts_gains_none_by_being_marked() {
    let todos = both();
    let mut bare: Vec<Value> = [0, 2]
        .map(|at| json!({"key": format!("to-do:{}", todos[at].key), "item": todos[at].item}))
        .into();
    marked(&mut bare, &afar());
    assert_eq!(
        [&bare[0], &bare[1]].map(|record| (record.get("acts"), &record["far"], &record["of"])),
        [
            (None, &json!(true), &json!(SKIFF)),
            (None, &json!(true), &json!(LOST))
        ],
        "each is marked far with who says it, and bears no acts: {bare:?}"
    );
}

#[test]
fn a_sayer_is_gone_only_where_its_to_do_says_its_session_ended() {
    let mut item = both()[0].item.clone();
    assert!(!sayer(&item).gone, "a session that says no state runs");
    item["owner"]["state"] = json!("ended");
    assert!(sayer(&item).gone, "one said ended is gone");
    item["owner"]["state"] = json!("parked");
    assert!(!sayer(&item).gone, "and one parked is not");
}
