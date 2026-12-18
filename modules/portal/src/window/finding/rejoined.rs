//! The session shown beginning again under him. A session that
//! takes up newer tools ends and is begun again in its place, and
//! the join the window held ends with it as it does where a session
//! ends for good: the window turned to another buffer with the keys
//! its own, and what he went on typing was read as the window's keys
//! over a session he hadn't chosen. So where the join shown ends as
//! a session's end does, with another buffer listed or after it had
//! run a while, the window stays on its cell for a while and asks
//! the node how the cell is joined, a second apart: a join made
//! again that lasts is the session begun again, shown where the one
//! before it was with the keys whose they were, and the line says
//! so. Only once that while has passed with no join that lasted
//! does the window turn to the other buffer and say the session
//! ended, as it did at once before, or end where it has no other.
//! A lone window waits as one among buffers does: its node says a
//! session ended while it begins again as it says of one he quit,
//! and a window lost to the first is worse than a minute's wait on
//! the second (2026-12-14).
//!
//! A join that had run and ends by itself in any other way, with a
//! code no session's end gives or by a signal, is a join lost: a
//! node that restarts ends one so, and so does a way to another
//! machine that falls, and the whole window went with it (his
//! window is to outlast a node's restart, 2026-12-14). It is waited
//! on where it is too, the line saying that it is joined again once
//! the join made has run as long as a join lost has. No wait runs
//! out while the node is silent or just back, when it may only not
//! hold the cell yet; and where a node that answers holds the cell
//! of a join lost no more, the window ends as it did. A node's word
//! that nothing joins a cell ends no wait: it says so of a record
//! half written and of a session yet to be held as of one that
//! ended. No wait ends the window or asks the node while a cell he
//! asked for is yet to open.
//!
//! A join made again that shows nothing has joined nothing yet: a
//! way to another machine hangs so while nothing there answers,
//! and a node that still held the cell of a session that had quit
//! gave words for one, which read as that session begun again
//! (2026-12-15). It is neither that nor a join made again: a
//! session's wait ends at its minute as with no join made, and a
//! join lost is waited on.
//!
//! A cell he said to close from this window is waited for at no
//! time, and neither is a join that ends as it starts, which joined
//! nothing and ends the window with its failure said. A session
//! that falls at each start begins again without end, each join
//! lasting long enough to be said, so a cell is waited for only so
//! often in a while: its next end turns the window as an end always
//! did, and the line says why it wasn't waited for. A session its
//! host says was closed for everyone is waited for with no join
//! asked, which would wake it, while it is in that run (`closed`).
//!
//! A turn to another buffer is held where the node doesn't answer
//! for it: no word is no refusal, and is as true of every buffer
//! after, so none is struck and the same one is asked for again,
//! a second apart and one ask at a time, until the node says
//! something of it.
//!
//! A window he kept by Escape on a session that ended shows its
//! last screen, and no join runs under it. A key that names its
//! buffer there, Return on its row or an ask from outside asks the
//! node for it again, once: words join it where it is, and once
//! that join has lasted it is a session that ended no more. What
//! the node refuses is said at once, as is a join that ends before
//! it has lasted or a minute with no word, and the window stays
//! where it is: he asked, and nothing moves for the answer. What
//! he types to such a session is sent nowhere, and the line says
//! so and how it is asked for again.

use std::io::{self, Write};
use std::time::{Duration, Instant};

use terminal_kit::Failure;
use terminal_kit::layout::cut;

use super::super::{Ended, Window};
use super::NAMED;
use super::buffers::{ESC, Looked, Stood};
use crate::cells::{self, Cell};
use crate::modes::Mode;
use crate::reach::Asked;

mod closed;
mod kept;

/// How long the session shown is waited for once its join has ended:
/// half as long again as the slowest of the sessions timed beginning
/// again took, which was near forty seconds. A fail safe: a session
/// is that long in coming only where its machine's node says it ended
/// while it begins again, and once no node does, the wait goes back
/// to what making a join again needs.
const WITHIN: Duration = Duration::from_secs(60);

/// What the line says first of a turn held for its node.
const SILENT: &str = "the node isn't answering";

/// How long apart the node is asked how the cell is joined.
const APART: Duration = Duration::from_secs(1);

