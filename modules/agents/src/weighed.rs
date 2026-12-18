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
/// its machine is, what it spent, what it holds, what it landed, and
/// whether it works or listens and since when. None decides whether a
/// record only a whole making makes (served.rs's `WHOLE`) is there
/// but a fold's, which is looked for (served.rs's `lacks`), its
/// reach, named apart (turns.rs), or a landing's, which waits for the
/// watch's pace ([`PACED`]); a field not named here may bring a row,
/// so what it moves is made with the rows.
pub const DOING: [&str; 19] = [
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
    "presence.landings",
];

/// Those of [`DOING`] that no record told at once reads (served.rs's
/// `LIGHT`), nor the laying that looks for a fold to come: what a
/// session is at, what it spent, how busy its machine is and which
/// jobs it waits on, which only a row, a drawer or a place shows.
/// They were most of what
/// moved at rest: of the sessions said again in a minute, 102 moved
/// by their footer, 91 by their usage and 59 by their step, against
/// 38 by whether they work or listen, and 30 of the minute's 55
/// makings moved no record (journal, 2026-12-17). Whether a session
/// works, listens or is parked is not among them, since that may fold
/// it away. What it waits on is: a job past its time marks its cell
/// stuck, which its row and the mycelium's places say and the tree
/// is not laid by (standing.rs's `state`). Of 201 answers a node's
/// watch of the sessions gave in five minutes, it alone kept 64
/// from being taken lightly beside the 57 that were (journal,
/// 2026-12-18).
///
/// What it landed is among them too, though a landing brings Landed
/// a record and To Try one, which a watch is told of as it is made:
/// only Landed's row, its day, its drawer, To Try's row and its
/// session's own drawer read it, each made by a whole making alone.
/// A landing seen was made whole for at once: in 41 minutes at rest
/// the sessions moving the rows by more than their fields called for
/// 58 makings, where 125 were whole for more than the sessions'
/// fields moving, and landings were seen four times in three minutes
/// of the hour after, each a new one (journal, 2026-12-18). So its
/// records come at the watch's next telling: with the launcher shut,
/// up to its ten seconds after the landing was heard, where the one
/// thing that reads them then is the margin's letter for a landing
/// to try that a deadline or a session waiting lifts (the shell's
/// `ForYouHolds`), and open, as soon as before. Each landing is
/// still kept as its answer is taken in, however that answer is
/// weighed (sources.rs's `saw_landings`).
pub const PACED: [&str; 16] = [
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
    "presence.waits",
    "presence.landings",
];

/// Those of [`DOING`] beyond [`PACED`] that say whether a session
/// works or listens. No record told at once reads one but through
/// the tree as laid, where a session that only waits may fold: who
/// orchestrates is read of who is under whom, and a session out of
/// reach is named apart (turns.rs's `reach`). They moved 50 to 70
/// times a minute at rest, a turn begun or ended, and each called a
/// light making: 41 of a quiet minute's 48 makings, which moved no
/// record in 420 of the loop's 2000 ms (journal, 2026-12-18).
pub const STANDS: [&str; 3] = ["state", "presence.state", "presence.busy"];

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

/// Whether `field` says only whether a session works or listens
/// ([`STANDS`]): one of those, or a field under one.
#[must_use]
pub fn stands(field: &str) -> bool {
    among(&STANDS, field)
}

/// Whether `fields`, those one answer of the sessions moved by, say
/// at the most whether a session works or listens: one of them does
/// ([`stands`]) and each other is told at a pace ([`paced`]). The
/// weighing lays the folds before it takes such an answer in, to
/// tell whether it brought one (sources.rs's `heard_all`).
#[must_use]
pub fn stand_alone(fields: &[String]) -> bool {
    let (mut any, mut all) = (false, true);
    for field in fields {
        any |= stands(field);
        all &= stands(field) || paced(field);
    }
    any && all
}

/// Whether `fields`, those one answer of the sessions moved by, each
/// say only what is told at a pace ([`paced`]) or whether a session
/// works or listens ([`stands`]): an answer that brings no session,
/// takes none away and moves none in or out of reach (turns.rs's
/// `reach`). Nothing the weighing reads of every session reads one of
/// those fields: who can be joined (joels.rs's `joined_still`), who
/// is in reach (ride.rs's `reached_still`), which kept to reopen
/// ended (shut.rs's `ended`) and what the sessions ask (sources.rs's
/// `keep_wants`). So such an answer is taken in with none of them
/// read again ([`Spared`]). What it says landed or withdrew is read
/// of the sessions it names, however it is taken in.
#[must_use]
pub fn lightly(fields: &[String]) -> bool {
    fields.iter().all(|field| paced(field) || stands(field))
}

