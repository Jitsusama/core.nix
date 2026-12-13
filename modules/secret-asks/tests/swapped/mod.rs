//! A yes while its ask's file is changed under it. A yes's ask is read
//! before the asks are held, since its tree may be slow to read, and
//! its asker writes the folder: it can take the ask away and write
//! another under its id in that while, or write over it where it
//! stands, with a look of the folder between or none. Each case lays
//! one such order and says which ask is left held, and what came of
//! the yes.

use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use secret_asks::ask::WAITS_MS;
use serde_json::{Value, json};

use super::unread::UNREADABLE;
use super::{Stood, TURNED, WITHHELD};

/// The reason the second ask gives, where the first gave another.
const OTHER: &str = "To try another.";

impl Stood {
    /// The ask's file as it would read asking for another reason.
    fn second(&self) -> String {
        let first = std::fs::read_to_string(self.file()).expect("the ask reads");
        let second = first.replace("To try the line.", OTHER);
        assert_ne!(
            first, second,
            "the ask's file doesn't hold its why as it was written"
        );
        second
    }

    /// What puts another ask under this one's id, to be run once: the
    /// file taken away where it still stands and seen gone, then one
    /// written there that asks for another reason, and seen.
    fn swap(&self) -> impl FnOnce() + Send + 'static {
        let file = self.file();
        let second = self.second();
        let engine = Arc::clone(&self.engine);
        move || {
            match std::fs::remove_file(&file) {
                Ok(()) => {}
                // A case that lays an ask taken away has done so already.
                Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
                Err(why) => panic!("the first ask couldn't be taken away: {why}"),
            }
            engine.look();
            std::fs::write(&file, second).expect("another ask is written under its id");
            engine.look();
        }
    }

    /// Has another ask put under this one's id while the next yes reads
    /// it, as its releaser is asked whether it serves the ask read; and
    /// only then, where `turning`, the releaser turned, so the ask the
    /// yes read is the one it serves no more.
    fn swapped_meanwhile(&self, turning: bool) {
        let swap = self.swap();
        let turned = Arc::clone(&self.turned);
        *self
            .meanwhile
            .lock()
            .expect("what happens meanwhile is held by a thread that failed") =
            Some(Box::new(move || {
                swap();
                turned.store(turning, Ordering::SeqCst);
            }));
    }

    /// Has another ask put under this one's id once the next yes has
    /// read its ask, whatever that read as: a file that is no ask, and
    /// one taken away, ask nothing of the releaser.
    fn swapped_once_read(&self) {
        self.once_read(self.swap());
    }

    /// Has another ask written over this one's file once the next yes
    /// has read it, with no look of the folder between: as an asker's
    /// own program writes one, by a rename into place, which the
    /// folder's watch never sees as a file gone.
    pub(super) fn written_over_once_read(&self) {
        let file = self.file();
        let second = self.second();
        self.once_read(move || {
            std::fs::write(&file, second).expect("another ask is written over it");
        });
    }

    /// Says the yes `yes`, read from the row drawn again, is taken, and
    /// that the ask it shows ran once on it.
    fn runs_once_on(&self, yes: &Value) {
        let answer = self.engine.release(yes);
        assert_eq!(
            answer["releasing"], true,
            "a yes read from the row drawn again: {answer}"
        );
        let written = self.released();
        assert_eq!(
            (
                written["state"].as_str(),
                written["exit"].as_i64(),
                self.read.load(Ordering::SeqCst)
            ),
            (Some("ran"), Some(0), 1),
            "the ask drawn again didn't run once on its yes: {written}"
        );
    }
}

/// Says a yes `laid` so was told the ask changed and nothing came of
/// it: the ask held is the second, waiting and unanswered, and no value
/// was read. Answers what the journal was told.
fn left_the_second(stood: &Stood, answer: &Value, laid: &str) -> String {
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes {laid} wasn't told the ask changed: {answer}"
    );
    let row = stood.row();
    assert!(
        row["state"] == "waiting" && row.to_string().contains(OTHER),
        "after a yes {laid}, the row doesn't draw the ask now held, waiting: {row}"
    );
    let told = stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "after a yes {laid}, an answer was written for an ask nobody said yes to"
    );
    told
}

