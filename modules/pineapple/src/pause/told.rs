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
    /// An id is said as the record of what its stop paused here gives
    /// it, which pineapple writes: one that says nothing names nothing.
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
/// before it. Where the line would run past [`LINE_MOST`] the steps
/// before those machines give way first and then the machines, never
/// the words that say what they are owed ([`owing`]).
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
        line = owing(line, &unasked);
    }
    cut(line, LINE_MOST)
}

/// `line`, the steps said so far, and after them the machines `owed`
/// a record with the words that say so ([`undoing::NO_RECORD`]). Where
/// the whole fits [`LINE_MOST`] it is said whole. Where it wouldn't,
/// the steps give way first, cut down to what the rest leaves them
/// and never under half the line, and then the machines, named as far
/// as fit with the rest counted ([`fitted`]), so the line keeps its
/// bound, a cut falls among the steps alone, and the words that say a
/// record is owed and what ends the wait are said whole. Half a line
/// has room for one machine with its stops, each kept short as they
/// are, so the first owed is named whatever the steps hold.
fn owing(line: String, owed: &[Owed]) -> String {
    let names: Vec<String> = owed.iter().map(Owed::said).collect();
    let count = |said: &str| said.chars().count();
    // What is said beside the steps and the machines' names.
    let fixed = count("; ") + count(" ") + count(undoing::NO_RECORD);
    let list = count(&listed(&names));
    let steps = count(&line);
    // What the rest leaves the steps, which only a line past its
    // bound has them pass, and never under half of it.
    let room = LINE_MOST.saturating_sub(fixed + list).max(LINE_MOST / 2);
    let line = if steps > room {
        // A cut adds its mark to what it keeps.
        cut(line, room - CUT.len())
    } else {
        line
    };
    let room = LINE_MOST.saturating_sub(count(&line) + fixed);
    format!("{line}; {} {}", fitted(&names, room), undoing::NO_RECORD)
}

/// The machines `names` as [`listed`] joins them, whole where that
/// fits `room` characters, and else as many of the first as fit with
/// how many more there are, so a list too long for its line says how
/// many it left unnamed where a cut would lose them uncounted.
fn fitted(names: &[String], room: usize) -> String {
    let whole = listed(names);
    if whole.chars().count() <= room {
        return whole;
    }
    let told = |kept: usize| {
        let mut told = names[..kept].to_vec();
        told.push(match (kept, names.len() - kept) {
            (0, 1) => "1 machine".to_owned(),
            (0, rest) => format!("{rest} machines"),
            (_, 1) => "1 more machine".to_owned(),
            (_, rest) => format!("{rest} more machines"),
        });
        listed(&told)
    };
    // Each name more makes what is told longer, so the most that fit
    // is where fitting ends.
    let fewer: Vec<usize> = (0..names.len()).collect();
    let fits = |kept: &usize| told(*kept).chars().count() <= room;
    told(fewer.partition_point(fits).saturating_sub(1))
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

#[cfg(test)]
mod tests {
    use super::fitted;

    #[test]
    fn a_list_too_long_for_its_room_names_the_first_and_counts_the_rest() {
        let names = ["mac", "studio", "a-machine-with-a-long-name"].map(str::to_owned);
        let whole = "mac, studio and a-machine-with-a-long-name";
        let said: Vec<String> = [whole.len(), whole.len() - 1, 30, 29, 23, 22, 0]
            .iter()
            .map(|room| fitted(&names, *room))
            .collect();
        assert_eq!(
            said,
            [
                whole,
                "mac, studio and 1 more machine",
                "mac, studio and 1 more machine",
                "mac and 2 more machines",
                "mac and 2 more machines",
                "3 machines",
                "3 machines"
            ],
            "a list that fits its room is said whole; one character short of that, and \
             down to what it then says, the last machine is counted; then each fewer \
             named as the room shrinks, to the character, until none is and all are \
             counted, which is said whatever the room"
        );
        assert_eq!(
            fitted(&names[..1], 0),
            "1 machine",
            "one machine that doesn't fit is counted as one"
        );
    }
}
