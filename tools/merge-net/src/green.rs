//! The newest head that is green, said in a line of its own.
//!
//! A round's pass is said of the tests it ran. A test that runs long
//! goes on behind its round (`watch/trailing.rs`), so the round's line
//! names a head whose tests have not all ended: on 14 December the
//! round at ddd4b600 passed with tests behind it, its line was read as
//! the head being green and passed on as the commit to cut from, and
//! vm-desktop-looks then failed there twice. The state's `passed` is
//! no such word either: it is the head the next round compares with,
//! which a round that failed sets too.
//!
//! So a head is green once its round passed and each test handed to
//! run behind that round passed there too, on its first run or its
//! second, as a round's own tests do. The net says it then, once, and
//! keeps the head in `green.json` beside what it still waits on. A
//! test that fails or stalls there twice ends the wait and is said,
//! and that head is never green.
//!
//! Nor is a head green while a hold stands on a test. A held test
//! runs again only at a head that moves what it is built from, so a
//! round passes at a head where the test is as broken as it was: that
//! head is said not green, with the tests held.
//!
//! A wait nothing ends is left to age out: a run no builder took goes
//! to the next round's head, and a run still waiting when a later
//! round begins takes that round's head, so the earlier head is never
//! judged whole and never said green. The newest `KEPT` heads are
//! waited on. A head that goes green drops the waits on every head
//! before it, so an older head's test changes nothing afterwards.
//!
//! What is kept is said, never obeyed: no round, hold or search reads
//! it, so a file that can't be read or written costs a line in the
//! log and no round.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use crate::state::{State, now, short};

/// How many heads' tests behind their rounds are waited on. A round
/// takes about an hour and no test runs eight behind one; a wait
/// nothing ends leaves with the eighth round after it.
const KEPT: usize = 8;

/// One read, change and write of `green.json` at a time: a round and
/// each run behind one end on threads of their own.
static WRITING: Mutex<()> = Mutex::new(());

/// How a test handed to run behind a round ended there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    /// It passed, on its first run or its second, or failed where
    /// main lists it as quarantined, which fails no round either.
    Passed,
    /// It failed twice.
    Failed,
    /// It was stopped twice before it ended.
    Stalled,
}

/// A head whose round began, with the tests handed to run behind it.
struct Wait {
    head: String,
    /// Every test handed, as the line that says the head green names
    /// them.
    behind: Vec<String>,
    /// Those of them still to pass at the head.
    left: Vec<String>,
    /// Whether the round has passed.
    round: bool,
}

/// What `green.json` holds.
struct Kept {
    green: Option<String>,
    /// Oldest first.
    waits: Vec<Wait>,
    /// The newest heads a test failed or stalled at behind its round,
    /// oldest first: a round begun again at one waits on nothing.
    gone: Vec<String>,
}

impl Kept {
    fn read(state: &State) -> Result<Self, String> {
        let path = path(state);
        let kept: Value = match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|error| format!("reading {}: {error}", path.display()))?,
            Err(error) if error.kind() == ErrorKind::NotFound => Value::Null,
            Err(error) => return Err(format!("reading {}: {error}", path.display())),
        };
        let names = |listed: &Value| -> Vec<String> {
            listed
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|name| name.as_str().map(str::to_owned))
                .collect()
        };
        let waits = kept["waits"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|wait| {
                Some(Wait {
                    head: wait["head"].as_str()?.to_owned(),
                    behind: names(&wait["behind"]),
                    left: names(&wait["left"]),
                    round: wait["round"] == true,
                })
            })
            .collect();
        Ok(Self {
            green: kept["green"].as_str().map(str::to_owned),
            waits,
            gone: names(&kept["not"]),
        })
    }

    fn write(&self, state: &State) -> Result<(), String> {
        let waits: Vec<Value> = self
            .waits
            .iter()
            .map(|wait| {
                json!({
                    "head": wait.head,
                    "behind": wait.behind,
                    "left": wait.left,
                    "round": wait.round,
                })
            })
            .collect();
        let kept = json!({
            "green": self.green,
            "waits": waits,
            "not": self.gone,
            "at": now(),
        });
        let text = serde_json::to_string_pretty(&kept).map_err(|error| error.to_string())?;
        crate::whole::write(&path(state), &(text + "\n"))
    }

    /// Judge `head`, whose round passed and whose tests behind it, if
    /// any, passed too, as `how` says: green where no hold stands, kept
    /// so with the waits on it and on every head before it let go. Its
    /// wait is the one at `at`; with none, nothing ran behind it and
    /// every wait is on a head before it. The line that says which.
    fn judged(&mut self, state: &State, head: &str, at: Option<usize>, how: &str) -> String {
        let on = held(state);
        if on.is_empty() {
            self.green = Some(head.to_owned());
            let upto = at.map_or(self.waits.len(), |at| at + 1);
            self.waits.drain(..upto);
            return format!("{} is green: its round passed, and {how}", short(head));
        }
        if let Some(at) = at {
            self.waits.remove(at);
        }
        format!(
            "{} isn't green: its round passed, and {how}, but a hold stands on {}, which \
             failed at a head before it and hasn't passed since",
            short(head),
            on.join(", ")
        )
    }

    /// The line for the wait at `at`, where its round and every test
    /// behind it have passed; none while either is still to.
    fn settled(&mut self, state: &State, at: usize) -> Option<String> {
        let wait = &self.waits[at];
        if !wait.round || !wait.left.is_empty() {
            return None;
        }
        let (head, behind) = (wait.head.clone(), wait.behind.join(", "));
        let how = format!("what ran long behind it passed there too: {behind}");
        Some(self.judged(state, &head, Some(at), &how))
    }
}