/// Says a yes `laid` so was told the ask changed and touched nothing:
/// the row still waits, the ask written over its file stands as
/// written, no answer is written and no value was read.
fn touched_nothing(stood: &Stood, answer: &Value, laid: &str) {
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes {laid} wasn't told the ask changed: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "after a yes {laid}, the ask's row doesn't wait: {row}"
    );
    let stands = std::fs::read_to_string(stood.file()).unwrap_or_default();
    assert!(
        stands.contains(OTHER),
        "after a yes {laid}, the ask written over doesn't stand as written: {stands:?}"
    );
    stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "after a yes {laid}, an answer was written for an ask nobody said yes to"
    );
}

/// How often the journal was told, at notice, that the drawn ask's
/// file changed as a yes read it.
fn told_it_changed_as_read(stood: &Stood) -> usize {
    let said = format!(
        "<5>secret-asks: {}'s file changed as a yes read it",
        stood.id
    );
    stood
        .told
        .lock()
        .expect("the lines told are held by a thread that failed")
        .iter()
        .filter(|line| **line == said)
        .count()
}

#[test]
fn a_yes_releases_no_ask_whose_file_was_written_over_once_it_was_read() {
    // An asker's own program writes an ask by a rename into place,
    // which no look of the folder sees as a file gone, so an ask
    // written over so is held as it was. A yes that had read the first
    // was taken: the first ran, and the answer's writing took away the
    // second's file, an ask nothing had read (a council, 2026-12-13).
    let stood = Stood::with_an_ask("over-read");
    let stale = stood.yes();
    stood.written_over_once_read();
    let answer = stood.engine.release(&stale);
    touched_nothing(&stood, &answer, "for an ask written over once it was read");
    // The reading says only that the ask changed, as a line drawn
    // before its tree moved does, so the journal is told in words what
    // this yes met (a council, 2026-12-13).
    assert_eq!(
        told_it_changed_as_read(&stood),
        1,
        "the journal isn't told once that an ask's file changed as its yes read it"
    );

    // The ask written there is what the next yes reads: held from
    // then, drawn, and released on a yes read from its row.
    let answer = stood.engine.release(&stale);
    left_the_second(
        &stood,
        &answer,
        "read from the row before its ask was written over",
    );
    assert_eq!(
        told_it_changed_as_read(&stood),
        1,
        "a yes that takes in the ask now held is said to have met a file changed as it read"
    );
    stood.runs_once_on(&stood.yes());
}

#[test]
fn a_yes_whose_asks_file_is_taken_away_once_it_was_read_is_said_to_have_met_a_change() {
    // The notice said the file was written again for each way the
    // yes's second reading differed, one taken away among them, which
    // nothing wrote (a council, 2026-12-13).
    let stood = Stood::with_an_ask("away-read");
    let yes = stood.yes();
    let file = stood.file();
    stood.once_read(move || {
        std::fs::remove_file(&file).expect("the ask is taken away");
    });
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes whose ask's file was taken away once it was read: {answer}"
    );
    assert_eq!(
        told_it_changed_as_read(&stood),
        1,
        "the journal isn't told once that an ask's file changed as its yes read it, where it \
         was taken away"
    );
    stood.read_nothing();
}

