//! The running of what another machine asks: the runs and lends an
//! end carries, a run handed to this machine's node, what lets a
//! room beside this one run here, what a run says sent back, and
//! what a node's asks are told of a machine that knows no run.

use crate::lend::{BACKLOG, Lent};
use crate::link::asks::roads::Unrun;
use crate::link::frames::turns::jumps_shares;
use crate::link::membership::Hello;
use crate::link::runs::{RunSaid, RunningHere};
use crate::link::starts::{Asking, Starting};
use crate::link::tally::Counted;
use crate::link::{End, Frame, Refused, entries, runs, send, starts};
use crate::placement::Need;
use crate::share::exchange::{Exchange, Places};
use crate::store::Store;
use crate::wire::{Entered, Ran, Run};
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::AsyncWrite;
use tokio::sync::{mpsc, oneshot};

/// The node's asks and the hello `other` said, as this build reads
/// it, where the node keeps this link, so it can be asked a run: a
/// machine those asks keep as one whose node knows no run
/// ([`starts::Asks::runless`]) is sent one again where it now says
/// another hello than it did then. Told only as the node comes to
/// reach the machine through this link, after the link took the
/// machine's claim and was admitted and with nothing awaited before
/// the reach, so a link turned away lets nothing go.
pub(in crate::link) fn runs_asked_anew(
    starting: Option<&Starting>,
    other: &Hello,
) -> Option<(starts::Asks, String)> {
    let Some(Asking::Kept(asks, _)) = starting.and_then(|s| s.asking.as_ref()) else {
        return None;
    };
    let hello = serde_json::to_string(other).ok()?;
    asks.says(&other.machine, &hello);
    Some((asks.clone(), hello))
}

/// Whether `why`, how a run asked of the machine `other` failed, is
/// that machine's node answering that it knows no such request, as
/// one older than the request does under a link's end that carries
/// runs. Only as its end says it of its own node, first: a refusal
/// may quote what its asker chose further in, and holds nothing.
pub(in crate::link) fn knows_no_run(why: &str, other: &str) -> bool {
    why.strip_prefix(other).is_some_and(|said| {
        said.starts_with(" refused the run: not a request: unknown variant `Run`")
    })
}

/// Tells the node's asks how a command runs on `machine`, as this dial
/// that reached it says, even when a link that machine dialled holds it
/// and carries the starts.
pub(in crate::link) fn know_how_it_runs(starting: Option<&Starting>, machine: &str) {
    if let Some(Asking::Kept(asks, there)) = starting.and_then(|s| s.asking.as_ref()) {
        asks.know(machine, there.clone());
    }
}

/// The runs and lends an end carries: those it asked of the other
/// machine, and those the other end asked of this one. Both number their
/// asks from one count, so a [`Frame::Taken`] names one or the other.
pub(in crate::link) struct Runs {
    /// Where what each run asked of the other machine says goes, by ask.
    pub(in crate::link) asked: HashMap<u64, mpsc::UnboundedSender<Ran>>,
    /// Each run the other end asked of this machine, by its ask.
    pub(in crate::link) here: HashMap<u64, RunningHere>,
    /// Where what each lend asked of the other machine answers goes, by
    /// ask.
    pub(in crate::link) borrowed: HashMap<u64, mpsc::UnboundedSender<Lent>>,
    /// Each lend the other end asked of this machine, by its ask.
    pub(in crate::link) lending: HashMap<u64, RunningHere>,
    /// The entries the other end asked of this machine.
    pub(in crate::link) entering: entries::Entering,
    /// Where what each ask for entries made of the other machine
    /// says goes, by ask.
    pub(in crate::link) entered: HashMap<u64, mpsc::UnboundedSender<Entered>>,
    /// What tells the task feeding each fed run asked of the other
    /// machine that that end takes one more piece, by ask.
    pub(in crate::link) feeding: HashMap<u64, mpsc::Sender<()>>,
    /// Where runs and lends tell the link's loop what to send.
    pub(in crate::link) saying: mpsc::UnboundedSender<RunSaid>,
}