/// How long a join made again has to last before the session is said
/// to have begun again: one made by what the node said of the session
/// that ended ends in less. One made for a join lost has to run as
/// long as a join lost has, `RAN`, and so has one made under a lone
/// window: a session that falls again sooner ends a join that ran no
/// while, which a lone window has no other buffer to wait for, and
/// the window closed under a session that was beginning again.
const LASTS: Duration = Duration::from_secs(2);

/// How long a join has to have run for its end to be a join lost
/// and not one that joined nothing: a session that isn't there ends
/// a join sooner. Chosen, not measured.
const RAN: Duration = Duration::from_secs(10);

/// How long after he said to close a cell its end is taken for that.
const CLOSED: Duration = Duration::from_secs(60);

/// How many waits one cell is given inside `OFTEN`: a session takes
/// up newer tools more seldom than that, and one that falls at each
/// start would hold the window on itself for as long as it did.
const ROUNDS: usize = 3;

/// How long a wait that began counts against its cell's next.
const OFTEN: Duration = Duration::from_secs(300);

/// What the line says besides of a lone window's wait for its
/// session: after a session he quit himself the window stays for
/// the while with nothing else to show, and he may not want it.
const CLOSES: &str = ":q closes";

/// What the line says while a session that ended is asked for
/// again, after that it ended.
const ASKING: &str = "asking for it again";

/// What a failure says and why, as the parts of a line.
pub(super) fn told(failure: &Failure) -> Vec<String> {
    let said = failure.json(false);
    let part = |key: &str| said[key].as_str().filter(|part| !part.is_empty());
    let parts = [part("what"), part("why")].into_iter().flatten();
    parts.map(str::to_owned).collect()
}

/// One wait for the session shown.
#[derive(Debug)]
struct Waited {
    /// The address of its cell.
    address: String,
    /// How its join ended.
    went: Ended,
    /// How that end is said to the shell, which a join made again
    /// that ends writes over.
    cut: Option<i32>,
    /// When it did.
    since: Instant,
    /// When its join last fell, in seconds since 1970, which a
    /// join made again that ends writes over.
    fell: i64,
    /// When the window next looks at it.
    next: Instant,
    /// Whether a join made again runs.
    joined: bool,
    /// Whether its join was lost, where no session's end explains
    /// its end.
    lost: bool,
    /// Whether he asked for it, over a session that ended and is
    /// shown still: asked of the node once, and never turned from.
    asked: bool,
    /// What he typed to it since, kept to send (`kept`).
    typed: kept::Typed,
    /// Whether its join ended closed for everyone, and then the run
    /// its session says, or that the node let its cell go (`closed`).
    closed: Option<closed::Closed>,
}

/// The wait for the session shown to begin again, while there is one,
/// the cells he last said to close, and the buffers whose joins ended
/// by themselves under this window.
#[derive(Debug)]
pub(in crate::window) struct Rejoins {
    /// Those buffers, by their cells' addresses, each with when its
    /// join ended, in seconds since 1970 by this machine's clock.
    /// None is turned to as another ends, or two that the node
    /// still lists would be opened in turn for ever; one he opens
    /// himself is as any other again.
    lapsed: Vec<(String, i64)>,
    /// The ended buffers he has looked at since they ended, which
    /// the line counts no more: those above among them, once the
    /// node says they ended.
    pub(super) looked: Looked,
    /// The ends of buffers behind him that the row is yet to say.
    pub(in crate::window) ends: Stood,
    waited: Option<Waited>,
    closed: Option<(Vec<String>, Instant)>,
    /// The waits that began lately, each by its cell's address.
    begun: Vec<(String, Instant)>,
    /// Since when the join shown has run.
    made: Instant,
    /// The buffer a turn from a session that ended was opening as
    /// its node didn't answer, and when it is asked for again; none
    /// while an ask for a buffer is out, whoever sent it.
    stalled: Option<(Cell, Instant)>,
}

impl Default for Rejoins {
    /// What a window opens with, its first join just made.
    fn default() -> Self {
        Self {
            lapsed: Vec::new(),
            looked: Looked::default(),
            ends: Stood::default(),
            waited: None,
            closed: None,
            begun: Vec::new(),
            made: Instant::now(),
            stalled: None,
        }
    }
}

impl Rejoins {
    /// Notes that the join shown was made at `at`.
    pub(in crate::window) fn made(&mut self, at: Instant) {
        self.made = at;
    }