#[test]
fn a_yes_whose_ask_is_written_over_and_shut_once_read_runs_nothing_and_is_told_it_cant_be_read() {
    // An asker that watches its own file learns when a yes first
    // reads it, and can write another ask over it and shut it before
    // the asks are held. The second reading then can't be made.
    // Taken as nothing changed, the yes ran the ask it read first,
    // and its answer took away a file nothing had read; answered at
    // all, the yes to the first was said to be a yes to what no line
    // showed (two councils, 2026-12-13). It ends nothing and runs
    // nothing, the journal isn't told of a writing it didn't read,
    // and nothing is left behind that a later yes goes by: the same
    // yes, sent again once the file opens, is held to the ask the
    // file now reads as, and is told it changed.
    let stood = Stood::with_an_ask("over-shut");
    let yes = stood.yes();
    let (file, second) = (stood.file(), stood.second());
    stood.once_read(move || {
        std::fs::write(&file, second).expect("another ask is written over it");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000))
            .expect("the ask's file is shut");
    });
    let answer = stood.engine.release(&yes);
    assert_eq!(
        (
            answer["error"]["code"].as_str(),
            answer["error"]["message"].as_str()
        ),
        (Some("failed"), Some(UNREADABLE)),
        "a yes to an ask written over and shut once it was read, by an account a file's \
         mode binds: {answer}"
    );
    let row = stood.row();
    assert!(
        row["state"] == "waiting" && !row.to_string().contains(OTHER),
        "after a yes to an ask written over and shut, the row doesn't draw the ask it \
         showed, waiting: {row}"
    );
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask written over and shut"
    );
    stood.read_nothing();
    // Held to what the journal wasn't told alone, an engine that
    // told it nothing of the order an asker would pick passed (a
    // council, 2026-12-13).
    // The words are of the second reading alone: said as a file
    // shut at both is, the journal didn't hold which reading it was
    // (a council, 2026-12-13).
    assert_eq!(
        stood.told_of_file(),
        [format!(
            "<5>secret-asks: {}'s file can't be read at a yes, and wasn't shut as the yes \
             began: {}",
            stood.id,
            std::io::Error::from_raw_os_error(libc::EACCES)
        )],
        "what the journal is told of an ask's file written over and shut once a yes read it"
    );
    stood.takes_mode(0o600);
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "sent again once an ask written over and shut opens",
    );
}

#[test]
fn a_yes_to_an_ask_shut_then_written_over_and_opened_as_it_read_is_told_it_cant_be_read() {
    // The other order an asker has: shut as the yes begins, then
    // another ask written over it and opened before the asks are
    // held. Nothing the yes read is of the file, so it takes
    // nothing in and says nothing of a writing it can't know of;
    // the next yes reads the file whole, is told the ask changed
    // and has the journal told of the ask it takes in. No case
    // laid it (a council, 2026-12-13).
    let stood = Stood::with_an_ask("shut-over-opens");
    let yes = stood.yes();
    let second = stood.second();
    let why = stood.shut();
    let file = stood.file();
    stood.once_read(move || {
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))
            .expect("the ask's file opens again");
        std::fs::write(&file, second).expect("another ask is written over it");
    });
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes to an ask shut, then written over and opened as it read: {answer}"
    );
    let row = stood.row();
    assert!(
        row["state"] == "waiting" && !row.to_string().contains(OTHER),
        "after a yes to an ask shut, then written over and opened, the row doesn't draw the \
         ask it showed, waiting: {row}"
    );
    assert_eq!(
        stood.told_of_file(),
        [format!(
            "<5>secret-asks: {}'s file couldn't be read as a yes began: {why}",
            stood.id
        )],
        "what the journal is told of an ask's file shut, then written over and opened"
    );
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "sent again once an ask shut and written over opens",
    );
    assert_eq!(
        stood.told_holding(" asked by ").len(),
        2,
        "the journal isn't told of the ask taken in where the one shut was written over"
    );
}

