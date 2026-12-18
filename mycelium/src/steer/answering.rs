//! What a steer says only of an answer: the ask or the look it answers,
//! what it gives or that it clears its ask and gives nothing, and which
//! showing of that it names; what a laid says of the ask it names; and
//! what a steer says of an answer of the person's that was kept and
//! handed later.
//!
//! The person's lists keep an answer given to a session that can't
//! be told then, and hand it once it can, a minute on or hours. The
//! steer's `at` says the handing, so its session read the answer as
//! a line typed that second. Such a steer says `kept`, an object of
//! three words and no other: `given`, when the person gave it, as
//! `at` is written; `since`, the `since` of the ask it answered,
//! letter for letter as that ask's session said it, so never since
//! when the answer was kept; and `hash`, sixteen hex digits that sum
//! what the ask said. `since` and `hash` may each be left out. It is
//! one more field of a line the node writes anyway and goes with
//! that line, so the node keeps nothing new between asks. It grants
//! nothing and the node reads nothing by it: no session is woken,
//! parked or ordered for it, and no answer taken or turned back.

use jiff::Timestamp;
use serde_json::{Map, Value};

use super::acts::{ANSWERING, LAID};
use crate::record::NAME_MOST;

/// The field of an answer saying which showing of its ask or its look
/// it answers: the count the session's presence says of it, which the
/// person's lists say back, so an answer written for a showing since
/// taken back isn't taken for the one that stands. The harness refuses
/// an answer naming none where the ask or the look says one.
const RAISED: &str = "raised";

/// The field of an answer that clears its ask with no yes and no no,
/// said in place of a choice and of words. Such an answer grants
/// nothing a choice or the person's words would: it is no pick
/// ([`super::Steer::picks`]), and no steer that does an act is said as
/// typed.
const CLEARED: &str = "cleared";

/// The most a showing counts to: the largest whole number the harness
/// reads as a count, so the node writes none its session then reads
/// as no count.
const MOST: u64 = (1 << 53) - 1;

/// The field of a steer that says its answer was kept and handed
/// later than the person gave it. Words that say it at all are
/// never written as typed (`asked.rs`).
pub(super) const KEPT: &str = "kept";

/// The most characters of a time as it is written.
const TIME_MOST: usize = 64;

/// How many hex digits a kept answer's hash is written in.
const HASH_DIGITS: usize = 16;

/// Whether `body`, whose act is `act`, names an ask, a look or a
/// choice only as its act may, or what is wrong with it: an answer as
/// [`answers`] holds it, a laid as [`laid`] does, and any other names
/// none.
pub(super) fn held_to(body: &Map<String, Value>, act: Option<&str>) -> Result<(), String> {
    match act {
        Some("answer") => answers(body),
        Some(LAID) => laid(body),
        _ if ANSWERING.iter().any(|field| body.contains_key(*field)) => {
            Err("only an answer names an ask, a look or a choice".to_owned())
        }
        _ => Ok(()),
    }
}

/// Whether `body`, a laid's, names the ask that was laid, as `want`,
/// which showing of it, as `raised`, and nothing an answer answers
/// by, or what is wrong with it. A showing that is no count is kept
/// out of `body` ([`keep_showing`]), so one said so reads here as
/// none said: a session drops a laid naming no showing without a
/// word, and whatever laid the ask would hear it as told.
fn laid(body: &Map<String, Value>) -> Result<(), String> {
    let named = body.get("want").and_then(Value::as_str);
    if named.is_none_or(|want| want.trim().is_empty()) {
        return Err("a laid names the want that was laid, as `want`".to_owned());
    }
    let others = ANSWERING.iter().filter(|field| **field != "want");
    match others.into_iter().find(|field| body.contains_key(**field)) {
        Some(field) => Err(format!("a laid names only its want, not {field}")),
        None if !body.contains_key(RAISED) => {
            Err("a laid names the showing that was laid, as `raised`".to_owned())
        }
        None => Ok(()),
    }
}

