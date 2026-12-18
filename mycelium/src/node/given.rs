//! The ways in this node keeps now: a line of a ways file while the
//! file names it, a way its configuration names, a make's way while the
//! node keeps its link. A machine's record outlives the node, and the
//! way that named it may be taken out while no node runs, so the node
//! reads here which ways it still keeps, and by them which machine no
//! way names any more ([`Unnamed`]): one that would read out of reach
//! for good, since nothing is left to dial it and nothing ran to say
//! it left.
//!
//! A way in kept is also what a bulk stream to its machine is asked
//! over ([`Ways::bulk_to`]): the node sends a carried session's
//! scratch parts to a machine by name, and only a way whose machine
//! said that name over it this run, a key having proved it, is
//! asked for one.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use crate::link::dial::bulk::{Asked, Unborne};
use crate::link::dial::{self, Dial};
use crate::link::discovery;
use crate::store::{self, Store};

/// How long a node runs before it leaves a machine out, in
/// milliseconds: it reads its ways files as it starts, and until then
/// no line of theirs is kept, so every machine one names would read
/// as named by none.
const WAYS_READ_WITHIN: i64 = 60_000;

/// One way in a node keeps, by what tells which machine it reaches.
pub(super) struct Line {
    /// The words it goes by past a restart, where it keeps its
    /// machine's name under them ([`Dial::lasting`]).
    pub(super) words: Option<String>,
    /// Whether a file names it, which may take it out again, rather
    /// than the node's configuration or its book.
    pub(super) by_file: bool,
    /// The name its machine said over it this run, once one has
    /// ([`Dial::machine`]).
    pub(super) pinned: Box<dyn Fn() -> Option<String> + Send + Sync>,
    /// The bulk stream into a realm to ask over it, or why it
    /// carries none ([`dial::Way::bulk`]). None for a way of no
    /// kind a node dials, as a case's stand-in is.
    pub(super) bulk: Option<Bulk>,
}

/// What says the bulk stream into a realm to ask over a way, or why
/// the way carries none.
pub(super) type Bulk = Box<dyn Fn(&str) -> Result<Asked, Unborne> + Send + Sync>;

impl Line {
    /// The way in `dial`, named by a file where `by_file`: asked for
    /// a bulk stream as the way it is where it is one of the kinds a
    /// node dials ([`Self::of_way`]), and as a provider's program
    /// where it is that alone ([`dial::Program::bulk`]).
    pub(super) fn of<D: Dial>(dial: &Arc<D>, by_file: bool) -> Self {
        let any: Arc<dyn Any + Send + Sync> = Arc::clone(dial) as _;
        let any = match any.downcast::<dial::Way>() {
            Ok(way) => return Self::of_way(&way, by_file),
            Err(any) => any,
        };
        let by_program =
            |program: Arc<dial::Program>| -> Bulk { Box::new(move |realm| program.bulk(realm)) };
        Self {
            bulk: any.downcast::<dial::Program>().ok().map(by_program),
            ..Self::plain(dial, by_file)
        }
    }

    /// The way in `way`, one of the kinds a node dials, named by a
    /// file where `by_file`: a bulk stream over it is asked as that
    /// way says ([`dial::Way::bulk`]).
    pub(super) fn of_way(way: &Arc<dial::Way>, by_file: bool) -> Self {
        let asking = Arc::clone(way);
        Self {
            bulk: Some(Box::new(move |realm| asking.bulk(realm))),
            ..Self::plain(way, by_file)
        }
    }

    /// The way in `dial`, asked for no bulk stream.
    fn plain<D: Dial>(dial: &Arc<D>, by_file: bool) -> Self {
        let pinning = Arc::clone(dial);
        Self {
            words: dial.lasting(),
            by_file,
            pinned: Box::new(move || pinning.machine()),
            bulk: None,
        }
    }
}

/// The ways in kept now, and the files the node reads more of them
/// from.
#[derive(Default)]
pub(super) struct Ways {
    kept: Mutex<Kept>,
    files: OnceLock<Vec<PathBuf>>,
    /// Whether any way in ever kept each machine's name, as this run
    /// first read it of one no link had reached, since every way's
    /// file is read to say it. A way comes to keep a name as a link is
    /// let in, which lists the machine whatever is kept here, and
    /// forgets one as a machine the node made is let go, which leaves
    /// by its book.
    once_named: Mutex<BTreeMap<String, bool>>,
    /// The machines this run has said it lists no more, so each is
    /// said once a leaving.
    said: Mutex<BTreeSet<String>>,
}

/// Each way in kept, by the order it was.
#[derive(Default)]
struct Kept {
    lines: BTreeMap<u64, Line>,
    next: u64,
}

/// One way in while it is kept: once dropped, as the keeping of its
/// link ends, it is kept no longer.
pub(super) struct Way {
    ways: Arc<Ways>,
    line: u64,
}