impl Runs {
    /// Whether nothing of these crosses the link now: no run, lend
    /// or session's entries asked of either end is under way.
    pub(in crate::link) fn idle(&self) -> bool {
        self.asked.is_empty()
            && self.here.is_empty()
            && self.borrowed.is_empty()
            && self.lending.is_empty()
            && self.entered.is_empty()
            && self.entering.idle()
    }

    /// None yet, and where what runs tell the link's loop comes out.
    pub(in crate::link) fn new() -> (Self, mpsc::UnboundedReceiver<RunSaid>) {
        let (saying, said) = mpsc::unbounded_channel();
        let runs = Self {
            asked: HashMap::new(),
            here: HashMap::new(),
            borrowed: HashMap::new(),
            lending: HashMap::new(),
            entering: entries::Entering::default(),
            entered: HashMap::new(),
            feeding: HashMap::new(),
            saying,
        };
        (runs, said)
    }

    /// Hands what the run asked as `ask` of the other machine said on to
    /// its asker, letting go of it once it ends.
    pub(in crate::link) fn ran(&mut self, ask: u64, ran: Ran) {
        let ends = ran.ends();
        // A run its asker let go of has nobody to hear it.
        if let Some(asker) = self.asked.get(&ask) {
            let _ = asker.send(ran);
        }
        if ends {
            self.asked.remove(&ask);
            self.feeding.remove(&ask);
        }
    }

    /// Hands what the entries asked as `ask` of the other machine
    /// say on to their asker, letting go of it once they end. What
    /// comes under a number no asker here holds, as after its asker
    /// let go, is dropped.
    pub(in crate::link) fn entered(&mut self, ask: u64, entered: Entered) {
        let ends = entered.ends();
        if let Some(asker) = self.entered.get(&ask) {
            let _ = asker.send(entered);
        }
        if ends {
            self.entered.remove(&ask);
        }
    }

    /// Hands what the lend asked as `ask` of the other machine answered on
    /// to its asker, letting go of it once it ends.
    pub(in crate::link) fn lent(&mut self, ask: u64, lent: Lent) {
        let ends = lent.ends();
        // A lend its asker let go of has nobody to hear it.
        if let Some(asker) = self.borrowed.get(&ask) {
            let _ = asker.send(lent);
        }
        if ends {
            self.borrowed.remove(&ask);
        }
    }

    /// The frame that sends what the lend the other end asked as `ask`
    /// answered, and what to do once it is written. One that ends is let
    /// go of here, but its entry, whose stop tells its hand to let the
    /// answer go, is kept with what is told until the frame is written:
    /// dropped now, it would let the answer go while still queued, and the
    /// node's stop, which waits on that, would end the link before the
    /// write.
    pub(in crate::link) fn lending_said(
        &mut self,
        ask: u64,
        lent: Lent,
        told: Option<oneshot::Sender<()>>,
    ) -> (Frame, Wrote) {
        let ended = if lent.ends() {
            self.lending.remove(&ask)
        } else {
            None
        };
        (Frame::Lent { ask, lent }, Wrote { told, ended })
    }

    /// Lets the run or lend asked as `ask` of this machine send one more
    /// piece, widening its window by one the other end took; a lend's never
    /// past [`BACKLOG`], so a worker saying it took what it was never sent
    /// holds back no more of the lender's answer.
    pub(in crate::link) fn taken(&self, ask: u64) {
        if let Some(running) = self.here.get(&ask) {
            running.window.add_permits(1);
        } else if let Some(lending) = self.lending.get(&ask)
            && lending.window.available_permits() < BACKLOG
        {
            lending.window.add_permits(1);
        } else {
            self.entering.taken(ask);
        }
    }
}

