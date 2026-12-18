//! How a machine takes one emptier's word, so that two nodes never
//! move the same machine's sessions, and what the nodes that read
//! that word do by it.
//!
//! Two armed nodes that don't hear each other both judge themselves
//! the one to act, and each would empty the machine its watch names.
//! Both reach that machine, so the machine settles it. A node that
//! empties says in its own machine's record the machines it asks to
//! empty or is emptying ([`facts::StopsAndStarts::empties`]). The
//! machine's own node reads the nodes that name it so, takes one
//! ([`Taken`]) and says it in its own record
//! ([`facts::Machine::emptied_by`]), which every node that reaches
//! the machine is told by its own link with it.
//!
//! What goes by the word. A node begins its program on a machine
//! only at a look where that machine's record, said now, names it
//! ([`Shared::names_this_node`]), and it names the machine from the
//! look that cordons it until its program ended well with no path
//! that may be needed left there, and through a look that stands it
//! down while its program runs ([`Shared::says_it_empties`]): so an
//! emptying its node stands down from is left whole, and the next
//! node takes the rest only once the machine names it. No node
//! stops a machine whose record names another node
//! ([`OTHERS`]), which is how a node that didn't empty a machine
//! reads that a path stayed there: the node that knows keeps the
//! machine's word. And the machine's node refuses a program's carry
//! asked from any machine but the one it names
//! ([`Shared::takes_its_emptiers`]), which holds where a node acts
//! on a word it read a moment before.
//!
//! Whom a machine takes. The name grants: a program on the machine
//! named has its carry of this machine's sessions taken
//! ([`crate::node::asked_carry`]). So a machine takes its maker's
//! node, or the node of a machine that maker made which a file of
//! root's on the machine itself names ([`EMPTIERS_AT`]), and never
//! a node on that node's own word alone: root on one machine then
//! names no emptier of another. No file, or one that isn't taken,
//! names none, and the log says which it read as that changes.
//!
//! What this costs, known. The word reaches a node a look or two
//! after it is said, so an emptying begins that much later. That a
//! node is armed and names the machine is its own word: one a
//! machine may take that says so falsely keeps the machine up, and
//! moves no more than root's file there let it. And an emptier
//! that falls silent lets the machine go [`facts::HEARD_WITHIN`]
//! on, the rows of what stayed there lying in a folder no other
//! node reads: its stop keeps its disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use super::super::Shared;
use super::super::demand::names_a_machine;
use super::acts::said_now;
use super::armed::{self, May};
use super::empties::{Hands, stayed_on};
use super::{Line, Slot};
use crate::facts::{self, Looks, Seen};
use crate::link;
use crate::store::{self, Staying, Store};

/// What a machine whose record names another node its emptier is
/// named among what keeps it up: the key its record says it by.
pub(super) const OTHERS: &str = "emptied_by";

/// How often a node reads anew which node its machine takes: its
/// record is measured many times a minute, and the nodes that ask
/// say so once a look.
const READ_EVERY: Duration = Duration::from_secs(10);

/// Where the file lies that names the machines, beside the one that
/// made it, whose node a machine takes as its emptier.
pub(super) const EMPTIERS_AT: &str = "/etc/mycelium/emptied-by";

/// How many machines that file names at most.
pub(super) const EMPTIERS_MOST: usize = 8;

/// The word its first line reads.
const EMPTIERS: &str = "emptied-by";

/// The machines the file at [`EMPTIERS_AT`] names, taken only as
/// root's, and never by a node that runs as root: its own account,
/// and a session's that runs as it, could then write the file.
fn emptiers() -> Result<BTreeSet<String>, String> {
    if rustix::process::getuid().is_root() {
        return Err("this node runs as root, so the file is no word but its own".to_owned());
    }
    emptiers_as(Path::new(EMPTIERS_AT), armed::ROOT)
}

