//! A model's request read as it was written: a word of it that
//! can't be read at all costs the request its whole reading.

use super::*;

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