/// What is held of a lend's answer until the link's loop has written
/// its frame: what tells its hand so, and, for the piece that ends it,
/// the entry whose stop would tell its hand to let the answer go sooner.
/// Dropped unwritten, both go untold, as the loop does with what it
/// still queued when it ends.
pub(in crate::link) struct Wrote {
    told: Option<oneshot::Sender<()>>,
    ended: Option<RunningHere>,
}

impl Wrote {
    /// Tells the lend's hand its frame was written, and only then lets
    /// go of its entry.
    pub(in crate::link) fn wrote(self) {
        let Self { told, ended } = self;
        if let Some(told) = told {
            let _ = told.send(());
        }
        drop(ended);
    }
}

/// What lets a sibling room's run ([`End::lets_a_run`]).
enum LetBy {
    /// The machine that made this one said the room was given the
    /// quest named, this one.
    Given(String),
    /// The same machine made both rooms, and this one's maker gave
    /// the room no part in the quest it names
    /// ([`End::made_alike`]).
    MadeAlike,
}

/// `run`, asked over the link from `from`, as this end hands it to its
/// node: one that doesn't say who asks is taken as a strictly fenced
/// agent's, and the machine it came from is the one at the other end,
/// whatever it says. That a link's end proved it (`proven`), and that
/// the machine that made this one asked it (`made`), and that it is
/// let on the word of which machine made both rooms (`made_alike`),
/// are this end's words alone, so what the other end said of any is
/// dropped.
pub(in crate::link) fn arrived(mut run: Run, from: &str) -> Run {
    run.by
        .get_or_insert(crate::wire::By::Agent(crate::declared::Kind::Strict));
    run.from = Some(from.to_owned());
    run.proven = false;
    run.made = false;
    run.made_alike = false;
    run
}

/// How `command` begins, for a line of the log: its first four words
/// and 120 of their letters at most, written as Rust writes a string,
/// so nothing another machine says breaks the line.
fn begins(command: &[String]) -> String {
    let words: Vec<&str> = command.iter().take(4).map(String::as_str).collect();
    let cut: String = words.join(" ").chars().take(120).collect();
    format!("{cut:?}")
}

/// What a run refused over a link nothing proved ends by, where no
/// way kept could come to prove it ([`End::waits_on_a_way`]): how the
/// same run is asked so that it is taken.
const ASK_LINKED_SO: &str = "ask from a machine linked so";

impl<S: Store> End<S> {
    /// Why this end hands its node no run the other end asks, where
    /// nothing proved that end ([`Self::proved`]): what would prove
    /// it, closing by what a ways-written line's far end waits on
    /// ([`Self::waits_on_a_way`]) or, of any other, by how the run is
    /// asked so that it is taken.
    fn runs_only_proved(&self) -> String {
        let here = &self.here;
        let only = format!(
            "{here} runs only what is asked over a link that proved who asks, by a key pinned \
             to its name or by {here}'s own dial of a line of its SSH file, which this one \
             didn't"
        );
        match self.waits_on_a_way() {
            Some(waits) => format!("{only}: {waits}"),
            None => format!("{only}: {ASK_LINKED_SO}"),
        }
    }

    /// The refusal of a run numbered `ask`, which a run's asker reads
    /// as how its run ended.
    pub(in crate::link) fn run_refused(&self, ask: u64) -> Refused {
        let why = format!("{} runs nothing for {}", self.here, self.refused_as());
        Refused::Answered(Box::new(Frame::Ran {
            ask,
            ran: Ran::Failed(why),
        }))
    }

