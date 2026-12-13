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
//! whose fault it is, and where one alone of a yes's two readings
//! couldn't be made, of which that was.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use secret_asks::ask::WAITS_MS;
use serde_json::Value;

use super::Stood;

/// The most bytes an ask's file may hold, as the engine has it.
const MOST: usize = 64 * 1024;

/// What an asker is told of a file past that.
const TOO_BIG: &str = "not an ask: its file is too big";

/// What a yes is told where its ask's file can't be read.
pub(super) const UNREADABLE: &str = "its file can't be read";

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

    /// Makes the asks' folder no folder, which opening any file in
    /// it fails for in words of its own, a fault no ask lays on its
    /// own file. Answers what puts the folder back.
    fn no_folder(&self) -> impl FnOnce() + Send + 'static {
        let asks = self.folder.join("asks");
        taken_away(&asks);
        move || put_back(&asks)
    }

    /// Has the asks' folder made no folder once the next yes has
    /// read its ask, and answers what puts it back.
    fn no_folder_once_read(&self) -> impl FnOnce() {
        let asks = self.folder.join("asks");
        let stands = asks.clone();
        self.once_read(move || taken_away(&stands));
        move || put_back(&asks)
    }
}

/// Where the folder at `asks` is kept while a file stands in its
/// place.
fn kept(asks: &Path) -> PathBuf {
    asks.with_extension("away")
}

/// Puts a file where the folder at `asks` stood.
fn taken_away(asks: &Path) {
    std::fs::rename(asks, kept(asks)).expect("the asks' folder is moved away");
    std::fs::write(asks, "no folder").expect("a file stands where the folder did");
}

/// Puts the folder at `asks` back where a file stood for it.
fn put_back(asks: &Path) {
    std::fs::remove_file(asks).expect("the file where the folder stood is taken away");
    std::fs::rename(kept(asks), asks).expect("the asks' folder is put back");
}

/// The system's words for a file whose folder is no folder.
fn no_folder_said() -> String {
    std::io::Error::from_raw_os_error(libc::ENOTDIR).to_string()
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
    // the machine's, and the journal is warned of it.
    let stood = Stood::with_an_ask("unopened-fault");
    let yes = stood.yes();
    let back = stood.no_folder();
    let answer = stood.engine.release(&yes);
    back();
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
            no_folder_said()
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
fn a_yes_whose_asks_folder_is_shut_warns_the_journal_of_a_fault_no_ask_laid_on_itself() {
    // A right refused says nothing of where: told by its number
    // alone, the asks' folder shut to the daemon refused every yes
    // at notice, as each ask's own doing, where the machine's day
    // doesn't read (a council, 2026-12-13).
    let stood = Stood::with_an_ask("folder-shut");
    let yes = stood.yes();
    let asks = stood.folder.join("asks");
    let takes = |mode: u32| {
        std::fs::set_permissions(&asks, std::fs::Permissions::from_mode(mode))
            .expect("the asks' folder takes its mode");
    };
    takes(0o000);
    let opened = std::fs::File::open(stood.file());
    let answer = stood.engine.release(&yes);
    takes(0o700);
    let why = opened
        .expect_err(
            "a file in a folder of mode 000 opens here, so this case proves nothing: run it \
             as an account that may not read every file, with its temporary folder on a \
             filesystem that holds modes",
        )
        .to_string();
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes to an ask whose folder is shut: {answer}"
    );
    assert_eq!(
        stood.told_of_file(),
        [format!(
            "<4>secret-asks: {}'s file can't be read at a yes: {why}",
            stood.id
        )],
        "what the journal is warned of an ask's file in a folder shut to the daemon"
    );
}