/// The tests a hold stands on.
fn held(state: &State) -> Vec<String> {
    let holds = state.holds();
    let tests = holds.iter().filter_map(|hold| hold["test"].as_str());
    tests.map(str::to_owned).collect()
}

fn path(state: &State) -> PathBuf {
    state.root.join("green.json")
}

fn writing() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Read what is kept, change it, write it and say the line the change
/// gives, if any. What can't be read or written is said and costs
/// nothing more.
fn change(state: &State, change: impl FnOnce(&mut Kept) -> Option<String>) {
    let _one = writing();
    let done = Kept::read(state).and_then(|mut kept| {
        let line = change(&mut kept);
        kept.write(state).map(|()| line)
    });
    match done {
        Ok(Some(line)) => state.say(&line),
        Ok(None) => {}
        Err(error) => state.say(&format!(
            "which head is green wasn't kept, and no round waits on it: {error}"
        )),
    }
}

/// A round begins at `head` with `behind` handed to run behind it:
/// they may end before the round does, so they are waited on from
/// here. A round begun again at the head, as after one no builder
/// took a test of, adds what it hands to what the head waits on
/// still; where a test failed there since, nothing waits and the
/// head stays not green.
pub fn handed(state: &State, head: &str, behind: &[String]) {
    if behind.is_empty() {
        return;
    }
    change(state, |kept| {
        if kept.gone.iter().any(|gone| gone == head) {
            return None;
        }
        let mut wait = match kept.waits.iter().position(|wait| wait.head == head) {
            Some(at) => kept.waits.remove(at),
            None => Wait {
                head: head.to_owned(),
                behind: Vec::new(),
                left: Vec::new(),
                round: false,
            },
        };
        for test in behind {
            for names in [&mut wait.behind, &mut wait.left] {
                if !names.contains(test) {
                    names.push(test.clone());
                }
            }
        }
        wait.round = false;
        kept.waits.push(wait);
        let over = kept.waits.len().saturating_sub(KEPT);
        kept.waits.drain(..over);
        None
    });
}

/// The round at `head` passed, with `behind` handed to run behind it.
/// With none the head is green now. With some it is green once the
/// last of them passes there, which may be now; where one failed or
/// stalled there already, the wait is gone and nothing more is said.
pub fn passed_round(state: &State, head: &str, behind: &[String]) {
    change(state, |kept| {
        if kept.gone.iter().any(|gone| gone == head) {
            return None;
        }
        let at = kept.waits.iter().position(|wait| wait.head == head);
        let Some(at) = at else {
            // Nothing was handed at this head in this round or an
            // earlier one of it.
            return behind
                .is_empty()
                .then(|| kept.judged(state, head, None, "nothing ran behind it"));
        };
        kept.waits[at].round = true;
        kept.settled(state, at)
    });
}

/// The round at `head` failed: nothing is waited on there, and what
/// failed is the round's to say.
pub fn failed_round(state: &State, head: &str) {
    change(state, |kept| {
        kept.waits.retain(|wait| wait.head != head);
        None
    });
}

/// `test` ended as `came` at `head`, behind its round. Heard of a
/// head nothing waits on, as one a newer green passed by, it changes
/// nothing.
pub fn heard(state: &State, head: &str, test: &str, came: Came) {
    change(state, |kept| {
        let at = kept.waits.iter().position(|wait| wait.head == head)?;
        let how = match came {
            Came::Passed => {
                kept.waits[at].left.retain(|left| left != test);
                return kept.settled(state, at);
            }
            Came::Failed => "failed",
            Came::Stalled => "stalled",
        };
        kept.waits.remove(at);
        kept.gone.push(head.to_owned());
        let over = kept.gone.len().saturating_sub(KEPT);
        kept.gone.drain(..over);
        Some(format!(
            "{} isn't green: {test} {how} there twice behind its round",
            short(head)
        ))
    });
}

