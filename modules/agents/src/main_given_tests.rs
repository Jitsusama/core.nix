//! Cases of the word an answer kept is steered with, saying when he
//! gave it (wants/kept/given.rs): which steers the daemon lays it on
//! and which it never does. In a file of their own since
//! `main_pressed_tests.rs` is near its length.

use super::*;

/// The want SKIFF asks by.
const WANT: &str = "question@2026-12-15T12:00:00.000Z";

/// When the cases' answer is handed: a minute and a half and more
/// after he gave it, as on his laptop.
const HANDED: u128 = 1_797_336_097_321;

/// What the keep says of an answer he gave two milliseconds past noon.
fn word() -> Value {
    json!({"given": "2026-12-15T12:00:00.002Z", "since": "2026-12-15T12:00:00.000Z",
        "hash": "00000000000000aa"})
}

/// An answer kept for SKIFF, to hand as `ask` for the ask `record`
/// says, saying that of its giving.
fn kept(ask: Value, record: Value) -> wants::kept::Give {
    wants::kept::Give {
        address: "SKIFF".to_owned(),
        ask,
        record,
        surface: None,
        kept: word(),
    }
}

/// SKIFF's ask as its session says it again.
fn asked() -> Value {
    json!({"address": "SKIFF", "answers": {"want": WANT, "raised": 4,
        "choices": [{"value": "yes"}]}})
}

/// The steer made of `give`, or why none was.
fn steered(give: &wants::kept::Give) -> Result<Value, String> {
    kept_steer(give, HANDED).map(|ask| ask["steer"].clone())
}

/// An answer kept a minute and a half was steered saying the second
/// it was handed alone, and its session read it as a line typed then
/// (his laptop, 2026-12-18). Each steer the keep's handing makes says
/// when he gave it and the ask his row showed, beside when it is
/// handed, which stays what it was: his pick, his words alone to a
/// line said again, which were dated their giving already, and his
/// answer in words to a session that asks it no more.
#[test]
fn a_kept_answers_steer_says_when_he_gave_it_beside_when_it_is_handed() {
    let handed = "2026-12-15T12:01:37.321Z";
    let pick = json!({"ask": "answer", "address": "SKIFF", "want": WANT, "value": "yes"});
    let alone = json!({"ask": "talk", "address": "SKIFF", "text": "the blue key",
        "at": "2026-12-15T12:00:00.002Z"});
    let worded = json!({"ask": "talk", "address": "SKIFF", "text": "they said yes"});
    assert_eq!(
        (
            steered(&kept(pick, asked())),
            steered(&kept(alone, Value::Null)),
            steered(&kept(worded, Value::Null))
        ),
        (
            Ok(
                json!({"act": "answer", "want": WANT, "from": "joel", "at": handed,
                "raised": 4, "value": "yes", "kept": word()})
            ),
            Ok(
                json!({"text": "the blue key", "id": format!("talk-{HANDED}"), "from": "joel",
                "at": "2026-12-15T12:00:00.002Z", "kept": word()})
            ),
            Ok(
                json!({"text": "they said yes", "id": format!("talk-{HANDED}"), "from": "joel",
                "kept": word()})
            )
        ),
        "the steer of a pick kept, of his words alone and of his answer in words"
    );
}

/// The word is the keep's alone to say. An answer or a talk pressed
/// now is steered at once and says none, whatever its asker names:
/// a program at the daemon's socket could else date its words as an
/// answer he gave before. Nor does a kept answer the keep says no
/// time of, and nor does a pick kept for a session this machine only
/// hears of, which the node that told its stub would refuse for the
/// word, for good.
#[test]
fn only_an_answer_the_keep_dates_is_steered_saying_when_he_gave_it() {
    let pick = json!({"ask": "answer", "address": "SKIFF", "want": WANT, "value": "yes",
        "kept": word()});
    let talk = json!({"ask": "talk", "address": "SKIFF", "text": "go on", "kept": word()});
    let says = |steer: Option<Result<Value, String>>| {
        steer
            .and_then(Result::ok)
            .map(|ask| ask["steer"].get("kept").cloned())
    };
    let undated = wants::kept::Give {
        kept: Value::Null,
        ..kept(pick.clone(), asked())
    };
    let mut far = asked();
    far["relayedFrom"] = json!("kestrel");
    let says_kept =
        |give: &wants::kept::Give| steered(give).map(|steer| steer.get("kept").cloned());
    assert_eq!(
        (
            says(wants::answer_of(&pick, &[asked()], HANDED)),
            says(acts::steer_of(&talk, HANDED)),
            says_kept(&undated),
            says_kept(&kept(pick.clone(), far))
        ),
        (Some(None), Some(None), Ok(None), Ok(None)),
        "the word on an answer pressed now that names one, on a talk that does, on a \
         kept answer with no time and on a kept pick for a session only heard of"
    );
}
