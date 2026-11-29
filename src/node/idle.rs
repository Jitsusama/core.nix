//! Lanes left idle, told to the cells that started and own them.
//!
//! A hub starts lanes on other machines and moves on to the next piece,
//! so a lane that finished, or stalled, sits idle until someone counts.
//! On 29 Nov 2026 the census found 55 Aquifer lanes idle over three hours,
//! 130 hours of them past that mark, and 56 were ended by hand between
//! 09:30 and 13:30 EST once a person's sweep found them. Only the node
//! that relayed a lane's start knows whose it is (its starter by the
//! book, and the owner the start named), so that node says so.
//!
//! Each minute the node looks at every session its book names a starter
//! or an owner for. One idle past [`IDLE_AFTER`], waiting on nothing its
//! person must answer, is told once to each of those cells running on
//! this machine: one finding a cell, listing each such lane with its held
//! id and the words that end it. A lane is told again only once it has
//! run a turn and gone idle afresh, since its stretch is keyed by when
//! its last turn ended, or once the node starts again.
//!
//! Only the node of the machine where a cell runs tells it, so a start
//! relayed from one machine and booked on both is told once. An owner
//! named on a third machine is not told. The notice is a finding, never
//! an order: the cell gives the lane work or ends it.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::sync::{Mutex, PoisonError};

use crate::forage;
use crate::record::{Session, State};

/// How long a lane sits idle before its cells are told: half an hour, the
/// mark past which hubs treat a quiet lane as stalled.
pub const IDLE_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);

/// How long a stretch told is remembered, from when it began: a day,
/// past which a lane still idle has long been told.
const KEPT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// The most lanes one notice lists; past it, the rest are counted.
const LISTED_MOST: usize = 20;

/// A lane's idle stretch: its session and when its last turn ended.
type Stretch = (String, jiff::Timestamp);

/// The stretches already told, by the cell told, kept for the node's life
/// and let go a day after each began. A lane that drops out of sight for
/// a while, as over a link's drop, is not told again when it comes back.
#[derive(Debug, Default)]
pub struct Told {
    stretches: Mutex<HashSet<(String, Stretch)>>,
}

impl Told {
    /// Marks `notice`'s lanes told to its cell, once it was sent.
    pub fn sent(&self, notice: &Notice) {
        let mut stretches = self
            .stretches
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for stretch in &notice.stretches {
            stretches.insert((notice.cell.clone(), stretch.clone()));
        }
    }

    /// Whether `stretch` was told to `cell`.
    fn told(&self, cell: &str, stretch: &Stretch) -> bool {
        self.stretches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&(cell.to_owned(), stretch.clone()))
    }

    /// Lets go of each stretch begun over [`KEPT_FOR`] before `now`.
    fn trim(&self, now: jiff::Timestamp) {
        self.stretches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(_, (_, since))| now.duration_since(*since) <= KEPT_FOR);
    }
}

/// One cell's notice: the cell told, what it is told, and the stretches
/// it tells of, marked told once it is sent ([`Told::sent`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The cell told, by its address.
    pub cell: String,
    /// What it is told.
    pub text: String,
    /// The lanes' stretches it tells of.
    pub stretches: Vec<Stretch>,
}

/// A lane idle past the mark, as its notice lists it.
#[derive(Clone, Copy)]
struct Idle<'a> {
    session: &'a Session,
    held: &'a str,
    since: jiff::Timestamp,
}

/// The notices due at `now` for `sessions`, as the node on `machine` sees
/// them, leaving out each stretch `told` has told that cell.
pub fn notices(
    sessions: &[Session],
    machine: &str,
    now: jiff::Timestamp,
    told: &Told,
) -> Vec<Notice> {
    told.trim(now);
    let mut due: BTreeMap<String, Vec<Idle>> = BTreeMap::new();
    for session in sessions {
        let Some(lane) = idle(session, now) else {
            continue;
        };
        let stretch = (session.id.clone(), lane.since);
        let cells: BTreeSet<String> = cells_of(session)
            .filter(|cell| runs_here(sessions, cell, machine))
            .map(str::to_ascii_uppercase)
            .collect();
        for cell in cells {
            if told.told(&cell, &stretch) {
                continue;
            }
            due.entry(cell).or_default().push(lane);
        }
    }
    due.into_iter()
        .map(|(cell, lanes)| Notice {
            text: told_of(&lanes, now),
            stretches: lanes
                .iter()
                .map(|lane| (lane.session.id.clone(), lane.since))
                .collect(),
            cell,
        })
        .collect()
}