/// The machines the file at `file` names, none where there is no
/// file, taken only where the user `owner` owns it and its folder,
/// as the file that arms a node is ([`armed::text_of`]): its word
/// on the first line, then a machine's name a line,
/// [`EMPTIERS_MOST`] at the most, the last line ended or not.
///
/// # Errors
///
/// Why the file isn't taken. It is taken whole or not at all,
/// since each name grants a program on that machine the carry of
/// this machine's sessions.
pub(super) fn emptiers_as(file: &Path, owner: u32) -> Result<BTreeSet<String>, String> {
    let Some(text) = armed::text_of(file, owner)? else {
        return Ok(BTreeSet::new());
    };
    let mut lines = text.strip_suffix('\n').unwrap_or(&text).split('\n');
    if lines.next() != Some(EMPTIERS) {
        return Err(format!("its first line isn't the word `{EMPTIERS}`"));
    }
    let names: Vec<&str> = lines.collect();
    if names.len() > EMPTIERS_MOST {
        return Err(format!("it names more than {EMPTIERS_MOST} machines"));
    }
    if let Some(line) = names.iter().position(|name| !names_a_machine(name)) {
        let line = line.saturating_add(2);
        return Err(format!("its line {line} could be no machine's name"));
    }
    Ok(names.into_iter().map(str::to_owned).collect())
}

/// What a node's log was last told of the emptiers its machine
/// takes: what the file read as then, nothing before its first
/// reading.
#[derive(Debug, Default)]
pub(super) struct Emptiers(Option<Result<BTreeSet<String>, String>>);

impl Emptiers {
    /// Takes what the file of emptiers says at a reading, `read`,
    /// answering the machines it names, none where it isn't taken,
    /// and what the log is told: which those are, or why none is,
    /// at the first reading and at each that reads otherwise than
    /// the last.
    pub(super) fn take(
        &mut self,
        read: Result<BTreeSet<String>, String>,
    ) -> (BTreeSet<String>, Option<String>) {
        let names = read.clone().unwrap_or_default();
        if self.0.as_ref() == Some(&read) {
            return (names, None);
        }
        let said = match &read {
            Ok(names) if names.is_empty() => format!(
                "takes only its maker's node as its emptier: no file of root's at \
                 {EMPTIERS_AT} names another machine"
            ),
            Ok(names) => {
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                format!(
                    "takes as its emptier its maker's node or the node of a machine root's \
                     file at {EMPTIERS_AT} names: {}",
                    names.join(", ")
                )
            }
            Err(why) => format!(
                "takes only its maker's node as its emptier: the file at {EMPTIERS_AT} \
                 isn't taken: {why}"
            ),
        };
        self.0 = Some(read);
        (names, Some(said))
    }
}

/// Why a machine that keeps copies of this machine's hyphae is none
/// to empty or to stop.
pub(super) const KEEPS_COPIES: &str = "it keeps copies of the hyphae this machine shares";

/// The node a machine takes as the one that empties it, and what its
/// own node has seen of each node that looks, in memory alone: a
/// node that starts again meets each anew and takes none until it
/// has seen the word of every node that names its machine change.
#[derive(Debug, Default)]
pub(super) struct Taken {
    /// What it has seen of each machine whose node looks.
    looks: Looks,
    /// The machine whose node it takes.
    by: Option<String>,
    /// When it last read which.
    read: Option<Instant>,
    /// What its log was last told of the machines root's file
    /// names.
    emptiers: Emptiers,
    /// Where a test laid that file, and as whose.
    laid_at: Option<(PathBuf, u32)>,
}

impl Taken {
    /// The machine whose node `own` takes as its emptier at `now`,
    /// of `machines`, the others a link spoke of since its node
    /// began, where `maker` is the machine its node reads as the
    /// one that made it. A node asks where its word says it is
    /// armed and names `own` among those it empties, and it is
    /// `maker` or a machine whose record says `maker` made it. The
    /// one taken is kept while it asks still and its word was seen
    /// to change inside [`facts::HEARD_WITHIN`]. Else none is taken while
    /// one that asks is met and not yet seen to change, and
    /// otherwise the first that is heard: one on a machine some
    /// machine made before one on a machine no machine made, and
    /// names order each kind.
    pub(super) fn take(
        &mut self,
        (own, maker): (&str, Option<&str>),
        machines: &[facts::Machine],
        now: Instant,
    ) -> Option<String> {
        self.looks.see(machines, now);
        self.read = Some(now);
        let seen: BTreeMap<String, Seen> = self.looks.seen(now).into_iter().collect();
        let asks = |one: &&facts::Machine| {
            let said = one.stops_and_starts.as_ref();
            let named = |names: &Vec<String>| names.iter().any(|name| name == own);
            let made = one.made_by.as_deref();
            (said.is_some_and(|said| said.armed == Some(true)))
                && said.is_some_and(|said| said.empties.as_ref().is_some_and(named))
                && maker.is_some_and(|maker| one.name == maker || made == Some(maker))
                && one.name != own
        };
        let asking: Vec<&facts::Machine> = machines.iter().filter(asks).collect();
        let stands = |name: &str, how: Seen| seen.get(name) == Some(&how);
        let asked_by = |name: &str| asking.iter().any(|one| one.name == name);
        let kept = (self.by.take()).filter(|by| asked_by(by) && stands(by, Seen::Heard));
        self.by = kept.or_else(|| {
            if asking.iter().any(|one| stands(&one.name, Seen::Unknown)) {
                return None;
            }
            let order = |one: &facts::Machine| (one.made_by.is_none(), one.name.clone());
            (asking.iter())
                .filter(|one| stands(&one.name, Seen::Heard))
                .min_by_key(|one| order(one))
                .map(|one| one.name.clone())
        });
        self.by.clone()
    }
}