    /// Notes that the join of the buffer at `address` ended by
    /// itself under this window, at `fell`, in place of any end
    /// of it noted before.
    pub(super) fn lapses(&mut self, address: String, fell: i64) {
        self.lapsed.retain(|(lapsed, _)| *lapsed != address);
        self.lapsed.push((address, fell));
    }

    /// When the join of the buffer at `address` ended by itself
    /// under this window; none once he has opened it since.
    pub(super) fn fell(&self, address: &str) -> Option<i64> {
        let its = |(lapsed, _): &&(String, i64)| lapsed == address;
        self.lapsed.iter().find(its).map(|(_, fell)| *fell)
    }

    /// Notes that he opened the buffer at `address` himself.
    pub(super) fn opens(&mut self, address: &str) {
        self.lapsed.retain(|(lapsed, _)| lapsed != address);
    }

    /// Whether a join lost is being made again for the cell at
    /// `address`, where no session's end is said.
    pub(super) fn joins_lost(&self, address: &str) -> bool {
        matches!(&self.waited, Some(waited) if waited.lost && waited.address == address)
    }

    /// The wait that stands for the cell at `address`, where one
    /// does: a wait for a cell he has left since is none of its.
    fn waits_for(&self, address: &str) -> Option<&Waited> {
        let its = |waited: &&Waited| waited.address == address;
        self.waited.as_ref().filter(its)
    }

    /// Notes that he said to close `cells`, whose joins then end by
    /// his own word.
    pub(super) fn closes(&mut self, cells: &[Cell]) {
        let addresses = cells.iter().map(|cell| cell.address.clone()).collect();
        self.closed = Some((addresses, Instant::now()));
    }

    /// Whether the cell at `address` is one he said to close lately
    /// by `now`.
    fn closed(&self, address: &str, now: Instant) -> bool {
        let lately = |at: Instant| now.saturating_duration_since(at) < CLOSED;
        let named = |closed: &Vec<String>| closed.iter().any(|closed| closed == address);
        matches!(&self.closed, Some((closed, at)) if lately(*at) && named(closed))
    }

    /// Whether the cell at `address` is waited for once more at
    /// `now`, which then counts against its next wait.
    fn waits_again(&mut self, address: &str, now: Instant) -> bool {
        let lately = |at: Instant| now.saturating_duration_since(at) < OFTEN;
        self.begun.retain(|(_, at)| lately(*at));
        let its = |(cell, _): &&(String, Instant)| cell == address;
        let waits = self.begun.iter().filter(its).count() < ROUNDS;
        if waits {
            self.begun.push((address.to_owned(), now));
        }
        waits
    }

    /// When the window is to be woken to look at its wait, or to
    /// ask again for the buffer of a turn held, while it has one.
    pub(in crate::window) fn wakes(&self) -> Option<Instant> {
        let stalled = self.stalled.as_ref().map(|(_, next)| *next);
        let waits = self.waited.as_ref().map(|waited| waited.next);
        waits.into_iter().chain(stalled).min()
    }

    /// Lets go of a turn held, as a buffer is asked for or the one
    /// it opens is answered for: it asks for its own no more until
    /// it is held again, so one ask is out at a time.
    pub(in crate::window) fn lets_go(&mut self) {
        self.stalled = None;
    }
}

/// What the journal says a wait came to after `took`.
fn after(what: &str, took: Duration) -> String {
    format!("{what} after {} s", took.as_secs())
}

