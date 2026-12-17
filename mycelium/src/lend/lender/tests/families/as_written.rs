//! A model's request read as it was written: a word of it that is a
//! map of the one name the JSON library keeps to itself is that map,
//! never the text under the name read again, and one that can't be
//! read at all costs the request its whole reading.

use super::*;

/// The one name the library's own reader of a word keeps to itself.
const ITS_OWN: &str = "$serde_json::private::RawValue";

/// What a refusal says of the word a request put where its lend
/// can't bound it.
type Says = fn(&serde_json::Value) -> String;

/// What `lend` is refused with, its status and why: none where it is
/// carried to its relay.
async fn refused_or_carried(lending: &mut Lending, lend: Lend) -> Option<(u16, String)> {
    let mut answers = answer(&lending.lender, "agents-1", lend);
    tokio::select! {
        answered = next(&mut answers) => match answered {
            Some(Lent::Refused { status, why }) => Some((status, why)),
            other => panic!("the lend is refused or carried, not {other:?}"),
        },
        _ = lending.relay.asked() => None,
    }
}

// A word written that can't be read at all, a number past any
// counted, is no word its lend could judge as saying nothing: the
// request is read as naming nothing, not even its model, and is
// refused in those words before its relay is asked.
#[tokio::test]
async fn a_word_past_reading_costs_its_request_its_whole_reading() {
    let mut lending = openai();
    for (path, most, key) in [
        ("/v1/chat/completions", "max_completion_tokens", "n"),
        ("/v1/responses", "max_output_tokens", "service_tier"),
        ("/v1/responses", "max_output_tokens", "prompt"),
    ] {
        let said = format!(r#"{{"model":"a-model","{most}":64,"{key}":1e999}}"#);
        let lend = Lend {
            body: STANDARD.encode(&said),
            ..lend(path)
        };
        assert_eq!(
            refused_or_carried(&mut lending, lend).await,
            Some((400, "a model's request names no model".to_owned())),
            "wanted {key} that is a number past any counted to cost its request its reading: \
             {said}"
        );
    }
    assert!(!lending.relay.was_asked(), "none was carried");
}

// The library's own reader of a word takes a map of that name as the
// text under it, read again: a request would be judged as asking one
// answer, a tier at the lend's prices or a prompt its body spells,
// and its upstream be handed the map. Each is a map, refused as any
// other word its lend can't bound, under that name as under any
// other.
#[tokio::test]
async fn a_word_put_as_text_under_the_librarys_own_name_is_the_map_it_is() {
    let mut lending = openai();
    let words: [(&str, &str, &str, &str, Says); 3] = [
        (
            "/v1/chat/completions",
            "max_completion_tokens",
            "n",
            "1",
            |word| format!("a model's request may ask one answer, not {word}"),
        ),
        (
            "/v1/responses",
            "max_output_tokens",
            "service_tier",
            "\"default\"",
            |word| {
                format!(
                    "a model's request names the service tier {word}, which this machine's \
                     lend has no price for"
                )
            },
        ),
        (
            "/v1/responses",
            "max_output_tokens",
            "prompt",
            "\"Hi.\"",
            |_| {
                "a model's request names prompt, asking with what its upstream keeps, which its \
                 body can't bound"
                    .to_owned()
            },
        ),
    ];
    for name in ["any other name", ITS_OWN] {
        for (path, most, key, text, says) in words {
            let word = json!({ name: text });
            let body = json!({"model": "a-model", most: 64, key: word});
            let lend = asking_at(path, &body);
            assert_eq!(
                refused_or_carried(&mut lending, lend).await,
                Some((400, says(&word))),
                "wanted {key} that is a map of {name} refused as the map it is: {body}"
            );
        }
    }
    assert!(!lending.relay.was_asked(), "none was carried");
}