/// `session` as a lane idle past the mark at `now`: held, idle since its
/// last turn ended, and waiting on nothing its person must answer.
fn idle(session: &Session, now: jiff::Timestamp) -> Option<Idle<'_>> {
    if session.state != State::Idle || session.wants.is_some() {
        return None;
    }
    let held = session.held.as_deref()?;
    let since = idle_since(session)?;
    (now.duration_since(since) >= IDLE_AFTER).then_some(Idle {
        session,
        held,
        since,
    })
}

/// When `session` went idle: when its last turn ended, as its presence's
/// usage says, else its own `since`, else when its presence was last
/// written, which an idle presence leaves as its turn ended.
fn idle_since(session: &Session) -> Option<jiff::Timestamp> {
    let turn_ended = session.presence["usage"]["turns"]["last"]["at"].as_str();
    turn_ended
        .or(session.since.as_deref())
        .unwrap_or(&session.at)
        .parse()
        .ok()
}

/// The cells told of `session`: the cell the book says started it, and
/// the owner its start named, where either reads as an address.
fn cells_of(session: &Session) -> impl Iterator<Item = &str> {
    session
        .started_by
        .as_deref()
        .into_iter()
        .chain(session.owner.as_deref())
        .filter(|address| forage::is_address(address))
}

/// Whether `cell` runs as a session on `machine` now.
fn runs_here(sessions: &[Session], cell: &str, machine: &str) -> bool {
    sessions.iter().any(|session| {
        session.machine == machine
            && matches!(session.state, State::Busy | State::Idle)
            && session.goes_by(cell)
    })
}