#[test]
fn a_yes_whose_asks_file_opens_once_it_was_read_is_told_it_cant_be_read_and_of_no_change() {
    // A fault that clears between a yes's two readings leaves them
    // unlike, and nothing was written. Told the ask changed, he
    // looked for a difference nobody made and the day's readings
    // counted one; the journal held that the file had changed, and
    // then that it could now be read, whatever the second reading
    // found (three councils, 2026-12-13). The yes is answered as
    // one to a file that can't be read, which is true of it as it
    // began, and the next reads the file whole.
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
        (
            answer["error"]["code"].as_str(),
            answer["error"]["message"].as_str()
        ),
        (Some("failed"), Some(UNREADABLE)),
        "a yes whose ask's file opened once it was read: {answer}"
    );
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask whose file opened once a yes had read it"
    );
    let told = stood.read_nothing();
    assert!(
        !told.contains("ASK_OUTCOME=changed"),
        "the day's readings count a change where a file only opened between a yes's two \
         readings: {told}"
    );
    assert_eq!(
        stood.told_of_file(),
        [format!(
            "<5>secret-asks: {}'s file couldn't be read as a yes began: {why}",
            stood.id
        )],
        "what the journal is told of a file that opened between a yes's two readings"
    );
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["releasing"], true,
        "the next yes to an ask whose file opened once a yes had read it: {answer}"
    );
}

#[test]
fn a_fault_of_the_machines_that_clears_between_a_yess_two_readings_is_warned_of_as_it_was() {
    // The order that line is written for, which no case laid: laid
    // by an asker's mode alone, the line passed said at notice
    // whatever the fault was (a council, 2026-12-13).
    let stood = Stood::with_an_ask("fault-clears");
    let yes = stood.yes();
    stood.once_read(stood.no_folder());
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes whose ask's folder was no folder as it began: {answer}"
    );
    assert_eq!(
        stood.told_of_file(),
        [format!(
            "<4>secret-asks: {}'s file couldn't be read as a yes began: {}",
            stood.id,
            no_folder_said()
        )],
        "what the journal is warned of a fault of the machine's that cleared between a yes's \
         two readings"
    );
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(
        answer["releasing"], true,
        "the next yes to an ask whose folder stands again: {answer}"
    );
}

#[test]
fn two_unlike_faults_at_a_yess_two_readings_are_each_told_at_its_own_level() {
    // The second alone was told, so a fault of the machine's at the
    // first, as no descriptor left, was written nowhere where the
    // file was also shut by its asker (a council, 2026-12-13).
    let stood = Stood::with_an_ask("two-faults");
    let yes = stood.yes();
    let why = stood.shut();
    stood.once_read(stood.no_folder());
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes whose two readings failed for unlike faults: {answer}"
    );
    assert_eq!(
        stood.told_of_file(),
        [
            format!(
                "<4>secret-asks: {}'s file couldn't be read as a yes began: {}",
                stood.id,
                no_folder_said()
            ),
            format!(
                "<5>secret-asks: {}'s file can't be read at a yes: {why}",
                stood.id
            )
        ],
        "what the journal is told of a yes's two readings that failed for unlike faults"
    );
}

#[test]
fn a_file_its_asker_shut_and_a_fault_of_the_machines_after_are_each_told_at_its_own_level() {
    // The other order of two unlike faults, which no case laid: the
    // asker's as the yes begins, the machine's with the asks held
    // (a council, 2026-12-13).
    let stood = Stood::with_an_ask("faults-turned");
    let yes = stood.yes();
    let why = stood.shut();
    let back = stood.no_folder_once_read();
    let answer = stood.engine.release(&yes);
    back();
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes whose ask's file was shut as it began and its folder no folder after: {answer}"
    );
    assert_eq!(
        stood.told_of_file(),
        [
            format!(
                "<5>secret-asks: {}'s file couldn't be read as a yes began: {why}",
                stood.id
            ),
            format!(
                "<4>secret-asks: {}'s file can't be read at a yes: {}",
                stood.id,
                no_folder_said()
            )
        ],
        "what the journal is told of a file its asker shut and a fault of the machine's after"
    );
}

