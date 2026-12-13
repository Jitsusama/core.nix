//! A plain file at an ask's path that isn't read as an ask: one past
//! the most an ask may hold, and one the daemon may not open.
//!
//! A yes reads its ask's file twice, once with the asks held, and what
//! bounds that reading is that no more of a file is read than an ask
//! may be. No case held the bound (a council, 2026-12-13).
//!
//! A file that can't be opened isn't shown to hold another ask than
//! the one a line showed, so its yes is answered as a yes that
//! failed, where a file written over with what no line showed is
//! answered as refused unseen.

use std::os::unix::fs::PermissionsExt;

use serde_json::Value;

use super::Stood;

/// The most bytes an ask's file may hold, as the engine has it.
const MOST: usize = 64 * 1024;

/// What an asker is told of a file past that.
const TOO_BIG: &str = "not an ask: its file is too big";

/// An ask's `words` with blanks after them, `bytes` long in all,
/// which read as the same ask.
fn padded(words: &str, bytes: usize) -> String {
    format!("{words}{}", " ".repeat(bytes - words.len()))
}

impl Stood {
    /// What the asker of the ask `id` was answered: its state and why.
    fn told_asker(&self, id: &str) -> (Option<String>, Option<String>) {
        let answer = self.folder.join("asks").join(format!("{id}.answer.json"));
        let answered = std::fs::read_to_string(answer).unwrap_or_default();
        let written: Value = serde_json::from_str(&answered).unwrap_or_default();
        let said = |field: &str| written[field].as_str().map(str::to_owned);
        (said("state"), said("why"))
    }
}

#[test]
fn a_file_of_the_most_bytes_an_ask_may_hold_is_drawn_and_one_more_is_none() {
    let stood = Stood::with_an_ask("sized");
    let (most, past) = ("5a".repeat(16), "5b".repeat(16));
    std::fs::write(stood.file_of(&most), padded(&stood.said_under(&most), MOST))
        .expect("an ask of the most bytes is put up");
    std::fs::write(
        stood.file_of(&past),
        padded(&stood.said_under(&past), MOST + 1),
    )
    .expect("an ask of one byte more is put up");
    stood.engine.look();
    let (rows, _) = stood.engine.rows();
    let drawn = |id: &str| rows.iter().any(|row| row["thing"] == format!("ask:{id}"));
    assert!(
        drawn(&most),
        "an ask of the most bytes a file may hold isn't drawn: {:?}",
        stood.told_asker(&most)
    );
    assert!(
        !drawn(&past),
        "an ask one byte past the most a file may hold is drawn"
    );
    assert_eq!(
        stood.told_asker(&past),
        (Some("refused".to_owned()), Some(TOO_BIG.to_owned())),
        "the asker of a file one byte past the most isn't told it was refused, and why"
    );
}

#[test]
fn a_yes_whose_ask_was_written_over_past_the_most_bytes_ends_it_refused() {
    // The reading made with the asks held is bounded as the first is.
    let stood = Stood::with_an_ask("sized-read");
    let (file, words) = (stood.file(), stood.said_under(&stood.id));
    *stood
        .once_read
        .lock()
        .expect("what happens once the ask is read is held by a thread that failed") =
        Some(Box::new(move || {
            std::fs::write(&file, padded(&words, MOST + 1)).expect("the ask is written over");
        }));
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes whose ask was written over past the most bytes once it was read: {answer}"
    );
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["error"]["code"], "refused",
        "the next yes to an ask written over past the most bytes: {answer}"
    );
    assert_eq!(
        stood.told_asker(&stood.id),
        (Some("refused".to_owned()), Some(TOO_BIG.to_owned())),
        "the asker of an ask written over past the most bytes isn't told it was refused, and why"
    );
}

#[test]
fn a_yes_to_an_ask_whose_file_cant_be_opened_is_answered_as_one_that_failed() {
    // Answered refused, its session was told he saw nothing of an ask
    // he had said yes to: the file isn't shown to be another's.
    let stood = Stood::with_an_ask("unopened");
    let yes = stood.yes();
    std::fs::set_permissions(stood.file(), std::fs::Permissions::from_mode(0o000))
        .expect("the ask's file is shut to its owner");
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "refused",
        "a yes to an ask whose file can't be opened: {answer}"
    );
    stood.waits_no_more();
    let (state, why) = stood.told_asker(&stood.id);
    assert_eq!(
        state.as_deref(),
        Some("failed"),
        "the asker of an ask whose file couldn't be opened at its yes is told other than \
         that it failed: {why:?}"
    );
}