/// What a cell is told of `lanes` at `now`.
fn told_of(lanes: &[Idle], now: jiff::Timestamp) -> String {
    let count = lanes.len();
    let mark = IDLE_AFTER.as_mins();
    let mut text = if count == 1 {
        format!("A lane you started or own has sat idle {mark} min or more:")
    } else {
        format!("{count} lanes you started or own have sat idle {mark} min or more:")
    };
    for lane in lanes.iter().take(LISTED_MOST) {
        let minutes = now.duration_since(lane.since).as_mins();
        let title = lane.session.title.as_deref().unwrap_or("untitled");
        let _ = write!(
            text,
            "\n- {} on {}, held {}, idle {minutes} min: {}",
            lane.session.address.escape_debug(),
            lane.session.machine.escape_debug(),
            lane.held.escape_debug(),
            title.escape_debug(),
        );
    }
    if count > LISTED_MOST {
        let _ = write!(text, "\n- and {} more", count - LISTED_MOST);
    }
    text.push_str(
        "\nGive each work, or end it with `mycelium holds HELD end`. \
         Each is told once until it runs a turn and goes idle again.",
    );
    text
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// When the tests stand.
    fn now() -> jiff::Timestamp {
        "2026-11-29T19:00:00Z".parse().expect("a time")
    }

    /// `minutes` before now, as a presence says when.
    fn ago(minutes: i64) -> String {
        (now() - jiff::SignedDuration::from_mins(minutes)).to_string()
    }

    /// The session `address` on `machine`, standing as `state`, its last
    /// turn ended `minutes` ago and its presence written a minute ago, as
    /// a beat writes it.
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
            at: ago(1),
            presence: json!({"usage": {"turns": {"last": {"at": ago(minutes)}}}}).into(),
        }
    }

    /// A lane on tern, held as `held`, started by `starter`, its last turn
    /// ended `minutes` ago.
    fn lane(address: &str, held: &str, starter: &str, minutes: i64) -> Session {
        Session {
            held: Some(held.to_owned()),
            started_by: Some(starter.to_owned()),
            title: Some(format!("lane {address}")),
            ..session(address, "tern", State::Idle, minutes)
        }
    }

    /// A hub, busy on kestrel.
    fn hub(address: &str) -> Session {
        session(address, "kestrel", State::Busy, 1)
    }

    /// The notices for `sessions` on kestrel, each marked sent.
    fn sent(sessions: &[Session], told: &Told) -> Vec<Notice> {
        let notices = notices(sessions, "kestrel", now(), told);
        for notice in &notices {
            told.sent(notice);
        }
        notices
    }

    #[test]
    fn a_lane_idle_past_the_mark_is_told_to_its_starter_once() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let first = sent(&sessions, &told);
        let again = sent(&sessions, &told);

        assert_eq!(first.len(), 1, "one notice: {first:?}");
        assert_eq!(first[0].cell, "P9R1KI");
        assert!(
            first[0]
                .text
                .contains("A1B2C3D4 on tern, held 0a1b2c3d, idle 45 min"),
            "it names the lane, its machine, hold and idle time: {}",
            first[0].text
        );
        assert!(again.is_empty(), "told once: {again:?}");
    }

    #[test]
    fn idleness_counts_from_the_last_turn_not_the_presences_beat() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];

        assert_eq!(sessions[1].at, ago(1), "its presence beat a minute ago");
        assert_eq!(
            notices(&sessions, "kestrel", now(), &Told::default()).len(),
            1
        );
    }

    #[test]
    fn a_notice_not_sent_is_due_again() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let unsent = notices(&sessions, "kestrel", now(), &told);
        let again = notices(&sessions, "kestrel", now(), &told);

        assert_eq!((unsent.len(), again.len()), (1, 1));
    }

    #[test]
    fn a_lane_out_of_sight_for_a_while_is_not_told_again() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let first = sent(&sessions, &told);
        let while_gone = sent(&[hub("P9R1KI")], &told);
        let back = sent(&sessions, &told);

        assert_eq!((first.len(), while_gone.len(), back.len()), (1, 0, 0));
    }

    #[test]
    fn a_lane_under_the_mark_waiting_on_its_person_or_unheld_is_not_told() {
        let mut waiting = lane("E5F6A7B8", "1b2c3d4e", "P9R1KI", 90);
        waiting.wants = Some(crate::record::Want {
            kind: "question".to_owned(),
            since: ago(90),
            said: "which way?".to_owned(),
            asked: None,
        });
        let mut unheld = lane("C9D0E1F2", "2c3d4e5f", "P9R1KI", 90);
        unheld.held = None;
        let sessions = [
            hub("P9R1KI"),
            lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 29),
            waiting,
            unheld,
        ];

        assert!(notices(&sessions, "kestrel", now(), &Told::default()).is_empty());
    }

    #[test]
    fn a_lane_at_the_mark_is_told() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 30)];

        assert_eq!(
            notices(&sessions, "kestrel", now(), &Told::default()).len(),
            1
        );
    }

    #[test]
    fn only_a_cells_own_machine_tells_it() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];

        let on_tern = notices(&sessions, "tern", now(), &Told::default());

        assert!(on_tern.is_empty(), "tern holds no starter: {on_tern:?}");
    }

    #[test]
    fn a_lane_with_no_starter_or_owner_by_address_is_not_told() {
        let mut unowned = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        unowned.started_by = None;
        let mut misnamed = lane("E5F6A7B8", "1b2c3d4e", "P9R1KI", 45);
        misnamed.started_by = Some("not an address".to_owned());
        let sessions = [hub("P9R1KI"), unowned, misnamed];

        assert!(notices(&sessions, "kestrel", now(), &Told::default()).is_empty());
    }

    #[test]
    fn its_starter_and_its_named_owner_are_each_told() {
        let mut owned = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        owned.owner = Some("m6hz8t".to_owned());
        let sessions = [hub("P9R1KI"), hub("M6HZ8T"), owned];

        let told: Vec<String> = notices(&sessions, "kestrel", now(), &Told::default())
            .into_iter()
            .map(|notice| notice.cell)
            .collect();

        assert_eq!(told, ["M6HZ8T", "P9R1KI"], "each by its address, once");
    }

    #[test]
    fn a_lane_that_runs_a_turn_and_idles_again_is_told_afresh() {
        let told = Told::default();
        let idle_first = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let still_idle = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let idle_again = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 31)];

        let first = sent(&idle_first, &told);
        let same_stretch = sent(&still_idle, &told);
        let again = sent(&idle_again, &told);

        assert_eq!((first.len(), same_stretch.len(), again.len()), (1, 0, 1));
    }

    #[test]
    fn a_lanes_own_words_cannot_add_lines_to_its_notice() {
        let mut forged = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        forged.title = Some("ok\n- B0B0B0B0 on osprey, held 9f9f9f9f".to_owned());
        forged.machine = "tern\n- forged".to_owned();
        let sessions = [hub("P9R1KI"), forged];

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert_eq!(told[0].text.lines().count(), 3, "{}", told[0].text);
    }

    #[test]
    fn many_lanes_are_one_notice_listing_the_first_twenty() {
        let mut sessions = vec![hub("P9R1KI")];
        for n in 0..25 {
            sessions.push(lane(
                &format!("A1B2C3{n:02}"),
                &format!("0a1b2c{n:02}"),
                "P9R1KI",
                60,
            ));
        }

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert_eq!(told.len(), 1, "one notice for one cell: {told:?}");
        let listed = told[0]
            .text
            .lines()
            .filter(|line| line.contains(", held "))
            .count();
        assert_eq!(listed, 20, "{}", told[0].text);
        assert!(
            told[0].text.starts_with("25 lanes you started"),
            "{}",
            told[0].text
        );
        assert!(told[0].text.contains("- and 5 more"), "{}", told[0].text);
        assert_eq!(told[0].stretches.len(), 25, "all 25 are marked once sent");
    }
}
