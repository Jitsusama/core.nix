//! What a steer says only of an answer: the ask or the look it answers,
//! what it gives, and which showing of that it names.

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
