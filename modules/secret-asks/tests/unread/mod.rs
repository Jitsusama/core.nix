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
//! 2026-12-13). The journal is told of such a file at the level of
//! whose fault it is, and by how it stands with the asks held where
//! a yes's two readings of it differ.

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

    /// Each line the journal was told that holds `words`.
    fn told_holding(&self, words: &str) -> Vec<String> {
        self.told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .iter()
            .filter(|line| line.contains(words))
            .cloned()
            .collect()
    }

    /// Each line the journal was told of a file that couldn't be
    /// read at a yes.
    fn told_unread(&self) -> Vec<String> {
        self.told_holding("can't be read at a yes")
    }

    /// A moment past the ask's ten minutes, read from its file.
    fn past_its_wait(&self) -> i64 {
        let said: Value =
            serde_json::from_str(&std::fs::read_to_string(self.file()).expect("the ask reads"))
                .expect("the ask is JSON");
        said["asked_ms"].as_i64().expect("the ask says when") + WAITS_MS + 1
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
    stood.once_read(move || {
        std::fs::write(&file, padded(&words, MOST + 1)).expect("the ask is written over");
    });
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
    assert!(
        !answer.to_string().contains(&why) && !row.to_string().contains(&why),
        "the system's words for a file that couldn't be opened reached the yes's answer or \
         his row: {answer} {row}"
    );
    stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask whose file couldn't be opened at a yes"
    );
    // A mode that shuts its file is its asker's to lay at each yes,
    // so it is said at notice: at warning it counted against the
    // machine's day as often as its asker chose (a council,
    // 2026-12-13).
    assert_eq!(
        stood.told_unread(),
        [format!(
            "<5>secret-asks: {}'s file can't be read at a yes: {why}",
            stood.id
        )],
        "what the journal is told of an ask's file its asker shut, at a yes"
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
fn a_yes_to_an_ask_whose_file_a_fault_of_the_machines_keeps_shut_warns_the_journal() {
    // A fault no asker lays on its own file by a mode or a lease is
    // the machine's, and the journal is warned of it. The asks'
    // folder is made no folder here, which opening any file in it
    // fails for in words of its own.
    let stood = Stood::with_an_ask("unopened-fault");
    let yes = stood.yes();
    let (asks, away) = (stood.folder.join("asks"), stood.folder.join("asks.away"));
    std::fs::rename(&asks, &away).expect("the asks' folder is moved away");
    std::fs::write(&asks, "no folder").expect("a file stands where the folder did");
    let answer = stood.engine.release(&yes);
    std::fs::remove_file(&asks).expect("the file where the folder stood is taken away");
    std::fs::rename(&away, &asks).expect("the asks' folder is put back");
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes to an ask whose folder is no folder: {answer}"
    );
    assert_eq!(
        stood.told_unread(),
        [format!(
            "<4>secret-asks: {}'s file can't be read at a yes: {}",
            stood.id,
            std::io::Error::from_raw_os_error(libc::ENOTDIR)
        )],
        "what the journal is warned of an ask's file a fault of the machine's kept shut"
    );
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["releasing"], true,
        "a yes to the ask once its folder stands again: {answer}"
    );
}

#[test]
fn a_yes_whose_asks_file_opens_once_it_was_read_is_told_it_changed_and_what_kept_it_shut() {
    // A fault that clears between a yes's two readings leaves them
    // unlike, and the yes is told the ask changed, which has him
    // read it again: the next yes reads it whole. The journal was
    // told the file had changed, though nobody wrote it, and what
    // kept it shut was written nowhere (two councils, 2026-12-13).
    let stood = Stood::with_an_ask("unopened-opens");
    let yes = stood.yes();
    let why = stood.shut();
    let file = stood.file();
    stood.once_read(move || {
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))
            .expect("the ask's file opens again");
    });
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes whose ask's file opened once it was read: {answer}"
    );
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask whose file opened once a yes had read it"
    );
    stood.read_nothing();
    assert_eq!(
        (
            stood.told_holding("as a yes"),
            stood.told_unread(),
            stood.told_holding("changed as a yes read it")
        ),
        (
            vec![format!(
                "<5>secret-asks: {}'s file couldn't be read as a yes began, and can now: {why}",
                stood.id
            )],
            Vec::new(),
            Vec::new()
        ),
        "what the journal is told of a file that opened between a yes's two readings"
    );
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["releasing"], true,
        "the next yes to an ask whose file opened once a yes had read it: {answer}"
    );
}

#[test]
fn an_ask_whose_file_cant_be_opened_is_ended_at_its_ten_minutes_by_the_tidy() {
    // Nobody presses yes: the daemon's own tidy ends the ask by what
    // it holds, opening no file, and its answer's writing takes the
    // shut file away. A tidy that came to read the file as a yes
    // does, and passed over one it couldn't open, left such an ask
    // waiting for ever (a council, 2026-12-13).
    let stood = Stood::with_an_ask("unopened-tidied");
    let past = stood.past_its_wait();
    stood.shut();
    stood.now.store(past, Ordering::SeqCst);
    stood.engine.tidy();
    stood.waits_no_more();
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=expired\n"),
        "the journal isn't told an ask the tidy ended with its file shut ran out: {told}"
    );
    assert_eq!(
        stood.told_asker(&stood.id),
        (
            Some("ended".to_owned()),
            Some("ended unanswered".to_owned())
        ),
        "what the asker of an ask the tidy ended with its file shut is told"
    );
    assert!(
        !stood.file().exists(),
        "an ask the tidy ended with its file shut still stands in the folder"
    );
    assert_eq!(
        stood.told_unread(),
        Vec::<String>::new(),
        "the journal is told of a file unread at a yes where the tidy ended its ask"
    );
}

#[test]
fn a_yes_past_its_ten_minutes_to_an_ask_whose_file_cant_be_opened_ends_it_unanswered() {
    // An ask nobody can read ends at its ten minutes, and at a yes
    // only the order release asks in holds that: the daemon's own
    // wait to tidy runs on a clock that stands still while the lid is
    // shut, so past it the yes is what ends a stale ask. No case held
    // the order (a council, 2026-12-13). The ten minutes outrank the
    // file: it is taken away with the answer, unread, whatever may
    // have been written there since, as the tidy takes it.
    let stood = Stood::with_an_ask("unopened-late");
    let yes = stood.yes();
    let past = stood.past_its_wait();
    stood.shut();
    stood.now.store(past, Ordering::SeqCst);
    while stood.heard.try_recv().is_ok() {}
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("ended", &[]).as_str()),
        "a yes past its ten minutes to an ask whose file can't be opened: {answer}"
    );
    // It ends by the door any ask past its wait ends by, which
    // tells the watchers and the journal: not by words alike said
    // from a branch of a shut file's own.
    assert!(
        stood.heard.try_recv().is_ok(),
        "the watches weren't told an ask ended with its file shut"
    );
    stood.waits_no_more();
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=expired\n"),
        "the journal isn't told an ask a yes ended with its file shut ran out: {told}"
    );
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
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=locked\n"),
        "the journal isn't told a yes to an ask whose file is shut met a locked screen: {told}"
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