/// One run of a node: when it began, the ways in it keeps, the
/// sends it has in hand over them, the orders of a carry it told
/// that stand, and the passes ahead it took to where they stand.
#[derive(Clone)]
pub(super) struct Run {
    /// When it began, in milliseconds since the epoch.
    pub(super) began: i64,
    pub(super) ways: Arc<Ways>,
    /// The sessions' scratch parts it sends by the bulk road
    /// ([`super::bulk_sent`]): kept in its memory alone, so a node
    /// started again holds none and is asked each again.
    pub(super) sends: Arc<crate::bulk::sends::Sends>,
    /// The orders of a carry it told that stand through a refusal
    /// ([`super::carried::order_stands`]): kept in its memory alone,
    /// so a node started again waits none out.
    pub(super) orders: Arc<super::carried::order_stands::Orders>,
    /// The pass ahead that stands whole where each session will
    /// land ([`super::carried::stands_ahead`]): kept in its memory
    /// alone, so a node started again lays none on an order.
    pub(super) ahead: Arc<super::carried::stands_ahead::StandsAhead>,
}

impl Run {
    /// A run that begins now, keeping no way in yet.
    pub(super) fn now() -> Self {
        Self {
            began: jiff::Timestamp::now().as_millisecond(),
            ways: Arc::default(),
            sends: Arc::default(),
            orders: Arc::default(),
            ahead: Arc::default(),
        }
    }
}

impl Ways {
    /// Keeps the way in `line` until what is returned is dropped.
    pub(super) fn keeping(self: &Arc<Self>, line: Line) -> Way {
        let mut kept = self.kept();
        let at = kept.next;
        kept.next += 1;
        kept.lines.insert(at, line);
        drop(kept);
        Way {
            ways: Arc::clone(self),
            line: at,
        }
    }

    /// Keeps `files` as the ways files this run reads; said once, as
    /// the node starts.
    pub(super) fn read_from(&self, files: Vec<PathBuf>) {
        let _ = self.files.set(files);
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The bulk stream into `realm` to ask of `machine`: the words
    /// of the first way kept now that carries one, among those whose
    /// machine said that name over them this run, or why the first
    /// of them carries none where none does. None where no way kept
    /// says the name, which refuses nothing: whoever asks says what
    /// that comes to. The name a way kept under its words in an
    /// earlier run, or that its file gives it, proves nothing of
    /// where a stream over it would land, so neither is read. It
    /// dials nothing and gives words alone, so no way is held while
    /// a stream is dialled, and a way dropped since is asked no more.
    pub(super) fn bulk_to(&self, machine: &str, realm: &str) -> Option<Result<Asked, Unborne>> {
        let kept = self.kept();
        let said = |line: &&Line| (line.pinned)().as_deref() == Some(machine);
        let asked = (kept.lines.values().filter(said))
            .filter_map(|line| line.bulk.as_ref())
            .map(|bulk| bulk(realm));
        let mut unborne = None;
        for asked in asked {
            match asked {
                Ok(asked) => return Some(Ok(asked)),
                Err(why) => unborne = unborne.or(Some(why)),
            }
        }
        unborne.map(Err)
    }

    /// The machines the ways kept now name: each by the names it kept
    /// and the one said over it this run. A line of a file, or a way
    /// that keeps names, that has neither has reached nobody yet, and
    /// one whose names can't be read may keep any, so either may name
    /// any machine. The node's own way that keeps no name is never
    /// told which machine it reaches, so it holds none.
    fn names(&self, store: &impl Store) -> Names {
        let lines: Vec<(Option<String>, bool, Option<String>)> = (self.kept().lines.values())
            .map(|line| (line.words.clone(), line.by_file, (line.pinned)()))
            .collect();
        let mut named = BTreeSet::new();
        for (words, by_file, pinned) in lines {
            let kept = words.as_ref().map(|words| store.reached_over(words));
            let Ok(kept) = kept.transpose() else {
                return Names::Any;
            };
            let reached: Vec<String> = kept.into_iter().flatten().chain(pinned).collect();
            if reached.is_empty() && (by_file || words.is_some()) {
                return Names::Any;
            }
            named.extend(reached);
        }
        Names::These(named)
    }

    /// Whether any way in ever kept `machine`'s name, read once a run;
    /// none where the ways can't be read, which is read again.
    fn once_named(&self, store: &impl Store, machine: &str) -> Option<bool> {
        let mut known = (self.once_named.lock()).unwrap_or_else(PoisonError::into_inner);
        if let Some(named) = known.get(machine) {
            return Some(*named);
        }
        let named = store.way_kept(machine).ok()?;
        known.insert(machine.to_owned(), named);
        Some(named)
    }

    /// Says in the log, once a leaving, that `machine` is listed no
    /// more, where it is `left_out`, and once that it is listed again.
    fn say(&self, machine: &str, left_out: bool) {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        if !left_out {
            if said.remove(machine) {
                said!("{machine} is listed again");
            }
        } else if said.insert(machine.to_owned()) {
            said!(
                "{machine} is listed no more: a way in once named it, none this node keeps \
                 does now, no link has reached it this run and no session is kept on it; \
                 its record stays, so a way that names it again lists it"
            );
        }
    }
}

impl Run {
    /// What judges, for one reading of the machines `store` keeps,
    /// which of them no way in names any more.
    pub(super) fn unnamed<'a, S: Store>(&'a self, store: &'a S) -> Unnamed<'a, S> {
        let run_for = jiff::Timestamp::now().as_millisecond() - self.began;
        Unnamed {
            ways: &self.ways,
            store,
            began: self.began,
            ways_read: run_for >= WAYS_READ_WITHIN,
            ways_unread: false,
            named: None,
            holding: None,
            files_read: None,
        }
    }
}

/// The machines the ways a node keeps name.
enum Names {
    These(BTreeSet<String>),
    /// A way may name any machine ([`Ways::names`]).
    Any,
}

/// One reading of which machines no way in names any more
/// ([`Run::unnamed`]).
pub(super) struct Unnamed<'a, S> {
    ways: &'a Ways,
    store: &'a S,
    began: i64,
    /// Whether the node has run long enough to have read its ways.
    ways_read: bool,
    /// Whether the names the ways ever kept couldn't be read this
    /// reading, so none is read of them again in it.
    ways_unread: bool,
    /// The machines the ways kept now name, read once it is asked.
    named: Option<Names>,
    /// The machines a session is kept on, read once it is asked.
    holding: Option<BTreeSet<String>>,
    /// Whether each ways file the run reads can be read now, read once
    /// it is asked.
    files_read: Option<bool>,
}

