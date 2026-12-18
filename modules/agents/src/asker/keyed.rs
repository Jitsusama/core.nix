//! A portal's key that answers what a session asks the person: the one
//! press a portal makes that is said to the node as pressed on a
//! surface of theirs.
//!
//! A session whose harness draws nothing shows its approval in no
//! panel of its own, so the portal that draws it is where it is
//! answered, and the session takes a pick for one only from a surface
//! the node vouches. The node vouches a surface only on this daemon's
//! word, so the portal asks here, as the shell does, and says a key of
//! the person's made the press (`keyed`, true). The word goes on only
//! where the connection is a portal's as a sprout's is proved
//! ([`super::a_portal`]): its program, in a terminal window of the
//! person's own.
//!
//! Only an answer. Every other press a portal might say a key made
//! goes as it did, naming no surface and said in the journal
//! (peered.rs's `pressed_on`): a portal pauses, stops and talks to a
//! session by the node, and nothing here is asked to vouch those.
//!
//! What it holds to is what a portal's proof holds to (asker.rs), and
//! no more: a fence against habit and mistakes. A command a session
//! runs fenced reaches neither this socket nor a terminal's, and has
//! no window to type into. One that can type into a window of the
//! person's answers the same approval in its session's own panel
//! today.
//!
//! A portal's own program that isn't shown to be in such a window may
//! be the person's, refused by a proof that read their desk wrong, so
//! the journal is told what was read of it ([`UNSHOWN`]): a key of
//! theirs that vouched nothing is seen where it happened.

use std::io;
use std::os::unix::net::UnixStream;

use serde_json::Value;

use super::Seen;

/// The ask that answers what a session asks (acts.rs).
const ANSWER: &str = "answer";

/// How a refusal opens where the sender is the portal's program and
/// isn't shown to be in a window: what the journal's line is told by.
pub const UNSHOWN: &str = "the portal isn't shown to be in a terminal window of the person's own";

/// Whether the process at the other end of `stream` is a portal in a
/// terminal window of the person's own, as a sprout's is proved
/// ([`super::a_portal`]), for a press no asker is told the refusal of.
///
/// # Errors
///
/// Why not, as [`super::a_portal`] says it, but for the portal's
/// program not shown to be in a window: what was read of it
/// ([`unshown`]).
pub fn a_portal(stream: &UnixStream) -> Result<(), String> {
    super::proved(stream, |seen, uid| {
        judged(seen, uid, || super::main_pid_of(super::SESSIONS_TERMINAL))
    })
}

/// Whether `seen` is a portal in a window of the person's, or why not:
/// [`super::portal_or_why`]'s words, and [`unshown`]'s in place of
/// the ones that say only that it wasn't shown to be in a window.
fn judged(
    seen: &Seen,
    uid: u32,
    sessions_terminal: impl FnOnce() -> io::Result<u32>,
) -> io::Result<Result<(), String>> {
    let told = super::portal_or_why(seen, uid, sessions_terminal)?;
    Ok(told.map_err(|why| match why {
        super::UNWINDOWED => unshown(seen),
        other => other.to_owned(),
    }))
}

/// What was read of `seen`, a portal's program not shown to be in a
/// window of the person's: where it runs, and the terminal it runs
/// under, which its scope would name.
fn unshown(seen: &Seen) -> String {
    let unified = |line: &str| line.strip_prefix("0::").map(str::to_owned);
    let cgroup = seen.cgroup.lines().find_map(unified);
    let none = || "none".to_owned();
    let terminal = seen.terminal.map_or_else(none, |pid| pid.to_string());
    let cgroup = cgroup.unwrap_or_else(none);
    format!("{UNSHOWN}: it runs in {cgroup}, under the terminal {terminal}")
}

/// The surface the answer `said` is told the node as pressed on: a
/// portal's, where it says a key of the person's made it and `portal`,
/// what asker.rs makes of its connection, takes it for one. None for
/// any other ask, for an answer that says no key made it, and where
/// `portal` doesn't, which is asked only of a keyed answer. A refusal
/// of the portal's own program ([`UNSHOWN`]) is handed to `journal`
/// in one line, with the reason it is paced by.
pub fn by_a_portal(
    said: &Value,
    portal: impl FnOnce() -> Result<(), String>,
    journal: impl FnOnce(String, &str),
) -> Option<&'static str> {
    if said["ask"] != ANSWER || said["keyed"] != Value::Bool(true) {
        return None;
    }
    match portal() {
        Ok(()) => Some(super::PORTAL),
        Err(why) => {
            if why.starts_with(UNSHOWN) {
                journal(unvouched(&why), UNSHOWN);
            }
            None
        }
    }
}

