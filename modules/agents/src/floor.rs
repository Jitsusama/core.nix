//! A floor between makings of the rows for what the fleet does by itself.
//! Every session's step made every row whole, about 2.8 times a second
//! at 60 to 150 ms each with 204 sessions working: a quarter of a core
//! all day, and more with each seat added (perf, 2026-12-07). What the
//! sessions, jobs, talks and the rest of the node's watches say of
//! themselves is now made at most once in [`BETWEEN`], so a row Joel
//! didn't cause can show that much late. An ask of the daemon's own is
//! Joel's: it makes at once as before, and so does everything heard for
//! [`HIS_FOR`] after it, since what his act changes comes back through
//! those same watches. A window, a to-do, a file or an inbox that moved
//! makes at once too, but lifts nothing after it: those are the fleet's
//! as often as his, a session's window retitled or a steer landing in an
//! inbox, and a lift for each would leave the floor seldom down.
//!
//! The floor runs from when one making began to when the next may, and
//! is told so by the weighing that lets a making run: told apart, as a
//! making ended, a loop that forgot to say so had no floor at all, and
//! no case could see it. So a making that takes a second leaves none
//! between it and the next, where from its end there was always one;
//! at the 60 to 150 ms they take that is a tenth of the floor, and the
//! hourly line's share of the thread says if they ever near it
//! (makings.rs).
//!
//! Not every record is made at each making. The rows, the drawers,
//! Recent, Landed and the talks are most of what one costs, and the
//! launcher, shut, asks to be told of them once in ten seconds: made
//! each second for it, they held a tenth of a core at rest (journal,
//! 2026-12-16). So where all that moved is how sessions already held
//! are doing ([`Moved::Doing`]), the making is light: it makes only
//! what is told at once (served.rs's `LIGHT`). The move is owed a
//! whole making until it gets one, [`AHEAD`] of when a watch is next
//! told of those kinds ([`Floor::paced`]), so what the watch is told
//! is as new as it was when each making was whole; and the loop is
//! woken for it. Anything else that moved may bring a record, which a
//! watch is told of at once whatever its pace, so it is made whole as
//! soon as the floor lets it, as is everything for Joel's ask and his
//! three seconds after it.
//!
//! Where the sessions alone moved, the one record they may bring is a
//! row: a session begun or gone, or a fold of them that came. Made
//! whole for each, 23 to 40 makings a minute of 50 to 60 still were at
//! rest, a twentieth of a core where six would keep the launcher's
//! pace (journal, 2026-12-17). So what moves the sessions by more than
//! how they do, and by nothing beside them ([`Moved::Rows`]), is made
//! of the rows alone (served.rs's `Tier`) as soon as the floor lets
//! it, as is a light making that finds a row to come: the row is told
//! as soon as it was, and the whole making stays owed ahead of the
//! telling, as after a light one.

use std::time::{Duration, Instant};

use daemon_serve::serve::Shared;

use crate::served::{Tier, costly, doing};
use crate::turns::Weighing;

/// The least time from one making to the next that only the fleet asks.
pub const BETWEEN: Duration = Duration::from_secs(1);

/// How long after something of Joel's is heard every move makes at once.
pub const HIS_FOR: Duration = Duration::from_secs(3);

/// How often the makings are whole where no watch names a kind that
/// only a whole one makes, or none is told of one sooner: as often as
/// the shut launcher asks, so how a get or a list says a session is
/// doing is no older than its rows say it.
pub const UNWATCHED: Duration = Duration::from_secs(10);

/// How long ahead of a watch's telling the whole making owed is made:
/// a few times the 60 to 150 ms one takes, so it has landed by then
/// (one that lands later is told as it lands, daemon-serve's `told_in`),
/// and short of [`BETWEEN`], so the floor holds the next making until
/// the telling is past and one telling is owed one whole making.
pub const AHEAD: Duration = Duration::from_millis(500);

/// What a weighing found moved, of what the rows read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// Nothing.
    Nothing,
    /// Only how sessions already held are doing (served.rs's `doing`),
    /// which brings no record but a fold a light making looks for.
    Doing,
    /// The sessions alone, by more than how they do: one begun or
    /// gone, or a field that may decide a row, which brings no record
    /// but a row.
    Rows,
    /// More than that, which may bring any record.
    More,
}