/// Whether `body`, an answer's that says [`CLEARED`], clears a want by
/// the showing it names and gives nothing, or what is wrong with it. A
/// showing that is no count is kept out of `body` ([`keep_showing`]),
/// so one said so reads here as none said.
fn clears(body: &Map<String, Value>) -> Result<(), String> {
    if body.get(CLEARED) != Some(&Value::Bool(true)) {
        return Err("an answer is cleared only as `\"cleared\": true`".to_owned());
    }
    if body.contains_key("value") || body.contains_key("other") {
        return Err("a cleared answer gives no choice and no words".to_owned());
    }
    if body.contains_key("look") {
        return Err("only a want is cleared, never a look".to_owned());
    }
    if !body.contains_key(RAISED) {
        return Err("a cleared answer names the showing it clears, as `raised`".to_owned());
    }
    Ok(())
}

/// Whether `body`, an answer's, names the one thing it answers and
/// gives the one thing that takes, a choice, the person's words or a
/// clearing ([`clears`]), or what is wrong with it.
fn answers(body: &Map<String, Value>) -> Result<(), String> {
    let named = |field: &str| {
        body.get(field)
            .and_then(Value::as_str)
            .is_some_and(|it| !it.trim().is_empty())
    };
    match (named("want"), named("look")) {
        (false, false) => return Err("an answer names the want or the look it answers".to_owned()),
        (true, true) => return Err("an answer answers a want or a look, not both".to_owned()),
        _ => {}
    }
    if body.contains_key(CLEARED) {
        return clears(body);
    }
    match (named("value"), named("other")) {
        (false, false) => Err("an answer gives a choice's value or the person's words".to_owned()),
        (true, true) => Err("an answer gives a choice or words, not both".to_owned()),
        (false, true) if named("look") => Err("a look takes a choice, never words".to_owned()),
        _ => Ok(()),
    }
}

/// Keeps in `body`, what is written of a steer, the showing `said`
/// names, where the steer is an answer or a laid and the showing a
/// whole number from one to [`MOST`], written as it was said. One of
/// any other shape, or beside any other act, is passed over as a
/// field of no name is and refuses no answer: the session's own
/// refusal then says why, and a steer that was written before it is
/// written still. A laid left with none is refused ([`laid`]).
///
/// Keeps too what `said` says of an answer kept and handed later
/// ([`keep_kept`]).
pub(super) fn keep_showing(said: &Map<String, Value>, body: &mut Map<String, Value>) {
    keep_kept(said, body);
    let shown = matches!(
        body.get("act").and_then(Value::as_str),
        Some("answer" | LAID)
    );
    let counts = |raised: &&Value| raised.as_u64().is_some_and(|it| (1..=MOST).contains(&it));
    if let Some(raised) = said.get(RAISED).filter(counts).filter(|_| shown) {
        body.insert(RAISED.to_owned(), raised.clone());
    }
}

/// Keeps in `body`, what is written of a steer, the `kept` that
/// `said` names, where the steer is an answer or words and the
/// field is shaped as this file's head says ([`kept_as_written`]).
/// One of any other shape, or beside any other act, is passed over
/// as a field of no name is and refuses no steer: the word grants
/// nothing, and a refusal would lose the person the answer it dates.
fn keep_kept(said: &Map<String, Value>, body: &mut Map<String, Value>) {
    let carries = matches!(
        body.get("act").and_then(Value::as_str),
        None | Some("answer")
    );
    if let Some(kept) = said
        .get(KEPT)
        .filter(|kept| carries && kept_as_written(kept))
    {
        body.insert(KEPT.to_owned(), kept.clone());
    }
}

/// Whether `kept` is an object that says when the answer was given,
/// as a time that reads, and beside it at most the ask's `since`, one
/// line no longer than a want's id may be, and its `hash`.
fn kept_as_written(kept: &Value) -> bool {
    let time =
        |part: &Value| one_line(part, TIME_MOST).is_some_and(|at| at.parse::<Timestamp>().is_ok());
    let hash = |part: &Value| {
        one_line(part, HASH_DIGITS).is_some_and(|hash| {
            hash.len() == HASH_DIGITS && hash.bytes().all(|digit| digit.is_ascii_hexdigit())
        })
    };
    let Some(parts) = kept.as_object() else {
        return false;
    };
    parts.get("given").is_some_and(time)
        && parts.iter().all(|(word, part)| match word.as_str() {
            "given" => true,
            "since" => one_line(part, NAME_MOST).is_some(),
            "hash" => hash(part),
            _ => false,
        })
}

