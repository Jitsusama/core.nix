//! Whether pi draws the session of new work the window starts. Pi
//! draws it, as it draws any, unless the window was started with
//! `PORTAL_SPROUTS_SCREEN=none`: its work is then asked for a
//! session with no screen of pi's, as `mycelium sprout --screen
//! none` asks one, which the window opens as its record and draws
//! itself, pi's screen one command away (`:Pi`). Joel, 14 December
//! 2026: "i will want us to controll ALL rendering", and "treat a
//! session as a ostiole buffer in reality".
//!
//! It is a variable and no word of `:Sprout` while such a session
//! is read working on no machine of his: a window he starts is
//! started without it, so his own work begins as it did, and one
//! started to read such a session working says it once, for all
//! the work it starts.
//!
//! Such work is the node's command's alone to ask. The agents
//! daemon's ask has no word for it, and tells the node which
//! surface asked, where the node starts no such session for an ask
//! that names its asker; so neither the daemon nor the node's own
//! socket (node.rs) is asked, and the journal is told that as it
//! is told of any work the command was asked for. A node from
//! before the word starts nothing, and the line says so in its
//! command's words.

use std::ffi::OsString;

/// The variable that says the work this window starts has sessions
/// with no screen of pi's, where its value is [`NONE`]. Any other
/// value says nothing, and pi draws them.
pub(super) const SCREEN: &str = "PORTAL_SPROUTS_SCREEN";

/// The one value [`SCREEN`] takes, which is the one the node's own
/// `--screen` takes.
const NONE: &str = "none";

/// What asks the node's command for a session with no screen of
/// pi's: one word with its `=`, as the place is.
const WORD: &str = "--screen=none";

/// Why the agents daemon isn't asked for such work, as the journal
/// is told it.
pub(super) const UNASKED: &str = "agents asks for no session without a screen of pi's";

/// Whether pi draws the session of work asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Draws {
    /// It does, as it draws any session.
    Pi,
    /// It draws nothing: the window draws all there is to see.
    Nothing,
}

impl Draws {
    /// What `said`, the value of [`SCREEN`] where it is set, says
    /// of the work this window starts.
    pub(super) fn said(said: Option<OsString>) -> Self {
        if said.is_some_and(|said| said == NONE) {
            Self::Nothing
        } else {
            Self::Pi
        }
    }

    /// The word the node's command is asked by, where there is one.
    pub(super) fn word(self) -> Option<&'static str> {
        (self == Self::Nothing).then_some(WORD)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use serde_json::{Value, json};

    use super::super::agents::tests::{Does, door};
    use super::super::tests::mend;
    use super::super::{Doors, Road, Started, by_either, started};
    use super::*;
    use crate::cells::tests::work;
    use crate::journal;
    use crate::journal::tests::{gone, listening, next};
    use crate::shell::tests::stand_in;

    #[test]
    fn only_the_one_value_asks_for_a_session_pi_draws_nothing_of() {
        let said = |value: &str| Draws::said(Some(OsString::from(value)));
        assert_eq!(Draws::said(None), Draws::Pi, "a window started without it");
        assert_eq!(said("none"), Draws::Nothing, "its one value");
        for other in ["", "None", "none ", "pi", "1"] {
            assert_eq!(said(other), Draws::Pi, "{other:?} was read as none");
        }
        assert_eq!(Draws::Pi.word(), None, "a word for a session pi draws");
        assert_eq!(Draws::Nothing.word(), Some("--screen=none"), "the word");
    }

    /// A command standing in for the node's: each ask is a line of
    /// its words in `asks`, and it answers `says`, or `refuses`
    /// where one is given and the work is asked to need a cloud
    /// machine.
    fn node(asks: &Path, says: &Value, refuses: Option<&Value>) -> Command {
        let quoted = |said: &Value| said.to_string().replace('\'', "'\\''");
        let refuses = quoted(refuses.unwrap_or(says));
        stand_in(&format!(
            "echo \"$0 $*\" >> '{}'; case \" $0 $* \" in *' --need=cloud '*) echo '{refuses}';; \
             *) echo '{}';; esac",
            asks.display(),
            quoted(says)
        ))
    }

    /// The work started on the kestrel, as the node's command says.
    fn on_kestrel() -> (Value, Started) {
        let says = json!({"Ok": {"Started": {"machine": "kestrel", "held": "fc4a5671"}}});
        let started = Started {
            machine: "kestrel".to_owned(),
            held: "fc4a5671".to_owned(),
            address: None,
            by: Road::Command,
        };
        (says, started)
    }

