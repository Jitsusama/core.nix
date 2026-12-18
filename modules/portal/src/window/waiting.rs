//! The window's side of how long cells have waited on Joel: the node
//! asked since when each that needs him has, once for each change in
//! who needs him, and what the window says until it answers. The
//! cells' own records don't say it, so it comes after them, on a
//! thread of its own: the first frame is drawn from the cells alone
//! and waits on nothing, and whatever goes by the waits (the list's
//! order among the cells that need him, the cell next goes to) says
//! in words that they aren't read yet until they are, and never
//! stands on waits read for other cells as though they were these
//! (the design's ruling, 2026-12-08). The line counts the cells and
//! says no order, so nothing on it waits for them.
//!
//! The same answer says which of those cells want him only to have
//! seen a look that asks nothing of him. Such a cell needs nothing
//! he can do in it: the key that goes to the next cell that needs
//! him passes it and the line counts it out. Where the look is read
//! in its own cell and nowhere here, the cell is come to by its name
//! as before, which tells its session he saw it (looks/shows.rs).
//! Where it opens from here, a page or a file copied over, it is the
//! looks list's to open, and the line counts it as a look waiting,
//! so the fact goes on being said in one place (docs/design.md, One
//! Home for Each Fact). The list stands such a cell as showing a
//! look and places it among the cells that don't need him, so its
//! first row is still the cell that key goes to.
//!
//! A cell whose ask he has answered whole needs him for nothing
//! either, until its session takes the answer: seconds for most,
//! minutes for one compacting. The node says it needs him all the
//! while, since its session's presence asks on. The agents daemon
//! that keeps the answer says which asks those are (reach/kept.rs),
//! each by its session's address and since when it asked, and such
//! a cell is passed by that key, counted out and stood in a list as
//! answered exactly while one names its address and the wait read
//! for it: an ask raised since has another start and shows at once,
//! and with no daemon to say so every cell is as the node says it.

use std::io::Write;

use daemon_serve::watch::Held;

use super::Window;
use crate::cells::{self, Cell, Standing, Waits, Wants};
use crate::looks::{self, Look};
use crate::reach::Asked;
use crate::reach::kept::Kept;

/// What a window holds of the waits it has asked the node for.
#[derive(Debug, Default)]
pub(super) struct Waiting {
    /// The cells whose waits the node was last asked for, until it
    /// answers that it can't say, when it's asked again as the cells
    /// next change.
    asked: Option<Wants>,
    /// The cells the waits now held were read for, less each that
    /// has since stopped needing him or asked something else: its
    /// wait ended there, so it is no wait of the one it begins next.
    read: Wants,
    /// The looks among the wants of the cells read that ask nothing
    /// of him, each let go with its cell's wait.
    shows: Vec<Look>,
    /// The asks he answered whole whose answers are kept for their
    /// sessions, as the agents daemon's watch says them; none while
    /// it is away.
    kept: Held,
    /// The words the daemon was last away in that the journal was
    /// told, each told once and no more of them than `AWAY_SAID`.
    away: Vec<String>,
}

/// How many different words of the daemon's being away the journal
/// is told for one window: one that hangs up and refuses by turns
/// fills no journal.
const AWAY_SAID: usize = 4;

impl Waiting {
    /// What a window opens holding: the waits `read` for the cells
    /// `held` that need him before it opened, where they were, with
    /// the looks read with them that ask nothing of him.
    pub(super) fn opened(held: &Held, read: Option<(Waits, Vec<Look>)>) -> Self {
        let wants = read.as_ref().map(|_| cells::wants(held));
        Self {
            asked: wants.clone(),
            read: wants.unwrap_or_default(),
            shows: read.map(|(_, shows)| shows).unwrap_or_default(),
            kept: Held::default(),
            away: Vec::new(),
        }
    }
}

impl<Out: Write> Window<Out> {
    /// Asks the node since when each cell that needs Joel has, where
    /// who needs him or what one asks has changed since it was last
    /// asked. Nothing is asked while no cell needs him. A wait held
    /// for a cell that needs him no more, or asks something else, is
    /// let go first: were it kept, a cell that came to need him again
    /// would stand on the wait it had before, said as though read.
    pub(super) fn read_waits(&mut self) {
        let wants = cells::wants(&self.held);
        let waiting = &mut self.waiting;
        waiting.read.retain(|want| wants.contains(want));
        let held = |address: &String| waiting.read.iter().any(|want| want.address == *address);
        self.order.waits.retain(|address, _| held(address));
        let shown = |look: &Look| look.address.as_ref().is_some_and(held);
        waiting.shows.retain(shown);
        if wants.is_empty() {
            waiting.asked = None;
            return;
        }
        if waiting.asked.as_ref() == Some(&wants) {
            return;
        }
        self.waiting.asked = Some(wants.clone());
        // A thread that has gone leaves the waits unread, which is said
        // wherever they would be.
        let _ = self.reads.send(Asked::Waits(wants));
    }

    /// Takes the node's answer for `wants`: since when each has
    /// waited, where it said, which the list is laid by at once, the
    /// choice staying on its cell. An answer for cells other than
    /// those last asked for is old, and waits for the one asked since.
    /// With it come the looks among their wants that ask nothing of
    /// him, kept until their cells ask something else.
    pub(super) fn waited(&mut self, wants: Wants, since: Option<Waits>, shows: Vec<Look>) {
        if self.waiting.asked.as_ref() != Some(&wants) {
            return;
        }
        let Some(since) = since else {
            self.waiting.asked = None;
            return;
        };
        self.order.waits = since;
        self.waiting.read = wants;
        self.waiting.shows = shows;
        self.laid_by_waits();
    }

