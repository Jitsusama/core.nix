//! What acts.rs holds of a row the launcher says it drew: its session
//! is told the to-do is laid at the person's side (laid.rs), once for
//! each saying, only on that word of the launcher's and never as the
//! to-do is told, and what the word is refused for.

use super::*;
use crate::laid::tests::Stood;

/// The acts told the three to-dos, with `stood` telling what is laid.
fn laying(stood: &Stood) -> Arc<Acts> {
    let acts = Acts::new(None, None, unwoken());
    acts.laying(Arc::clone(&stood.lays));
    tell(&acts, &afar());
    acts
}

/// What `acts` answers the launcher's word that it drew `item`'s row,
/// which `of` says and whose row shows `said`: whether it is taken,
/// and its refusal's code.
fn drawn(acts: &Arc<Acts>, item: &str, of: &str, said: &str) -> (Value, Value) {
    let ask = json!({"id": 3, "ask": "drawn", "item": item, "of": of, "said": said});
    let answer = acts.own()(&ask).unwrap_or_default();
    (answer["drawn"].clone(), answer["error"]["code"].clone())
}

/// The word that SKIFF's saying `raised` of the far to-do is laid.
fn laid(raised: u64) -> Done {
    Done {
        key: "Q:far".to_owned(),
        of: SKIFF.to_owned(),
        address: "SKIFF1".to_owned(),
        raised,
        at: 0,
    }
}

#[test]
fn a_far_to_do_told_and_never_said_drawn_has_its_session_told_nothing() {
    let stood = Stood::handing();
    let acts = laying(&stood);
    tell(&acts, &afar());
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        Vec::<Done>::new(),
        "a to-do the daemon told, which no launcher said it drew, was said laid"
    );
}

#[test]
fn a_row_said_drawn_has_its_session_told_laid_once_for_each_saying() {
    let stood = Stood::handing();
    let acts = laying(&stood);
    assert_eq!(
        drawn(&acts, "Q:far", SKIFF, &shown()),
        (json!(true), Value::Null),
        "the launcher's word on a row as it shows wasn't taken"
    );
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        [laid(1)],
        "the session wasn't told its first saying is laid"
    );
    assert_eq!(
        drawn(&acts, "Q:far", SKIFF, &shown()),
        (json!(true), Value::Null),
        "the same row said drawn again, as at a new connection, wasn't taken"
    );
    tell(&acts, &afar());
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        [laid(1)],
        "a saying said drawn twice was said laid twice"
    );
    let anew = saying(SKIFF, 2);
    tell(&acts, &afar_as(anew.clone()));
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        [laid(1)],
        "a saying said anew was said laid before the launcher drew it"
    );
    assert_eq!(
        drawn(&acts, "Q:far", SKIFF, &anew.shown()),
        (json!(true), Value::Null),
        "the launcher's word on the row said anew wasn't taken"
    );
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        [laid(1), laid(2)],
        "the session wasn't told its second saying is laid"
    );
}

#[test]
fn a_row_said_drawn_that_is_not_the_one_told_is_refused_and_tells_nobody() {
    let stood = Stood::handing();
    let acts = laying(&stood);
    let other = saying(SKIFF, 2).shown();
    for (item, of, said, code) in [
        ("Q:gone", SKIFF, shown(), "unknown-item"),
        ("Q:far", OTHER, shown(), "changed"),
        ("Q:far", SKIFF, other, "changed"),
        ("Q:home", SKIFF, shown(), "changed"),
        ("Q:far", "", shown(), "bad-ask"),
        ("Q:far", SKIFF, String::new(), "bad-ask"),
    ] {
        assert_eq!(
            drawn(&acts, item, of, &said),
            (Value::Null, json!(code)),
            "{item} said drawn as {of:?}'s, showing {said:?}"
        );
    }
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        Vec::<Done>::new(),
        "a word refused told a session laid"
    );
}

#[test]
fn a_row_drawn_whose_session_gives_no_address_or_no_count_tells_nobody() {
    let stood = Stood::handing();
    let acts = laying(&stood);
    let lost = sayer(&both()[2].item);
    assert_eq!(
        drawn(&acts, "Q:lost", LOST, &lost.shown()),
        (json!(true), Value::Null),
        "the launcher's word on a row of a session with no address wasn't taken"
    );
    let uncounted = saying(SKIFF, 0);
    tell(&acts, &afar_as(uncounted.clone()));
    assert_eq!(
        drawn(&acts, "Q:far", SKIFF, &uncounted.shown()),
        (json!(true), Value::Null),
        "the launcher's word on a row whose saying bears no count wasn't taken"
    );
    stood.lays.turn();
    assert_eq!(
        stood.given(),
        Vec::<Done>::new(),
        "a session that gives no address, or no count of its saying, was sent a word"
    );
}

#[test]
fn a_saying_told_no_longer_is_sent_no_more_and_one_ended_rests() {
    let stood = Stood::refusing("refused", "skiff is out of reach");
    let acts = laying(&stood);
    drawn(&acts, "Q:far", SKIFF, &shown());
    stood.lays.turn();
    assert_eq!(stood.given(), [laid(1)], "the word wasn't sent once");
    let mut gone = saying(SKIFF, 1);
    gone.gone = true;
    tell(&acts, &afar_as(gone));
    stood.turned_after(600);
    assert_eq!(
        stood.given(),
        [laid(1)],
        "a word for a session that has ended was sent on"
    );
    tell(&acts, &afar());
    stood.turned_after(600);
    assert_eq!(
        stood.given(),
        [laid(1), laid(1)],
        "a word that rested wasn't sent once its session ran again"
    );
    tell(&acts, &afar_as(saying(OTHER, 1)));
    stood.turned_after(600);
    assert_eq!(
        stood.given(),
        [laid(1), laid(1)],
        "a word for a saying told no longer was sent on"
    );
}