/// What the journal says of a portal's keyed answer steered naming no
/// surface, and `why`.
fn unvouched(why: &str) -> String {
    format!("agents: an answer a portal's key gave is steered naming no surface, since {why}")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A portal's connection, and one that is none.
    const PROVED: fn() -> Result<(), String> = || Ok(());
    const UNPROVED: fn() -> Result<(), String> = || Err(crate::asker::UNPROVED.to_owned());

    /// A journal that is to be told nothing.
    const UNTOLD: fn(String, &str) = |line, why| panic!("the journal was told {line:?}, {why:?}");

    #[test]
    fn a_keyed_answer_a_portal_sent_is_said_as_pressed_on_a_portal() {
        let answer = json!({"ask": "answer", "address": "P9R1KI", "keyed": true});
        assert_eq!(by_a_portal(&answer, PROVED, UNTOLD), Some("portal"));
    }

    #[test]
    fn an_unproved_process_that_says_a_key_made_its_answer_presses_on_no_portal() {
        let answer = json!({"ask": "answer", "address": "P9R1KI", "keyed": true});
        assert_eq!(by_a_portal(&answer, UNPROVED, UNTOLD), None);
        // The launcher's own keyed answer, and a sender nothing could read.
        for why in [crate::asker::REFUSED, "who asked can't be told: no bus"] {
            let named = by_a_portal(&answer, || Err(why.to_owned()), UNTOLD);
            assert_eq!(named, None, "{why}");
        }
    }

    const PORTALS: &str = "/nix/store/9n2nmpm3-portal-0.1.0/bin/portal";
    const APPS: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice";

    /// The portal read standing on a desk, in a window of a terminal
    /// of the person's own, but for the terminal it runs under.
    fn under(terminal: Option<u32>) -> Seen {
        Seen {
            pid: 2_875_021,
            parent: 2_874_914,
            cgroup: format!("0::{APPS}/kitty-2874914-0.scope\n"),
            exe: PORTALS.to_owned(),
            terminal,
        }
    }

    #[test]
    fn a_portals_own_program_not_shown_to_be_in_a_window_is_said_in_the_journal() {
        let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
        let read = |seen: &Seen| judged(seen, 1000, unasked).expect("not asked");
        assert_eq!(read(&under(Some(2_874_914))), Ok(()), "as it stands there");
        let scope = format!("{APPS}/kitty-2874914-0.scope");
        let named = format!("{UNSHOWN}: it runs in {scope}, under the terminal none");
        assert_eq!(read(&under(None)), Err(named.clone()), "a scope only named");
        let other = format!("{UNSHOWN}: it runs in {scope}, under the terminal 31000");
        assert_eq!(read(&under(Some(31_000))), Err(other), "another's window");
        let nowhere = Seen {
            cgroup: "1:name=systemd:/x\n".to_owned(),
            ..under(None)
        };
        let none = format!("{UNSHOWN}: it runs in none, under the terminal none");
        assert_eq!(read(&nowhere), Err(none), "no unified line");
        let shell = Seen {
            exe: "/nix/store/hasnvc0j-bash-5.3p20/bin/bash".to_owned(),
            ..under(Some(2_874_914))
        };
        let unproved = Err(crate::asker::UNPROVED.to_owned());
        assert_eq!(read(&shell), unproved, "another program is told as it was");
        // The journal hears it once, paced by the one reason.
        let told = std::cell::RefCell::new(Vec::new());
        let journal = |line: String, why: &str| told.borrow_mut().push((line, why.to_owned()));
        let answer = json!({"ask": "answer", "address": "P9R1KI", "keyed": true});
        let surface = by_a_portal(&answer, || Err(named.clone()), journal);
        assert_eq!(surface, None, "it vouches nothing");
        let line = format!(
            "agents: an answer a portal's key gave is steered naming no surface, since {named}"
        );
        assert_eq!(told.into_inner(), [(line, UNSHOWN.to_owned())]);
    }

    #[test]
    fn an_answer_no_key_made_and_any_other_press_name_no_portal_and_ask_nothing() {
        let asked = std::cell::Cell::new(0);
        let portal = || {
            asked.set(asked.get() + 1);
            Ok(())
        };
        let unkeyed = json!({"ask": "answer", "address": "P9R1KI"});
        assert_eq!(
            by_a_portal(&unkeyed, portal, UNTOLD),
            None,
            "no key made it"
        );
        let worded = json!({"ask": "answer", "address": "P9R1KI", "keyed": "true"});
        assert_eq!(
            by_a_portal(&worded, portal, UNTOLD),
            None,
            "a word is no yes"
        );
        for press in crate::acts::PRESSED {
            let other = json!({"ask": press, "address": "P9R1KI", "keyed": true});
            let named = by_a_portal(&other, portal, UNTOLD);
            assert_eq!(named.is_some(), press == "answer", "a keyed {press}");
        }
        assert_eq!(
            asked.get(),
            1,
            "who sent it is asked of a keyed answer alone"
        );
    }
}