impl Moved {
    /// What a weighing `found` moved, `moved` saying whether anything
    /// did: only how sessions already held are doing where the sessions
    /// alone moved, by fields that each say so (served.rs's `doing`)
    /// and by nothing beside them; the rows where they alone moved by
    /// any other field; else more, as wherever it can't be told, since
    /// a record told late is worse than a making to spare.
    #[must_use]
    pub fn of(found: &Weighing, moved: bool) -> Self {
        let others = |(source, moved): &(&str, bool)| *moved && *source != "sessions";
        let more = found.beside || !found.came.is_empty() || found.heard.iter().any(others);
        let doing = found.fields.iter().all(|one| doing(one));
        match (moved, more || found.fields.is_empty(), doing) {
            (false, ..) => Self::Nothing,
            (true, true, _) => Self::More,
            (true, false, true) => Self::Doing,
            (true, false, false) => Self::Rows,
        }
    }
}

impl From<bool> for Moved {
    /// Whether anything moved, where what did isn't told apart.
    fn from(moved: bool) -> Self {
        if moved { Self::More } else { Self::Nothing }
    }
}

/// When a whole making owed may run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Due {
    /// As soon as the floor lets a making run.
    #[default]
    Now,
    /// At a time, and once the floor lets a making run.
    At(Instant),
    /// At a time, [`AHEAD`] of a watch's telling, whatever the floor
    /// holds of a light making before it.
    Ahead(Instant),
}

impl Due {
    /// How long from `now` until it comes.
    fn within(self, now: Instant) -> Duration {
        match self {
            Self::Now => Duration::ZERO,
            Self::At(at) | Self::Ahead(at) => at.saturating_duration_since(now),
        }
    }
}

/// Whose doing a thing heard is, as far as the daemon can tell from where
/// it came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The fleet's, said of itself through the node's watches.
    Fleets,
    /// His or the fleet's: the desktop, a file, an inbox.
    Eithers,
    /// His: an ask of the daemon's own.
    His,
}

/// How much of the floor what was heard takes away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lift {
    /// None: a making waits for the floor.
    #[default]
    None,
    /// This making alone runs at once.
    Once,
    /// This making runs at once, and each for [`HIS_FOR`] after it.
    His,
}

impl Whose {
    /// What a thing of this doing lifts, `moved` saying whether it
    /// changed anything the rows read.
    #[must_use]
    pub const fn lifts(self, moved: bool) -> Lift {
        match (self, moved) {
            (Self::His, _) => Lift::His,
            (Self::Eithers, true) => Lift::Once,
            (Self::Eithers, false) | (Self::Fleets, _) => Lift::None,
        }
    }
}

/// Whether a making is owed, when the last began and until when Joel's
/// last act lifts the floor; and since when a whole making is owed,
/// whether by more than the sessions alone, when the last began, when
/// the one owed may run, how much the last let run made and, where it
/// was whole, for what.
#[derive(Default)]
pub struct Floor {
    owed: bool,
    made: Option<Instant>,
    his_until: Option<Instant>,
    whole_owed: Option<Instant>,
    more: bool,
    /// Whether what is owed a making may bring a row ([`Moved::Rows`]).
    rows: bool,
    whole_made: Option<Instant>,
    /// How long until a watch is told of what only a whole making
    /// makes, [`Duration::MAX`] where no watch is; none until it's
    /// said, so every making is whole.
    told_in: Option<Duration>,
    due: Due,
    last: Option<Tier>,
    why: Option<&'static str>,
}

