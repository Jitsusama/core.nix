//! Putting a strain to the network as a need, through the door the unit
//! names.
//!
//! A need is put to what it is about, never to a name, and the road it
//! goes by is the harness's own: found by its words among the cells that
//! work on them and, where none holds it, a cell started for it. The
//! reader is no session and walks no road of its own beside that one. It
//! hands the need to a program, the door, a JSON line on its input, and
//! takes what the door answers, a JSON line on its output:
//!
//! ```json
//! {"key": "strain/overloaded/HARBOR", "asker": "strain@kestrel",
//!  "about": ["tern:src/link"], "near": "HARBOR",
//!  "passOver": ["HARBOR"], "text": "HARBOR, a cell on kestrel, ..."}
//! ```
//!
//! ```json
//! {"need": "strain@kestrel/mxpin1uu", "fit": "SKIFF1", "started": null}
//! ```
//!
//! `about` is what the strained cell says it works on, so the need finds
//! the cells of that cell's own web; `passOver` names the strained cell,
//! which must never be handed its own strain; `near` is the cell a
//! started cell is started beside. `key` is the strain's unit: a door
//! asked twice under one key answers as it did the first time and starts
//! nothing, so a reader that begins again never puts a need twice.
//!
//! A door that ends 0 put the need, one that ends 75 says later, and the
//! need is put again next round; any other end, a door stopped at its
//! time, or an answer that is no such line, is a refusal, kept with the
//! door's own first words cut short. The need's text is this file's
//! words with counts, a machine's name and an address in them: nothing
//! a cell or a message wrote is in it.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use sense_reader::run::{Ran, run, said_on};
use serde::Deserialize;
use serde_json::json;

use crate::is_address;

/// How long the door has to put a need, which may be the time a cell
/// takes to start.
pub const WITHIN: Duration = Duration::from_secs(120);

/// The code a door ends with to say later.
const LATER: i32 = 75;

/// The longest id of a need that is kept, in bytes.
const LONGEST_ID: usize = 100;

/// An overloaded cell's strain, as a need is made of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strain<'a> {
    /// The strain's unit, which the need is keyed by.
    pub unit: &'a str,
    /// The strained cell's address.
    pub address: &'a str,
    /// What that cell says it works on.
    pub subjects: &'a [String],
    /// This machine's name.
    pub machine: &'a str,
    /// What the cell was sent in the hour, and the median cell.
    pub heard: u32,
    pub median: u32,
}

/// What the door answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answered {
    /// The need was put: its id, and the cell that took it or the cell
    /// started for it.
    Put {
        need: String,
        took: Option<String>,
        started: Option<String>,
    },
    /// Not now: the need is put again next round.
    Later(String),
    /// The door refused it, or said what can't be read.
    Refused(String),
}

#[derive(Deserialize)]
struct Line {
    need: String,
    #[serde(default)]
    fit: Option<String>,
    #[serde(default)]
    started: Option<String>,
}

/// The words of the need a strain is put as.
#[must_use]
pub fn words(strain: &Strain) -> String {
    let Strain {
        unit,
        address,
        machine,
        heard,
        median,
        ..
    } = strain;
    format!(
        "{address}, a cell on {machine}, was sent {heard} messages by address in the last \
         hour, where the median cell was sent {median}. That is a strain on the web it works \
         in: what is put to it waits behind what it already holds. This need was put by the \
         machine's strain reader, a program that counts whom messages were put to and reads \
         none of their words; no person and no cell asked for it.\n\nYou hold this need \
         because you work on what {address} works on, or because you were started for it. \
         Take a share of its load, by offer: see what waits on it (`mycelium unanswered`), \
         tell {address} in one message which of its questions or subjects you will answer \
         from now on, answer them, and tell their askers to put the like to you or to need. \
         {address} may say no, and nothing here orders it or you.\n\nThe strain is \
         `{unit}`. Once the reader's record says it eased, hand back what you took; if you \
         were started for this alone, end then."
    )
}

/// The line the door is handed for `strain`.
fn handed(strain: &Strain) -> Vec<u8> {
    let mut line = json!({
        "key": strain.unit,
        "asker": format!("strain@{}", strain.machine),
        "about": strain.subjects,
        "near": strain.address,
        "passOver": [strain.address],
        "text": words(strain),
    })
    .to_string();
    line.push('\n');
    line.into_bytes()
}

/// Whether `id` can be kept as a need's: a short run of plain letters.
fn is_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= LONGEST_ID
        && id
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || b"./_@-".contains(&each))
}

/// What a door that ran said of the need.
fn answered(ran: &Ran) -> Answered {
    if ran.stopped {
        return Answered::Refused(said_on(ran));
    }
    match ran.code {
        Some(0) => {}
        Some(LATER) => return Answered::Later(said_on(ran)),
        _ => return Answered::Refused(said_on(ran)),
    }
    let said = String::from_utf8_lossy(&ran.said);
    let line = said.lines().find(|line| !line.trim().is_empty());
    let Some(Ok(line)) = line.map(serde_json::from_str::<Line>) else {
        return Answered::Refused("it ended 0 and answered no line that names a need".to_owned());
    };
    let cell = |named: Option<String>| named.filter(|address| is_address(address));
    if !is_id(&line.need) {
        return Answered::Refused("it ended 0 and named a need by no id that is kept".to_owned());
    }
    Answered::Put {
        need: line.need,
        took: cell(line.fit),
        started: cell(line.started),
    }
}

