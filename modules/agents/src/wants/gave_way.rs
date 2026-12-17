//! The journal's line for an answer of his to an ask that has given
//! way: one naming a want its session asks no more, or a raising it
//! counts no more.
//!
//! Such an answer was refused to whoever pressed it and written
//! nowhere, so how often his answer met an ask that had moved could
//! not be counted on his machine (K205V7's read at home, 2026-12-17).
//! A choice so named is refused and his words naming an earlier
//! raising go on to their session (`answer_of`); each says so here,
//! once, by the address, the want and the two counts. Never his words,
//! the choice, or the want the answer named, which is its sender's to
//! say and could be anything.

use serde_json::Value;

use super::{asked_by, capitals, offered, raising};

/// The line for the answer `said`, given how it went (`went`,
/// `answer_of`'s): none for any answer to the want and the raising its
/// session, found among `wants`, says now, for one naming no raising,
/// and for one refused for anything else.
pub(super) fn line(said: &Value, wants: &[Value], went: &Result<Value, String>) -> Option<String> {
    let address = asked_by("answer", &said["address"]).ok()?;
    let refused = match went {
        Ok(_) => false,
        Err(why) if *why == format!("{address} asks something else now") => true,
        Err(_) => return None,
    };
    let record = wants.iter().find(|one| {
        one["address"]
            .as_str()
            .is_some_and(|own| capitals(own) == address)
    })?;
    let offered = offered(record, &said["want"]);
    let standing = offered["want"].as_str()?;
    let picks = said["value"]
        .as_str()
        .is_some_and(|value| !value.is_empty());
    let (what, they) = if picks {
        ("a choice for", "wasn't sent: it names")
    } else {
        ("his words for", "weren't sent: they name")
    };
    if said["want"].as_str().is_some_and(|named| named != standing) {
        return refused.then(|| {
            format!(
                "agents: {what} {address} {they} another want than {standing}, which it asks now"
            )
        });
    }
    let named = raising(&said["raised"])?;
    // A line that takes his words alone says its count under a name
    // of its own (own_words.rs).
    let now = raising(&offered["raised"]).or_else(|| raising(&offered["ownRaised"]))?;
    if named == now {
        return None;
    }
    let raising = format!("raising {named} of {standing}, which counts {now} now");
    Some(if refused {
        format!("agents: {what} {address} {they} {raising}")
    } else {
        format!("agents: {what} {address} went on naming {raising}")
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{PutOff, answer_of, asks};
    use super::line;

    const WANT: &str = "question@2026-12-16T11:00:00.000Z";

    /// SKIFF's question as its record serves it, asked as `ask` says.
    fn record(ask: &Value) -> Value {
        let wants = json!({"kind": "question", "said": "which trip?",
            "since": "2026-12-16T11:00:00.000Z", "ask": ask});
        let mut record = asks("SKIFF", &wants, (&PutOff::default(), 0));
        record["address"] = json!("SKIFF");
        record
    }

    /// The line for an answer of `fields` to `record`, as it went.
    fn told(record: &Value, fields: &Value) -> Option<String> {
        let mut said = json!({"ask": "answer", "address": "SKIFF"});
        for (part, value) in fields.as_object().into_iter().flatten() {
            said[part] = value.clone();
        }
        let wants = std::slice::from_ref(record);
        let went = answer_of(&said, wants, 0)?;
        line(&said, wants, &went)
    }

    /// His words naming a raising its session counts no more go on, and
    /// a choice so named is refused; each is one line that says which,
    /// with the address, the want and both counts, and nothing he wrote
    /// or chose.
    #[test]
    fn an_answer_naming_a_raising_since_replaced_is_said_once_and_how_it_went() {
        let alone = record(&json!({"choices": [], "allowOther": true, "raised": 3}));
        let listed = record(&json!({"choices": [{"value": "first"}],
            "allowOther": true, "raised": 3}));
        let went_on = format!(
            "agents: his words for SKIFF went on naming raising 2 of {WANT}, which counts 3 now"
        );
        for record in [&alone, &listed] {
            assert_eq!(
                told(record, &json!({"other": "the blue key", "raised": 2})),
                Some(went_on.clone()),
                "{record}"
            );
        }
        assert_eq!(
            told(&listed, &json!({"value": "first", "raised": 2})),
            Some(format!(
                "agents: a choice for SKIFF wasn't sent: it names raising 2 of {WANT}, which \
                 counts 3 now"
            )),
        );
        for said in [
            json!({"other": "the blue key", "raised": 3}),
            json!({"other": "the blue key"}),
            json!({"value": "first", "raised": 3}),
            json!({"value": "first"}),
            json!({"value": "first", "raised": "2"}),
            json!({"raised": 2}),
        ] {
            assert_eq!(told(&listed, &said), None, "{said}");
        }
    }

    /// An answer naming a want its session asks no more is refused, his
    /// words as a choice is, and says so without the name it gave: a
    /// sender's own words are no line of the daemon's.
    #[test]
    fn an_answer_naming_a_want_asked_no_more_is_said_without_the_name_it_gave() {
        let listed = record(&json!({"choices": [{"value": "first"}],
            "allowOther": true, "raised": 3}));
        let earlier = "question@2026-12-15T09:00:00.000Z\nagents: a line of its own";
        assert_eq!(
            told(&listed, &json!({"other": "the blue key", "want": earlier})),
            Some(format!(
                "agents: his words for SKIFF weren't sent: they name another want than \
                 {WANT}, which it asks now"
            )),
        );
        assert_eq!(
            told(
                &listed,
                &json!({"value": "first", "want": earlier, "raised": 2})
            ),
            Some(format!(
                "agents: a choice for SKIFF wasn't sent: it names another want than {WANT}, \
                 which it asks now"
            )),
        );
        assert_eq!(
            told(&listed, &json!({"value": "first", "want": WANT})),
            None
        );
    }
}
