//! A plain file at an ask's path that isn't read as an ask: one past
//! the most an ask may hold, and one the daemon may not open.
//!
//! A yes reads its ask's file twice, once with the asks held, and what
//! bounds that reading is that no more of a file is read than an ask
//! may be. No case held the bound (a council, 2026-12-13).
//!
//! A file that can't be opened says nothing of what it holds, so a
//! yes that finds one ends nothing: its asker chooses whether its
//! file opens, and answered either way it was told what the engine
//! couldn't know, that he had said yes to the ask a line showed or
//! that he saw nothing of it. A fault of the machine's that kept the
//! file from opening ended the ask for good too (a council,
//! 2026-12-13).

use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::Ordering;

use secret_asks::ask::WAITS_MS;
use serde_json::Value;

use super::Stood;

/// The most bytes an ask's file may hold, as the engine has it.
const MOST: usize = 64 * 1024;

/// What an asker is told of a file past that.
const TOO_BIG: &str = "not an ask: its file is too big";

/// What a yes is told where its ask's file can't be read.
const UNREADABLE: &str = "its file can't be read";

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

    /// Gives the ask's file `mode`.
    pub(super) fn takes_mode(&self, mode: u32) {
        std::fs::set_permissions(self.file(), std::fs::Permissions::from_mode(mode))
            .expect("the ask's file takes its mode");
    }

    /// Shuts the ask's file to every account a mode binds, and
    /// answers the system's words for why it then can't be opened.
    /// Whoever may read every file reads this one too, and a yes
    /// would then run the ask under words about something else, so
    /// the case ends here for such an account.
    pub(super) fn shut(&self) -> String {
        self.takes_mode(0o000);
        std::fs::File::open(self.file())
            .expect_err(
                "a file of mode 000 opens for whoever runs this case, which needs an account \
                 that a file's mode binds",
            )
            .to_string()
    }

    /// Each line the journal was told of a file that couldn't be
    /// read at a yes.
    fn told_unread(&self) -> Vec<String> {
        self.told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .iter()
            .filter(|line| line.contains("can't be read at a yes"))
            .cloned()
            .collect()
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
fn a_yes_to_an_ask_whose_file_cant_be_opened_ends_nothing_and_a_later_yes_runs_it() {
    let stood = Stood::with_an_ask("unopened");
    let yes = stood.yes();
    let why = stood.shut();
    let answer = stood.engine.release(&yes);
    // His row says the fixed words, and never the system's, which
    // are the journal's alone: no case held either (a council,
    // 2026-12-13).
    assert_eq!(
        (
            answer["error"]["code"].as_str(),
            answer["error"]["message"].as_str(),
            answer["error"]["said"].as_str()
        ),
        (
            Some("failed"),
            Some(UNREADABLE),
            Some(stood.words.fill("failed", &[("why", UNREADABLE)]).as_str())
        ),
        "a yes to an ask whose file can't be opened: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "an ask whose file couldn't be opened at a yes doesn't wait on: {row}"
    );
    stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask whose file couldn't be opened at a yes"
    );
    assert_eq!(
        stood.told_unread(),
        [format!(
            "<4>secret-asks: {}'s file can't be read at a yes: {why}",
            stood.id
        )],
        "what the journal is warned of an ask's file that couldn't be read at a yes"
    );
    // The ask stood all the while, so a yes once its file opens
    // again is a yes to it.
    stood.takes_mode(0o600);
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["releasing"], true,
        "a yes to the ask once its file opens again: {answer}"
    );
    let written = stood.released();
    assert_eq!(
        written["state"], "ran",
        "the ask whose file opens again didn't run on its yes: {written}"
    );
}

#[test]
fn a_yes_past_its_ten_minutes_to_an_ask_whose_file_cant_be_opened_ends_it_unanswered() {
    // An ask nobody can read ends at its ten minutes, and at a yes
    // only the order release asks in holds that: the daemon's own
    // wait to tidy runs on a clock that stands still while the lid is
    // shut, so past it the yes is what ends a stale ask. No case held
    // the order (a council, 2026-12-13).
    let stood = Stood::with_an_ask("unopened-late");
    let yes = stood.yes();
    let said: Value =
        serde_json::from_str(&std::fs::read_to_string(stood.file()).expect("the ask reads"))
            .expect("the ask is JSON");
    let asked = said["asked_ms"].as_i64().expect("the ask says when");
    stood.shut();
    stood.now.store(asked + WAITS_MS + 1, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("ended", &[]).as_str()),
        "a yes past its ten minutes to an ask whose file can't be opened: {answer}"
    );
    stood.waits_no_more();
    stood.read_nothing();
    assert_eq!(
        stood.told_asker(&stood.id).0.as_deref(),
        Some("ended"),
        "the asker of an ask that ended with its file shut isn't told it ended"
    );
    assert!(
        !stood.file().exists(),
        "an ask that ended with its file shut still stands in the folder"
    );
    assert_eq!(
        stood.told_unread(),
        Vec::<String>::new(),
        "the journal is warned of a file unread at a yes that came past the ask's ten minutes"
    );
}

#[test]
fn a_yes_at_a_locked_screen_to_an_ask_whose_file_cant_be_opened_is_told_it_is_locked() {
    // No yes is weighed at a locked screen, a file that can't be
    // read among what isn't: warned of there, a key nobody at the
    // desk pressed wrote the journal a fault.
    let stood = Stood::with_an_ask("unopened-locked");
    let yes = stood.yes();
    stood.shut();
    stood.locked.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("locked", &[]).as_str()),
        "a yes at a locked screen to an ask whose file can't be opened: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "an ask whose file is shut doesn't wait on past a yes at a locked screen: {row}"
    );
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written at a locked screen for an ask whose file is shut"
    );
    assert_eq!(
        stood.told_unread(),
        Vec::<String>::new(),
        "the journal is warned of a file unread at a yes that met a locked screen"
    );
}
