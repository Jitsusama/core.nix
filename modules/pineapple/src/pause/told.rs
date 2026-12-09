//! The lines Joel is told of a stop on everything: the one line of a
//! stop or its undo, naming the machines whose sessions park and each
//! step a machine couldn't take, and the line of agents' starts refused
//! again while a stop stands.

use super::words::{CUT, LINE_MOST, and, cut, listed, named, one_line};
use super::{Took, undoing};

/// A machine nothing here is a record to ask with
/// ([`undoing::NO_RECORD`]), in the realm it was reached in, and the
/// stops whose records it is owed, each once.
struct Owed<'a> {
    machine: &'a str,
    realm: Option<&'a str>,
    stops: Vec<String>,
}

impl Owed<'_> {
    /// The machine as the line names it: its realm and the stops whose
    /// records are owed back in brackets by its name, each stop's id
    /// as [`named`] says names, so one can't write a line of its own.
    fn said(&self) -> String {
        let machine = one_line(self.machine, " ");
        let stops = named(&self.stops);
        match self.realm {
            Some(realm) => format!("{machine} (in {}, for {stops})", one_line(realm, " ")),
            None => format!("{machine} (for {stops})"),
        }
    }
}

/// The machines whose sessions park for a stop that `took`, each once.
#[must_use]
pub fn recorded(took: &[Took]) -> Vec<&str> {
    let mut machines: Vec<&str> = Vec::new();
    for one in took.iter().filter(|one| one.recorded) {
        if !machines.contains(&one.machine.as_str()) {
            machines.push(&one.machine);
        }
    }
    machines
}

/// The one line Joel is told of a stop or its undo, `act` as
/// "stopping", or for an undo "resuming", or another word where its
/// sessions stay stopped: how many sessions, on which machines, and
/// each step a machine couldn't take, with why, and for "resuming"
/// that it is tried again each minute, or, where a step says the
/// stop's own record can't be read or reads as standing, not until
/// what that step waits on ([`undoing::until`]), since no look undoes
/// before. A step beside such a one is said tried by no look meanwhile:
/// a look undoes nothing while any stop not yet undone stands or went
/// unread. One stop's undo has every machine wait so or none, so that
/// is said only of several stops' undos given as one, as a resume
/// Joel typed gives them, and of another stop's step than the one
/// whose record it is. The machines nothing
/// here is a record to ask with ([`undoing::NO_RECORD`]) are said last
/// and together, so its words are said once however many they are,
/// and without the minute's try: the stop's record is read for again
/// each minute, and those words say themselves what ends the wait.
/// Each is named once for each realm it was reached in, with each
/// stop that reached it there with no record, by id and once however
/// often that stop names it, since it is that stop's record that is
/// owed back; its realm is said in the same brackets by its name, so
/// one named with a realm isn't read as lending it to those named
/// before it. Where the line runs past [`LINE_MOST`], the steps before
/// those machines are cut first, down to half the line, so the
/// machines owed a record and the stops they are owed stay ahead of
/// what is cut.
#[must_use]
pub fn said(act: &str, took: &[Took], sessions: Option<usize>) -> String {
    said_held(act, took, sessions, false)
}

/// As [`said`], where `held` says a look undoes nothing for what no
/// step here says: a stop not yet undone went unread where its undo
/// read its record by name ([`super::typed::Beside`]).
pub(super) fn said_held(act: &str, took: &[Took], sessions: Option<usize>, held: bool) -> String {
    let reached = recorded(took);
    let count = match sessions {
        Some(1) => "1 session".to_owned(),
        Some(count) => format!("{count} sessions"),
        None => "every session".to_owned(),
    };
    let mut line = if reached.is_empty() {
        format!("{act} nothing fully")
    } else {
        format!("{act} {count} on {}", and(&reached))
    };
    let after = if act == "resuming" {
        ", tried again each minute"
    } else {
        ""
    };
    // A look undoes nothing while one stop's record is unread or
    // reads as standing, so no step of another stop is tried either.
    let held = held
        || took
            .iter()
            .any(|one| one.failed.iter().any(|step| undoing::may_stand(step)));
    let mut unasked: Vec<Owed> = Vec::new();
    for one in took.iter().filter(|one| !one.failed.is_empty()) {
        if one.failed == [undoing::NO_RECORD] {
            let (machine, realm) = (one.machine.as_str(), one.realm.as_deref());
            let at = unasked
                .iter()
                .position(|owed| (owed.machine, owed.realm) == (machine, realm))
                .unwrap_or_else(|| {
                    unasked.push(Owed {
                        machine,
                        realm,
                        stops: Vec::new(),
                    });
                    unasked.len() - 1
                });
            if !unasked[at].stops.contains(&one.stop) {
                unasked[at].stops.push(one.stop.clone());
            }
            continue;
        }
        let machine = one_line(&one.machine, " ");
        let at = match &one.realm {
            Some(realm) => format!("{machine} in {}", one_line(realm, " ")),
            None => machine,
        };
        let waits = one.failed.iter().find_map(|step| undoing::until(step));
        let so = if let Some(until) = waits.filter(|_| act == "resuming") {
            until
        } else if held && act == "resuming" {
            undoing::HELD_BACK
        } else if one.recorded || act != "stopping" {
            after
        } else if !one.reached {
            ", so its agents run on"
        } else {
            ", so its agents may run on"
        };
        line = format!("{line}; {at} {}{so}", one.failed.join(", "));
    }
    if !unasked.is_empty() {
        let unasked: Vec<String> = unasked.iter().map(Owed::said).collect();
        let owed = format!("; {} {}", listed(&unasked), undoing::NO_RECORD);
        // What a cut adds is left room for, so the whole isn't cut twice.
        let room = LINE_MOST.saturating_sub(owed.chars().count() + CUT.len());
        line = format!("{}{owed}", cut(line, room.max(LINE_MOST / 2)));
    }
    cut(line, LINE_MOST)
}

/// The line Joel is told when agents' starts in `realms`, found open
/// while a stop stands, were refused again.
#[must_use]
pub fn refused_again(realms: &[String]) -> String {
    let named: Vec<&str> = realms
        .iter()
        .map(String::as_str)
        .filter(|realm| !realm.is_empty())
        .collect();
    if named.is_empty() {
        "refused agents' starts again, open while a stop stands".to_owned()
    } else {
        format!(
            "refused agents' starts again in {}, open while a stop stands",
            and(&named)
        )
    }
}
