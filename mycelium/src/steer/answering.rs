//! What a steer says only of an answer: the ask or the look it answers,
//! what it gives, and which showing of that it names.

use serde_json::{Map, Value};

/// The field of an answer saying which showing of its ask or its look
/// it answers: the count the session's presence says of it, which the
/// person's lists say back, so an answer written for a showing since
/// taken back isn't taken for the one that stands. The harness refuses
/// an answer naming none where the ask or the look says one.
const RAISED: &str = "raised";

/// The most a showing counts to: the largest whole number the harness
/// reads as a count, so the node writes none its session then reads
/// as no count.
const MOST: u64 = (1 << 53) - 1;

/// Whether `body`, an answer's, names the one thing it answers and
/// gives the one thing that takes, or what is wrong with it.
pub(super) fn answers(body: &Map<String, Value>) -> Result<(), String> {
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
    match (named("value"), named("other")) {
        (false, false) => Err("an answer gives a choice's value or the person's words".to_owned()),
        (true, true) => Err("an answer gives a choice or words, not both".to_owned()),
        (false, true) if named("look") => Err("a look takes a choice, never words".to_owned()),
        _ => Ok(()),
    }
}

/// Keeps in `body`, what is written of a steer, the showing `said`
/// names, where the steer is an answer and the showing a whole number
/// from one to [`MOST`], written as it was said. One of any other
/// shape, or beside any other act, is passed over as a field of no
/// name is and refuses nothing: the session's own refusal then says
/// why, and a steer that was written before it is written still.
pub(super) fn keep_showing(said: &Map<String, Value>, body: &mut Map<String, Value>) {
    let answer = body.get("act").and_then(Value::as_str) == Some("answer");
    let counts = |raised: &&Value| raised.as_u64().is_some_and(|it| (1..=MOST).contains(&it));
    if let Some(raised) = said.get(RAISED).filter(counts).filter(|_| answer) {
        body.insert(RAISED.to_owned(), raised.clone());
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::steer::Steer;

    /// The largest whole number the harness reads as a count.
    const SAFE: u64 = 9_007_199_254_740_991;

    // The person's lists answer a look by the showing of it they were
    // told, as `raised`, and from 11 to 13 December 2026 the node wrote
    // the answer without it: 31 such answers at one machine were
    // refused by their sessions as naming no showing, and each look
    // stayed on the person's list until its session took it back.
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
}
