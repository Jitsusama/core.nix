//! Lanes left idle, told to the cell that owns them.
//!
//! A hub starts lanes on other machines and moves on to the next piece,
//! so a lane that finished, or stalled, sits idle until someone counts.
//! On 29 Nov 2026 the census found 55 Aquifer lanes idle over three hours,
//! 130 hours of them past that mark, and 56 were ended by hand between
//! 09:30 and 13:30 EST once a person's sweep found them. Only the node
//! that relayed a lane's start knows whose it is ([`Session::owner`],
//! else its starter by the book), so that node says so.
//!
//! Each minute the node looks at every session its book names an owner or
//! a starter for. One idle past [`IDLE_AFTER`], waiting on nothing its
//! person must answer, is told once to that cell: one finding a cell,
//! listing each such lane with its held id and the words that end it. A
//! lane told is told again only after it has been busy and gone idle
//! afresh, since its idle stretch is keyed by when it went idle.
//!
//! Only the node of the machine where the owner runs tells it, so a start
//! relayed from one machine and booked on both is told once. The notice is
//! a finding, never an order: the owner gives the lane work or ends it.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::sync::{Mutex, PoisonError};

use crate::forage;
use crate::record::{Session, State};

/// How long a lane sits idle before its owner is told: half an hour, the
/// mark past which hubs treat a quiet lane as stalled.
pub const IDLE_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);

/// The most lanes one notice lists; past it, the rest are counted.
const LISTED_MOST: usize = 20;

/// The lanes already told, each by its session and the moment it went
/// idle, kept for the node's life and trimmed to the lanes still idle.
#[derive(Debug, Default)]
pub struct Told {
    stretches: Mutex<HashSet<(String, String)>>,
}

/// One owner's notice: the cell told and what it is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The cell told, by its address.
    pub owner: String,
    /// What it is told.
    pub text: String,
}

/// A lane idle past the mark, as its notice lists it.
struct Idle<'a> {
    session: &'a Session,
    held: &'a str,
    since: jiff::Timestamp,
}

/// The notices due at `now` for `sessions`, as the node on `machine` sees
/// them, each lane told once per idle stretch by `told`.
pub fn notices(
    sessions: &[Session],
    machine: &str,
    now: jiff::Timestamp,
    told: &Told,
) -> Vec<Notice> {
    let mut stretches = told
        .stretches
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let mut due: BTreeMap<String, Vec<Idle>> = BTreeMap::new();
    let mut still = HashSet::new();
    for session in sessions {
        let Some(lane) = idle(session, now) else {
            continue;
        };
        let Some(owner) = owner_of(session) else {
            continue;
        };
        if !runs_here(sessions, owner, machine) {
            continue;
        }
        let stretch = (session.id.clone(), lane.since.to_string());
        still.insert(stretch.clone());
        if stretches.insert(stretch) {
            due.entry(owner.to_ascii_uppercase()).or_default().push(lane);
        }
    }
    stretches.retain(|stretch| still.contains(stretch));
    due.into_iter()
        .map(|(owner, lanes)| Notice {
            text: told_of(&lanes, now),
            owner,
        })
        .collect()
}

/// `session` as a lane idle past the mark at `now`: held, idle since a
/// moment it says, and waiting on nothing its person must answer.
fn idle(session: &Session, now: jiff::Timestamp) -> Option<Idle<'_>> {
    if session.state != State::Idle || session.wants.is_some() {
        return None;
    }
    let held = session.held.as_deref()?;
    // An idle session says no `since` of its own; its presence was last
    // written as it went idle.
    let since: jiff::Timestamp = session.since.as_deref().unwrap_or(&session.at).parse().ok()?;
    (now.duration_since(since) >= IDLE_AFTER).then_some(Idle {
        session,
        held,
        since,
    })
}

/// The cell that owns `session`: the owner its start named, else the cell
/// the book says started it, where either reads as an address.
fn owner_of(session: &Session) -> Option<&str> {
    session
        .owner
        .as_deref()
        .or(session.started_by.as_deref())
        .filter(|address| forage::is_address(address))
}

/// Whether `owner` runs as a session on `machine` now.
fn runs_here(sessions: &[Session], owner: &str, machine: &str) -> bool {
    sessions.iter().any(|session| {
        session.machine == machine
            && matches!(session.state, State::Busy | State::Idle)
            && session.goes_by(owner)
    })
}