#[test]
fn a_file_its_asker_shut_and_its_folder_shut_after_are_told_in_like_words_at_unlike_levels() {
    // Both readings fail for want of a right, and whose doing each
    // is tells them apart: the file's own mode as the yes begins,
    // the asks' folder shut to the daemon with the asks held. It is
    // the one order where two readings differ by that alone, and no
    // case laid it (a council, 2026-12-13).
    let stood = Stood::with_an_ask("shut-then-folder");
    let yes = stood.yes();
    let why = stood.shut();
    let asks = stood.folder.join("asks");
    let takes = move |mode: u32| {
        std::fs::set_permissions(&asks, std::fs::Permissions::from_mode(mode))
            .expect("the asks' folder takes its mode");
    };
    let shuts = takes.clone();
    stood.once_read(move || shuts(0o000));
    let answer = stood.engine.release(&yes);
    takes(0o700);
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes whose ask's file was shut as it began and its folder shut after: {answer}"
    );
    assert_eq!(
        stood.told_of_file(),
        [
            format!(
                "<5>secret-asks: {}'s file couldn't be read as a yes began: {why}",
                stood.id
            ),
            format!(
                "<4>secret-asks: {}'s file can't be read at a yes: {why}",
                stood.id
            )
        ],
        "what the journal is told of a file its asker shut and a folder shut after it"
    );
}

#[test]
fn a_file_gone_or_no_file_as_a_yes_began_and_shut_by_its_second_reading_ends_nothing() {
    // The order its sibling below lays, turned: no file a yes could
    // read as it begins, and a shut one with the asks held. No case
    // laid it (a council, 2026-12-13). The journal is told of the
    // second reading alone, in words that don't say the first read.
    for (name, linked) in [("gone-shut", false), ("linked-shut", true)] {
        let stood = Stood::with_an_ask(name);
        let yes = stood.yes();
        let file = stood.file();
        let words = std::fs::read_to_string(&file).expect("the ask reads");
        std::fs::remove_file(&file).expect("the ask's file is taken away");
        if linked {
            std::os::unix::fs::symlink("nowhere", &file)
                .expect("a link is put where the ask's file stood");
        }
        stood.once_read(move || {
            if linked {
                std::fs::remove_file(&file).expect("the link is taken away");
            }
            std::fs::write(&file, words).expect("the ask is written again");
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000))
                .expect("the ask's file is shut");
        });
        while stood.heard.try_recv().is_ok() {}
        let answer = stood.engine.release(&yes);
        assert_eq!(
            (
                answer["error"]["code"].as_str(),
                answer["error"]["message"].as_str()
            ),
            (Some("failed"), Some(UNREADABLE)),
            "a yes whose ask's file was no file as it began and shut after ({name}), by an \
             account a file's mode binds: {answer}"
        );
        // Inside its wait the ask owes the tidy nothing.
        assert!(
            stood.heard.try_recv().is_err(),
            "a yes inside its ask's wait that ended nothing woke the daemon ({name})"
        );
        let row = stood.row();
        assert_eq!(
            (row["state"].as_str(), stood.answered().as_str()),
            (Some("waiting"), ""),
            "the row's state and the answer written after such a yes ({name}): {row}"
        );
        assert_eq!(
            stood.told_of_file(),
            [format!(
                "<5>secret-asks: {}'s file can't be read at a yes, and wasn't shut as the yes \
                 began: {}",
                stood.id,
                std::io::Error::from_raw_os_error(libc::EACCES)
            )],
            "what the journal is told of a file no file as a yes began and shut after ({name})"
        );
        stood.read_nothing();
    }
}