impl<Out: Write> Window<Out> {
    /// Takes the end of the join shown. One that ended as a session's
    /// end does, with another buffer listed or after a while and no
    /// word of his to close it, begins the wait for its session, and
    /// any other that had run a while the wait for a join lost; one
    /// made again in a wait is waited on with it; any other ends as
    /// it always did, which may end the window, as does the end of a
    /// cell waited for too often of late, the line then saying so.
    pub(in crate::window) fn join_ended(&mut self) -> Option<Ended> {
        let went = Ended::Went {
            code: self.went,
            said: self.last_said(),
        };
        let (now, fell) = (Instant::now(), (self.clock)());
        let address = self.cell.address.clone();
        let shut = self.closed_for_everyone();
        if let Some(waited) = &mut self.rejoins.waited
            && waited.address == address
        {
            (waited.joined, waited.fell) = (false, fell);
            if waited.asked {
                self.rejoins.lapses(address, fell);
                self.asked_in_vain(now, &[]);
            } else if shut {
                waited.closed = Some(closed::Closed::Held(None));
                self.closed_in_its_wait(now);
            }
            return None;
        }
        let code = self.went;
        let ran = now.saturating_duration_since(self.rejoins.made) >= RAN;
        let begins = matches!(code, Some(0 | 3)) && (ran || self.other_buffer().is_some());
        let lost = !begins && ran;
        if !(begins || lost) || self.rejoins.closed(&address, now) {
            return self.outlives(went, fell);
        }
        let end = code.map_or_else(
            || "was killed by a signal".to_owned(),
            |code| format!("ended with {code}"),
        );
        if !self.rejoins.waits_again(&address, now) {
            let minutes = OFTEN.as_secs() / 60;
            let often = format!("waited for {ROUNDS} times in {minutes} min, no more");
            let how = format!("{end}: {often}");
            self.journal.rejoined(&self.cell, &how);
            let ended = self.outlives(went, fell);
            if let Some((_, says, _)) = &mut self.gone {
                says.insert(1, often);
            }
            return ended;
        }
        let said = self.says_it_waits(lost);
        self.notes(&said.iter().map(String::as_str).collect::<Vec<_>>());
        let waits = if shut { closed::UNASKED } else { &*said[1] };
        let how = format!("{end}: {waits}");
        self.journal.rejoined(&self.cell, &how);
        // A wait for a cell he left a moment ago gives way to it.
        if let Some(left) = self.rejoins.waited.take() {
            self.says_unsent(&left.typed, &left.address);
        }
        self.rejoins.waited = Some(Waited {
            address,
            went,
            cut: self.cut,
            since: now,
            fell,
            next: now + APART,
            joined: false,
            lost,
            asked: false,
            typed: kept::Typed::default(),
            closed: shut.then_some(closed::Closed::Held(None)),
        });
        None
    }

    /// What the line says of a wait for the session shown, or for
    /// its join where that was `lost`: what ended, what is waited
    /// for and, of a lone window's session, how the window closes.
    fn says_it_waits(&self, lost: bool) -> Vec<String> {
        let name = cut(&self.cell.name, NAMED);
        if lost {
            let says = format!("the join to {name} ended");
            return vec![says, "joining it again".to_owned()];
        }
        let waits = format!("waiting {} s for it to begin again", WITHIN.as_secs());
        let closes = self.other_buffer().is_none().then(|| self.closed_by());
        let parts = [Some(format!("{name} ended")), Some(waits), closes];
        parts.into_iter().flatten().collect()
    }

    /// Whether no join runs under the cell shown: it is waited for
    /// with no join made again running, or its session ended under
    /// this window, which rests on it.
    pub(in crate::window) fn joins_nothing(&self) -> bool {
        match self.rejoins.waits_for(&self.cell.address) {
            Some(waited) => !waited.joined,
            None => self.rests_on_an_end(),
        }
    }

    /// Says that what he typed to a session that ended was sent
    /// nowhere, and how it is asked for again, or that it is being;
    /// and of one waited for unasked, what the line says of its wait.
    pub(in crate::window) fn says_it_ended(&mut self) {
        let waited = self.rejoins.waits_for(&self.cell.address);
        let unasked = waited.filter(|waited| !waited.asked);
        if let Some(lost) = unasked.map(|waited| waited.lost) {
            let mut said = self.says_it_waits(lost);
            said.insert(0, "nothing sent".to_owned());
            self.modes.note = Some(said);
            return;
        }
        let ended = format!("{} ended", cut(&self.cell.name, NAMED));
        let number = self.buffers.number(&self.cell.address);
        let again = match &self.rejoins.waited {
            Some(_) => Some(ASKING.to_owned()),
            None => number.map(|number| format!(":b {number} asks for it again")),
        };
        let parts = [Some("nothing sent".to_owned()), Some(ended), again];
        self.modes.note = Some(parts.into_iter().flatten().collect());
    }

