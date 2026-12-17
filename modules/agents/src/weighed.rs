//! What a weighing found moved, of what the rows read, which decides
//! how much the making it calls for makes (floor.rs), and the fields
//! of a session that say so. The sessions say how they do far more
//! often than anything else moves: in a minute at rest they were said
//! again 545 times, and all but 18 of the 1,635 fields that moved,
//! beyond when each was said, were of how they do (journal,
//! 2026-12-16). So what moved is told apart by its fields, and each
//! kind is made no more of than it can bring.

use crate::turns::Weighing;

/// The fields by which a session says how it does (turns.rs's
/// `differing` names them so): its step and what it is doing, how busy
/// its machine is, what it spent, what it holds, and whether it works
/// or listens and since when. None decides whether a record only a
/// whole making makes (served.rs's `WHOLE`) is there but a fold's,
/// which is looked for (served.rs's `lacks`), or its reach, named
/// apart (turns.rs); a field not named here may bring a row, so what
/// it moves is made with the rows.
pub const DOING: [&str; 18] = [
    "step",
    "doing",
    "since",
    "told",
    "state",
    "presence.step",
    "presence.doing",
    "presence.strip",
    "presence.trees",
    "presence.stepDetail",
    "presence.load",
    "presence.footer",
    "presence.usage",
    "presence.changed",
    "presence.waits",
    "presence.since",
    "presence.state",
    "presence.busy",
];

/// Those of [`DOING`] that no record told at once reads (served.rs's
/// `LIGHT`), nor the laying that looks for a fold to come: what a
/// session is at, what it spent and how busy its machine is, which
/// only a row, a drawer or a place shows. They were most of what
/// moved at rest: of the sessions said again in a minute, 102 moved
/// by their footer, 91 by their usage and 59 by their step, against
/// 38 by whether they work or listen, and 30 of the minute's 55
/// makings moved no record (journal, 2026-12-17). Whether a session
/// works, listens or is parked is not among them, since that may fold
/// it away, and nor is what it waits on, left out for want of a case.
pub const PACED: [&str; 14] = [
    "step",
    "doing",
    "since",
    "told",
    "presence.step",
    "presence.doing",
    "presence.strip",
    "presence.trees",
    "presence.stepDetail",
    "presence.load",
    "presence.footer",
    "presence.usage",
    "presence.changed",
    "presence.since",
];

/// Whether `field` is one of `fields` or a field under one.
fn among(fields: &[&str], field: &str) -> bool {
    let under = |one: &str| {
        field
            .strip_prefix(one)
            .is_some_and(|rest| rest.starts_with('.'))
    };
    fields.iter().any(|one| field == *one || under(one))
}

/// Whether `field`, one a session said read otherwise, says only how
/// it does ([`DOING`]): one of those, or a field under one.
#[must_use]
pub fn doing(field: &str) -> bool {
    among(&DOING, field)
}

/// Whether `field` says only what a watch is told of at its pace
/// ([`PACED`]): one of those, or a field under one.
#[must_use]
pub fn paced(field: &str) -> bool {
    among(&PACED, field)
}

/// What is heard beside the sessions that brings no record but a row
/// or one told at once (served.rs's `LIGHT`): which windows are open,
/// on which workspaces and screens, and how the teams are shaped.
/// Each orders the rows and says what a row reads, and the windows
/// decide what is kept to reopen, all of which a making of the rows
/// or a light one makes; Landed, the talks and a drawer's facts read
/// none of them. Made whole for each, they were most of the 11 to 13
/// whole makings a minute made at rest for more than the sessions
/// moving, where six keep the launcher's pace (journal, 2026-12-17).
/// Recent reads which sessions are to reopen, so one a window brings
/// to it is told at the pace, as one a session's closing brings is.
pub const LAID: [&str; 4] = ["windows", "workspaces", "screens", "teams"];

/// What a weighing found moved, of what the rows read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// Nothing.
    Nothing,
    /// Only what sessions already held say that no record told at once
    /// reads ([`PACED`]), which brings no record and moves none of
    /// those: it is owed the whole making a watch's pace asks, and
    /// none before it.
    Paced,
    /// Only how sessions already held are doing ([`DOING`]), which
    /// brings no record but a fold a light making looks for.
    Doing,
    /// The sessions, by more than how they do: one begun or gone, or
    /// a field that may decide a row; or what is heard beside them
    /// that may ([`LAID`]). It brings no record but a row.
    Rows,
    /// More than that, which may bring any record.
    More,
}

