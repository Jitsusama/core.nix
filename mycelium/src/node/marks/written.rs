//! The sessions this node itself saw the person write to, and when:
//! what an act held to the person's line is judged by
//! (`../acted/typed_within.rs`). A mark answers whether given words
//! were the person's; this answers only how lately they wrote to a
//! session at all, so it keeps one time for each address and no sum.
//!
//! A time is laid in three places and no other, each at what this
//! node saw itself or took from a process it proved. Where a session's own pi said a line typed at
//! the node's own socket and the node read that session's commands
//! as fenced away from its pi (`own.rs`): unfenced, a command could
//! have been the pi. And where the node told a session a steer it
//! took at its own socket, saw the person's own login say, proved
//! the launcher or the portal asked and laid `typed` on, once that
//! steer was written into an inbox here or answered as told by the
//! link that took it ([`Shared::steer_told`]). Only a surface of [`TAKES_KEYS`]
//! counts, a closed list: a page writes words in the person's name
//! and proves no key they pressed, and a surface this build doesn't
//! know lays nothing. The portal is on it since a line typed in it
//! is the person's as surely as the launcher's, and only as the
//! node itself proved it the program declared for their keys
//! (`../asker/surface/portal.rs`), whose word of those keys lays a
//! time already. And where the program this machine declares
//! as handing the person's keys on said that keys went to a cell
//! this node lists (`keyed.rs`). A steer the node tells on the word of a
//! link's end is a carry, which never bears `typed`, so no time is
//! laid on another node's word; a line typed at a worker socket is
//! marked unfenced always, so none is laid there either.
//!
//! All of it is kept in memory alone, by the address the node holds
//! the session listed under and the machine it stood on, and timed
//! by this node's own clocks as it is laid: never by a time a
//! steer, a mark or a message bears. Two are read, since the one
//! that never runs back stands still while its machine sleeps, so
//! a line laid before a sleep of hours would read at the waking as
//! young as it was when the machine slept. The time of day is kept
//! beside it and the longer of the two ages is the line's: a sleep
//! then only refuses sooner, and a time of day set back changes
//! nothing. The newest takes the place of the older of its address,
//! so the bound is a count of addresses: past [`MOST`] the oldest
//! goes first. An address that stands on two machines so keeps the
//! time of the one written to last, which only refuses the other
//! sooner. A node that starts again holds none, and says since when
//! it has held any.
//!
//! Beside a line's time is kept how many runs this node began for
//! it of each act whose row counts them (`most_a_line`,
//! `../acted/most_a_line.rs`): a number for each such act's name,
//! which a machine's declaration bounds, in memory alone as the
//! line is and gone with it, so the newer line of an address begins
//! every count of that address again. The portal's word bears no
//! key, so where one line ends is not told by it: a word that
//! follows the line kept for its cell soon enough is more of that
//! line and keeps its counts ([`Marks::keys_went_to`]).

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::num::NonZeroU32;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use jiff::Timestamp;

use super::super::{Shared, sessions_going_by};
use super::{MOST, Marks};
use crate::steer::Steer;
use crate::store::Store;
use crate::wire::Sprout;

/// The surfaces whose typed line is a key the person pressed. A
/// surface joins it only by a change that names it here.
const TAKES_KEYS: [&str; 2] = ["launcher", Sprout::PORTAL];

/// One session the person wrote to, as this node saw it.
#[derive(Debug)]
struct Line {
    /// The address its session is listed by, in capitals.
    address: String,
    /// The machine that session stood on.
    machine: String,
    /// When this node saw the line, on its clock that never runs
    /// back and stands still while the machine sleeps.
    seen: Instant,
    /// The time of day it saw it, which a sleep doesn't stop.
    at: Timestamp,
    /// The runs this node began for it, by the name of each act
    /// whose row counts them.
    runs: BTreeMap<String, u32>,
}

impl Line {
    /// How long ago it was seen as of `now`: the longer of what the
    /// two clocks say, the time of day's only where `now` is past it.
    fn ago(&self, now: Timestamp) -> Duration {
        let by_day = Duration::try_from(now.duration_since(self.at)).unwrap_or_default();
        self.seen.elapsed().max(by_day)
    }
}

/// The sessions a node saw the person write to, oldest first, and
/// when it began to keep any.
#[derive(Debug)]
pub(super) struct Written {
    /// When this was made, as the node started.
    since: Timestamp,
    /// One line for each address, the oldest first.
    kept: Mutex<VecDeque<Line>>,
}

impl Default for Written {
    /// A node's own, made as the node starts.
    fn default() -> Self {
        Self {
            since: Timestamp::now(),
            kept: Mutex::default(),
        }
    }
}

impl Marks {
    /// Keeps that this node saw the person write, now, to the session
    /// listed as `address` on `machine`, in place of any time kept
    /// for that address, and lets the oldest go past [`MOST`].
    pub(in crate::node) fn wrote_to(&self, address: &str, machine: &str) {
        self.lays(address, machine, None);
    }

