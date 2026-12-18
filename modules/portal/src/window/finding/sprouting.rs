//! New work started from the command line, and its cell shown once
//! the node holds one: `:Sprout WORDS` (sprout.rs). The node's
//! command is asked on a thread of its own, and a key never waits
//! on it: the line says it is asked, then where it started, and the
//! window goes to the cell by itself only while he is where he was
//! when he asked, in Normal with nothing selected and no other cell
//! being opened. Where he has gone to another cell since, is typing
//! or is over a list, it says the cell's address and what opens it,
//! and nothing moves under his hands.
//!
//! A node that says the address its session was present as names
//! the cell. One from before that says the hold alone, and the cell
//! is the one whose session's record names that hold: the node is
//! asked which that is as it starts and again as its cells move,
//! one ask at a time, until it says. An address that names no cell
//! once the node's cells have moved is no reason to wait for good:
//! the session is asked after then as well, and whichever names a
//! cell first shows it.
//!
//! The line says where it started, and that the node's command was
//! asked for it where neither the agents daemon nor the node's
//! own socket was there to ask (sprout/agents.rs, sprout/node.rs):
//! work either of those was asked for says no road.
//!
//! Work that named no place and has no repository to begin in is
//! not lost to a refusal, and he isn't asked where: it is asked
//! again with no repository, and the line says so. The line asked
//! him for a place there until 11 December 2026, and each of three
//! starts he typed that day failed over the place he answered
//! ("it is too complicated"), so a place is his to say and never
//! his to be asked: a zone before the words, `++in=`, or `:Sprout!`,
//! which asks before the node is (modes/placing.rs).
//!
//! A zone he named that names none, where one zone alone ends as it
//! does, is no refusal either: the work is asked in that zone
//! (places/alike.rs), and the line says first which he named and
//! which it was asked in, whether it started or not, since work
//! that begins where he didn't type is his to know of.
//!
//! Work asked that the node has yet to answer for stays said. The
//! note that it was asked went at his next key, as any note does,
//! and a start that took minutes then said nothing until it ended
//! (Joel, 2026-12-11: "it also took forever to get feedback"). So
//! the row under the line says it while no note stands there, with
//! how long it has been on its way, counted on each second: the
//! note that it was asked gives way to the count a second on, which
//! says the same and that it is still going.
//!
//! A cell started stays said until it is here, as work asked does:
//! the note that it started went at his next key, and a cell that
//! never came was awaited for good with no word (2026-12-16). So
//! the row under the line says it isn't here yet, counted on each
//! second, and at `AWAITED_MOST` the line says once that none came
//! and what opens it once one does. One that comes after that is
//! said by its address and never opened under him: he asked it
//! minutes before, and nothing opens by itself that late.
//!
//! The journal is told how each start ended, once, with the seconds
//! from his ask by this machine's clock (journal/sprouted.rs): work
//! asked again with no repository counts from his own ask. A cell
//! that hadn't come at its bound is an entry too, and a second one
//! says it if it comes after.

use std::io::Write;
use std::time::{Duration, Instant};

use terminal_kit::layout::cut;

use super::NAMED;
use crate::cells::{self, Cell};
use crate::journal::sprouted::Came;
use crate::modes::Mode;
use crate::places;
use crate::reach::Sprouting;
use crate::sprout::{self, Road, Sprout, Started};
use crate::window::{By, Window};

/// What the line's note says as new work is asked, and as work
/// that begins in no repository is.
const ASKED: [&str; 2] = ["sprouting", "its cell opens once it's here"];
const UNHOUSED: [&str; 2] = ["sprouting with no repository", ASKED[1]];

/// What the line says of work the node's command was asked for,
/// neither the agents daemon nor the node's own socket being there
/// to ask: its session reads as his own only by what he types to
/// it (sprout/agents.rs), and the journal says why neither was.
const BY_COMMAND: &str = "by the command, not through agents";

/// How long a cell started is awaited where he is: past it the line
/// says once that none came, and one that comes later is said and
/// never opened. A cell comes within a minute of its start where
/// its machine is up, so three say that something is wrong.
const AWAITED_MOST: Duration = Duration::from_secs(180);

/// What the row under the line says of a cell started and not here.
const UNSEEN: &str = "its cell isn't here yet";

/// What the line says first of work asked in another zone than the
/// one he named, which names none: nothing where none was taken.
fn misnamed(asked: &Sprout, took: Option<&str>) -> Option<String> {
    let named = asked.place.as_deref()?.trim();
    Some(format!("no zone is named {named}: asked in {}", took?))
}

