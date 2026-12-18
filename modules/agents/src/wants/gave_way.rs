//! The journal's line for an answer of his to an ask that has given
//! way: one naming a want its session asks no more, or a raising it
//! counts no more; and the refusal its sender is given.
//!
//! Such an answer was refused to whoever pressed it and written
//! nowhere, so how often his answer met an ask that had moved could
//! not be counted on his machine (K205V7's read at home, 2026-12-17).
//! A choice so named is refused and his words naming an earlier
//! raising go on to their session (`answer_of`); each says so here,
//! once, by the address, the want and the two counts. Never his words,
//! the choice, or the want the answer named, which is its sender's to
//! say and could be anything.
//!
//! His words refused for naming a want its session asks no more are
//! still his to say: the shell that sent them holds them, and offers
//! one key that sends them on as a plain line naming no want (DM2UB0's
//! ruling, 2026-12-18). A key can't hang on a sentence matched letter
//! for letter in another program, so that refusal bears its kind in
//! one word beside the sentence (`refusedBy`), as a kept record's does
//! (`answerRefusedBy`, `kept/let_by.rs`), and it is none of that set's
//! words, so neither is read for the other. A choice so refused bears
//! none: it is no line to send on, and a pick answers only the ask
//! that offered it.

use serde_json::{Value, json};

use super::{asked_by, capitals, offered, raising};

/// The word a refusal bears beside its sentence where his words named
/// a want its session has put another in place of.
const REPLACED: &str = "replaced";

/// How an answer of his met what its session asks now.
struct Met<'a> {
    /// Its session, in capitals.
    address: String,
    /// Whether it was refused because that ask had given way.
    refused: bool,
    /// Whether it picks a choice.
    picks: bool,
    /// Whether it names another want than the one standing.
    other: bool,
    /// What the thing it answers offers now.
    offered: &'a Value,
    /// The want its session asks now.
    standing: &'a str,
}

/// How the answer `said` met the ask its session, found among `wants`,
/// says now, refused with `why` where it was: none for one refused for
/// anything but an ask given way, and where its session asks nothing.
fn met<'a>(said: &Value, wants: &'a [Value], why: Option<&str>) -> Option<Met<'a>> {
    let address = asked_by("answer", &said["address"]).ok()?;
    let refused = match why {
        None => false,
        Some(why) if why == format!("{address} asks something else now") => true,
        Some(_) => return None,
    };
    let record = wants.iter().find(|one| {
        one["address"]
            .as_str()
            .is_some_and(|own| capitals(own) == address)
    })?;
    let offered = offered(record, &said["want"]);
    let standing = offered["want"].as_str()?;
    Some(Met {
        address,
        refused,
        picks: said["value"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        other: said["want"].as_str().is_some_and(|named| named != standing),
        offered,
        standing,
    })
}

/// The refusal whoever sent the answer `said` is given, refused with
/// `why` (`answer_of`'s) against `wants`: the sentence under the code
/// for what is no ask, and beside it the one word of its kind only
/// where his own words were refused for naming another want than the
/// one their session asks now. Any other refusal bears no kind, so a
/// shell that reads none offers no key.
pub(super) fn refused(said: &Value, wants: &[Value], why: &str) -> Value {
    let words = said["other"]
        .as_str()
        .is_some_and(|other| !other.trim().is_empty());
    let replaced = met(said, wants, Some(why))
        .is_some_and(|met| met.refused && met.other && !met.picks && words);
    let mut error = json!({"code": "not-an-ask", "message": why});
    if replaced {
        error["refusedBy"] = json!(REPLACED);
    }
    json!({"error": error})
}

/// The line for the answer `said`, given how it went (`went`,
/// `answer_of`'s): none for any answer to the want and the raising its
/// session, found among `wants`, says now, for one naming no raising,
/// and for one refused for anything else.
pub(super) fn line(said: &Value, wants: &[Value], went: &Result<Value, String>) -> Option<String> {
    let Met {
        address,
        refused,
        picks,
        other,
        offered,
        standing,
    } = met(said, wants, went.as_ref().err().map(String::as_str))?;
    let (what, they) = if picks {
        ("a choice for", "wasn't sent: it names")
    } else {
        ("his words for", "weren't sent: they name")
    };
    if other {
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

    use super::super::{KIND, PutOff, Wants, answer_of, asks};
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

    /// His words refused for naming a want its session asks no more
    /// say the refusal's kind in one word beside the sentence, to the
    /// shell that sent them, whether their session is heard or not. A
    /// choice so refused says none, as does an answer refused for a
    /// count or for anything else: only words are his to send on as a
    /// line.
    #[test]
    fn words_refused_for_a_want_asked_no_more_say_the_kind_beside_the_sentence() {
        let mut listed = record(&json!({"choices": [{"value": "first"}],
            "allowOther": true, "raised": 3}));
        // Held as the daemon's loop holds a want's record.
        listed["kind"] = json!(KIND);
        let mut unheard = listed.clone();
        unheard["unheard"] = json!(true);
        let said = |fields: Value| {
            let mut said = json!({"ask": "answer", "address": "SKIFF"});
            for (part, value) in fields.as_object().into_iter().flatten() {
                said[part] = value.clone();
            }
            said
        };
        let earlier = "question@2026-12-15T09:00:00.000Z";
        let words = said(json!({"other": "the blue key", "want": earlier}));
        let pick = said(json!({"value": "first", "want": earlier}));
        let sentence = "SKIFF asks something else now";
        let replaced = json!({"error": {"code": "not-an-ask", "message": sentence,
            "refusedBy": "replaced"}});
        let unsaid = json!({"error": {"code": "not-an-ask", "message": sentence}});

        let heard = Wants::default();
        let _ = heard.hold(std::slice::from_ref(&listed).iter(), 0);
        assert_eq!(
            heard.answer(&words, None, 0),
            Some(replaced.clone()),
            "his words to a want asked no more didn't say the refusal's kind"
        );
        assert_eq!(
            heard.answer(&pick, None, 0),
            Some(unsaid.clone()),
            "a choice to a want asked no more said a kind, as if it were words to send on"
        );
        assert_eq!(
            heard.answer(&said(json!({"value": "first", "raised": 2})), None, 0),
            Some(unsaid.clone()),
            "a choice naming a raising since replaced said the kind of another want"
        );
        let uncounted = heard.answer(
            &said(json!({"other": "the blue key", "raised": "2"})),
            None,
            0,
        );
        assert_eq!(
            uncounted.map(|answer| answer["error"]["refusedBy"].clone()),
            Some(Value::Null),
            "words refused for a raising that's no count said a kind"
        );

        let kept = Wants::default();
        let _ = kept.hold(std::slice::from_ref(&unheard).iter(), 0);
        assert_eq!(
            kept.kept_answer_by(&words, None, 0, Some("launcher")),
            Some(Err(replaced)),
            "his words to a want an unheard session asks no more didn't say the kind"
        );
        assert_eq!(
            kept.kept_answer_by(&pick, None, 0, Some("launcher")),
            Some(Err(unsaid)),
            "a choice to a want an unheard session asks no more said a kind"
        );
    }
}