    /// Keeps that the person's keys went, now, to that session, as
    /// [`Self::wrote_to`] keeps a line, but as more of the line kept
    /// for it on that machine where that one is younger than
    /// `one_line`: its time is the newer and the runs counted for it
    /// stay. Keys that go on would else begin an act's count again
    /// with every word said of them.
    pub(in crate::node) fn keys_went_to(&self, address: &str, machine: &str, one_line: Duration) {
        self.lays(address, machine, Some(one_line));
    }

    /// Lays the line of now for `address` on `machine` in place of
    /// the one kept for that address, with the runs counted for that
    /// one where it stood on that machine and is younger than
    /// `more_of`, and with none counted otherwise.
    fn lays(&self, address: &str, machine: &str, more_of: Option<Duration>) {
        let address = address.to_ascii_uppercase();
        let now = Timestamp::now();
        let mut kept = self.1.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let runs = (kept.iter_mut())
            .find(|one| one.address == address && one.machine == machine)
            .filter(|one| more_of.is_some_and(|within| one.ago(now) < within))
            .map(|one| std::mem::take(&mut one.runs))
            .unwrap_or_default();
        kept.retain(|one| one.address != address);
        kept.push_back(Line {
            address,
            machine: machine.to_owned(),
            seen: Instant::now(),
            at: now,
            runs,
        });
        while kept.len() > MOST {
            kept.pop_front();
        }
    }

    /// How long ago this node saw the person write to the session
    /// listed as `address`, in any case, on one of `machines`, a
    /// sleep of this machine's counted, and the time of day it saw
    /// that line at, both of one line by one look: none where it
    /// holds no such line, as after it started again. The time is
    /// the one kept as the line was laid and not this moment less
    /// the age, so it names the line whatever a sleep or a clock
    /// set back made of its age.
    pub(in crate::node) fn wrote_to_ago(
        &self,
        address: &str,
        machines: &[&str],
    ) -> Option<(Duration, Timestamp)> {
        let kept = self.1.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let line = kept.iter().find(|one| {
            one.address.eq_ignore_ascii_case(address) && machines.contains(&one.machine.as_str())
        })?;
        Some((line.ago(Timestamp::now()), line.at))
    }

    /// Since when this node has kept the lines it saw: its start.
    pub(in crate::node) fn written_since(&self) -> Timestamp {
        self.1.since
    }

    /// How many runs of the act `name` this node began for the
    /// newest line it saw the person write to the session listed as
    /// `address`, in any case, on one of `machines`: none where it
    /// holds no such line.
    pub(in crate::node) fn begun_for(
        &self,
        name: &str,
        address: &str,
        machines: &[&str],
    ) -> Option<u32> {
        let mut kept = self.1.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let line = written_to(&mut kept, address, machines)?;
        Some(line.runs.get(name).copied().unwrap_or_default())
    }

    /// Counts one run more of the act `name` for that line where
    /// fewer than `most` are counted, and answers whether it did:
    /// read and written in one step under the lock, so two asks at
    /// once never both take a line's last run. None where this node
    /// holds no such line.
    pub(in crate::node) fn begins_for(
        &self,
        (name, most): (&str, NonZeroU32),
        address: &str,
        machines: &[&str],
    ) -> Option<bool> {
        let mut kept = self.1.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let line = written_to(&mut kept, address, machines)?;
        let runs = line.runs.entry(name.to_owned()).or_default();
        let more = *runs < most.get();
        if more {
            *runs += 1;
        }
        Some(more)
    }
}

/// The line of `kept` the person wrote to the session listed as
/// `address`, in any case, on one of `machines`.
fn written_to<'a>(
    kept: &'a mut VecDeque<Line>,
    address: &str,
    machines: &[&str],
) -> Option<&'a mut Line> {
    kept.iter_mut().find(|one| {
        one.address.eq_ignore_ascii_case(address) && machines.contains(&one.machine.as_str())
    })
}