impl<S: Store> Unnamed<'_, S> {
    /// Whether `machine` is one to leave out of the machines: a way in
    /// once kept its name, so it was given by a way that could be
    /// taken out; no way kept now names it; no link has reached it
    /// since the node began; and no session is kept on it, so none is
    /// lost with it. Never before the node has read its ways, nor
    /// while a ways file it reads can't be read, which names nothing
    /// without its lines being taken out. What the node's book holds
    /// of it is the caller's to weigh.
    pub(super) fn leaves_out(&mut self, machine: &str) -> bool {
        let left_out = self.ways_read
            && store::last_linked(self.store, machine).is_none_or(|at| at < self.began)
            && self.once_named(machine)
            && !self.named_now(machine)
            && !self.holds_a_session(machine)
            && self.files_read();
        self.ways.say(machine, left_out);
        left_out
    }

    fn once_named(&mut self, machine: &str) -> bool {
        if self.ways_unread {
            return false;
        }
        let named = self.ways.once_named(self.store, machine);
        self.ways_unread = named.is_none();
        named.unwrap_or(false)
    }

    fn named_now(&mut self, machine: &str) -> bool {
        let (ways, store) = (self.ways, self.store);
        match self.named.get_or_insert_with(|| ways.names(store)) {
            Names::These(named) => named.contains(machine),
            Names::Any => true,
        }
    }

    fn holds_a_session(&mut self, machine: &str) -> bool {
        let store = self.store;
        let holding = self.holding.get_or_insert_with(|| {
            let presences = store.presences().into_iter();
            presences
                .filter_map(|presence| presence.elsewhere)
                .collect()
        });
        holding.contains(machine)
    }

    fn files_read(&mut self) -> bool {
        let files = self.ways.files.get();
        *self.files_read.get_or_insert_with(|| {
            let mut files = files.into_iter().flatten();
            files.all(|file| discovery::read(file).is_ok())
        })
    }
}

impl Drop for Way {
    fn drop(&mut self) {
        self.ways.kept().lines.remove(&self.line);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, OnceLock};

    use super::{Line, Ways};
    use crate::link::dial::bulk::{Through, Unborne};
    use crate::link::dial::{Dial, Held, Program, Ssh, Way};

    /// A line of a file of SSH links to `machine`, which its machine
    /// has said its name over where `said`.
    fn line(machine: &str, said: bool) -> Ssh {
        let named = Arc::new(OnceLock::new());
        if said {
            named.set(machine.to_owned()).expect("a name said once");
        }
        Ssh {
            destination: format!("worker@{machine}.example"),
            options: vec!["IdentityFile=/keys/kestrel".to_owned()],
            command: "/run/current-system/sw/bin/mycelium".to_owned(),
            named: Some(named),
            held: None,
            lined: None,
        }
    }

    /// A provider's way whose machine said it is `machine`.
    fn program(machine: &str) -> Program {
        let way = Program::parse(&format!("moorage-link:{machine}")).expect("a provider's way");
        way.named.set(machine.to_owned()).expect("a name said once");
        way
    }