#[test]
fn a_yes_past_an_asks_ten_minutes_ends_no_ask_written_over_and_shut_once_it_was_read() {
    // Past the ten minutes a yes ends the ask held, where its two
    // readings are alike. Unlike by a file shut, the yes ended it
    // too, and its answer's writing took away, unread, an ask
    // written over it since: what its sibling above holds no yes
    // does, reached by a mode (a council, 2026-12-13). The yes
    // ends nothing, and the tidy ends the ask as it ends any: the
    // yes wakes the daemon, whose wait to tidy runs on a clock that
    // stands still while the lid is shut. Left to that wait, his
    // row drew a stale ask as waiting, and each yes to it failed (a
    // council, 2026-12-13).
    let stood = Stood::with_an_ask("over-shut-late");
    let yes = stood.yes();
    let said: Value =
        serde_json::from_str(&std::fs::read_to_string(stood.file()).expect("the ask reads"))
            .expect("the ask is JSON");
    let asked = said["asked_ms"].as_i64().expect("the ask says when");
    stood.now.store(asked + WAITS_MS + 1, Ordering::SeqCst);
    let (file, second) = (stood.file(), stood.second());
    stood.once_read(move || {
        std::fs::write(&file, second).expect("another ask is written over it");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000))
            .expect("the ask's file is shut");
    });
    while stood.heard.try_recv().is_ok() {}
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["message"].as_str(),
        Some(UNREADABLE),
        "a yes past its ask's ten minutes, the ask written over and shut once read, by an \
         account a file's mode binds: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "a yes past its ask's ten minutes ended an ask written over and shut once read: {row}"
    );
    assert!(
        stood.heard.try_recv().is_ok(),
        "a yes past its ask's ten minutes that ended nothing didn't wake the daemon to tidy"
    );
    assert_eq!(
        stood.answered(),
        "",
        "a yes past its ask's ten minutes answered an ask written over and shut once read"
    );
    stood.takes_mode(0o600);
    let stands = std::fs::read_to_string(stood.file()).unwrap_or_default();
    assert!(
        stands.contains(OTHER),
        "after such a yes, the ask written over and shut doesn't stand as written: {stands:?}"
    );
    stood.read_nothing();
    // The tidy is what ends it: an engine that marked the ask ended
    // at the yes and answered nobody passed, its row waiting no
    // more (a council, 2026-12-13). It comes after a look, as the
    // daemon answers the wake.
    stood.engine.look();
    stood.engine.tidy();
    stood.waits_no_more();
    let answered: Value = serde_json::from_str(&stood.answered()).unwrap_or_default();
    assert_eq!(
        (answered["state"].as_str(), stood.file().exists()),
        (Some("ended"), false),
        "what the tidy answered the asker of such an ask, and whether its file still stands"
    );
}

#[test]
fn a_yes_at_a_locked_screen_whose_ask_was_written_over_once_read_is_told_it_is_locked() {
    // No yes is weighed at a locked screen. One whose two readings
    // differed by a file written over was told the ask changed
    // there, the journal written a line and the day's readings a
    // change, by a key nobody at the desk pressed: the lock was
    // asked of first only where the file was shut (a council,
    // 2026-12-13).
    let stood = Stood::with_an_ask("over-locked");
    let yes = stood.yes();
    stood.written_over_once_read();
    stood.locked.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("locked", &[]).as_str()),
        "a yes at a locked screen whose ask was written over once it was read: {answer}"
    );
    let row = stood.row();
    assert!(
        row["state"] == "waiting" && !row.to_string().contains(OTHER),
        "after such a yes at a locked screen, the row doesn't draw the ask it showed, \
         waiting: {row}"
    );
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=locked\n") && !told.contains("ASK_OUTCOME=changed"),
        "what the day's readings hold of a yes at a locked screen whose ask was written \
         over: {told}"
    );
    assert_eq!(
        stood.told_of_file(),
        Vec::<String>::new(),
        "the journal is told of an ask's file at a yes that met a locked screen"
    );
    stood.locked.store(false, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "sent again at an unlocked screen, its ask written over at a locked one",
    );
}

#[test]
fn a_yes_that_read_no_ask_ends_no_ask_written_over_it_since() {
    // A file that is no ask ends the ask held. With an ask written
    // over it once the yes had read that, and no look between, the yes
    // ended the ask held all the same and took the newer's file away
    // with its answer (a council, 2026-12-13).
    let stood = Stood::with_an_ask("over-unread");
    let yes = stood.yes();
    stood.written_over_once_read();
    std::fs::write(stood.file(), "no ask").expect("the ask is written over");
    let answer = stood.engine.release(&yes);
    touched_nothing(
        &stood,
        &answer,
        "that read a file that was no ask, with an ask written over it after",
    );
}

#[test]
fn a_yes_that_found_its_ask_gone_isnt_told_gone_of_one_written_there_since() {
    // An ask taken away and written again inside one waking of the
    // folder's watch is never seen gone. A yes that read in between
    // was told the ask was gone while its file stood (a council,
    // 2026-12-13).
    let stood = Stood::with_an_ask("over-gone");
    let yes = stood.yes();
    stood.written_over_once_read();
    std::fs::remove_file(stood.file()).expect("the ask is taken away");
    let answer = stood.engine.release(&yes);
    touched_nothing(
        &stood,
        &answer,
        "that found its ask taken away, with one written there after",
    );
}