/// How many seconds work asked at `began` had been on its way by
/// `now`, both by this machine's clock: none where that clock was
/// set back meanwhile.
fn lasted(began: i64, now: i64) -> i64 {
    now.saturating_sub(began).max(0)
}

/// The most squares of the work's words the row under the line
/// says while it is on its way.
const WORK: usize = 40;

/// Work asked of the node that it has yet to answer for.
#[derive(Debug)]
struct Asked {
    words: String,
    since: Instant,
    /// When he asked it, in seconds since 1970 by this machine's
    /// clock, for the journal's count of how long its end took.
    began: i64,
    /// What the line says it is: `ASKED` or `UNHOUSED`.
    said: [&'static str; 2],
}

/// New work on its way to a cell the window shows.
#[derive(Debug, Default)]
pub(in crate::window) struct Awaiting {
    /// What's asked and unanswered, the oldest first.
    asked: Vec<Asked>,
    /// What the row under the line says of the oldest, as last
    /// counted; nothing while none is asked.
    says: Vec<String>,
    /// When it is next to be counted on.
    ticks: Option<Instant>,
    /// The cells started that the window has yet to show.
    cells: Vec<Awaited>,
}

impl Awaiting {
    /// Says how long the oldest work asked has been on its way by
    /// `now`, and how many more wait behind it, and is counted on
    /// at its next whole second. Once none is asked it says how long
    /// the oldest cell started and still within its bound has been
    /// awaited, and nothing once there is none.
    fn counted(&mut self, now: Instant) {
        let Some(oldest) = self.asked.first() else {
            self.awaits_counted(now);
            return;
        };
        let seconds = now.saturating_duration_since(oldest.since).as_secs();
        let said = oldest.said[0];
        let sprouting = match self.asked.len() - 1 {
            0 => said.to_owned(),
            more => format!("{said}, {more} more after it"),
        };
        self.says = vec![sprouting, format!("{seconds} s"), cut(&oldest.words, WORK)];
        self.ticks = Some(oldest.since + Duration::from_secs(seconds + 1));
    }

    /// Says how long the oldest cell started and within its bound
    /// has been awaited by `now`, counted on at its next second.
    fn awaits_counted(&mut self, now: Instant) {
        let Some(oldest) = self.cells.iter().find(|awaited| !awaited.late) else {
            self.says.clear();
            self.ticks = None;
            return;
        };
        let seconds = now.saturating_duration_since(oldest.since).as_secs();
        let on = format!("sprouted on {}", cut(&oldest.started.machine, NAMED));
        self.says = vec![on, UNSEEN.to_owned(), format!("{seconds} s")];
        self.ticks = Some(oldest.since + Duration::from_secs(seconds + 1));
    }

    /// Takes work of those `words` as answered for, by `now`, and
    /// gives when he asked it, where it was asked.
    fn answered(&mut self, words: &str, now: Instant) -> Option<i64> {
        let at = self.asked.iter().position(|asked| asked.words == words);
        let began = at.map(|at| self.asked.remove(at).began);
        self.counted(now);
        began
    }

    /// When the window is to be woken to count on.
    pub(in crate::window) fn ticks(&self) -> Option<Instant> {
        self.ticks
    }
}

/// A cell started that the window has yet to show.
#[derive(Debug)]
pub(in crate::window) struct Awaited {
    started: Started,
    /// When he asked it, as the work asked kept it.
    began: i64,
    /// When the node said it started, which its bound counts from.
    since: Instant,
    /// Whether its bound has passed and the line has said so.
    late: bool,
    /// The address of the cell the window showed as he asked.
    from: String,
    /// The session that holds it, once the node said which.
    session: Option<String>,
    /// Whether the node is being asked which session holds it.
    asked: bool,
    /// Whether the node's cells have moved since it was last asked.
    moved: bool,
}

impl Awaited {
    /// Its cell among those the node holds, once it holds it: the
    /// one of the address the node said, or the one whose session
    /// holds it, since a cell may go by another address than the one
    /// its session was present as and would else be awaited for good.
    fn cell<'a>(&self, all: &'a [Cell]) -> Option<&'a Cell> {
        let named = |cell: &&Cell| {
            let address = self.started.address.as_deref();
            address.is_some_and(|address| cell.address.eq_ignore_ascii_case(address))
        };
        let held = |cell: &&Cell| self.session.as_ref() == Some(&cell.session);
        all.iter().find(named).or_else(|| all.iter().find(held))
    }
}