/// The text `part` is, where it is text of one line that says
/// something in no more than `most` characters.
fn one_line(part: &Value, most: usize) -> Option<&str> {
    let said = part.as_str().filter(|said| !said.is_empty())?;
    let fits = said.chars().count() <= most && !said.chars().any(char::is_control);
    fits.then_some(said)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::record::NAME_MOST;
    use crate::steer::{Crossed, Steer};

    /// The largest whole number the harness reads as a count.
    const SAFE: u64 = 9_007_199_254_740_991;

    // The person's lists answer a look by the showing of it they were
    // told, as `raised`. An answer written without it is refused by
    // its session as naming no showing, and its look stays on the
    // person's list until its session takes it back.
    #[test]
    fn an_answer_keeps_the_showing_it_names_where_that_is_a_count_from_one() {
        let seen = json!({"act": "answer", "look": "look-1", "value": "seen"});
        let picked = json!({"act": "answer", "want": "question@t", "other": "roll it back"});
        let talk = json!({"text": "hi", "id": "talk-1"});
        let park = json!({"act": "park", "at": "t", "from": "joel"});
        let kept = [json!(1), json!(3), json!(SAFE)];
        let passed_over = [
            json!(0),
            json!(-1),
            json!(1.5),
            json!(3.0),
            json!(SAFE + 1),
            json!("3"),
            json!([3]),
            json!({"count": 3}),
            json!(true),
            Value::Null,
        ];
        let naming = |steer: &Value, raised: &Value| {
            let mut said = steer.clone();
            said["raised"] = raised.clone();
            said
        };
        let written = |said: &Value| {
            let steer = Steer::new("AB12", said);
            Value::Object(
                steer
                    .unwrap_or_else(|why| panic!("{said} is refused: {why}"))
                    .body,
            )
        };
        for answer in [&seen, &picked] {
            for raised in &kept {
                let said = naming(answer, raised);
                assert_eq!(
                    written(&said),
                    said,
                    "a showing of {raised} is written as said"
                );
            }
            for raised in &passed_over {
                assert_eq!(
                    &written(&naming(answer, raised)),
                    answer,
                    "a showing said as {raised} is passed over, and the answer written without it"
                );
            }
        }
        for other in [&talk, &park] {
            assert_eq!(
                &written(&naming(other, &json!(3))),
                other,
                "only an answer names a showing, so {other} is written without one"
            );
        }
    }

    /// What is written of `steer` saying `kept` of its answer.
    fn kept_written(steer: &Value, kept: &Value) -> Value {
        let mut said = steer.clone();
        said["kept"] = kept.clone();
        let steer = Steer::new("AB12", &said);
        Value::Object(
            steer
                .unwrap_or_else(|why| panic!("{said} is refused: {why}"))
                .body,
        )
    }

    // An answer the person gave while its session's node was off was
    // handed a minute and a half on, and its session read it as a
    // line typed the second it was handed. The person's lists say
    // when it was given beside the handing, on the answer they hand
    // and on the person's own words handed as a talk; a node that
    // wrote only the fields it knew dropped the word, so its session
    // never read it.
    #[test]
    fn a_steer_keeps_what_it_says_of_an_answer_kept_where_that_is_shaped_right() {
        let pick = json!({"act": "answer", "want": "question@t", "value": "yes", "raised": 2,
            "at": "2026-12-18T06:59:33.982Z", "from": "joel"});
        let words = json!({"act": "answer", "want": "question@t", "other": "roll it back"});
        let talk = json!({"text": "the blue key", "id": "talk-1", "from": "joel",
            "at": "2026-12-18T06:57:56.661Z"});
        let whole = json!({"given": "2026-12-18T06:57:56.661Z",
            "since": "2026-12-18T06:50:00.000Z", "hash": "00000000000000aa"});
        let said = [
            whole.clone(),
            json!({"given": "2026-12-18T06:57:56.661Z"}),
            json!({"given": "2026-12-18T06:57:56Z", "since": "s".repeat(NAME_MOST)}),
            json!({"given": "2026-12-18T01:57:56-05:00", "hash": "0123456789abcdef"}),
        ];
        for steer in [&pick, &words, &talk] {
            for kept in &said {
                let mut as_said = steer.clone();
                as_said["kept"] = kept.clone();
                assert_eq!(
                    kept_written(steer, kept),
                    as_said,
                    "what is written of {steer} saying it was kept as {kept}"
                );
            }
        }
        // It rides an answer or words and nothing else: an act that
        // carries only itself stays bare, and is refused for no word.
        let park = json!({"act": "park", "at": "t", "from": "joel"});
        let pause = json!({"act": "pause", "from": "joel"});
        for other in [&park, &pause] {
            assert_eq!(
                &kept_written(other, &whole),
                other,
                "what is written of {other}, which is no answer and no words, saying \
                 it was kept"
            );
        }
    }

    // A line said typed reads in its session as one the person typed
    // there as it arrives, and a node times the person's last line to
    // a session by it. An answer kept and handed later was given when
    // its word says, so a steer that says the word at all, shaped
    // right or not, is never written as typed, by this node's own
    // socket or across a link from the machine that made it; and it
    // is refused for neither word, the person's own login seen or
    // not, since a refusal would lose the answer.
    #[test]
    fn a_steer_saying_its_answer_was_kept_is_never_written_as_a_line_typed_now() {
        let typed = json!({"text": "the blue key", "from": "joel", "typed": true});
        let makers = Crossed {
            checked: true,
            makers: true,
        };
        let strangers = Crossed::seen(false);
        let said_kept = [
            json!({"given": "2026-12-18T06:57:56.661Z"}),
            json!({"given": "a minute ago"}),
            json!(true),
            Value::Null,
        ];
        for kept in &said_kept {
            let mut said = typed.clone();
            said["kept"] = kept.clone();
            for checked in [true, false] {
                let mut steer = Steer::new("AB12", &said).expect("words are a steer");
                assert_eq!(
                    steer.seen(&said, checked),
                    Ok(()),
                    "how the socket takes {said}, the person's login seen: {checked}"
                );
                assert!(
                    !steer.asked_as().1,
                    "{said} is written as typed at the socket, the person's login seen: \
                     {checked}"
                );
            }
            for from in [makers, strangers] {
                let steer = Steer::crossed("AB12", &said, from);
                let steer = steer.unwrap_or_else(|why| panic!("{said} from {from:?}: {why}"));
                assert!(
                    !steer.asked_as().1,
                    "{said} is written as typed across a link from {from:?}"
                );
            }
            assert_eq!(
                Steer::not_one("AB12", &said),
                None,
                "why {said} is no steer"
            );
        }
        // Typed is still said one way alone, and of bare words alone:
        // the word kept excuses neither.
        let mut twice = typed.clone();
        twice["typed"] = json!("yes");
        twice["kept"] = said_kept[0].clone();
        assert!(
            Steer::not_one("AB12", &twice).is_some(),
            "{twice} is taken for a steer"
        );
        // And a line that says no such word is typed as it ever was.
        let mut steer = Steer::new("AB12", &typed).expect("words are a steer");
        assert_eq!(
            steer.seen(&typed, true),
            Ok(()),
            "how the socket takes {typed}"
        );
        assert!(steer.asked_as().1, "{typed} is written as typed");
    }

    // The word grants nothing, so one of another shape refuses no
    // steer: a refusal would lose the person the answer it dates. It
    // is passed over whole and never written in part, since a reader
    // takes what is written as the whole of what was said.
    #[test]
    fn a_word_of_an_answer_kept_of_another_shape_is_passed_over_and_refuses_nothing() {
        let pick = json!({"act": "answer", "want": "question@t", "value": "yes"});
        let given = "2026-12-18T06:57:56.661Z";
        let passed_over = [
            json!(given),
            json!(true),
            json!([given]),
            Value::Null,
            json!({}),
            json!({"since": "2026-12-18T06:50:00.000Z"}),
            json!({"given": 1_797_577_076_661_i64}),
            json!({"given": "a minute ago"}),
            json!({"given": ""}),
            json!({"given": given, "since": ""}),
            json!({"given": given, "since": 7}),
            json!({"given": given, "since": "s".repeat(NAME_MOST + 1)}),
            json!({"given": given, "since": "one line\nand another"}),
            json!({"given": given, "hash": "aa"}),
            json!({"given": given, "hash": "00000000000000ag"}),
            json!({"given": given, "hash": "00000000000000aaa"}),
            json!({"given": given, "hash": 170}),
            json!({"given": given, "kept": "for an hour"}),
        ];
        for kept in &passed_over {
            assert_eq!(
                kept_written(&pick, kept),
                pick,
                "what is written of an answer saying it was kept as {kept}"
            );
        }
    }
}
