//! How what a lender hands a machine it made is read off the wire:
//! its lend is the object its lender wrote, whatever name it is
//! keyed by. And the lines a lend is asked and answered by, which a
//! `lend serve` of one build and a node of another say to each
//! other, held to their letters.

use serde_json::json;

use super::{Hands, Lend, Lent};
use crate::wire::Request;

/// What is handed, as its lender writes it, the lend a map of `name`
/// to the text of a lend that names tern.
fn handed(name: &str) -> (String, serde_json::Value) {
    let lend = json!({ name: json!({"vms": ["tern"], "budgets": {}}).to_string() });
    (json!({"lend": lend, "key": "a key"}).to_string(), lend)
}

// The library's own reader of a word takes a map of the one name it
// keeps to itself as the text under that name, read again. A lend so
// handed is the map its lender wrote, as it is under any other name,
// and never the lend its text spells.
#[test]
fn a_lend_handed_as_text_under_the_librarys_own_name_is_the_map_it_is() {
    let (said, lend) = handed("any other name");
    let plain: Hands = serde_json::from_str(&said).expect("what is handed reads");
    assert_eq!(
        plain.lend, lend,
        "a map of any other name is read as that map, so the case judges"
    );

    let (said, lend) = handed("$serde_json::private::RawValue");
    let hidden: Hands = serde_json::from_str(&said).expect("what is handed reads");
    assert_eq!(
        hidden.lend, lend,
        "wanted the map as it was handed, and not the lend its text spells"
    );
}

/// What a `lend serve` writes a node to borrow a model call for the
/// lender's default budget, letter for letter.
const ASKED: &str = "{\"Lend\":{\"budget\":null,\"method\":\"POST\",\
                     \"path\":\"/apis/anthropic/v1/messages\",\
                     \"headers\":[[\"content-type\",\"application/json\"]],\"body\":\"e30=\"}}";

/// The lend [`ASKED`] asks, counted against `budget`.
fn asked(budget: Option<&str>) -> Lend {
    Lend {
        budget: budget.map(str::to_owned),
        method: "POST".to_owned(),
        path: "/apis/anthropic/v1/messages".to_owned(),
        headers: vec![("content-type".to_owned(), "application/json".to_owned())],
        body: "e30=".to_owned(),
    }
}

// A machine's `lend serve` is the one its image was built with and
// its node may be a newer build, or an older one, so the line one
// writes is read by a build that is not its own. A key of the ask
// renamed, reshaped or added as one a line must hold reads here as
// no lend, or writes another line than this.
#[test]
fn a_lend_asked_of_a_node_is_the_line_another_builds_lend_serve_writes() {
    let read = serde_json::from_str::<Request>(ASKED);
    assert_eq!(
        read.map_err(|error| error.to_string()),
        Ok(Request::Lend(asked(None))),
        "wanted the line read as the lend it asks"
    );
    let written = serde_json::to_string(&Request::Lend(asked(None)));
    assert_eq!(
        written.map_err(|error| error.to_string()),
        Ok(ASKED.to_owned()),
        "wanted the lend written as that line, letter for letter"
    );

    let named = ASKED.replace("\"budget\":null", "\"budget\":\"spare\"");
    let read = serde_json::from_str::<Request>(&named);
    assert_eq!(
        read.map_err(|error| error.to_string()),
        Ok(Request::Lend(asked(Some("spare")))),
        "wanted a budget named read as that budget"
    );
}

// Each piece of a lend's answer is a line of its own that the other
// build's `lend serve` reads, so each is held to its letters both
// ways: a piece renamed or reshaped writes another line, and a line
// as it stands reads as another piece or as none.
#[test]
fn each_piece_a_lend_answers_is_the_line_another_builds_lend_serve_reads() {
    let event = ("content-type".to_owned(), "text/event-stream".to_owned());
    let pieces = [
        (
            Lent::Head {
                status: 200,
                headers: vec![event],
            },
            "{\"Head\":{\"status\":200,\"headers\":[[\"content-type\",\"text/event-stream\"]]}}",
        ),
        (Lent::Body("e30=".to_owned()), "{\"Body\":\"e30=\"}"),
        (Lent::Done, "\"Done\""),
        (
            Lent::Refused {
                status: 429,
                why: "past the day's count".to_owned(),
            },
            "{\"Refused\":{\"status\":429,\"why\":\"past the day's count\"}}",
        ),
    ];
    for (piece, line) in pieces {
        let written = serde_json::to_string(&piece);
        assert_eq!(
            written.map_err(|error| error.to_string()),
            Ok(line.to_owned()),
            "wanted {piece:?} written as its line, letter for letter"
        );
        let read = serde_json::from_str::<Lent>(line);
        assert_eq!(
            read.map_err(|error| error.to_string()),
            Ok(piece),
            "wanted {line} read as the piece it is"
        );
    }
}