#[test]
fn a_yes_past_an_asks_ten_minutes_ends_no_ask_written_over_it_since() {
    // An ask past its ten minutes is ended by the yes that finds it
    // so. The file is read again before that: ended first, the ask
    // held was answered, and the answer's writing took away the file
    // of an ask written over it that nothing had read. That is a
    // yes's order alone: the engine's tidy ends an ask past its time
    // by the ask it holds, and reads no file again.
    let stood = Stood::with_an_ask("over-late");
    let yes = stood.yes();
    let said: Value =
        serde_json::from_str(&std::fs::read_to_string(stood.file()).expect("the ask reads"))
            .expect("the ask is JSON");
    let asked = said["asked_ms"].as_i64().expect("the ask says when");
    stood.now.store(asked + WAITS_MS + 1, Ordering::SeqCst);
    stood.written_over_once_read();
    let answer = stood.engine.release(&yes);
    touched_nothing(
        &stood,
        &answer,
        "past its ask's ten minutes, with an ask written over it after",
    );
}

#[test]
fn a_yes_on_its_way_writes_no_older_ask_over_one_another_yes_took_in() {
    // Two yeses for one line can be on their way at once, each on a
    // thread of its own. One that had read the ask before it was
    // written over, and came to the asks once another yes had taken
    // the newer in, carried the digest of the ask it read: the older
    // was held again over the newer, and the row drew an ask its file
    // no longer said (a council, 2026-12-13). Laid on one thread: the
    // other yes is said whole from where the first has read.
    let stood = Stood::with_an_ask("two-yeses");
    let yes = stood.yes();
    let (file, second) = (stood.file(), stood.second());
    let (engine, other) = (Arc::clone(&stood.engine), yes.clone());
    stood.once_read(move || {
        std::fs::write(&file, second).expect("another ask is written over it");
        let answer = engine.release(&other);
        assert_eq!(
            answer["error"]["code"], "changed",
            "the yes that read the ask written over the first: {answer}"
        );
    });
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "that read its ask before it was written over, another yes having taken the newer in",
    );
}

#[test]
fn a_yes_for_one_ask_releases_no_other_put_under_its_id_meanwhile() {
    // An ask taken away and another written under its id while the yes
    // read the first was the one held when the yes was taken, and was
    // released on a yes given to the first's line (a council,
    // 2026-12-13).
    let stood = Stood::with_an_ask("swapped");
    let yes = stood.yes();
    stood.swapped_meanwhile(false);
    let answer = stood.engine.release(&yes);
    let told = left_the_second(
        &stood,
        &answer,
        "for an ask, with another put under its id as it was read",
    );
    assert!(
        told.contains("ASK_OUTCOME=changed\n"),
        "the journal isn't told the yes met a changed ask: {told}"
    );
}

#[test]
fn a_yes_ends_no_other_ask_put_under_its_id_for_what_the_first_was_refused() {
    // The same while, with the ask the yes read one that may no longer
    // be served: the ask then held is another, which nothing judged.
    let stood = Stood::with_an_ask("swapped-turned");
    let yes = stood.yes();
    stood.swapped_meanwhile(true);
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "for an ask no longer served, with another put under its id as it was read",
    );
}

#[test]
fn a_yes_with_a_stale_digest_writes_no_older_ask_over_one_put_meanwhile() {
    // A yes whose digest isn't that of the ask as read has the ask read
    // held in place of the one drawn, which is right where the file was
    // written over as it stood. With another put under the id in that
    // while the ask read was the older of the two: it was written over
    // the newer, and the row drew an ask its asker had taken away (a
    // council, 2026-12-13).
    let stood = Stood::with_an_ask("swapped-stale");
    let mut yes = stood.yes();
    yes["digest"] = json!("the digest of no ask");
    stood.swapped_meanwhile(false);
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "whose digest is stale, with another ask put under its id as it was read",
    );
}

#[test]
fn a_yes_that_read_no_ask_ends_no_other_put_under_its_id_meanwhile() {
    // A file that is no ask ends the ask held, since nothing else
    // would. With another put under the id once the yes had read that,
    // the ask held was one nothing had read: it was ended all the same,
    // and its asker told it failed (a council, 2026-12-13).
    let stood = Stood::with_an_ask("swapped-unread");
    let yes = stood.yes();
    stood.swapped_once_read();
    std::fs::write(stood.file(), "no ask").expect("the ask is written over");
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "that read a file that was no ask, with an ask put under its id after",
    );
}