/// Puts `strain` to the network through `door`, which has `within` to
/// answer.
#[must_use]
pub fn put(door: &Path, strain: &Strain, within: Duration) -> Answered {
    match run(&mut Command::new(door), handed(strain), within, true) {
        Ok(ran) => answered(&ran),
        Err(why) => Answered::Refused(format!("it couldn't be run: {why}")),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::Value;

    use super::*;
    use crate::common::executable;

    const SUBJECTS: [&str; 2] = ["tern:src/link", "tern:docs"];

    fn subjects() -> Vec<String> {
        SUBJECTS.iter().map(|&subject| subject.to_owned()).collect()
    }

    fn strain(subjects: &[String]) -> Strain<'_> {
        Strain {
            unit: "strain/overloaded/HARBOR",
            address: "HARBOR",
            subjects,
            machine: "kestrel",
            heard: 66,
            median: 6,
        }
    }

    /// A door in a folder of its own that keeps what it was handed
    /// beside it and then does as `script` says.
    fn door(script: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let folder = tempfile::tempdir().expect("a folder");
        let door = folder.path().join("door");
        executable(
            &door,
            &format!("#!/bin/sh\ncat > \"$0.handed\"\n{script}\n"),
        );
        (folder, door)
    }

    fn asked(script: &str) -> (Answered, Value) {
        let (folder, door) = door(script);
        let subjects = subjects();
        let answered = put(&door, &strain(&subjects), Duration::from_secs(600));
        let handed = fs::read_to_string(folder.path().join("door.handed")).unwrap_or_default();
        (
            answered,
            serde_json::from_str(&handed).unwrap_or(Value::Null),
        )
    }

    #[test]
    fn the_door_is_handed_the_need_keyed_by_its_unit_and_passing_its_cell_over() {
        let (_, handed) = asked(r#"echo '{"need": "n/1"}'"#);
        assert_eq!(handed["key"], "strain/overloaded/HARBOR");
        assert_eq!(handed["asker"], "strain@kestrel");
        assert_eq!(handed["about"], json!(SUBJECTS));
        assert_eq!(handed["near"], "HARBOR");
        assert_eq!(handed["passOver"], json!(["HARBOR"]));
        let text = handed["text"].as_str().unwrap_or_default();
        assert!(
            text.starts_with("HARBOR, a cell on kestrel, was sent 66 messages"),
            "{text}"
        );
        assert!(text.contains("the median cell was sent 6."), "{text}");
        assert!(text.contains("nothing here orders it or you"), "{text}");
    }

    #[test]
    fn a_door_that_ends_0_put_the_need_and_says_who_took_it_or_was_started() {
        let (took, _) = asked(r#"echo '{"need": "strain@kestrel/mx.1", "fit": "SKIFF1"}'"#);
        assert_eq!(
            took,
            Answered::Put {
                need: "strain@kestrel/mx.1".to_owned(),
                took: Some("SKIFF1".to_owned()),
                started: None,
            }
        );
        let (started, _) =
            asked(r#"echo '{"need": "n/2", "fit": null, "started": "TERN01", "more": 1}'"#);
        assert_eq!(
            started,
            Answered::Put {
                need: "n/2".to_owned(),
                took: None,
                started: Some("TERN01".to_owned()),
            }
        );
    }

    #[test]
    fn a_cell_named_by_no_address_is_kept_as_none() {
        let (put, _) = asked(r#"echo '{"need": "n/3", "fit": "a sentence", "started": "x"}'"#);
        assert_eq!(
            put,
            Answered::Put {
                need: "n/3".to_owned(),
                took: None,
                started: None,
            }
        );
    }

    #[test]
    fn a_door_that_ends_75_says_later_and_any_other_end_refuses() {
        let (later, _) = asked("echo 'the start book is full this hour' >&2; exit 75");
        assert_eq!(
            later,
            Answered::Later("it ended 75: the start book is full this hour".to_owned())
        );
        let (refused, _) = asked("echo 'no such asker' >&2; exit 77");
        assert_eq!(
            refused,
            Answered::Refused("it ended 77: no such asker".to_owned())
        );
    }

    #[test]
    fn an_answer_that_names_no_need_is_a_refusal_though_the_door_ended_0() {
        for said in [
            "",
            "echo started",
            r#"echo '{"fit": "SKIFF1"}'"#,
            r#"echo '{"need": "an id of words"}'"#,
            r#"echo '{"need": ""}'"#,
        ] {
            let (answered, _) = asked(said);
            assert!(
                matches!(&answered, Answered::Refused(why) if why.starts_with("it ended 0 and")),
                "{said:?} was read as {answered:?}"
            );
        }
    }

    #[test]
    fn a_door_past_its_time_is_stopped_and_refused() {
        let (folder, door) = door("sleep 600");
        let subjects = subjects();
        // Three seconds, since a loaded machine starts a shell late and
        // the door must be running before it is stopped.
        let answered = put(&door, &strain(&subjects), Duration::from_secs(3));
        assert_eq!(
            answered,
            Answered::Refused("it was stopped at its time".to_owned()),
            "in {}",
            folder.path().display()
        );
    }

    #[test]
    fn a_door_that_isnt_there_is_a_refusal_that_says_so() {
        let subjects = subjects();
        let answered = put(
            Path::new("/nonexistent/door"),
            &strain(&subjects),
            Duration::from_secs(600),
        );
        assert!(
            matches!(&answered, Answered::Refused(why) if why.starts_with("it couldn't be run")),
            "{answered:?}"
        );
    }

    #[test]
    fn the_need_s_words_hold_the_counts_the_cell_and_the_unit_and_no_more_of_them() {
        let subjects = subjects();
        let words = words(&strain(&subjects));
        for held in [
            "66 messages",
            "sent 6.",
            "`strain/overloaded/HARBOR`",
            "on kestrel",
        ] {
            assert!(words.contains(held), "{held:?} is missing from: {words}");
        }
        assert!(
            !words.contains("tern:"),
            "a cell's own subjects are no words of the need: {words}"
        );
    }
}