impl<Out: Write> Window<Out> {
    /// Has new work started, asked from the cell shown, and says so
    /// on the line: the keys stay whose they are.
    pub(super) fn sprouts(&mut self, words: String, place: Option<String>) {
        let began = (self.clock)();
        self.sprouts_since(words, place, began);
    }

    /// Has work he asked at `began` started, as `sprouts` does.
    fn sprouts_since(&mut self, words: String, place: Option<String>, began: i64) {
        let since = Instant::now();
        let unhoused = place.as_deref().is_some_and(places::unhoused);
        let asked = Asked {
            words: words.clone(),
            since,
            began,
            said: if unhoused { UNHOUSED } else { ASKED },
        };
        let start = Sprouting::Start(Sprout { words, place }, self.cell.clone());
        if self.sprouting.send(start).is_ok() {
            self.notes(&asked.said);
            self.awaited.asked.push(asked);
            self.awaited.counted(since);
        } else {
            self.notes(&["nothing is left to ask the node"]);
        }
    }

    /// Has the places that could finish what he typed of one asked
    /// for, on the thread that starts work: the node lists them the
    /// first time, which no key waits on, and the line that asks
    /// takes them as they come (modes/placing.rs).
    pub(super) fn places(&mut self, typed: String, back: bool) {
        if self.sprouting.send(Sprouting::Places(typed, back)).is_err() {
            self.notes(&["nothing is left to ask the node"]);
        }
    }

    /// Has the places that could finish what he typed of one asked
    /// for as he types it, to list over the line. A thread that's
    /// gone lists none, and Tab says so where he asks it.
    pub(super) fn fits_a_place(&mut self, typed: String) {
        // Nothing is said of a list that can't come: it was a help.
        let _unheard = self.sprouting.send(Sprouting::Fit(typed));
    }

    /// Takes what became of work he said to start: why it didn't,
    /// said on the line as the node said it, or that it did, whose
    /// cell is awaited from here on. Work with nowhere to begin that
    /// named no place is asked again with no repository, and work
    /// asked in the zone `took`, for one he named that names none,
    /// has that said first.
    pub(super) fn sprouted(
        &mut self,
        from: &Cell,
        asked: &Sprout,
        took: Option<&str>,
        started: Result<Started, Vec<String>>,
    ) {
        let now = (self.clock)();
        let began = self.awaited.answered(&asked.words, Instant::now());
        let began = began.unwrap_or(now);
        let misnamed = misnamed(asked, took);
        let first = misnamed.as_deref().into_iter();
        let started = match started {
            Ok(started) => started,
            Err(why) if asked.place.is_none() && sprout::unplaced(&why) => {
                let nowhere = Some(places::NOWHERE.to_owned());
                self.sprouts_since(asked.words.clone(), nowhere, began);
                return;
            }
            Err(why) => {
                let parts: Vec<&str> = first.chain(why.iter().map(String::as_str)).collect();
                self.notes(&parts);
                self.journal.sprout_refused(lasted(began, now), &parts);
                return;
            }
        };
        let on = format!("sprouted on {}", cut(&started.machine, NAMED));
        let unnamed = started.address.is_none();
        // The road is the working, said last: a narrow row sheds it.
        let by = (started.by == Road::Command).then_some(BY_COMMAND);
        let parts = first.chain([on.as_str(), ASKED[1]]).chain(by);
        let parts: Vec<&str> = parts.collect();
        self.notes(&parts);
        self.awaited.cells.push(Awaited {
            started,
            began,
            since: Instant::now(),
            late: false,
            from: from.address.clone(),
            session: None,
            asked: false,
            // An address names its cell without the node being asked
            // more: only once its cells have moved and still hold no
            // such cell is the session that holds it asked after.
            moved: unnamed,
        });
        self.awaits();
    }

    /// Counts on, at a wake-up come at `now`, how long work asked
    /// has been on its way, or its cell awaited. The note that it
    /// was asked, or that it started and no more, gives way to the
    /// count, which says the same and how long; a cell past its
    /// bound is said so first.
    pub(in crate::window) fn sprouts_counted(&mut self, now: Instant) {
        if self.awaited.ticks.is_none_or(|at| now < at) {
            return;
        }
        let unseen = self.says_unseen(now);
        self.awaited.counted(now);
        let counted = |note: &[String]| note.len() == 2 && note[1] == ASKED[1];
        if unseen.is_some() {
            self.modes.note = unseen;
        } else if self.modes.note.as_deref().is_some_and(counted) {
            self.modes.note = None;
        }
    }