impl Floor {
    /// Weighs what was heard at `now`, whether it `moved` anything the
    /// rows read and what of the floor it `lift`s, saying whether the
    /// rows are made now, and if so whether ahead of the floor: a move
    /// is owed a making until it's made, at once where the floor is
    /// lifted or once [`BETWEEN`] has passed since the last began. One
    /// that the floor wouldn't have held is not ahead of it, whatever
    /// was lifted, so the count of those ahead says how often the floor
    /// was in the way (makings.rs).
    ///
    /// The making is whole ([`Self::whole`]) where the move is owed one
    /// and it is due: at once where more moved than the sessions alone,
    /// Joel's act lifts the floor, no whole one was made yet or a
    /// watch is told at once; else [`AHEAD`] of a watch's telling, or
    /// [`UNWATCHED`] after the last where none is told within that. A
    /// whole making owed and due is let run though nothing more moved.
    /// One due ahead of a telling doesn't wait for the floor a lesser
    /// making began, which would land it after the telling; it is not
    /// said ahead of the floor, which the count keeps for what a lift
    /// let run (turns.rs). A making not whole is of the rows where
    /// what is owed may bring one, and else light ([`Self::tier`]).
    pub fn makes(&mut self, moved: impl Into<Moved>, lift: Lift, now: Instant) -> Option<bool> {
        let moved = moved.into();
        if moved != Moved::Nothing {
            self.owed = true;
            self.whole_owed.get_or_insert(now);
            self.more |= moved == Moved::More;
            self.rows |= moved == Moved::Rows;
        }
        if lift == Lift::His {
            self.his_until = Some(now + HIS_FOR);
        }
        let his = self.lifted(now);
        self.due = self.due(his, now);
        let held = !self.floor(now).is_zero();
        let whole = self.whole_owed.is_some() && self.due.within(now).is_zero();
        let timed = whole && self.before_the_floor();
        if held && lift == Lift::None && !his && !timed {
            return None;
        }
        if !(self.owed || whole) {
            return None;
        }
        self.owed = false;
        self.made = Some(now);
        if whole {
            self.why = Some(self.why(his));
            self.made_whole(now);
        } else {
            let tier = if self.rows { Tier::Rows } else { Tier::Light };
            (self.last, self.rows, self.why) = (Some(tier), false, None);
        }
        Some(held && (lift != Lift::None || his))
    }

