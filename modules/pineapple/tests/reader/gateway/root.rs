//! The reader over a gateway that gives no thread as Slack's own JSON,
//! the one form a thread is asked for in: it words the thread for a
//! model all the same, or refuses the form. Its wording puts lines of
//! its own behind a first message's quote, so none of it is read, and the
//! thread has no first message to say what a stop in it is about. The
//! stop is kept all the same, reaching everything rather than what a
//! wording says, and the journal says why.

use serde_json::{Value, json};

use super::cut::{stop, tags};
use super::{FAILS, THREAD, Until, each, hearing, poisoned, said};

/// What the fake gateway says of anything but a thread: a search for
/// Joel tagged finds the stop, said in a thread, and two older words; the
/// phrase's can't be read, so a row is told and the case ends.
fn beside(tool: &str, asked: &Value, now: u64) -> String {
    if tool != "slack_search_public_and_private" {
        return said(tool, now);
    }
    if asked["query"] == "pineapple" {
        return poisoned();
    }
    let stop = stop();
    let found = [
        (now - 60, stop.as_str()),
        (now - 7200, "an older word"),
        (now - 7300, "the oldest word"),
    ];
    tags(asked, &found, 3)
}

/// The one stop a reader came to judge reaches everything, and its
/// journal holds `line`.
fn reaches_everything(answer: fn(&str, &Value, u64) -> String, line: &str) {
    let until = Until {
        judging: 1,
        asks: 0,
        read_at: None,
    };
    let came = hearing(answer, &until);
    assert_eq!(
        each(&came.said, "verdict"),
        ["stop"],
        "a stop in a thread whose first message can't be read is a stop still"
    );
    assert_eq!(
        came.said[0]["reaches"],
        json!(["everything"]),
        "with no first message to say what its thread is about, it reaches everything"
    );
    assert!(
        came.journal.contains(line),
        "and the journal says the thread gave no first message: {}",
        came.journal
    );
}

#[test]
fn a_thread_the_gateway_words_for_a_model_gives_no_first_message() {
    reaches_everything(
        |tool, asked, now| {
            if tool != "slack_read_thread" {
                return beside(tool, asked, now);
            }
            // As the gateway words a thread asked for in no form, the
            // replies' count its own line behind the quote.
            json!({ "messages": format!(
                "=== THREAD PARENT MESSAGE ===\nFrom: Someone (U0OTHER001)\nTime: today\n\
                 Message TS: {THREAD}\n\
                 > a review, please: https://code.example.com/example/shop/pull/12\n\
                 > Thread: 2 replies (latest: today)\n\n\
                 === THREAD REPLIES (1 of 2 replies) ===\n"
            ) })
            .to_string()
        },
        "<4>the gateway gave a thread's first message in no JSON of Slack's",
    );
}

#[test]
fn a_thread_the_gateway_refuses_as_json_gives_no_first_message() {
    reaches_everything(
        |tool, asked, now| {
            if tool != "slack_read_thread" {
                return beside(tool, asked, now);
            }
            format!("{FAILS}format json needs a user-token Slack connection")
        },
        "<4>the gateway's slack_read_thread said nothing: ",
    );
}