    /// Hands a run the other end asks of this machine to its node, only
    /// where the link proved the other end ([`Self::proved`]): by the
    /// key it came in by, or by this node's own dial of a line of its
    /// SSH file. Of two machines only one dials, so the key alone had
    /// the one that dialled run nothing for the other, which ran for
    /// it: a hub by which end dialled (KP0L6A 7d8a55e4, 16 December
    /// 2026). The node judges the run by who asks, as it does one a
    /// key proved. It is said `made` where that machine is the one
    /// kept as having made this one ([`Self::vouches_for_its_maker`]):
    /// the word by which a node that runs nothing asked from another
    /// machine may tell its maker's run from any other's.
    pub(in crate::link) fn run_here(&mut self, ask: u64, run: Run) {
        let run = arrived(run, &self.other);
        let node = if self.proved() {
            self.node
                .clone()
                .ok_or_else(|| format!("{} runs nothing over this link", self.here))
        } else {
            Err(self.runs_only_proved())
        };
        let node = match node {
            Ok(node) => node,
            Err(why) => {
                said!("{} asked {} to run, refused: {why}", self.other, self.here);
                // The link outlives this call, so its loop is there to send it.
                let _ = self.runs.saying.send(RunSaid::Ran(ask, Ran::Failed(why)));
                return;
            }
        };
        let made = self.vouches_for_its_maker();
        self.runs_on(node, ask, Run { made, ..run });
    }

    /// Answers a run a worker this machine dialled asks
    /// ([`Self::lent`]): handed to this machine's node as a strictly
    /// fenced agent's whatever it said of who asks, asked by no
    /// person and declaring no fence. One that names a machine goes
    /// on unpinned, so the node places it as it places one asked
    /// here, on this machine or another it reaches; one that names
    /// none is pinned here, as any run asked over a link is. Either
    /// needs a machine that says it runs Linux
    /// ([`crate::run::A_WORKERS_SYSTEM`]), whatever the node keeps
    /// of this worker, but an act ([`Run::act`]), which runs none
    /// of its asker's words and is held to no system. One fed its
    /// asker's input, or naming a folder, is refused in words that
    /// say what works, and the log says either way.
    pub(in crate::link) fn run_for_its_worker(&mut self, ask: u64, run: Run) {
        let run = arrived(run, &self.other);
        let (machine, here) = (self.other.clone(), self.here.clone());
        let refused = if run.fed.is_some() {
            Some((
                "it is fed its asker's input",
                format!(
                    "{here} feeds no run that a worker it dialled asks yet, so nothing was \
                     started: ask it again with no input, its command reading what it needs \
                     itself"
                ),
            ))
        } else if run.folder.is_some() {
            Some((
                "it names a folder to run in",
                format!(
                    "{here} runs what a worker it dialled asks only where its own node puts \
                     it, and this names a folder: ask it again naming none, and it begins in \
                     a scratch {here} keeps for its quest or for {machine}"
                ),
            ))
        } else {
            None
        };
        let node = match (refused, self.node.clone()) {
            (None, Some(node)) => node,
            (refused, _) => {
                let (why, told) = refused.unwrap_or_else(|| {
                    let told = format!("{here} runs nothing over this link");
                    ("its link reaches no node here", told)
                });
                said!("run: refused a run {machine}, a worker this machine dialled, asked: {why}");
                // The link outlives this call, so its loop is there to send it.
                let _ = self.runs.saying.send(RunSaid::Ran(ask, Ran::Failed(told)));
                return;
            }
        };
        let (does, what) = match run.act.as_deref() {
            Some(act) => ("ask an act", begins(std::slice::from_ref(&act.name))),
            None => ("run", begins(&run.command)),
        };
        said!(
            "run: let {machine}, a worker this machine dialled, {does} as a strictly fenced \
             agent's: {what}"
        );
        let mut run = Run {
            by: Some(crate::wire::By::Agent(crate::declared::Kind::Strict)),
            asked_by: None,
            work: crate::placement::Work {
                fence: None,
                ..run.work
            },
            ..run
        };
        let linux = Need::System(crate::run::A_WORKERS_SYSTEM.to_owned());
        if run.act.is_none() && !run.work.needs.contains(&linux) {
            run.work.needs.push(linux);
        }
        let named = |need: &Need| matches!(need, Need::Machine(_));
        if run.work.needs.iter().any(named) {
            self.runs_placed(node, ask, run);
        } else {
            self.runs_on(node, ask, run);
        }
    }