impl Slot {
    /// Has this node read the file of its machine's emptiers at
    /// `file`, as `owner`'s: a test's own, which lays nothing as
    /// root.
    #[cfg(test)]
    pub(in crate::node) fn emptiers_laid_at(&self, file: &Path, owner: u32) {
        let mut laid = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        laid.taken.laid_at = Some((file.to_owned(), owner));
    }

    /// The machine whose node this node's machine takes as its
    /// emptier at `now`: read anew, of what `read` says its maker is
    /// and its store holds, where it was last read [`READ_EVERY`]
    /// ago or longer, and as it was last read otherwise.
    ///
    /// Of the machines read, only its maker and those root's file
    /// names are weighed ([`emptiers`]), so a node that file doesn't
    /// name is never met, and one it comes to name is met anew. A
    /// machine that reads no maker reads no file. The log says
    /// which machines the file names as that changes
    /// ([`Emptiers::take`]). Its files are read with the slot let
    /// go, which its measure and its look take too: two readings
    /// at once cost one to spare.
    fn taken(
        &self,
        own: &str,
        now: Instant,
        read: impl FnOnce() -> (Option<String>, Vec<facts::Machine>),
    ) -> Option<String> {
        let held = || {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        let lately = |at: Instant| now.saturating_duration_since(at) < READ_EVERY;
        let laid_at = {
            let laid = held();
            if laid.taken.read.is_some_and(lately) {
                return laid.taken.by.clone();
            }
            laid.taken.laid_at.clone()
        };
        let (maker, machines) = read();
        let named = maker.as_ref().map(|_| match &laid_at {
            Some((file, owner)) => emptiers_as(file, *owner),
            None => emptiers(),
        });
        let mut laid = held();
        let taken = &mut laid.taken;
        let named = named.map(|read| taken.emptiers.take(read));
        let (named, said) = named.unwrap_or_default();
        if let Some(said) = said {
            said!("{own} {said}");
        }
        let weighed = |one: &facts::Machine| {
            maker.as_deref() == Some(one.name.as_str()) || named.contains(&one.name)
        };
        let machines: Vec<facts::Machine> = machines.into_iter().filter(weighed).collect();
        taken.take((own, maker.as_deref()), &machines, now)
    }
}

impl<S: Store> Shared<S> {
    /// The machine whose node this machine takes as the one that
    /// empties it now ([`Taken::take`]), of its maker and the
    /// machines root's file here names ([`Slot::taken`]): none
    /// where no such node asks or this node reads no maker for
    /// itself, since a machine no machine made is the person's own,
    /// which no node empties.
    pub(in crate::node) fn emptied_by(&self) -> Option<String> {
        self.stops_starts.taken(&self.machine, Instant::now(), || {
            let Ok(maker) = self.reads_its_maker() else {
                return (None, Vec::new());
            };
            let (but, now) = (self.machine.as_str(), Timestamp::now());
            let staying = Staying {
                named: None,
                but,
                now,
            };
            let spoke = |name: &str| {
                store::last_linked(&self.store, name).is_some_and(|at| at >= self.run.began)
            };
            let mut names = BTreeSet::new();
            let machines = (self.store.machines_staying(&staying).into_iter())
                .filter(|one| names_a_machine(&one.name) && spoke(&one.name))
                .filter(|one| names.insert(one.name.clone()))
                .collect();
            (Some(maker), machines)
        })
    }

