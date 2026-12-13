//! A yes while its ask's file is changed under it. A yes's ask is read
//! before the asks are held, since its tree may be slow to read, and
//! its asker writes the folder: it can take the ask away and write
//! another under its id in that while, or write over it where it
//! stands. Each case lays one such order and says which ask is left
//! held, and what came of the yes.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::{Value, json};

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

    /// Has another ask put under this one's id as the next yes reads
    /// the clock, which it does once it has read its ask, whatever that
    /// read as: a file that is no ask, and one taken away, ask nothing
    /// of the releaser.
    fn swapped_at_the_clock(&self) {
        *self
            .at_clock
            .lock()
            .expect("what happens at the clock is held by a thread that failed") =
            Some(Box::new(self.swap()));
    }

    /// The ask's answer once one is written. The watches are told at
    /// each change, the answer's among them; a minute bounds each
    /// telling only so that an engine that writes no answer fails here
    /// rather than never ends.
    fn released(&self) -> Value {
        loop {
            let answered = self.answered();
            if !answered.is_empty() {
                return serde_json::from_str(&answered).expect("the ask's answer is JSON");
            }
            self.heard
                .recv_timeout(Duration::from_secs(60))
                .expect("the watches were told of no change with no answer written");
        }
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
    stood.swapped_at_the_clock();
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
    stood.swapped_at_the_clock();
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
    // asker heard nothing until its ten minutes ended (a council,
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
        (Some("failed"), Some(TURNED)),
        "the asker isn't told its ask failed after his yes, or why: {answered}"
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