    #[test]
    fn a_bulk_stream_is_asked_over_the_way_whose_machine_said_the_name_this_run() {
        let ways = Arc::new(Ways::default());
        let _osprey = ways.keeping(Line::of(&Arc::new(Way::Ssh(line("osprey", true))), true));
        let _tern = ways.keeping(Line::of(&Arc::new(Way::Ssh(line("tern", true))), true));

        let asked = ways.bulk_to("tern", "work");

        let asked = asked
            .expect("a way says tern's name")
            .expect("a line of an SSH file carries a stream");
        assert_eq!(
            asked.destination, "worker@tern.example",
            "the stream to tern is asked of another way's machine"
        );
        assert_eq!(
            asked.words[asked.words.len() - 3..],
            ["bulk", "--realm", "work"],
            "the words asked over tern's way ask no bulk stream into the realm"
        );
        // Nothing of the ways is held once it has answered: one more
        // is kept and asked.
        let _skiff = ways.keeping(Line::of_way(
            &Arc::new(Way::Ssh(line("skiff", true))),
            false,
        ));
        assert!(
            matches!(ways.bulk_to("skiff", "work"), Some(Ok(_))),
            "a way kept after a stream was asked for isn't asked for one"
        );
    }

    // A stream goes to a machine by name, and only a key proves a
    // name: the one its machine said over the way this run. A line
    // nobody has answered over yet, whatever its file calls it, and
    // a name no way says, answer none and refuse nothing.
    #[test]
    fn no_way_whose_machine_said_the_name_answers_none_and_refuses_nothing() {
        let ways = Arc::new(Ways::default());
        let unsaid = Arc::new(Way::Ssh(line("tern", false)));
        let _unsaid = ways.keeping(Line::of(&unsaid, true));
        let _osprey = ways.keeping(Line::of(&Arc::new(Way::Ssh(line("osprey", true))), true));

        assert_eq!(
            ways.bulk_to("tern", "work"),
            None,
            "a line tern has said no name over is asked for a stream to tern"
        );
        assert_eq!(
            ways.bulk_to("heron", "work"),
            None,
            "a machine no way names is answered otherwise than none"
        );
        assert_eq!(unsaid.machine(), None, "the case's line holds a name");
    }

    #[test]
    fn a_way_that_carries_no_stream_says_why_unless_another_to_its_machine_does() {
        let ways = Arc::new(Ways::default());
        let copies = Ssh {
            held: Some(Held {
                keys: PathBuf::from("/keys/known"),
                name: "skiff".to_owned(),
            }),
            ..line("skiff", true)
        };
        let _copies = ways.keeping(Line::of(&Arc::new(Way::Ssh(copies)), false));

        assert_eq!(
            ways.bulk_to("skiff", "work"),
            Some(Err(Unborne::KeepsCopies)),
            "the dial of the machine that keeps copies is asked for a stream"
        );

        let _linked = ways.keeping(Line::of(&Arc::new(Way::Ssh(line("skiff", true))), true));
        assert!(
            matches!(ways.bulk_to("skiff", "work"), Some(Ok(_))),
            "a line to skiff that carries a stream is passed over for the dial that doesn't"
        );
    }

    #[test]
    fn a_way_dropped_is_asked_for_no_stream() {
        let ways = Arc::new(Ways::default());
        let tern = ways.keeping(Line::of(&Arc::new(Way::Ssh(line("tern", true))), true));
        assert!(
            matches!(ways.bulk_to("tern", "work"), Some(Ok(_))),
            "the case's way carries no stream while it is kept"
        );

        drop(tern);

        assert_eq!(
            ways.bulk_to("tern", "work"),
            None,
            "a way no longer kept is still asked for a stream"
        );
    }

    // A machine a provider made is reached by its provider's program
    // and by no line of SSH: its way carries a stream as a line does,
    // whether the node made the machine by it or a file names it.
    #[test]
    fn a_providers_way_is_asked_a_bulk_stream_through_its_program() {
        let ways = Arc::new(Ways::default());
        let _made = ways.keeping(Line::of(&Arc::new(program("tern")), false));
        let _by_way = ways.keeping(Line::of(&Arc::new(Way::Program(program("heron"))), false));

        for machine in ["tern", "heron"] {
            let asked = ways.bulk_to(machine, "work");

            let asked = asked
                .expect("a way says the machine's name")
                .unwrap_or_else(|why| panic!("{machine}'s way carries no stream: {why:?}"));
            assert!(
                matches!(asked.through, Through::Program(_)),
                "the stream to {machine} is run through {:?}",
                asked.through
            );
            assert_eq!(
                asked.words,
                ["bulk", "--realm", "work", machine],
                "the words {machine}'s program is run with"
            );
        }
    }
}
