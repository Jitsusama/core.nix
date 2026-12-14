//! A make's line may say what its machine is called, a name a person
//! can say: kept with the make and read back from the book, left out
//! alone where it is no such name, and no other key is taken.

use std::time::Duration;

use serde_json::json;

use super::{offer_of, provider};
use crate::made::{Book, make};

/// What a program makes whose one line says `more` after where its
/// machine is, its name and its end, or why nothing is taken as made.
async fn made_saying(more: &str) -> Result<serde_json::Value, String> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let line = format!(
        r#"{{"place": "sbx-1", "machine": "lent-1", "until": "2099-10-31T20:00:00Z"{more}}}"#
    );
    let program = provider(dir.path(), &format!("printf '%s\\n' '{line}'"));
    let made = make(&offer_of(program), Duration::from_secs(60), "person").await?;
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    book.made(&made).expect("its making is kept");
    let kept = book.standing().expect("the book reads").made;
    assert_eq!(kept, vec![made.clone()], "the book reads back what it kept");
    Ok(serde_json::to_value(made).expect("a make's line"))
}

// The name a make gives its machine is kept with the make and read
// back from the book as it was said.
#[tokio::test]
async fn a_make_that_says_what_its_machine_is_called_keeps_the_name() {
    let made = made_saying(r#", "called": "the first cloud machine""#).await;

    let made = made.expect("a line that says a name is what it made");
    assert_eq!(made["called"], "the first cloud machine");
}

// A machine is made by the time its line is read, so a name that is
// none leaves the make standing with no name, and the log is told
// which machine's.
#[tokio::test]
async fn a_make_that_calls_its_machine_no_name_is_kept_with_none_and_said_by_machine() {
    let long = "n".repeat(65);
    for (unread, why) in [
        (json!(7), "it is no text"),
        (json!(long), "it is empty or longer than 64 characters"),
    ] {
        let made = made_saying(&format!(r#", "called": {unread}"#)).await;

        let made = made.expect("the machine is made, whatever it is called");
        assert!(made.get("called").is_none(), "{unread} is no name: {made}");
        let told = crate::lines::said_holding("made lent-1 and called it");
        let wanted = format!(
            "made lent-1 and called it what is left out, since {why}: the machine is kept \
             as made, with no name a person can say"
        );
        assert!(
            told.iter().any(|line| line.ends_with(&wanted)),
            "the log is told whose name is left out and why, in a line whole: {told:?}"
        );
    }
}