    /// Whether what the other end asks is weighed as a sibling room's:
    /// each end said its machine declares itself a worker, the other
    /// end didn't say it made this one, and it is no worker of this
    /// machine by its way in. A machine this one made for the person
    /// is no worker by its way in, so where both declare themselves
    /// workers it is weighed so too.
    pub(in crate::link) const fn asks_as_a_sibling(&self) -> bool {
        !self.worker && self.homed.siblings()
    }

    /// Answers a run a sibling room asks ([`Self::asks_as_a_sibling`]):
    /// handed to this machine's node where all [`Self::lets_a_run`]
    /// names holds, as a strictly fenced agent's whatever fence it
    /// said, declaring none, and marked `proven`, the word by which a
    /// node tells this run from any other asked from another machine.
    /// One that misses any of it is refused saying which, never run
    /// narrower, and the log says either way, naming the room that
    /// asked and, where it is let, the quest and how its command
    /// begins.
    /// One that is fed is refused before any of that: no room
    /// beside this one feeds a run here yet.
    pub(in crate::link) fn run_for_a_sibling(&mut self, ask: u64, run: Run) {
        let run = arrived(run, &self.other);
        let (machine, here) = (self.other.clone(), self.here.clone());
        if run.fed.is_some() {
            said!(
                "run: refused a run {machine}, a sibling room, asked: it is fed its asker's input"
            );
            let refused = Ran::Failed(crate::run::fed::not_for_a_worker_beside(&here));
            // The link outlives this call, so its loop is there to send it.
            let _ = self.runs.saying.send(RunSaid::Ran(ask, refused));
            return;
        }
        let node = self.lets_a_run(&run).and_then(|by| {
            let node = self.node.clone().ok_or_else(|| {
                Unrun::told(
                    format!("this link reaches no node of {here}'s"),
                    &format!("that {machine}'s link to {here} reaches no node there"),
                )
            })?;
            Ok((by, node))
        });
        match node {
            Ok((by, node)) => {
                let began = begins(&run.command);
                match &by {
                    LetBy::Given(quest) => said!(
                        "run: let {machine}, a sibling room, run for {quest}, which the machine \
                         that made {here} said it was given: {began}"
                    ),
                    LetBy::MadeAlike => said!(
                        "run: let {machine}, a sibling room, run for no quest of {here}'s, on its \
                         word that the machine that made {here} made it too: {began}"
                    ),
                }
                // Never both: a node from before the second word reads
                // one marked so as no end's, where one it read as
                // proven would begin in the scratch of the quest named.
                let made_alike = matches!(by, LetBy::MadeAlike);
                let strict = crate::wire::By::Agent(crate::declared::Kind::Strict);
                let run = Run {
                    by: Some(strict),
                    proven: !made_alike,
                    made_alike,
                    work: crate::placement::Work {
                        fence: None,
                        ..run.work
                    },
                    ..run
                };
                self.runs_on(node, ask, run);
            }
            Err(unrun) => {
                said!(
                    "run: refused a run {machine}, a sibling room, asked: {}",
                    unrun.why
                );
                let refused = Ran::Failed(unrun.said(&here, &machine));
                // The link outlives this call, so its loop is there to send it.
                let _ = self.runs.saying.send(RunSaid::Ran(ask, refused));
            }
        }
    }