    /// Asks the node for `cell` again where it is the one shown,
    /// its session ended under this window and he left the window
    /// on it: once, the line saying so with the keys the window's
    /// and any list over it put away. Whether it asked: no other
    /// cell is this one's to ask for, nor one a turn or a wait is
    /// on already, nor any once nothing is left to ask the node by.
    pub(super) fn asks_for_it_again(&mut self, cell: &Cell) -> bool {
        let shown = cell.address == self.cell.address && self.rests_on_an_end();
        let free = self.gone.is_none() && self.opening.is_none();
        if !shown || !free || self.rejoins.waited.is_some() {
            return false;
        }
        if self.asks.send(Asked::Join(cell.clone())).is_err() {
            return false;
        }
        let ended = format!("{} ended", cut(&self.cell.name, NAMED));
        self.modes.stand(&[&ended, ASKING]);
        self.journal.rejoined(&self.cell, "was asked for again");
        let now = Instant::now();
        self.rejoins.waited = Some(Waited {
            address: cell.address.clone(),
            went: Ended::Went {
                code: self.went,
                said: String::new(),
            },
            cut: None,
            since: now,
            fell: self.rejoins.fell(&cell.address).unwrap_or_default(),
            next: now + APART,
            joined: false,
            lost: false,
            asked: true,
            typed: kept::Typed::default(),
            closed: None,
        });
        true
    }

    /// Ends a wait he asked for with no session joined by `at`: the
    /// line says that it didn't begin again and then `why`, and
    /// the window stays on it with the keys whose they are. While
    /// a cell he has asked for since opens the line is that open's,
    /// which says the one key it hears, and this is said nowhere.
    fn asked_in_vain(&mut self, at: Instant, why: &[String]) {
        let Some(waited) = self.rejoins.waited.take() else {
            return;
        };
        let took = at.saturating_duration_since(waited.since);
        let never = format!("{} didn't begin again", cut(&self.cell.name, NAMED));
        let parts = std::iter::once(never.as_str()).chain(why.iter().map(String::as_str));
        if self.opening.is_none() {
            self.notes(&parts.collect::<Vec<_>>());
        }
        self.journal
            .rejoined(&self.cell, &after("didn't begin again", took));
    }

    /// How a lone window that waits is closed, by whose the keys
    /// are. He quits a session by typing to it, so they are most
    /// often the cell's as it ends, and `:q` typed then goes to a
    /// join that is gone: the chord that takes them is named first,
    /// the one the line names in Insert.
    fn closed_by(&self) -> String {
        match (&self.modes.mode, &self.leaves) {
            (Mode::Cell, Some(leaves)) => format!("{leaves}, then {CLOSES}"),
            _ => CLOSES.to_owned(),
        }
    }

    /// Looks at the wait for the session shown, woken at `at`: says
    /// it began again, or was joined again, once a join made again
    /// has lasted, ends as its end always did once the while has
    /// passed with none, and else asks the node how its cell is
    /// joined, unless a cell he asked for is yet to open: the node
    /// answers the newest ask alone, and his is the one to stand.
    /// The while passes for no wait under a node that is silent or
    /// just back, and is over at once for a join lost whose cell a
    /// node that answers holds no more. A wait for a cell he has
    /// left since is over.
    pub(in crate::window) fn waits_to_rejoin(&mut self, at: Instant) -> Option<Ended> {
        self.asks_a_held_turn_again(at);
        let waited = self.rejoins.waited.as_mut()?;
        if waited.address != self.cell.address {
            let left = self.rejoins.waited.take()?;
            self.says_unsent(&left.typed, &left.address);
            return None;
        }
        if at < waited.next {
            return None;
        }
        waited.next = at + APART;
        let since = waited.since;
        let took = at.saturating_duration_since(since);
        let (joined, lost, asked) = (waited.joined, waited.lost, waited.asked);
        // A join made for one lost that ends sooner than a join lost
        // does joined nothing, and its wait is still there to go on;
        // and so with one made under a lone window, whose next end
        // would else be no end to wait for.
        let lasts = if lost || self.other_buffer().is_none() {
            RAN
        } else {
            LASTS
        };
        let lasted = at.saturating_duration_since(self.rejoins.made) >= lasts;
        // A join that shows nothing has joined nothing yet.
        if joined && self.joined.shows() {
            self.sends_kept();
            if lasted {
                self.rejoins.waited = None;
                if asked {
                    // It is a session that ended no more.
                    self.rejoins.opens(&self.cell.address);
                }
                let name = cut(&self.cell.name, NAMED);
                let (says, how) = if lost {
                    (format!("joined {name} again"), "was made again")
                } else {
                    (format!("{name} began again"), "began again")
                };
                self.notes(&[&says]);
                // How long it was in coming, without the while it
                // was then held to run.
                let took = self.rejoins.made.saturating_duration_since(since);
                self.journal.rejoined(&self.cell, &after(how, took));
            }
            return None;
        }
        // Such a join for one lost is waited on, and one he asked
        // for ends with its join.
        if joined && (lost || asked) {
            return None;
        }
        // A cell he asked for that is yet to open is his to wait
        // on: the wait neither ends the window under it nor asks
        // the node over it.
        if self.opening.is_some() {
            return None;
        }
        // One he asked for was asked of the node once, and is held
        // to the while with nothing turned from at its end.
        if asked {
            if took >= WITHIN {
                let none = format!("no word of it in {} s", WITHIN.as_secs());
                self.asked_in_vain(at, &[none]);
            }
            return None;
        }
        let held = cells::at(&self.held, &self.cell.address);
        // A node that is silent or just back may only not hold the
        // cell yet, however long that takes; one that answers and
        // holds the cell of a join lost no more saw its session end.
        let over = took >= WITHIN || (lost && held.is_none());
        if over && !self.coming_up() {
            let waited = self.rejoins.waited.take()?;
            self.cut = waited.cut;
            let how = if lost {
                "wasn't made again"
            } else {
                "didn't begin again"
            };
            self.journal.rejoined(&self.cell, &after(how, took));
            let ended = self.outlives(waited.went, waited.fell);
            self.says_unsent(&waited.typed, &waited.address);
            return ended;
        }
        // A cell the node holds no more has nothing to be joined by
        // now, and may have once it's held again.
        let unasked = self.waits_unasked(held.is_some());
        if let Some(cell) = held.filter(|_| !joined && !unasked) {
            // A thread that has gone answers nothing, and the while
            // then passes as with a node that is silent.
            let _ = self.asks.send(Asked::Join(cell));
        }
        None
    }