    /// Says in `here`, this machine as it is measured, what its node
    /// says of who acts: that it looks, where it does, the node the
    /// machine takes as its emptier, and how many sessions it carried
    /// a node that would stop it is to wait on.
    pub(in crate::node) fn says_who_acts(&self, here: &mut facts::Machine) {
        here.stops_and_starts = self.stops_starts.said();
        here.emptied_by = self.emptied_by();
        here.carried_unwhole = self.counts_carried_unwhole();
    }

    /// Refuses a program's carry asked from `from` while this
    /// machine names another machine's node as its emptier: that
    /// node alone moves its sessions until its emptying ends. The
    /// log is told, once for the same words.
    ///
    /// # Errors
    ///
    /// Where it names another, saying which and the way on.
    pub(in crate::node) fn takes_its_emptiers(&self, from: &str) -> Result<(), String> {
        let Some(by) = self.emptied_by().filter(|by| by != from) else {
            return Ok(());
        };
        let why = format!(
            "{here} is being emptied by {by}'s node, which alone moves its sessions until \
             that ends: ask again once {here}'s own record names no emptier",
            here = self.machine
        );
        if self.untold.first(&why) {
            said!("{why}");
        }
        Err(why)
    }

    /// Whether `machine` says, in its own record said now, that it
    /// takes this node as its emptier: what a look begins an
    /// emptying by, and a program here has its carry asked of a
    /// machine this one didn't make by, so one whose record is old,
    /// or names another or none, waits.
    pub(in crate::node) fn names_this_node(&self, machine: &str) -> bool {
        let now = Timestamp::now();
        (self.others().iter())
            .filter(|one| one.name == machine && said_now(one, now))
            .any(|one| one.emptied_by.as_deref() == Some(self.machine.as_str()))
    }

    /// Whether `machine`'s own record names another machine's node
    /// as its emptier, which keeps every other node from stopping
    /// it ([`OTHERS`]).
    pub(super) fn another_empties(&self, one: Option<&facts::Machine>) -> bool {
        let by = one.and_then(|one| one.emptied_by.as_deref());
        by.is_some_and(|by| by != self.machine)
    }

    /// Whether `machine` is one this node may empty, root's file
    /// naming it: any but one that keeps copies of the hyphae this
    /// machine shares. It asks nothing of how the machine is
    /// stopped, which is the stopping node's to hold.
    ///
    /// # Errors
    ///
    /// Why it isn't.
    pub(super) fn empties_it(&self, machine: &str) -> Result<(), String> {
        if link::copies::says_its_name(&self.store, machine) {
            return Err(KEEPS_COPIES.to_owned());
        }
        Ok(())
    }

    /// Lays, for this machine's record to say, the machines this
    /// node asks to empty or is emptying at the look that made
    /// `line`: none said where no file of root's has it empty
    /// machines, as `hands` holds that. Of the machines it `may`
    /// stop it names the one whose program runs, whoever is the one
    /// to empty by now; each it cordons to be emptied and has not
    /// emptied, while it is the one to empty; and each its program
    /// says a path that may be needed stayed on, by its file under
    /// `folder`, every one it cordons where that file can't be
    /// read.
    pub(super) async fn says_it_empties(
        &self,
        line: &Line,
        may: Option<&May>,
        hands: &Hands,
        folder: &Path,
    ) {
        if hands.how.is_none() {
            return self.stops_starts.empty(None);
        }
        let Some(may) = may else {
            return self.stops_starts.empty(Some(Vec::new()));
        };
        let within = folder.to_owned();
        let stayed = tokio::task::spawn_blocking(move || stayed_on(&within)).await;
        let cordoned = self.demand.cordoned();
        let to_empty = |one: &&String| !self.aside(one, hands);
        let asks = |one: &&String| line.to_empty.empties && !hands.emptied.holds(one);
        let mut names: Vec<String> = hands.emptying.held(Instant::now()).0.into_iter().collect();
        names.extend(cordoned.iter().filter(to_empty).filter(asks).cloned());
        match stayed {
            Ok(Ok(rows)) => names.extend(rows.into_iter().map(|(machine, ..)| machine)),
            _ => names.extend(cordoned.iter().filter(to_empty).cloned()),
        }
        let mut said = BTreeSet::new();
        names.retain(|one| may.contains_key(one) && said.insert(one.clone()));
        self.stops_starts.empty(Some(names));
    }
}