    /// The quest a sibling room's run is let for, or why it isn't. A
    /// pinned key proved that room, the key its link came in by or
    /// this node's dial of a line of its SSH file
    /// ([`Self::hears_a_proven_sibling`]), which proves the place
    /// reached and leaves the name its own first word. The run is an
    /// agent's, or
    /// says nobody and so was taken as one ([`arrived`]): never the
    /// person's, nor one they asked. It needs nothing of a machine or
    /// this one by name, prefers and tolerates nothing, and names no
    /// folder, so it runs where this machine's node puts it. And it
    /// names a quest that the machine kept as having made this one
    /// said that room was given ([`Places::sibling_given`]): that
    /// record is its maker's word, kept on this machine's disk, and
    /// never the asking room's, so a room is run nothing for a quest
    /// its maker gave it no part in, nor for any where this machine
    /// keeps no such record or its link shares no quests. Why the
    /// record couldn't be read goes to the log alone. Where its maker
    /// gave the room no part in that quest, the run is let all the
    /// same where the same machine made both rooms
    /// ([`Self::made_alike`]), marked as that and for no quest; why
    /// it isn't goes to the log alone, and the room is told only
    /// that it was given no part. It is let so too where the room
    /// was given the quest and this machine doesn't share it itself
    /// ([`Self::given_or_made_alike`]).
    fn lets_a_run(&self, run: &Run) -> Result<LetBy, Unrun> {
        let (machine, here) = (&self.other, &self.here);
        // A run that says who asked it is the person's own, which
        // the node they typed it at sent as an agent's: the person
        // reads this, and takes the road of one that says it is
        // theirs.
        let persons = run.by == Some(crate::wire::By::Person) || run.asked_by.is_some();
        // Said of a maker only if one made this machine: an end
        // nothing proved is told nothing of what the record keeps,
        // so the road reads the same whether or not one is kept.
        let from =
            format!("ask it from the machine that made {here}, if one did, whose runs it takes");
        if !self.hears_a_proven_sibling() {
            let unproved = self.unproved_beside(format!(
                "nothing proved it is {machine}, neither the key this link came in by nor this \
                 node's dial of a line of its SSH file"
            ));
            let holds = format!("that {here} holds nothing that proves {machine}");
            // Proof is weighed first, so the person's run reads
            // both roads here, theirs ahead of a session's.
            return Err(if persons {
                Unrun::unproved_persons(unproved, &from, machine, &holds)
            } else {
                Unrun::told(unproved, &holds)
            });
        }
        if persons {
            let why = "it is the person's, or one they asked, and only an agent's runs for a \
                       room beside this one";
            return Err(Unrun::next(why, from));
        }
        let named = |need: &Need| matches!(need, Need::Machine(name) if name == here);
        if !run.work.needs.iter().all(named) {
            return Err(Unrun::again(
                format!("it needs more of a machine than that it is {here}"),
                "needing nothing else of one",
            ));
        }
        if !run.work.prefers.is_empty() || !run.work.tolerates.is_empty() {
            return Err(Unrun::again(
                "it prefers or tolerates something of a machine",
                "preferring and tolerating nothing",
            ));
        }
        if run.folder.is_some() {
            return Err(Unrun::again(
                "it names a folder to run in",
                "naming none, and it runs where this machine's node puts it",
            ));
        }
        let Some(quest) = run.quest.as_deref() else {
            let unnamed = format!("that {machine} asked {here} a run under no quest");
            return Err(Unrun::told("it names no quest", &unnamed));
        };
        if !crate::share::ledger::is_quest(quest) {
            let unnamed = format!("that {machine} asked {here} a run under what is no quest's id");
            return Err(Unrun::told("the quest it names is no quest's id", &unnamed));
        }
        let shares = self.exchange.as_ref().map(Exchange::places);
        let places = shares.ok_or_else(|| {
            Unrun::told(
                format!(
                    "this link shares no quests, so {here} keeps no word of what {machine} was \
                     given"
                ),
                &format!("that {here} shares no quests over its link with {machine}"),
            )
        })?;
        match places.sibling_given(machine, quest) {
            Ok(true) => Ok(self.given_or_made_alike(places, quest)),
            Ok(false) => self.made_alike(places).map_err(|why| {
                said!(
                    "run: {machine}, given no part in {quest}, isn't let on which machine made \
                     it: {why}"
                );
                Unrun::told(
                    format!(
                        "{here} keeps no word of the machine that made it that {machine} was \
                         given {quest}"
                    ),
                    &format!("that {here} keeps no word that {machine} was given {quest}"),
                )
            }),
            Err(error) => {
                said!(
                    "run: what the machine that made {here} said {machine} was given can't be \
                     read: {error}"
                );
                Err(Unrun::told(
                    format!(
                        "{here} can't read what the machine that made it said {machine} was given"
                    ),
                    &format!("that {here} can't read what {machine} was given"),
                ))
            }
        }
    }