#[test]
fn a_yes_that_found_its_ask_gone_is_told_of_another_put_under_its_id_meanwhile() {
    // An ask taken away is told as gone. With another put under the id
    // once the yes had found that, the yes was told its ask was gone
    // while a row for it waited (a council, 2026-12-13).
    let stood = Stood::with_an_ask("swapped-gone");
    let yes = stood.yes();
    stood.swapped_once_read();
    std::fs::remove_file(stood.file()).expect("the ask is taken away");
    let answer = stood.engine.release(&yes);
    left_the_second(
        &stood,
        &answer,
        "that found its ask taken away, with another put under its id after",
    );
}

#[test]
fn an_ask_written_over_with_one_no_longer_served_ends_at_its_first_yes() {
    // An ask written over where it stands is looked at no more, being
    // known, so a yes is what reads it. One no longer served was taken
    // for another put under the id, since it isn't the ask held: every
    // yes was told it changed, the row was drawn as before, and its
    // asker heard nothing until its ten minutes ended. It is ended,
    // and since no line of the ask written there reached him, its
    // asker is told it was refused, unseen: told it failed, it read
    // that he had said yes to an ask he never saw (two councils,
    // 2026-12-13).
    let stood = Stood::with_an_ask("rewritten-turned");
    let yes = stood.yes();
    std::fs::write(stood.file(), stood.second()).expect("the ask is written over");
    stood.turned.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        (
            answer["error"]["code"].as_str(),
            answer["error"]["message"].as_str(),
            answer["error"]["said"].as_str()
        ),
        (Some("refused"), Some(TURNED), Some(WITHHELD)),
        "a yes to an ask written over with one its releaser serves no more: {answer}"
    );
    stood.waits_no_more();
    stood.read_nothing();
    let answered = stood.answered();
    let written: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert_eq!(
        (written["state"].as_str(), written["why"].as_str()),
        (Some("refused"), Some(TURNED)),
        "the asker isn't told the ask it wrote over was refused, unseen, or why: {answered}"
    );
}

#[test]
fn a_yes_from_the_row_drawn_again_releases_the_ask_it_shows() {
    // The cases above stop at the row waiting. An ask left held that no
    // yes could release would be as lost to its asker as one ended, and
    // no case said a yes read from the row drawn again is taken (a
    // council, 2026-12-13). Here the other ask is put under the id
    // before the yes is said, the third order of the two.
    let stood = Stood::with_an_ask("swapped-again");
    let stale = stood.yes();
    (stood.swap())();
    let answer = stood.engine.release(&stale);
    left_the_second(
        &stood,
        &answer,
        "read from the row before another ask was put under its id",
    );

    let yes = stood.yes();
    assert_ne!(
        yes["digest"], stale["digest"],
        "the row drawn again carries the digest of the ask taken away"
    );
    stood.runs_once_on(&yes);
}

#[test]
fn a_yes_for_a_line_drawn_before_releases_no_ask_written_back_over_the_one_held() {
    // The digest alone doesn't say the ask held is the one read. With
    // another put under the id and drawn, and the first then written
    // back over it where it stands, a yes still on its way for the
    // first's line carries the digest of the ask as it reads. Taken,
    // it ran the ask held, which says another reason than the line he
    // read. What was read is held from there and drawn again, as for
    // any ask written over where it stands.
    let stood = Stood::with_an_ask("written-back");
    let first = std::fs::read_to_string(stood.file()).expect("the ask reads");
    let stale = stood.yes();
    (stood.swap())();
    std::fs::write(stood.file(), first).expect("the first ask is written back");
    let answer = stood.engine.release(&stale);
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes for the first's line, the first written back over the ask held: {answer}"
    );
    stood.read_nothing();

    let yes = stood.yes();
    assert_eq!(
        yes["digest"], stale["digest"],
        "the row drawn again isn't of the ask written back over the one held"
    );
    stood.runs_once_on(&yes);
}