impl<S: Store> Shared<S> {
    /// Keeps what became of `steer` once its session on `machine`
    /// is told, as [`Self::keep_told`] does, and that the person
    /// wrote to each session there that goes by the steer's address,
    /// as the steer was routed, where it is their own typed line as
    /// this node proved one: it saw their login say it (`checked`),
    /// laid `typed` on it, which it lays on the person's bare words
    /// alone and never on a carry told on a link's word, and proved
    /// that `surface`, one of [`TAKES_KEYS`], asked. It is called only
    /// once the steer is in
    /// an inbox here or its link answered it told, so one refused
    /// keeps nothing. The sessions are read again here and not handed
    /// in: a time is kept by the address a session is listed under,
    /// so one that came or went since the routing costs nothing.
    pub(in crate::node) fn steer_told(
        &self,
        steer: &Steer,
        machine: &str,
        unopened: Option<io::Error>,
        (person, surface): (bool, Option<&str>),
    ) {
        self.keep_told(steer, machine, unopened, person);
        let keys = surface.is_some_and(|surface| TAKES_KEYS.contains(&surface));
        if keys && steer.checked && steer.asked_as().1 {
            let all = self.lock().state.sessions();
            let told = sessions_going_by(&all, &steer.address);
            for session in told.iter().filter(|one| one.machine == machine) {
                self.marks.wrote_to(&session.address, machine);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! How old a line reads and how many are kept: a machine's sleep
    //! counted, a time of day set back read as nothing, one time an
    //! address and the bound. And what has a node's lines read older
    //! for a case elsewhere, so none waits out a real second to see
    //! one age.

    use jiff::SignedDuration;

    use super::*;

    impl Marks {
        /// Has every line this node holds read `by` older, as after a
        /// sleep of that long: the time of day each was seen at is set
        /// back, and the longer of a line's two ages is its age.
        pub(in crate::node) fn slept(&self, by: Duration) {
            let by = SignedDuration::try_from(by).expect("a sleep a time of day can say");
            let mut kept = self.1.kept.lock().expect("a lock no thread broke");
            for line in kept.iter_mut() {
                line.at -= by;
            }
        }
    }

    /// Moves the time of day kept for the newest line `marks` holds
    /// by `by`, as a machine that slept or a clock set back leaves
    /// it against the clock that never runs back.
    fn moved(marks: &Marks, by: SignedDuration) {
        let mut kept = marks.1.kept.lock().expect("a lock no thread broke");
        kept.back_mut().expect("a line").at += by;
    }

    /// How many lines `marks` holds.
    fn held(marks: &Marks) -> usize {
        marks.1.kept.lock().expect("a lock no thread broke").len()
    }

    #[test]
    fn a_line_laid_before_its_machine_slept_is_as_old_as_the_time_of_day_says() {
        // The clock that never runs back stands still through a
        // sleep, so the time of day alone says the hour that passed:
        // read by that clock only, this line would be a moment old
        // and an act held to minutes would run on it at the waking.
        let marks = Marks::default();
        marks.wrote_to("4UHC5Q", "skiff");
        moved(&marks, SignedDuration::from_hours(-1));

        let (ago, _) = marks.wrote_to_ago("4UHC5Q", &["skiff"]).expect("a line");

        assert!(
            ago >= Duration::from_secs(3600),
            "wanted the hour its machine slept counted in the line's age: {ago:?}"
        );
    }

    #[test]
    fn a_time_of_day_set_back_leaves_a_line_as_old_as_the_steady_clock_says() {
        // A time of day behind the one a line was laid at says no
        // age at all, and must not be read as a great one or end
        // the read: the clock that never runs back still answers.
        let marks = Marks::default();
        marks.wrote_to("4UHC5Q", "skiff");
        moved(&marks, SignedDuration::from_hours(1));

        let (ago, _) = marks.wrote_to_ago("4UHC5Q", &["skiff"]).expect("a line");

        assert!(
            ago < Duration::from_secs(60),
            "wanted the line a moment old, as the clock that never runs back says: {ago:?}"
        );
    }

    #[test]
    fn past_its_bound_the_address_written_to_longest_ago_goes_first() {
        // One more address than the bound: the first laid is the one
        // let go, and the next and the newest are both still held.
        let marks = Marks::default();
        for nth in 0..=MOST {
            marks.wrote_to(&format!("A{nth}"), "skiff");
        }

        let newest = format!("A{MOST}");
        assert_eq!(
            held(&marks),
            MOST,
            "wanted no more lines held than the bound"
        );
        assert_eq!(
            marks.wrote_to_ago("A0", &["skiff"]),
            None,
            "wanted the address written to longest ago let go"
        );
        assert!(
            marks.wrote_to_ago("A1", &["skiff"]).is_some(),
            "wanted the address written to next still held"
        );
        assert!(
            marks.wrote_to_ago(&newest, &["skiff"]).is_some(),
            "wanted the address written to last still held"
        );
    }

    #[test]
    fn a_newer_line_takes_the_place_of_the_older_of_its_address_on_any_machine() {
        // One time is kept an address, so the bound counts addresses:
        // the same address written to on a second machine, in any
        // case, leaves the first machine's line gone.
        let marks = Marks::default();
        marks.wrote_to("4UHC5Q", "skiff");
        marks.wrote_to("4uhc5q", "tern");

        assert_eq!(held(&marks), 1, "wanted one line held for the one address");
        assert_eq!(
            marks.wrote_to_ago("4UHC5Q", &["skiff"]),
            None,
            "wanted the older line, on the first machine, gone"
        );
        assert!(
            marks.wrote_to_ago("4UHC5Q", &["tern"]).is_some(),
            "wanted the newer line, on the second machine, held"
        );
    }
}