#[test]
fn a_file_shut_as_a_yes_began_and_gone_or_no_file_by_its_second_reading_isnt_said_to_open() {
    // The journal was told such a file could now be read: of one
    // taken away, and of a link put where it stood (a council,
    // 2026-12-13).
    for (name, linked) in [("shut-gone", false), ("shut-linked", true)] {
        let stood = Stood::with_an_ask(name);
        let yes = stood.yes();
        let why = stood.shut();
        let file = stood.file();
        stood.once_read(move || {
            std::fs::remove_file(&file).expect("the ask's file is taken away");
            if linked {
                std::os::unix::fs::symlink("nowhere", &file)
                    .expect("a link is put where the ask's file stood");
            }
        });
        let answer = stood.engine.release(&yes);
        assert_eq!(
            answer["error"]["message"].as_str(),
            Some(UNREADABLE),
            "a yes whose ask's file was shut as it began and no file after ({name}): {answer}"
        );
        assert_eq!(
            stood.told_of_file(),
            [format!(
                "<5>secret-asks: {}'s file couldn't be read as a yes began: {why}",
                stood.id
            )],
            "what the journal is told of a file shut as a yes began and no file after ({name})"
        );
        stood.read_nothing();
    }
}

#[test]
fn a_yes_at_a_locked_screen_whose_two_readings_differ_by_a_shut_file_is_told_it_is_locked() {
    // No yes is weighed at a locked screen. A file that opened
    // between the two readings was written to the journal before
    // the lock was asked of, by a key nobody at the desk pressed,
    // and no case laid a file shut between them there (a council,
    // 2026-12-13).
    for (name, opens) in [("locked-opens", true), ("locked-shuts", false)] {
        let stood = Stood::with_an_ask(name);
        let yes = stood.yes();
        if opens {
            stood.shut();
        }
        let file = stood.file();
        let mode = if opens { 0o600 } else { 0o000 };
        stood.once_read(move || {
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode))
                .expect("the ask's file takes its mode");
        });
        stood.locked.store(true, Ordering::SeqCst);
        let answer = stood.engine.release(&yes);
        assert_eq!(
            answer["error"]["said"].as_str(),
            Some(stood.words.fill("locked", &[]).as_str()),
            "a yes at a locked screen whose two readings differ by a shut file ({name}): {answer}"
        );
        let told = stood.read_nothing();
        assert!(
            told.contains("ASK_OUTCOME=locked\n"),
            "the journal isn't told such a yes met a locked screen ({name}): {told}"
        );
        assert_eq!(
            stood.told_of_file(),
            Vec::<String>::new(),
            "the journal is told of an ask's file at a yes that met a locked screen ({name})"
        );
    }
}

#[test]
fn a_yes_past_an_asks_ten_minutes_whose_file_opens_once_read_ends_nothing_and_wakes_the_tidy() {
    // That a yes whose two readings differ by a shut file ends
    // nothing past the ask's wait was held for one of its two
    // orders, a file shut once read. Laid here: shut as the yes
    // begins and open after. The yes wakes the daemon, whose tidy
    // ends the ask (a council, 2026-12-13).
    let stood = Stood::with_an_ask("opens-late");
    let yes = stood.yes();
    let past = stood.past_its_wait();
    let why = stood.shut();
    stood.now.store(past, Ordering::SeqCst);
    let file = stood.file();
    stood.once_read(move || {
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))
            .expect("the ask's file opens again");
    });
    while stood.heard.try_recv().is_ok() {}
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes past its ask's ten minutes whose file opened once it was read: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        (row["state"].as_str(), stood.answered().as_str()),
        (Some("waiting"), ""),
        "the row's state and the answer written after such a yes: {row}"
    );
    assert!(
        stood.heard.try_recv().is_ok(),
        "a yes past its ask's ten minutes that ended nothing didn't wake the daemon to tidy"
    );
    assert_eq!(
        stood.told_of_file(),
        [format!(
            "<5>secret-asks: {}'s file couldn't be read as a yes began: {why}",
            stood.id
        )],
        "what the journal is told of a file that opened once a yes past the wait had read it"
    );
    stood.engine.tidy();
    assert_eq!(
        (
            stood.told_asker(&stood.id).0.as_deref(),
            stood.file().exists()
        ),
        (Some("ended"), false),
        "what the tidy answered the asker of such an ask, and whether its file still stands"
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