    /// How a run is let for `quest`, which this machine's maker said
    /// the room at the other end was given. Its node runs one let as
    /// given only for a quest this machine shares itself, read here
    /// as that node reads it ([`crate::node::shared_here`]), and
    /// refuses it otherwise; the machine that makes rooms shares a
    /// seat's quest with that seat's room alone, so the room beside
    /// seldom does. So where this machine doesn't share it, or its
    /// ledger can't be read, the run is let on which machine made
    /// both rooms where that holds ([`Self::made_alike`]), for no
    /// quest; where it doesn't, it goes on as given, as it did before
    /// there was a second word, and the node says what it said then.
    fn given_or_made_alike(&self, places: &Places, quest: &str) -> LetBy {
        let (machine, here) = (&self.other, &self.here);
        let unshared = match crate::node::shared_here(places, quest) {
            Ok(Some(_)) => return LetBy::Given(quest.to_owned()),
            Ok(None) => format!("{here} doesn't share {quest} itself"),
            Err(error) => format!("{here}'s ledger of {quest} can't be read ({error})"),
        };
        self.made_alike(places).unwrap_or_else(|why| {
            said!(
                "run: {machine} was given {quest} and {unshared}, and it isn't let on which \
                 machine made it: {why}"
            );
            LetBy::Given(quest.to_owned())
        })
    }

    /// Lets the room at the other end run on the word of which
    /// machine made both, or says why not, for the log alone: said to
    /// that room, it would tell which machine this one keeps as its
    /// maker. This machine keeps a record of the machine that made it
    /// ([`Places::maker`]), read as the run is weighed, and laid as
    /// it was made, not kept on the first word of an end that said it
    /// made it ([`Places::maker_said_first`]). That machine
    /// isn't the other end, whose run is its maker's and no room's.
    /// And the other end last said over this link that the same
    /// machine made it ([`Self::said_maker`]), held to the very name
    /// the record reads, so by the rule that record is read by. The
    /// other end is proved as any sibling is
    /// ([`Self::hears_a_proven_sibling`]): by the key its link came
    /// in by, or by this node's own dial of a line of its SSH file,
    /// which proves the place reached and not its name. Which
    /// machine made it is its own word, so what this lets is only
    /// what the node bounds for a run so marked
    /// ([`Run::made_alike`]).
    fn made_alike(&self, places: &Places) -> Result<LetBy, String> {
        let (machine, here) = (&self.other, &self.here);
        let maker = match places.maker() {
            Ok(Some(maker)) => maker,
            Ok(None) => return Err(format!("{here} keeps no record of which machine made it")),
            Err(error) => {
                return Err(format!(
                    "{here}'s record of which machine made it can't be read: {error}"
                ));
            }
        };
        // The node judges this again, as it judges its maker's own
        // run ([`crate::node`]); said here so this end's log holds
        // why, and it hands its node nothing that node would refuse.
        match places.maker_said_first() {
            Ok(false) => {}
            Ok(true) => {
                return Err(format!(
                    "{here}'s record of which machine made it was kept on the first word \
                     of an end that said it did, not laid as {here} was made"
                ));
            }
            Err(error) => {
                return Err(format!(
                    "whether {here}'s record of which machine made it was laid as {here} \
                     was made can't be read: {error}"
                ));
            }
        }
        if maker == *machine {
            return Err(format!(
                "{machine} is kept as the machine that made {here}, which is no room beside it"
            ));
        }
        match self.said_maker.as_deref() {
            Some(said) if said == maker => Ok(LetBy::MadeAlike),
            Some(_) => Err(format!(
                "{machine} says another machine made it than the one {here} keeps as its own"
            )),
            None => Err(format!("{machine} has said no machine made it")),
        }
    }