/// The newest head kept as green, for `status`.
pub fn newest(state: &State) -> Option<String> {
    let _one = writing();
    match Kept::read(state) {
        Ok(kept) => kept.green,
        Err(error) => {
            state.say(&error);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Scratch;

    fn names(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    /// What the net has said, as its log keeps it.
    fn said(state: &State) -> String {
        fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default()
    }

    #[test]
    fn a_test_that_ends_before_its_round_does_is_counted_when_the_round_passes() {
        // A test is handed as its round begins and runs beside it, so
        // most pass before the round's last test: a wait begun only
        // as the round passed would never hear them.
        let state = Scratch::named("green-heard-first");
        handed(&state, "h", &names("vm-long vm-longer"));
        heard(&state, "h", "vm-long", Came::Passed);
        heard(&state, "h", "vm-longer", Came::Passed);
        assert_eq!(
            (newest(&state), said(&state).contains("green")),
            (None, false),
            "a head was green by the tests behind its round before the round passed"
        );
        passed_round(&state, "h", &names("vm-long vm-longer"));
        let log = said(&state);
        assert_eq!(
            (
                newest(&state),
                log.contains(
                    "h is green: its round passed, and what ran long behind it passed there \
                     too: vm-long, vm-longer"
                )
            ),
            (Some("h".to_owned()), true),
            "a round that passed after the tests behind it did left its head unsaid: {log}"
        );
    }

    #[test]
    fn a_head_waits_on_every_test_behind_its_round() {
        let state = Scratch::named("green-waits-on-each");
        handed(&state, "h", &names("vm-long vm-longer"));
        passed_round(&state, "h", &names("vm-long vm-longer"));
        heard(&state, "h", "vm-long", Came::Passed);
        assert_eq!(
            newest(&state),
            None,
            "a head was green with one of the two tests behind its round still to end"
        );
        heard(&state, "h", "vm-longer", Came::Passed);
        assert_eq!(
            newest(&state),
            Some("h".to_owned()),
            "a head whose round and both tests behind it passed wasn't kept as green"
        );
    }

    #[test]
    fn a_test_that_fails_behind_a_round_still_going_leaves_its_head_never_green() {
        let state = Scratch::named("green-failed-first");
        handed(&state, "h", &names("vm-long vm-longer"));
        heard(&state, "h", "vm-long", Came::Failed);
        passed_round(&state, "h", &names("vm-long vm-longer"));
        heard(&state, "h", "vm-longer", Came::Passed);
        let log = said(&state);
        assert_eq!(
            (
                newest(&state),
                log.matches("h isn't green: vm-long failed there twice")
                    .count(),
                log.contains("is green")
            ),
            (None, 1, false),
            "a head where a test failed behind its round went green once the round and the \
             other test passed, or its failure wasn't said once: {log}"
        );
    }

    #[test]
    fn an_older_heads_test_changes_nothing_once_a_newer_head_is_green() {
        let state = Scratch::named("green-older-after-newer");
        handed(&state, "old", &names("vm-long"));
        passed_round(&state, "old", &names("vm-long"));
        handed(&state, "new", &names("vm-long"));
        passed_round(&state, "new", &names("vm-long"));
        heard(&state, "new", "vm-long", Came::Passed);
        heard(&state, "old", "vm-long", Came::Passed);
        heard(&state, "old", "vm-long", Came::Failed);
        let log = said(&state);
        assert_eq!(
            (
                newest(&state),
                log.contains("old is"),
                log.contains("old isn't")
            ),
            (Some("new".to_owned()), false, false),
            "a test that ended at an older head moved or unsaid the newer head's green: {log}"
        );
    }

    #[test]
    fn an_older_head_that_ends_first_is_green_until_the_newer_one_is() {
        let state = Scratch::named("green-older-first");
        handed(&state, "old", &names("vm-long"));
        passed_round(&state, "old", &names("vm-long"));
        handed(&state, "new", &names("vm-long"));
        passed_round(&state, "new", &names("vm-long"));
        heard(&state, "old", "vm-long", Came::Passed);
        assert_eq!(
            newest(&state),
            Some("old".to_owned()),
            "an older head whose test passed while a newer head's still ran wasn't green"
        );
        heard(&state, "new", "vm-long", Came::Passed);
        assert_eq!(
            newest(&state),
            Some("new".to_owned()),
            "a newer head whose test passed after an older head went green wasn't green"
        );
    }

    #[test]
    fn a_round_that_fails_ends_the_wait_on_its_head() {
        let state = Scratch::named("green-round-failed-unit");
        passed_round(&state, "before", &[]);
        handed(&state, "h", &names("vm-long"));
        failed_round(&state, "h");
        heard(&state, "h", "vm-long", Came::Passed);
        assert_eq!(
            newest(&state),
            Some("before".to_owned()),
            "a head whose round failed went green, or the green before it was lost"
        );
    }

    #[test]
    fn a_head_isnt_green_while_a_hold_stands_on_a_test() {
        // A held test runs again only where a head moves what it is
        // built from, so a round passes at a head that is as broken
        // as the one the test failed at.
        let state = Scratch::named("green-held");
        passed_round(&state, "before", &[]);
        state
            .set_holds(vec![json!({ "test": "vm-held", "commit": "g" })])
            .unwrap();
        passed_round(&state, "h", &[]);
        handed(&state, "i", &names("vm-long"));
        heard(&state, "i", "vm-long", Came::Passed);
        passed_round(&state, "i", &names("vm-long"));
        let log = said(&state);
        let not = "but a hold stands on vm-held, which failed at a head before it and hasn't \
                   passed since";
        assert_eq!(
            (
                newest(&state),
                log.contains(&format!(
                    "h isn't green: its round passed, and nothing ran behind it, {not}"
                )),
                log.contains(&format!(
                    "i isn't green: its round passed, and what ran long behind it passed \
                     there too: vm-long, {not}"
                )),
            ),
            (Some("before".to_owned()), true, true),
            "a head whose round passed over a held test went green, or wasn't said not to \
             be: {log}"
        );
        state.set_holds(Vec::new()).unwrap();
        passed_round(&state, "j", &[]);
        assert_eq!(
            newest(&state),
            Some("j".to_owned()),
            "a head whose round passed once the hold was gone wasn't green"
        );
    }

    #[test]
    fn a_round_begun_again_at_its_head_waits_on_what_both_handed() {
        // A round no builder took a test of is begun again at its
        // head, and hands only what is still to run there.
        let state = Scratch::named("green-begun-again");
        handed(&state, "h", &names("vm-long"));
        handed(&state, "h", &names("vm-longer"));
        passed_round(&state, "h", &names("vm-longer"));
        heard(&state, "h", "vm-longer", Came::Passed);
        assert_eq!(
            newest(&state),
            None,
            "a head was green with a test its first round handed still to end"
        );
        heard(&state, "h", "vm-long", Came::Passed);
        let log = said(&state);
        assert_eq!(
            (
                newest(&state),
                log.contains("passed there too: vm-long, vm-longer")
            ),
            (Some("h".to_owned()), true),
            "a head whose two rounds' tests passed wasn't green, or named one alone: {log}"
        );
    }

    #[test]
    fn a_round_begun_again_where_a_test_failed_behind_it_leaves_the_head_not_green() {
        let state = Scratch::named("green-begun-again-failed");
        handed(&state, "h", &names("vm-long vm-longer"));
        heard(&state, "h", "vm-long", Came::Stalled);
        handed(&state, "h", &names("vm-longer"));
        heard(&state, "h", "vm-longer", Came::Passed);
        passed_round(&state, "h", &names("vm-longer"));
        passed_round(&state, "h", &[]);
        let log = said(&state);
        assert_eq!(
            (
                newest(&state),
                log.contains("h isn't green: vm-long stalled there twice behind its round"),
                log.contains("is green")
            ),
            (None, true, false),
            "a head where a test stalled behind its round went green by a round begun \
             again there: {log}"
        );
    }

    #[test]
    fn only_the_newest_heads_are_waited_on() {
        let state = Scratch::named("green-aged-out");
        for round in 0..=KEPT {
            handed(&state, &format!("h{round}"), &names("vm-long"));
        }
        passed_round(&state, "h0", &names("vm-long"));
        heard(&state, "h0", "vm-long", Came::Passed);
        assert_eq!(
            newest(&state),
            None,
            "a head {KEPT} rounds back was still waited on, and went green"
        );
    }

    #[test]
    fn a_file_that_cant_be_read_is_said_and_stops_nothing() {
        let state = Scratch::named("green-unread");
        fs::write(state.root.join("green.json"), "{ not json").unwrap();
        passed_round(&state, "h", &[]);
        let log = said(&state);
        assert_eq!(
            (
                newest(&state),
                log.contains("which head is green wasn't kept")
            ),
            (None, true),
            "a green.json that can't be read was written over or went unsaid: {log}"
        );
    }
}