    /// Holds a turn from a session that ended at the buffer `cell`,
    /// which it was opening as the node didn't answer: the line
    /// says so, that it is opening still and what Escape does, then
    /// what `silent`, the node's failure to answer, says beyond
    /// that and why, and the buffer is asked for again a second on.
    /// Whether it was held: with no turn under way nothing rides on
    /// the open, and he asks again himself. A node that stopped
    /// answering as a window turned had each buffer struck as
    /// refused, and the window closed with them all (read in the
    /// source, 2026-12-15).
    pub(super) fn holds_the_turn(&mut self, cell: &Cell, silent: &Failure) -> bool {
        if self.gone.is_none() {
            return false;
        }
        let said = silent.json(false);
        let what = said["what"].as_str().unwrap_or_default();
        // The line says once that the node isn't answering.
        let rest = what.strip_prefix(SILENT).map_or(what, str::trim_start);
        let opening = format!("opening {}", cut(&cell.name, NAMED));
        let parts = [
            Some(SILENT),
            Some(opening.as_str()),
            Some(ESC),
            Some(rest).filter(|rest| !rest.is_empty()),
            said["why"].as_str(),
        ];
        let parts: Vec<&str> = parts.into_iter().flatten().collect();
        self.modes.stand(&parts);
        self.opening = Some(cell.address.clone());
        self.rejoins.stalled = Some((cell.clone(), Instant::now() + APART));
        true
    }

    /// Asks again, woken at `at`, for the buffer a held turn was
    /// opening, once its second has passed, and no more until that
    /// ask is answered. A turn whose buffer was asked or answered
    /// for since is held no longer ([`Rejoins::lets_go`]), nor is
    /// one he left by Escape.
    fn asks_a_held_turn_again(&mut self, at: Instant) {
        let Some((cell, next)) = self.rejoins.stalled.take() else {
            return;
        };
        if at < next {
            self.rejoins.stalled = Some((cell, next));
        } else {
            // A thread that has gone answers nothing: the turn then
            // stands, asked for no more, until he leaves by Escape.
            let _ = self.asks.send(Asked::Join(cell));
        }
    }