    #[test]
    fn work_pi_draws_nothing_of_is_asked_of_the_command_alone_by_its_word_and_journalled() {
        let (heard, journal, folder) = listening("sprout-undrawn");
        let asks = folder.join("asks");
        // A daemon listens and would answer for it: it isn't asked.
        let tern = json!({"id": 1, "sprouted": {"machine": "tern", "held": "0a0a0a0a"}});
        let door = door("undrawn", Does::Says(vec![tern]));
        let socket = Some(door.socket.as_path());
        let (says, on_kestrel) = on_kestrel();
        let undrawn = (&mend(), Draws::Nothing);
        let command = node(&asks, &says, None);
        let doors = Doors::daemon(socket);
        let started = by_either(doors, command, &journal, work(), undrawn, None);
        assert_eq!(started, Ok(on_kestrel), "the start the command answered");
        assert_eq!(door.asked(), None, "the daemon was asked for it");
        let asked = std::fs::read_to_string(&asks).expect("the asks it kept");
        let words = "--realm work sprout -o json --need=cloud --screen=none -- ";
        let words = format!("{words}mend the gate's hinge\n");
        assert_eq!(asked, words, "the words the command was asked by");
        let entry = next(&heard).expect("an entry for work asked by the command");
        let why = format!(
            "MESSAGE=new work is asked by the node's command, not through agents: {UNASKED}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_BY=command\n\
             PORTAL_AGENTS={UNASKED}\n"
        );
        assert_eq!(entry, why, "what the journal is told of the road");
        assert_eq!(next(&heard), None, "more was journalled of it");
        gone(&folder);
    }

    #[test]
    fn a_window_started_with_the_variable_asks_its_work_so_and_one_without_it_as_ever() {
        let (heard, _journal, folder) = listening("sprout-undrawn-set");
        let asks = folder.join("asks");
        let (says, on_kestrel) = on_kestrel();
        // No runtime folder is named, so no daemon is there to ask.
        let login = |screen: Option<&'static str>| {
            let journal = folder.join("socket").into_os_string();
            move |name: &str| match name {
                "PORTAL_SPROUTS_SCREEN" => screen.map(OsString::from),
                journal::ELSEWHERE => Some(journal.clone()),
                _ => None,
            }
        };
        let command = || node(&asks, &says, None);
        let undrawn = started(work(), None, &mend(), command(), login(Some("none")));
        assert_eq!(undrawn, Ok(on_kestrel.clone()), "the start it answered");
        let drawn = started(work(), None, &mend(), command(), login(None));
        assert_eq!(drawn, Ok(on_kestrel), "the start it answered, pi drawing");
        let asked = std::fs::read_to_string(&asks).expect("the asks it kept");
        let asked: Vec<&str> = asked.lines().collect();
        assert_eq!(asked.len(), 2, "one ask a start: {asked:?}");
        assert!(asked[0].contains(" --screen=none -- "), "{asked:?}");
        assert!(!asked[1].contains("--screen"), "{asked:?}");
        let entries: Vec<String> = std::iter::from_fn(|| next(&heard)).collect();
        assert_eq!(entries.len(), 2, "each ask's road: {entries:?}");
        assert!(entries[0].contains(UNASKED), "why the first: {entries:?}");
        assert!(!entries[1].contains(UNASKED), "why the second: {entries:?}");
        gone(&folder);
    }

    #[test]
    fn work_asked_once_more_with_no_cloud_machine_keeps_the_word() {
        let (heard, journal, folder) = listening("sprout-undrawn-cloudless");
        let asks = folder.join("asks");
        let takes_none = "nowhere: skiff hasn't said a cloud machine";
        let refused = json!({"Refused": {"code": "no_machine", "why": takes_none}});
        let (says, on_kestrel) = on_kestrel();
        let undrawn = (&mend(), Draws::Nothing);
        let command = node(&asks, &says, Some(&refused));
        let doors = Doors::daemon(None);
        let started = by_either(doors, command, &journal, work(), undrawn, None);
        assert_eq!(started, Ok(on_kestrel), "begun where a machine takes it");
        let asked = std::fs::read_to_string(&asks).expect("the asks it kept");
        let asked: Vec<&str> = asked.lines().collect();
        let again = "--realm work sprout -o json --screen=none -- mend the gate's hinge";
        assert_eq!(asked.len(), 2, "asked once more and no oftener: {asked:?}");
        assert!(
            asked[0].contains(" --need=cloud --screen=none -- "),
            "{asked:?}"
        );
        assert_eq!(asked[1], again, "the second ask's words");
        let entries = std::iter::from_fn(|| next(&heard)).count();
        assert_eq!(entries, 3, "each ask's road, and why it was asked again");
        gone(&folder);
    }
}