    /// What the whole making owed, and due now, is made for, as the
    /// minute's line counts them (turns.rs): none whole before it, his
    /// ask, more that moved than the sessions alone, a watch told at
    /// once, or the pace of the watch next told. `his` says whether
    /// Joel's act lifts the floor.
    const fn why(&self, his: bool) -> &'static str {
        match (self.whole_made, self.told_in) {
            (None, _) | (_, None) => "none before",
            _ if his => "his ask",
            _ if self.more => "more moved",
            (_, Some(told_in)) if told_in.is_zero() => "a watch unpaced",
            _ => "the pace",
        }
    }

    /// Says how long it is until a watch is told of the kinds only a
    /// whole making makes (daemon-serve's `told_in`), or none where no
    /// watch names any, which the whole making owed is timed by from
    /// now on. Answers itself, for the loop to weigh what it heard by.
    pub fn paced(&mut self, told_in: Option<Duration>) -> &mut Self {
        self.told_in = Some(told_in.unwrap_or(Duration::MAX));
        self
    }

    /// The same, read of what `shared` serves: of its watches of what
    /// only a whole making makes (served.rs's `costly`), a paced one
    /// holding what it is told from when the whole making became owed.
    pub fn paced_by(&mut self, shared: &Shared) -> &mut Self {
        self.paced(shared.told_in(costly, self.owed()))
    }

    /// Since when a whole making is owed, which a paced watch holds
    /// what it is told from (daemon-serve's `told_in`); none while none
    /// is.
    #[must_use]
    pub const fn owed(&self) -> Option<Instant> {
        self.whole_owed
    }

    /// Whether the making last let run makes every record.
    #[must_use]
    pub const fn whole(&self) -> bool {
        matches!(self.last, Some(Tier::Whole))
    }

    /// How much the making last let run makes: every record, the rows
    /// with what is told at once, or that alone.
    #[must_use]
    pub const fn tier(&self) -> Tier {
        match self.last {
            Some(tier) => tier,
            None => Tier::Whole,
        }
    }

    /// How much the making last let run makes and, where that is every
    /// record, what it was made for, for the minute's count (turns.rs).
    #[must_use]
    pub const fn last(&self) -> (Tier, Option<&'static str>) {
        (self.tier(), self.why)
    }

    /// The light making last let run found a row to come (served.rs's
    /// `lacks`) and the rows were made in its place: it was one of the
    /// rows, and the whole one stays owed.
    pub const fn made_rows(&mut self) {
        self.last = Some(Tier::Rows);
    }

    /// A whole making is let run at `now`: none is owed after it.
    const fn made_whole(&mut self, now: Instant) {
        self.last = Some(Tier::Whole);
        self.whole_owed = None;
        (self.more, self.rows) = (false, false);
        self.whole_made = Some(now);
    }

    /// When the whole making owed may run, weighed at `now`, `his`
    /// saying whether Joel's act lifts the floor.
    fn due(&self, his: bool, now: Instant) -> Due {
        let (Some(made), Some(told_in), false) = (self.whole_made, self.told_in, his || self.more)
        else {
            return Due::Now;
        };
        if told_in.is_zero() {
            Due::Now
        } else if told_in <= UNWATCHED {
            Due::Ahead(now + told_in.saturating_sub(AHEAD))
        } else {
            Due::At(made + UNWATCHED)
        }
    }

    /// Whether the whole making owed runs though the floor holds: it is
    /// due ahead of a watch's telling, and the making the floor counts
    /// from was not a whole one.
    const fn before_the_floor(&self) -> bool {
        matches!(self.due, Due::Ahead(_)) && !self.whole()
    }

    /// How long from `now` the floor holds a making the fleet asks.
    fn floor(&self, now: Instant) -> Duration {
        let until = self.made.map(|made| made + BETWEEN);
        until.map_or(Duration::ZERO, |until| until.saturating_duration_since(now))
    }

    /// Whether Joel's last act still lifts the floor at `now`.
    #[must_use]
    pub fn lifted(&self, now: Instant) -> bool {
        self.his_until.is_some_and(|until| now < until)
    }

    /// How long from `now` until a making owed may run, for the loop to
    /// be woken then though nothing more is said; none while none is
    /// owed. A whole making owed waits until it is due, as last weighed,
    /// and for the floor too unless it runs before it.
    #[must_use]
    pub fn wait(&self, now: Instant) -> Option<Duration> {
        let floor = self.floor(now);
        let light = self.owed.then_some(floor);
        let due = self.due.within(now);
        let whole = if self.before_the_floor() {
            due
        } else {
            due.max(floor)
        };
        light
            .into_iter()
            .chain(self.whole_owed.map(|_| whole))
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    // With 204 sessions working each step made every row at once, one
    // making on the heels of the last.
    #[test]
    fn the_fleets_moves_are_made_once_in_the_floor_and_none_is_lost() {
        let start = Instant::now();
        let mut floor = Floor::default();
        let first = floor.makes(true, Lift::None, start);
        let soon = floor.makes(true, Lift::None, start + ms(200));
        let waits = floor.wait(start + ms(200));
        let again = floor.makes(true, Lift::None, start + ms(600));
        let nothing_new = floor.makes(false, Lift::None, start + ms(999));
        let due = floor.makes(false, Lift::None, start + ms(1000));
        let idle = (
            floor.makes(false, Lift::None, start + ms(5000)),
            floor.wait(start + ms(5000)),
        );
        assert_eq!(
            (first, soon, waits, again, nothing_new, due, idle),
            (
                Some(false),
                None,
                Some(ms(800)),
                None,
                None,
                Some(false),
                (None, None)
            ),
            "the first at once, a move 200 ms after a making began held and woken for in \
             800 ms, another held, still held a millisecond early, made once the floor is \
             up though nothing more was said, neither ahead of it, and nothing owed after"
        );
    }

    // What Joel does must show at once, and what it changes comes back
    // through the node's watches, the fleet's own road.
    #[test]
    fn what_joel_asks_makes_at_once_and_so_does_the_fleet_for_three_seconds() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, Lift::None, start);
        let his = floor.makes(true, Lift::His, start + ms(100));
        let after = floor.makes(true, Lift::None, start + ms(400));
        // A millisecond short of his three seconds it's lifted still,
        // though a making began ninety-nine before, and at them the
        // floor holds.
        let late = floor.makes(true, Lift::None, start + ms(3000));
        let within = floor.makes(true, Lift::None, start + ms(3099));
        let past = floor.makes(true, Lift::None, start + ms(3110));
        // An ask of his that moved nothing makes what's owed, and none
        // where nothing is.
        let asked = floor.makes(false, Lift::His, start + ms(3200));
        let unmoved = floor.makes(false, Lift::His, start + ms(3300));
        // His ask ten seconds on, the floor long up, is not ahead of it.
        let idle = floor.makes(true, Lift::His, start + ms(13_000));
        // His three seconds over, an ask with nothing owed, as an opening
        // of the launcher most often is, lifts the fleet's moves after it
        // all the same: the first not ahead, the floor long up, and the
        // one on its heels ahead.
        let quiet = floor.makes(false, Lift::His, start + ms(16_500));
        let then = (
            floor.makes(true, Lift::None, start + ms(16_600)),
            floor.makes(true, Lift::None, start + ms(16_900)),
        );
        assert_eq!(
            (
                his, after, late, within, past, asked, unmoved, idle, quiet, then
            ),
            (
                Some(true),
                Some(true),
                Some(false),
                Some(true),
                None,
                Some(true),
                None,
                Some(false),
                None,
                (Some(false), Some(true))
            ),
            "his move at once and ahead of the floor, the fleet's within three seconds of \
             it too, one of those the floor wouldn't have held not ahead of it, to the last \
             millisecond of them, the fleet's held once they're over, his ask making what's \
             owed, his ask with nothing owed making none, one the floor wasn't in the way \
             of made and not ahead, an ask with nothing owed past his seconds making none, \
             and the fleet's two moves after it made, the second ahead of the floor"
        );
    }

    // The loop's one line that says a watch's telling to the floor, run
    // against a watch: left to its own clock, the whole making was made
    // a pace before the shut launcher was told of it.
    #[test]
    fn a_whole_making_owed_holds_a_paced_watch_and_runs_ahead_of_its_telling() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixStream;

        use daemon_serve::asks::Domain;
        use daemon_serve::serve;
        use serde_json::json;

        const ROWS: Domain = Domain {
            name: "agents",
            kinds: &["row"],
            sole: &[],
            named_only: &[],
        };
        let folder = std::env::temp_dir().join(format!("agents-floor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let shared = Shared::new(ROWS, Box::new(|_| None));
        let listener = serve::listen(&folder.join("agents.sock")).expect("the daemon's socket");
        serve::accept(std::sync::Arc::clone(&shared), listener);
        let row = |name: &str| json!({"key": "row:agents:O", "kind": "row", "row": {"name": name}});
        shared.change(vec![row("kelp")], json!({}));
        let mut asking = UnixStream::connect(folder.join("agents.sock")).expect("a connection");
        let patience = Some(Duration::from_secs(5));
        asking.set_read_timeout(patience).expect("a patience");
        let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
        let watch = json!({"id": "rows", "ask": "watch", "kind": "row", "place": "agents",
            "every": 10_000});
        writeln!(asking, "{watch}").expect("the watch is asked");
        let mut line = String::new();
        reading.read_line(&mut line).expect("its first answer");
        let ago = |ms: u64| Instant::now().checked_sub(Duration::from_millis(ms));
        let mut floor = Floor::default();
        let mut made = |moved: Moved, at: Option<Instant>| {
            let at = at.expect("a clock that has run a minute");
            let made = floor.paced_by(&shared).makes(moved, Lift::None, at);
            made.map(|_| floor.whole())
        };
        // The first making; a step nine and a half seconds ago, owed a
        // whole one since; and a turn now, with half a second left.
        let turns = [
            made(Moved::Doing, ago(30_000)),
            made(Moved::Doing, ago(9_500)),
            made(Moved::Nothing, ago(0)),
        ];
        let asked = Instant::now();
        shared.mend(vec![row("wrack")], &[], json!({}));
        line.clear();
        let told = reading.read_line(&mut line).is_ok_and(|read| read > 0);
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(
            (turns, told && line.contains("wrack")),
            ([Some(true), Some(false), Some(true)], true),
            "whole first, the step light, and the whole making owed since made as \
             the watch's hold from then nears its end; and the row it made is told \
             as that hold ends, {:?} on, not a pace after: {line}",
            asked.elapsed()
        );
    }

    // A record new to a watch is told at once whatever its pace, so a
    // making is light only where what moved can bring none, and of the
    // rows alone only where a row is all it can bring.
    #[test]
    fn only_how_sessions_held_do_is_less_than_more() {
        let found = |heard: &[(&'static str, bool)], fields: &[&str]| Weighing {
            heard: heard.to_vec(),
            fields: fields.iter().map(|one| (*one).to_owned()).collect(),
            ..Weighing::default()
        };
        let sessions = [("sessions", true)];
        let doing = found(&sessions, &["presence.step", "presence.load.now", "state"]);
        let due = Weighing {
            came: vec!["due"],
            ..doing.clone()
        };
        let landed = Weighing {
            beside: true,
            ..doing.clone()
        };
        let of = |found: &Weighing| Moved::of(found, true);
        assert_eq!(
            [
                of(&doing),
                Moved::of(&doing, false),
                of(&found(&sessions, &["presence.step", "new"])),
                of(&found(&sessions, &["gone"])),
                of(&found(&sessions, &["standing"])),
                of(&found(&sessions, &["presence.stepped"])),
                of(&found(&sessions, &[])),
                of(&found(&[("sessions", true), ("windows", true)], &["step"])),
                of(&found(&[("sessions", true), ("windows", false)], &["step"])),
                of(&due),
                of(&landed),
            ],
            [
                Moved::Doing,
                Moved::Nothing,
                Moved::Rows,
                Moved::Rows,
                Moved::Rows,
                Moved::Rows,
                Moved::More,
                Moved::More,
                Moved::Doing,
                Moved::More,
                Moved::More,
            ],
            "a step, a load and a state are how sessions do, and nothing where nothing \
             moved; a session begun or gone, how one stands and a field not known may \
             bring a row; no field named, a window moved with it, a time come due and a \
             landing seen are each more; a window heard that moved nothing is not"
        );
    }

    // Each session begun or gone, and each fold that came, made every
    // record: 23 to 40 whole makings a minute at rest where the shut
    // launcher's pace asks six (journal, 2026-12-17).
    #[test]
    fn what_may_bring_a_row_is_made_of_the_rows_and_stays_owed_a_whole_making() {
        let start = Instant::now();
        let mut floor = Floor::default();
        // How much the making a turn lets run makes, and what a whole
        // one is for; none where it lets none run.
        let mut made = |told_in: u64, moved: Moved, lift: Lift, at: u64| {
            let made = floor
                .paced(Some(ms(told_in)))
                .makes(moved, lift, start + ms(at));
            made.map(|_| floor.last())
        };
        let rows = Some((Tier::Rows, None));
        let whole = |why: &'static str| Some((Tier::Whole, Some(why)));
        let paced = [
            made(10_000, Moved::Doing, Lift::None, 0),
            made(10_000, Moved::Rows, Lift::None, 1000),
            made(9700, Moved::Rows, Lift::None, 1300),
            made(9000, Moved::Doing, Lift::None, 2000),
            made(8000, Moved::Doing, Lift::None, 3000),
            made(500, Moved::Nothing, Lift::None, 10_500),
        ];
        let sooner = [
            made(9000, Moved::Rows, Lift::His, 11_000),
            made(8000, Moved::Rows, Lift::None, 15_000),
            made(7000, Moved::More, Lift::None, 16_000),
            made(0, Moved::Rows, Lift::None, 17_000),
        ];
        assert_eq!(
            (paced, sooner),
            (
                [
                    whole("none before"),
                    rows,
                    None,
                    rows,
                    Some((Tier::Light, None)),
                    whole("the pace")
                ],
                [
                    whole("his ask"),
                    rows,
                    whole("more moved"),
                    whole("a watch unpaced")
                ]
            ),
            "the first making whole; a session begun made of the rows as soon as the \
             floor lets it; one more held by the floor and made of the rows with the \
             step after it; a step alone light; and the whole making owed since made \
             ahead of the telling. His ask, more that moved and a watch told at once \
             each make what may bring a row whole"
        );
    }

    // The shut launcher is told of the rows once in ten seconds, and 87
    // makings a minute made every one of them for it at rest; made a
    // pace apart instead, they were ten seconds old as it was told
    // them, and a session begun waited as long for its row.
    #[test]
    fn how_sessions_do_is_made_whole_ahead_of_a_watchs_telling_and_more_at_once() {
        let start = Instant::now();
        let mut floor = Floor::default();
        // What the watch's telling is `told_in` as the turn at `at`
        // begins, whether the making it lets run is whole and whether
        // it ran ahead of the floor; none where it lets none run.
        let mut made = |told_in: Option<u64>, moved: Moved, lift: Lift, at: u64| {
            let made = floor
                .paced(told_in.map(ms))
                .makes(moved, lift, start + ms(at));
            (
                made.map(|ahead| (floor.whole(), ahead)),
                floor.wait(start + ms(at)),
            )
        };
        let (whole, light) = (Some((true, false)), Some((false, false)));
        // The shut launcher's watch holds nothing, so is told in its
        // whole pace; then holds from the move owed a whole making.
        let first = made(Some(10_000), Moved::Doing, Lift::None, 0);
        let owed = made(Some(10_000), Moved::Doing, Lift::None, 1000);
        let held = made(Some(9000), Moved::Doing, Lift::None, 2000);
        // A session begins while the floor holds, and a step is heard
        // before it is up: what is owed stays more than how they do.
        let began = [
            made(Some(8700), Moved::More, Lift::None, 2300),
            made(Some(8200), Moved::Doing, Lift::None, 2800),
            made(Some(8000), Moved::Nothing, Lift::None, 3000),
        ];
        let window = made(Some(7500), Moved::More, Lift::Once, 3500);
        let last = made(Some(1000), Moved::Doing, Lift::None, 10_000);
        let ahead = made(Some(500), Moved::Nothing, Lift::None, 10_500);
        let just_after = made(Some(300), Moved::Doing, Lift::None, 10_700);
        let told = made(Some(9200), Moved::Nothing, Lift::None, 11_500);
        assert_eq!(
            (first, owed, held, began, window, last),
            (
                (whole, None),
                (light, Some(ms(9500))),
                (light, Some(ms(8500))),
                [(None, Some(ms(700))), (None, Some(ms(200))), (whole, None)],
                (Some((true, true)), None),
                (light, Some(ms(500)))
            ),
            "the first making whole whatever the pace; how sessions do made light, \
             the whole one owed woken for half a second ahead of the telling; a \
             session begun held by the floor, and still more once a step is heard \
             with it, made whole as the floor is up, nothing owed after; a window \
             moved made whole ahead of the floor; and a light making half a second \
             before the whole one is due leaves the wait at that, not the floor's"
        );
        assert_eq!(
            (ahead, just_after, told),
            (
                (whole, None),
                (None, Some(ms(800))),
                (light, Some(ms(8700)))
            ),
            "the whole making made half a second ahead of the telling though the \
             floor held, and not counted ahead of it; a move just after it held by \
             the floor, since the last was whole, past the telling; then made light, \
             owed a whole one ahead of the next"
        );
        // His ask makes what is owed whole at once, and so the fleet's
        // moves for his three seconds; the launcher open, its watch is
        // told at once; with no watch, or one told later than that,
        // they are whole each ten seconds.
        let his = [
            made(Some(9000), Moved::Nothing, Lift::His, 11_700).0,
            made(Some(8700), Moved::Doing, Lift::None, 12_000).0,
        ];
        let opened = made(Some(0), Moved::Doing, Lift::None, 16_000).0;
        let unwatched = [
            made(None, Moved::Doing, Lift::None, 17_000),
            made(None, Moved::Nothing, Lift::None, 25_999),
            made(None, Moved::Nothing, Lift::None, 26_000),
            made(Some(60_000), Moved::Doing, Lift::None, 27_000),
            made(Some(51_000), Moved::Nothing, Lift::None, 36_000),
        ];
        assert_eq!(
            (his, opened, unwatched),
            (
                [Some((true, true)), Some((true, true))],
                whole,
                [
                    (light, Some(ms(9000))),
                    (None, Some(ms(1))),
                    (whole, None),
                    (light, Some(ms(9000))),
                    (whole, None)
                ]
            ),
            "his ask whole at once and the fleet's move in his three seconds too; a \
             watch told at once makes every making whole; and with no watch, or one \
             told a minute on, a whole one ten seconds after the last, woken for"
        );
    }

    // A session's window retitled, a steer landing in an inbox or
    // spend-watch's pass are the fleet's as often as Joel's: lifting the
    // floor for three seconds at each left it seldom down.
    #[test]
    fn what_may_be_the_fleets_makes_at_once_where_it_moved_and_lifts_nothing_after() {
        let start = Instant::now();
        let mut floor = Floor::default();
        floor.makes(true, Lift::None, start);
        let moved = floor.makes(true, Whose::Eithers.lifts(true), start + ms(100));
        let after = floor.makes(true, Lift::None, start + ms(300));
        let unmoved = floor.makes(false, Whose::Eithers.lifts(false), start + ms(400));
        assert_eq!(
            (
                moved,
                after,
                unmoved,
                floor.lifted(start + ms(400)),
                Whose::Fleets.lifts(true),
                Whose::His.lifts(false)
            ),
            (Some(true), None, None, false, Lift::None, Lift::His),
            "a window that moved made at once, the fleet's step after it held, an inbox \
             listed as it was making nothing of what's owed, the floor never lifted, the \
             fleet's own move lifting none and his ask lifting it though it moved nothing"
        );
    }
}