    /// Runs `run`, numbered `ask`, through this machine's node at
    /// `node`, pinned to this machine ([`Self::runs_placed`]).
    fn runs_on(&mut self, node: PathBuf, ask: u64, mut run: Run) {
        run.work.needs.push(Need::Machine(self.here.clone()));
        self.runs_placed(node, ask, run);
    }

    /// Runs `run`, numbered `ask`, through this machine's node at
    /// `node`, wherever that node places it, sending the other end
    /// what it says until it ends, the other end lets go of it or
    /// the link drops. One that is fed takes its input from the
    /// other end a piece at a time ([`Self::fed_here`]).
    fn runs_placed(&mut self, node: PathBuf, ask: u64, run: Run) {
        let window = Arc::new(tokio::sync::Semaphore::new(runs::RUN_WINDOW));
        let (stop, stopped) = oneshot::channel();
        let (fed, feeds) = run.fed.as_ref().map(|_| runs::Fed::new()).unzip();
        self.runs.here.insert(
            ask,
            RunningHere {
                window: window.clone(),
                _stop: stop,
                fed,
            },
        );
        self.handover.ran = true;
        tokio::spawn(runs::run(
            (node, self.here.clone()),
            run,
            (ask, self.runs.saying.clone()),
            (window, feeds),
            stopped,
        ));
    }

    /// Sends the other end what a run said.
    pub(in crate::link) async fn run_said(
        &mut self,
        said: RunSaid,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let mut wrote = None;
        let frame = match said {
            RunSaid::Ran(ask, ran) => {
                if ran.ends() {
                    self.runs.here.remove(&ask);
                }
                Frame::Ran { ask, ran }
            }
            RunSaid::Taken(ask) => Frame::Taken { ask },
            RunSaid::Feed(ask, feed) => Frame::Feed { ask, feed },
            RunSaid::Unfed(ask, sent) => {
                // One that ended or was let go meanwhile is told nothing.
                if !self.unfed(ask, sent) {
                    return Ok(());
                }
                Frame::Unrun { ask }
            }
            RunSaid::FeedTaken(ask) => {
                self.runs.takes_a_feed(ask);
                Frame::FeedTaken { ask }
            }
            RunSaid::Entered(ask, entered) => {
                if entered.ends() {
                    self.runs.entering.let_go(ask);
                }
                Frame::Entered { ask, entered }
            }
            RunSaid::Unrun(ask) => {
                self.runs.asked.remove(&ask);
                self.runs.feeding.remove(&ask);
                Frame::Unrun { ask }
            }
            RunSaid::Unentries(ask) => {
                self.runs.entered.remove(&ask);
                Frame::Unentries { ask }
            }
            RunSaid::Lent(ask, lent, told) => {
                let (frame, held) = self.runs.lending_said(ask, lent, told);
                wrote = Some(held);
                frame
            }
            RunSaid::Unlend(ask) => {
                self.runs.borrowed.remove(&ask);
                Frame::Unlend { ask }
            }
            RunSaid::Hands(handed) => Frame::Hands(handed),
        };
        // What stops a run or a lend follows the ask that began it,
        // which may still wait behind a start or a carry.
        let sent = if jumps_shares(&frame) {
            send(writing, &frame).await
        } else {
            self.say(frame, writing).await
        };
        // Told only once it went through: one that didn't, or that a stop
        // dropped still queued, lets its sender go untold.
        if sent.is_ok()
            && let Some(wrote) = wrote
        {
            wrote.wrote();
        }
        sent
    }
}