    /// Joins the cell shown again where it is, by the `words` the
    /// node gave for it, while its session is waited for and no join
    /// made again runs. The screen is the new join's from here; whose
    /// the keys are, the buffer shown before and what the line says
    /// stay as they were, and its end is no join cut to say to the
    /// shell any more. A refusal joins nothing and is asked past,
    /// but where he asked for the session it is said and ends the
    /// wait, as does a join that can't start. Words for a cell no
    /// wait is on, as the answer to an ask he has moved on from,
    /// change nothing.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn joins_again(
        &mut self,
        cell: &Cell,
        words: Result<Vec<String>, Failure>,
    ) -> io::Result<()> {
        let Some(words) = self.joins_pi_s_screen(cell, words)? else {
            return Ok(());
        };
        let shown = cell.address == self.cell.address;
        let waits = |waited: &Waited| waited.address == cell.address && !waited.joined;
        let waited = self.rejoins.waited.as_mut().filter(|waited| waits(waited));
        let (Some(waited), true) = (waited, shown) else {
            return Ok(());
        };
        let asked = waited.asked;
        let join = self.join + 1;
        let start = |words: Vec<String>| {
            let size = self.joined.size();
            let joined = self.recorded.joins(join, &words, size, &self.tell);
            joined.map_err(|why| vec![why.to_string()])
        };
        let joined = match words.map_err(|refused| told(&refused)).and_then(start) {
            Ok(joined) => joined,
            Err(why) if asked => {
                self.asked_in_vain(Instant::now(), &why);
                return Ok(());
            }
            Err(_) => return Ok(()),
        };
        if let Some(waited) = &mut self.rejoins.waited {
            waited.joined = true;
        }
        self.rejoins.made(Instant::now());
        self.join = join;
        joined.seeks_as(&self.joined);
        self.joined = joined;
        (self.went, self.cut, self.last) = (None, None, None);
        self.title_by_the_cell()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::Standing;

    #[test]
    fn a_cell_he_said_to_close_is_his_to_end_for_a_minute_and_no_other_is() {
        let gate = Cell {
            address: "GATE01".to_owned(),
            name: "Gate on a Room".to_owned(),
            session: String::new(),
            standing: Standing::Quiet,
            quest: String::new(),
        };
        let mut rejoins = Rejoins::default();
        let now = Instant::now();
        assert!(!rejoins.closed("GATE01", now), "closed before he said so");
        rejoins.closes(&[gate]);
        let soon = Instant::now() + Duration::from_secs(59);
        assert!(
            rejoins.closed("GATE01", soon),
            "his word to close it lapsed"
        );
        assert!(!rejoins.closed("ROOMS1", soon), "another cell's end is his");
        let late = Instant::now() + Duration::from_secs(61);
        assert!(
            !rejoins.closed("GATE01", late),
            "his word stood past a minute"
        );
        assert_eq!(rejoins.wakes(), None, "a wake with no wait");
    }

    #[test]
    fn a_buffer_whose_join_fell_twice_is_read_by_its_later_end() {
        let mut rejoins = Rejoins::default();
        rejoins.lapses("ROOMS1".to_owned(), 10);
        rejoins.lapses("GATE01".to_owned(), 20);
        rejoins.lapses("ROOMS1".to_owned(), 90);
        assert_eq!(rejoins.fell("ROOMS1"), Some(90), "its older end");
        assert_eq!(rejoins.fell("GATE01"), Some(20), "another's end");
        rejoins.opens("ROOMS1");
        assert_eq!(rejoins.fell("ROOMS1"), None, "one he opened, kept");
    }

    #[test]
    fn a_cell_is_waited_for_three_times_in_five_minutes_and_no_more() {
        let mut rejoins = Rejoins::default();
        let first = Instant::now();
        let at = |seconds: u64| first + Duration::from_secs(seconds);
        for seconds in [0, 10, 20] {
            assert!(
                rejoins.waits_again("GATE01", at(seconds)),
                "no wait at {seconds} s, inside the three"
            );
        }
        assert!(!rejoins.waits_again("GATE01", at(30)), "a fourth wait");
        assert!(
            rejoins.waits_again("ROOMS1", at(30)),
            "another cell's count"
        );
        assert!(
            !rejoins.waits_again("GATE01", at(299)),
            "the first wait lapsed short of five minutes"
        );
        assert!(
            rejoins.waits_again("GATE01", at(300)),
            "the first wait counted at five minutes, or one refused did"
        );
        assert!(
            !rejoins.waits_again("GATE01", at(301)),
            "a wait given wasn't counted"
        );
    }

    #[test]
    fn the_journal_says_a_wait_s_whole_seconds() {
        let took = Duration::from_millis(27_900);
        let said = after("began again", took);
        assert_eq!(said, "began again after 27 s", "not its whole seconds");
    }
}