/// What the weighing spared reading of every session, for answers of
/// theirs that moved none but by how it does ([`lightly`]), and owes
/// yet. On the laptop at rest the sessions answered 50 times in a
/// quiet minute, and the weighing, which read every session held for
/// each of those at each answer, took 453 of the loop's 2000 ms
/// (journal, 2026-12-18).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spared {
    /// Whether more was heard since the sessions were last read whole
    /// than answers of theirs that moved them lightly: something
    /// beside them that moved, a time come due, or the node's word
    /// that it took an answer of his. The sessions' next answer is
    /// then read whole, and what they ask kept, however it moved.
    pub owed: bool,
    /// Whether what the sessions ask was left unkept at a turn that
    /// moved them lightly. It is kept before the next making of any
    /// kind, so none serves an ask older than its turn.
    pub behind: bool,
    /// When the sessions last answered lightly, in milliseconds since
    /// 1970: until then each in reach was heard so, which is stamped
    /// before the next answer read whole is taken in.
    pub reached_to: Option<i64>,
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
    /// reads ([`PACED`]), which moves none of those and brings no
    /// record but a landing's, left to the pace with it: it is owed
    /// the whole making a watch's pace asks, and none before it.
    Paced,
    /// Only that and whether sessions already held work or listen
    /// ([`STANDS`]), which moves no record told at once and brings
    /// none but a fold. The weighing says which before the floor is
    /// told (sources.rs's `weighed`): [`Self::Paced`] where the tree
    /// lays no fold it didn't before, [`Self::Doing`] where it does.
    Stands,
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
    /// field is one of those ([`paced`]), or whether they work or
    /// listen where that is all there is beside ([`stand_alone`]); the
    /// rows where they moved by any other field, or where what moved
    /// beside them brings no more than a row ([`LAID`]); else more, as
    /// wherever it can't be told, since a record told late is worse
    /// than a making to spare.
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
            (true, false) if stand_alone(&found.fields) => Self::Stands,
            // Each of `DOING` is told at a pace or stands now, so this
            // answers only for one named there alone hereafter.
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
        let stands = found(&sessions, &["presence.step", "presence.load.now", "state"]);
        let paced = found(
            &sessions,
            &["presence.step", "presence.footer.right", "told"],
        );
        let due = Weighing {
            came: vec!["due"],
            ..paced.clone()
        };
        let shut = Weighing {
            beside: true,
            ..paced.clone()
        };
        let landed = found(&sessions, &["presence.landings", "presence.step"]);
        let of = |found: &Weighing| Moved::of(found, true);
        assert_eq!(
            [
                of(&paced),
                of(&stands),
                of(&found(
                    &sessions,
                    &["presence.usage.turns", "presence.busy"]
                )),
                of(&found(&sessions, &["presence.state"])),
                of(&found(&sessions, &["presence.waits"])),
                of(&found(&sessions, &["presence.waits", "state"])),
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
                of(&shut),
                of(&landed),
                of(&found(&sessions, &["presence.landings", "new"])),
            ],
            [
                Moved::Paced,
                Moved::Stands,
                Moved::Stands,
                Moved::Stands,
                Moved::Paced,
                Moved::Stands,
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
                Moved::Paced,
                Moved::Rows,
            ],
            "a step, a footer and when it was told are told at a pace; a state, \
             whether it is busy and what its presence says it is, with them or \
             alone, are whether sessions work or listen; what it waits on is told \
             at a pace alone, and with a state is no more than the state; nothing \
             where nothing moved; a \
             session begun or gone, how \
             one stands and a field not known may bring a row; no field named is \
             more; a window moved with a step, and the teams and screens alone, may \
             bring a row and no more; a workspace moved with a talk is more; a \
             window heard that moved nothing is not; a time come due and a shut \
             session placed are each more; a landing said by a session held is \
             told at a pace, and said with a session begun is no more than the rows"
        );
    }

    #[test]
    fn whether_a_session_works_or_listens_is_of_how_sessions_do_and_told_at_no_pace() {
        let beyond: Vec<&str> = STANDS.into_iter().filter(|one| !doing(one)).collect();
        let paced_too: Vec<&str> = STANDS.into_iter().filter(|one| paced(one)).collect();
        let alone = |fields: &[&str]| {
            let fields: Vec<String> = fields.iter().map(|one| (*one).to_owned()).collect();
            stand_alone(&fields)
        };
        assert_eq!(
            (
                beyond,
                paced_too,
                [stands("presence.state"), stands("presence.stated")],
                [
                    alone(&["state"]),
                    alone(&["presence.busy", "presence.step", "told"]),
                    alone(&["presence.step", "told"]),
                    alone(&["state", "reach"]),
                    alone(&["presence.busy", "presence.waits"]),
                    alone(&[]),
                ],
            ),
            (
                Vec::new(),
                Vec::new(),
                [true, false],
                [true, true, false, false, true, false],
            ),
            "each field saying whether a session works or listens is one of how it \
             does and none told at a pace, and one only spelt alike is not; they \
             stand alone with what is told at a pace or without, and not where \
             none of them moved, nor beside a session's reach or nothing; what \
             it waits on is told at a pace, so it stands alone beside that too"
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