impl Moved {
    /// What a weighing `found` moved, `moved` saying whether anything
    /// did: only how sessions already held are doing where the sessions
    /// alone moved, by fields that each say so ([`doing`]) and by
    /// nothing beside them, and only what is told at a pace where each
    /// field is one of those ([`paced`]); the rows where they moved by
    /// any other field, or where what moved beside them brings no
    /// more than a row ([`LAID`]); else more, as wherever it can't be
    /// told, since a record told late is worse than a making to spare.
    #[must_use]
    pub fn of(found: &Weighing, moved: bool) -> Self {
        let beside = |laid: bool| {
            let one = |(source, moved): &(&str, bool)| {
                *moved && *source != "sessions" && LAID.contains(source) == laid
            };
            found.heard.iter().any(one)
        };
        let laid = beside(true);
        let more = found.beside || !found.came.is_empty() || beside(false);
        let all = |says: fn(&str) -> bool| found.fields.iter().all(|one| says(one));
        match (moved, more || found.fields.is_empty() && !laid) {
            (false, _) => Self::Nothing,
            (true, true) => Self::More,
            (true, false) if laid => Self::Rows,
            (true, false) if all(paced) => Self::Paced,
            (true, false) if all(doing) => Self::Doing,
            (true, false) => Self::Rows,
        }
    }
}

impl From<bool> for Moved {
    /// Whether anything moved, where what did isn't told apart.
    fn from(moved: bool) -> Self {
        if moved { Self::More } else { Self::Nothing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A record new to a watch is told at once whatever its pace, so a
    // making is light only where what moved can bring none, of the
    // rows alone only where a row is all it can bring, and none at all
    // only where nothing told at once reads what moved.
    #[test]
    fn only_how_sessions_held_do_is_less_than_more() {
        let found = |heard: &[(&'static str, bool)], fields: &[&str]| Weighing {
            heard: heard.to_vec(),
            fields: fields.iter().map(|one| (*one).to_owned()).collect(),
            ..Weighing::default()
        };
        let sessions = [("sessions", true)];
        let doing = found(&sessions, &["presence.step", "presence.load.now", "state"]);
        let paced = found(
            &sessions,
            &["presence.step", "presence.footer.right", "told"],
        );
        let due = Weighing {
            came: vec!["due"],
            ..paced.clone()
        };
        let landed = Weighing {
            beside: true,
            ..paced.clone()
        };
        let of = |found: &Weighing| Moved::of(found, true);
        assert_eq!(
            [
                of(&paced),
                of(&doing),
                of(&found(
                    &sessions,
                    &["presence.usage.turns", "presence.busy"]
                )),
                of(&found(&sessions, &["presence.waits"])),
                Moved::of(&paced, false),
                of(&found(&sessions, &["presence.step", "new"])),
                of(&found(&sessions, &["gone"])),
                of(&found(&sessions, &["standing"])),
                of(&found(&sessions, &["presence.stepped"])),
                of(&found(&sessions, &[])),
                of(&found(&[("sessions", true), ("windows", true)], &["step"])),
                of(&found(&[("teams", true), ("screens", true)], &[])),
                of(&found(&[("workspaces", true), ("talks", true)], &[])),
                of(&found(&[("sessions", true), ("windows", false)], &["step"])),
                of(&due),
                of(&landed),
            ],
            [
                Moved::Paced,
                Moved::Doing,
                Moved::Doing,
                Moved::Doing,
                Moved::Nothing,
                Moved::Rows,
                Moved::Rows,
                Moved::Rows,
                Moved::Rows,
                Moved::More,
                Moved::Rows,
                Moved::Rows,
                Moved::More,
                Moved::Paced,
                Moved::More,
                Moved::More,
            ],
            "a step, a footer and when it was told are told at a pace; a state, \
             whether it is busy and what it waits on, with them or alone, are how \
             sessions do; nothing where nothing moved; a session begun or gone, how \
             one stands and a field not known may bring a row; no field named is \
             more; a window moved with a step, and the teams and screens alone, may \
             bring a row and no more; a workspace moved with a talk is more; a \
             window heard that moved nothing is not; a time come due and a landing \
             seen are each more"
        );
    }

    #[test]
    fn what_is_told_at_a_pace_is_of_how_sessions_do() {
        let beyond: Vec<&str> = PACED.into_iter().filter(|one| !doing(one)).collect();
        assert_eq!(
            (
                beyond,
                paced("presence.usage.pi.cost.usd"),
                paced("presence.stepped")
            ),
            (Vec::new(), true, false),
            "each field told at a pace is one of how a session does, a field under \
             one is too, and one only spelt alike is not"
        );
    }
}