    /// Whether the cell at `address` wants him only to have seen a
    /// look that asks nothing of him, wherever that look is read:
    /// a cell next passes and the line counts out. One whose look
    /// offers him a pick or takes his words is none, nor one that
    /// needs him no more, whose look went with its wait
    /// (`read_waits`).
    pub(super) fn only_shows(&self, address: &str) -> bool {
        let its = |look: &Look| look.address.as_deref() == Some(address);
        self.waiting.shows.iter().any(its)
    }

    /// Takes what the agents daemon's watch said of the asks he
    /// answered whole: an answer mends those held, and a daemon
    /// away leaves none, the journal told why once for each way it
    /// is away. The list is laid again, since how a cell stands in
    /// it may have changed.
    pub(super) fn answers_kept(&mut self, kept: Kept) {
        match kept {
            Kept::Says(answer) => {
                self.waiting.kept.took(&answer);
            }
            Kept::Away(why) => {
                self.waiting.kept = Held::default();
                let said = &mut self.waiting.away;
                if said.len() < AWAY_SAID && !said.contains(&why) {
                    self.journal.answers_unwatched(&why);
                    said.push(why);
                }
            }
        }
        self.found_again();
    }

    /// Whether what the cell at `address` asks is an ask he has
    /// answered whole, its answer kept for its session: the daemon
    /// names its address and the very start the wait read for it
    /// began at. A cell whose wait isn't read is none, nor one
    /// that has asked anew since.
    pub(super) fn answer_kept(&self, address: &str) -> bool {
        let Some(since) = self.order.waits.get(address) else {
            return false;
        };
        let said = |record: &serde_json::Value, field: &str| {
            let said = record.get(field).and_then(serde_json::Value::as_str);
            said.unwrap_or_default().to_owned()
        };
        self.waiting.kept.records().any(|(_, record)| {
            said(record, "address").eq_ignore_ascii_case(address)
                && cells::instant(&said(record, "since")).as_ref() == Some(since)
        })
    }

    /// Whether the key that goes to the next cell that needs him
    /// passes the cell at `address`: it wants him only to have seen
    /// a look, or asks what he has answered.
    pub(super) fn passed_by(&self, address: &str) -> bool {
        self.only_shows(address) || self.answer_kept(address)
    }

    /// The cells held as a list stands them: one that wants him only
    /// so as showing a look (looks/shows.rs), and one whose ask he
    /// has answered as answered. One that is both shows a look: it
    /// is there for him to open whatever became of his word.
    pub(super) fn stood(&self) -> Vec<Cell> {
        let mut all = looks::shows::listed(&self.held, &self.waiting.shows);
        let answered = |cell: &&mut Cell| {
            cell.standing == Standing::NeedsYou && self.answer_kept(&cell.address)
        };
        for cell in all.iter_mut().filter(answered) {
            cell.standing = Standing::Answered;
        }
        all
    }

    /// The looks that are all a cell other than the one shown wants
    /// him for. The cell shown is counted as the line counts any he
    /// is in, and its look with it.
    fn shown_elsewhere(&self) -> impl Iterator<Item = &Look> {
        let elsewhere = |look: &&Look| {
            let address = look.address.as_deref().unwrap_or_default();
            address != self.cell.address && self.only_shows(address)
        };
        self.waiting.shows.iter().filter(elsewhere)
    }

    /// How many cells the line's count of those that need him
    /// leaves out: each other than the one shown that wants him
    /// only so, and each that asks what he has answered, the one
    /// shown among them, since nothing waits on him there either.
    /// A cell that is both is left out once.
    pub(super) fn counted_out(&self) -> usize {
        let answered = |cell: &&Cell| {
            let address = cell.address.as_str();
            let shows = address != self.cell.address && self.only_shows(address);
            !shows && self.answer_kept(address)
        };
        let needing = cells::needing(&self.held);
        self.shown_elsewhere().count() + needing.iter().filter(answered).count()
    }

    /// How the cell shown stands, as its line says it: as the node
    /// says, but answered where it asks what he has answered. A
    /// wait is read only for a cell the node says needs him
    /// (`read_waits`), so one at rest is never so.
    pub(super) fn shown_standing(&self) -> Standing {
        if self.answer_kept(&self.cell.address) {
            return Standing::Answered;
        }
        self.cell.standing
    }

    /// How many of those looks open from here, read in no cell: the
    /// looks the line counts after the cells that need him, each
    /// opened from the looks list.
    pub(super) fn looks_waiting(&self) -> usize {
        let opens_here = |look: &&Look| self.led_by(look).is_none();
        self.shown_elsewhere().filter(opens_here).count()
    }

    /// Whether since when the cells that need Joel have isn't read:
    /// one of them needs him, or asks what it asks, since the waits
    /// held were read.
    pub(super) fn unread_waits(&self) -> bool {
        let read = &self.waiting.read;
        !cells::wants(&self.held)
            .iter()
            .all(|want| read.contains(want))
    }
}