    /// Takes each cell started `AWAITED_MOST` before `now` and not
    /// here as late, tells the journal of each, and gives what the
    /// line says of the last: that none came, and what opens it
    /// once one does.
    fn says_unseen(&mut self, now: Instant) -> Option<Vec<String>> {
        let clock = (self.clock)();
        let mut said = None;
        for awaited in &mut self.awaited.cells {
            let waited = now.saturating_duration_since(awaited.since);
            if awaited.late || waited < AWAITED_MOST {
                continue;
            }
            awaited.late = true;
            let machine = &awaited.started.machine;
            self.journal
                .sprout_unseen(lasted(awaited.began, clock), machine);
            let on = format!("sprouted on {}", cut(machine, NAMED));
            let none = format!("no cell after {} s", AWAITED_MOST.as_secs());
            let named = awaited.started.address.as_deref();
            let opens = named.map_or_else(
                || "it's listed once it's here".to_owned(),
                |address| format!(":e {} opens it once it's here", address.to_uppercase()),
            );
            said = Some(vec![on, none, opens]);
        }
        said
    }

    /// What the row under the line says while no note stands there
    /// and no screen is waited for: how long work asked has been on
    /// its way, or what the record shown is, a page over the cell
    /// or the cell itself.
    pub(in crate::window) fn rests(&self) -> Option<&[String]> {
        let asked = Some(self.awaited.says.as_slice()).filter(|says| !says.is_empty());
        asked.or(self.record_says()).or(self.own_says())
    }

    /// Takes which session holds a start, where the node said one.
    pub(super) fn held_by(&mut self, started: &Started, holder: Option<&str>) {
        for awaited in &mut self.awaited.cells {
            if awaited.started == *started {
                awaited.asked = false;
                awaited.session = holder.map(str::to_owned);
            }
        }
        self.awaits();
    }

    /// What follows each thing the node says of its cells: the list
    /// and what's read for it are brought up to them, and a cell
    /// awaited is looked for among them.
    pub(in crate::window) fn cells_moved(&mut self) {
        self.sees_the_cell_waited_for();
        self.sees();
        self.read_waits();
        self.found_again();
        self.read_lines();
        for awaited in &mut self.awaited.cells {
            awaited.moved = true;
        }
        self.awaits();
    }

    /// Shows each cell awaited that the node now holds, and has the
    /// node asked which session holds one not among them, where its
    /// cells have moved since it was last asked that, or since it
    /// said the address that should have named one.
    fn awaits(&mut self) {
        let all = cells::sessions(&self.held);
        let mut waiting = Vec::new();
        for mut awaited in std::mem::take(&mut self.awaited.cells) {
            if let Some(cell) = awaited.cell(&all) {
                self.shows_sprouted(cell.clone(), &awaited);
                continue;
            }
            if awaited.session.is_none() && awaited.moved && !awaited.asked {
                let find = Sprouting::Find(awaited.started.clone());
                // A thread that has gone finds none, and the cell
                // stays his to open by name.
                awaited.asked = self.sprouting.send(find).is_ok();
                awaited.moved = false;
            }
            waiting.push(awaited);
        }
        self.awaited.cells = waiting;
        self.awaited.counted(Instant::now());
    }

    /// Opens a cell he had started, where he is still on the cell he
    /// asked from in Normal, with nothing selected and nothing else
    /// being opened, and it came within its bound; else says it by
    /// its address, which `:e` opens.
    /// One he has opened himself meanwhile is neither opened nor said.
    /// The journal is told which of the three it was.
    fn shows_sprouted(&mut self, cell: Cell, awaited: &Awaited) {
        let lasted = lasted(awaited.began, (self.clock)());
        let stands = (awaited.started.machine.as_str(), cell.address.as_str());
        if cell.address == self.cell.address {
            self.journal.sprout_came(lasted, stands, Came::His);
            return;
        }
        let his = self.modes.mode == Mode::Normal;
        let stayed = self.cell.address == awaited.from && self.modes.selects().is_none();
        if his && stayed && self.opening.is_none() && !awaited.late {
            self.journal.sprout_came(lasted, stands, Came::Opening);
            self.ask_to_open(cell, By::Made);
        } else {
            self.journal.sprout_came(lasted, stands, Came::Said);
            let sprouted = format!("sprouted {}", cell.address);
            let opens = format!(":e {} opens it", cell.address);
            self.notes(&[&sprouted, &opens]);
        }
    }
}