/// What an owner is told of `lanes` at `now`.
fn told_of(lanes: &[Idle], now: jiff::Timestamp) -> String {
    let count = lanes.len();
    let mut text = if count == 1 {
        "A lane you started has sat idle over 30 min:".to_owned()
    } else {
        format!("{count} lanes you started have sat idle over 30 min:")
    };
    for lane in lanes.iter().take(LISTED_MOST) {
        let minutes = now.duration_since(lane.since).as_mins();
        let title = lane.session.title.as_deref().unwrap_or("untitled");
        let _ = write!(
            text,
            "\n- {} on {}, held {}, idle {minutes} min: {}",
            lane.session.address,
            lane.session.machine,
            lane.held,
            title.escape_debug(),
        );
    }
    if count > LISTED_MOST {
        let _ = write!(text, "\n- and {} more", count - LISTED_MOST);
    }
    text.push_str(
        "\nGive each work, or end it with `mycelium holds HELD end`. \
         Each is told once until it works and goes idle again.",
    );
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// When the tests stand.
    fn now() -> jiff::Timestamp {
        "2026-11-29T19:00:00Z".parse().expect("a time")
    }

    /// `minutes` before now, as a presence says when.
    fn ago(minutes: i64) -> String {
        (now() - jiff::SignedDuration::from_mins(minutes)).to_string()
    }

    /// The session `address` on `machine`, standing as `state`, last
    /// written `minutes` ago.
    fn session(address: &str, machine: &str, state: State, minutes: i64) -> Session {
        Session {
            id: address.to_ascii_lowercase(),
            address: address.to_owned(),
            machine: machine.to_owned(),
            title: None,
            working_on: None,
            groups: Vec::new(),
            state,
            step: None,
            since: None,
            orchestrated_by: None,
            quest: None,
            wants: None,
            landings: Vec::new(),
            doing: None,
            events: Vec::new(),
            window: None,
            held: None,
            started_by: None,
            owner: None,
            starter_quest: None,
            attach: None,
            host: None,
            conversation: None,
            at: ago(minutes),
            presence: std::sync::Arc::default(),
        }
    }

    /// A lane on tern, held as `held`, owned by `owner`, idle `minutes`.
    fn lane(address: &str, held: &str, owner: &str, minutes: i64) -> Session {
        Session {
            held: Some(held.to_owned()),
            owner: Some(owner.to_owned()),
            title: Some(format!("lane {address}")),
            ..session(address, "tern", State::Idle, minutes)
        }
    }

    /// The hub P9R1KI, busy on kestrel.
    fn hub() -> Session {
        session("P9R1KI", "kestrel", State::Busy, 1)
    }

    #[test]
    fn a_lane_idle_past_the_mark_is_told_to_its_owner_once() {
        let sessions = [hub(), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let first = notices(&sessions, "kestrel", now(), &told);
        let again = notices(&sessions, "kestrel", now(), &told);

        assert_eq!(first.len(), 1, "one notice: {first:?}");
        assert_eq!(first[0].owner, "P9R1KI");
        assert!(
            first[0].text.contains("A1B2C3D4 on tern, held 0a1b2c3d, idle 45 min"),
            "it names the lane, its machine, hold and idle time: {}",
            first[0].text
        );
        assert!(again.is_empty(), "told once: {again:?}");
    }

    #[test]
    fn a_lane_idle_under_the_mark_or_waiting_on_its_person_is_not_told() {
        let mut waiting = lane("E5F6A7B8", "1b2c3d4e", "P9R1KI", 90);
        waiting.wants = Some(crate::record::Want {
            kind: "question".to_owned(),
            since: ago(90),
            said: "which way?".to_owned(),
            asked: None,
        });
        let sessions = [hub(), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 20), waiting];

        assert!(notices(&sessions, "kestrel", now(), &Told::default()).is_empty());
    }

    #[test]
    fn only_the_owners_own_machine_tells_it() {
        let sessions = [hub(), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];

        let on_tern = notices(&sessions, "tern", now(), &Told::default());

        assert!(on_tern.is_empty(), "tern holds no owner: {on_tern:?}");
    }

    #[test]
    fn a_lane_with_no_owner_or_starter_is_not_told() {
        let mut unowned = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        unowned.owner = None;
        let sessions = [hub(), unowned];

        assert!(notices(&sessions, "kestrel", now(), &Told::default()).is_empty());
    }

    #[test]
    fn a_starter_is_told_where_no_owner_is_named() {
        let mut started = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        started.owner = None;
        started.started_by = Some("P9R1KI".to_owned());
        let sessions = [hub(), started];

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert_eq!(told.len(), 1, "its starter is told: {told:?}");
    }

    #[test]
    fn a_lane_that_works_and_idles_again_is_told_afresh() {
        let told = Told::default();
        let idle_first = [hub(), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let mut busy = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 1);
        busy.state = State::Busy;
        let idle_again = [hub(), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 31)];

        let first = notices(&idle_first, "kestrel", now(), &told);
        let while_busy = notices(&[hub(), busy], "kestrel", now(), &told);
        let again = notices(&idle_again, "kestrel", now(), &told);

        assert_eq!((first.len(), while_busy.len(), again.len()), (1, 0, 1));
    }

    #[test]
    fn many_lanes_are_one_notice_listing_the_first_twenty() {
        let mut sessions = vec![hub()];
        for n in 0..25 {
            sessions.push(lane(
                &format!("A1B2C3{n:02}"),
                &format!("0a1b2c{n:02}"),
                "P9R1KI",
                60,
            ));
        }

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert_eq!(told.len(), 1, "one notice for one owner: {told:?}");
        assert!(told[0].text.starts_with("25 lanes you started"), "{}", told[0].text);
        assert!(told[0].text.contains("- and 5 more"), "{}", told[0].text);
    }
}
