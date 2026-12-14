//! A build of mycelium a worker machine proved, passed on to the
//! machines beside it.
//!
//! A worker machine took a build only from the machine that made it,
//! so with that machine out of reach a build one had proved reached no
//! other. A node told that its own health proved a build it took
//! ([`Proved`]) asks, where its machine is a worker machine, each one
//! beside it that it reaches to take the same build ([`whom`], [`on`]),
//! as any take is asked ([`super::asked`]).
//!
//! A build goes onward only where its take asked for that and only
//! to the machines its word names ([`Take::onward`], [`super::word`]),
//! which is kept beside the link across the restart the take ends in
//! ([`super::pointed`]). So a node that proves a build
//! ([`super::started::settle`]) is told of it only where its take
//! named machines, or said every one, and is told the take as it was
//! said, so each it asks is asked with the same machines named. Of
//! any other it says in its log that the build stays and why
//! ([`proved`]), and asks no machine. A harness goes onward to no
//! machine ([`word::refused`]).
//!
//! Who passed a build on decides nothing where it is heard, but for a
//! build of the very revision the machine runs (below). The machine
//! asked fetches it, checks it signed by its own node's key and above
//! its own floor, proves it by its own health and points back by
//! itself, as it does a build its maker asks it to take: a sibling adds
//! only the asking. So a machine passes on what its own proof ended as
//! took, never a build it was only asked, one it pointed back from or
//! one still on trial, and only a build of mycelium, since a harness is
//! proved by nothing a node can tell.
//!
//! A build goes round once. A machine asked a build its link already
//! names answers that it took and proves nothing, so it passes nothing;
//! one passed the very build it has on trial answers that it is, and
//! one with another on trial refuses; and a machine whose last take was
//! of this build, however it ended, is not asked it again ([`whom`]).
//! One that runs another build of the revision passed to it keeps its
//! own ([`kept_its_own`]), so two builds of one revision aren't swapped
//! between two machines without end. Each machine that comes into
//! reach within [`WITHIN`] of the proof is asked once, since the links
//! a restart dropped come back one by one; one whose ask never left
//! this node, as its link dropped again first, is asked again as it
//! comes back, [`ASKS_MOST`] times at most. A machine of another
//! system or architecture is passed nothing: the build proved here is
//! this machine's kind alone.
//!
//! A build goes to one machine at a time. A machine is asked only once
//! the one before it, in the order of their names, has answered, and
//! one that restarts on the build answers only as its own proof ends;
//! so a machine whose trial of the build failed, which it says as
//! [`super::POINTED_BACK`] or [`super::UNPROVED`], ends the passing,
//! and none after it is asked. A machine seen to have ended its last
//! take of this build so ends it too, whichever machine asked it
//! ([`whom`]). One that took the build, refused it before any trial,
//! or never answered lets the next be asked.
//!
//! A machine's own no stands beside that: while the mark [`ALONE`]
//! stands beside a node's link as its proof ends, the build is passed
//! to no machine whatever its take asked, which is the reason its log
//! gives ([`alone`]), and a mark that can't be read for what it is
//! holds too. It holds a build from going out of its machine and
//! nothing from coming in: a marked machine still takes what one
//! beside it passes it. What comes in is held by a mark of its own,
//! [`STAYS`]: while it stands a machine takes no build passed to it
//! ([`stays`]), nor one a machine beside it asked at its own socket and
//! named this machine in, and still takes one the machine that made it
//! asks, or its own socket.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use super::{Given, Kind, Onward, Take, told, word};
use crate::declared::Declared;
use crate::facts::Machine;
use crate::guarded::Guards;
use crate::wire::Reply;

/// The mark beside a node's link that holds the build it proves to its
/// machine: laid by whoever holds a build back from the rest, before it
/// is taken there or while it is on trial, and read as the proof ends.
pub const ALONE: &str = "mycelium.alone";

/// The mark beside a node's link that keeps its machine on the build it
/// runs, whatever the machines beside it prove: laid by whoever must
/// not have the machine restart on a build nobody asked of it, and read
/// as a machine beside it passes one on.
pub const STAYS: &str = "mycelium.stays";

/// How long after its proof a machine asks those that come into
/// reach to take the build. The links a restart dropped come back
/// within a redial at its longest and say their machines within a
/// minute more, and the node looks again each minute, so three minutes
/// covers each and five leaves room for a slow one; a machine that
/// links later was out of reach for longer than a restart, and is its
/// maker's to bring up to date. Asked one at a time, with each answer
/// minutes on where a machine restarts, these reach one to three
/// machines and no more: no ask is made once they are over, and one
/// whose turn hadn't come is said as the passing ends. That is as it
/// should be where each machine that took the build is told of its own
/// proof, and passes it on by itself.
pub const WITHIN: Duration = Duration::from_secs(5 * 60);

// A machine that hasn't answered holds the turn until the five minutes
// are over only while an ask waits longer for how its take ended than
// they last: one that gave up sooner would let the next be asked
// while the one before it may still be on trial.
const _: () = assert!(super::asked::BACK_WITHIN.as_secs() > WITHIN.as_secs());

/// How often a machine is asked for one proof where its ask never left
/// this node: its link can drop between the look that found it and
/// the ask, and a link that reads as there and takes no ask must not
/// be asked at every move of the machines.
pub const ASKS_MOST: usize = 3;

/// Why an ask to take a build never left this node, so the machine it
/// was for heard nothing of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unasked(pub String);

/// What a node hears of the build its own health proved: told once,
/// and heard by whoever asks after, however late. A proof's end
/// tells it only of a build whose take asked for it to go onward
/// ([`proved`]), so a node hears of no other.
#[derive(Clone)]
pub struct Proved(Arc<watch::Sender<Option<Take>>>);

impl Default for Proved {
    fn default() -> Self {
        Self(Arc::new(watch::Sender::new(None)))
    }
}

impl Proved {
    /// Tells that this node's own health proved `take`.
    pub fn tell(&self, take: Take) {
        self.0.send_replace(Some(take));
    }

    /// The take this node's own health proved, once it is told one:
    /// a node that is told none, as one whose take asked for no
    /// passing, waits here for good.
    pub async fn told(&self) -> Take {
        let mut told = self.0.subscribe();
        loop {
            if let Some(take) = told.borrow_and_update().clone() {
                return take;
            }
            // Told by this very handle, which stands while this waits.
            let _ = told.changed().await;
        }
    }
}

/// Why a build its machine proved is passed to no other where no mark
/// holds it there: nothing its take said asked for a passing.
const UNASKED: &str =
    "its take asked for no passing, and a build goes onward only where its take asks";

/// Tells the node that takes builds with `given` that its own health
/// proved `take`, where the take asked for the build to go onward and
/// no mark holds it to this machine; or says in its log that the build is
/// passed to no machine, and why: the mark beside its link holds it
/// ([`alone`]), or its take asked for no passing ([`UNASKED`]), or
/// something stood where its word would that didn't name it
/// (`stray`, which says what and what follows of it:
/// [`super::pointed::Was::stray`]), so the take is read as asking
/// none. The mark is read now, as the proof
/// ends: one laid while the build was on trial is the reason said, and
/// holds a build whatever its take asked.
///
/// A proof told its node of itself, and the node passed the build on,
/// so one machine's take went on to every one in its reach, whoever asked
/// it and whatever they meant by it. A take that says nothing of a
/// passing is a take of the one machine, so its proof tells its node
/// nothing. The node is told the take as it was said, the word with
/// it, so the machines it asks pass the build on as this one does.
pub fn proved(given: &Given, take: &Take, stray: Option<&str>) {
    let why = match (alone(&given.links, &given.machine), stray) {
        (Some(held), _) => held,
        (None, _) if take.onward.passes() => return given.proved.tell(take.clone()),
        (None, Some(stray)) => stray.to_owned(),
        (None, None) if take.onward == Onward::Bare => word::BARE.to_owned(),
        (None, None) => UNASKED.to_owned(),
    };
    said!("{}", no_further(take, &why));
}

/// Why the mark beside the link in `links` holds a proved build to its
/// machine, if one stands there ([`ALONE`]). A hold fails closed: a mark
/// that is no file, or that can't be looked at, holds as one that is.
/// It names the machine held, `machine`, as a log read elsewhere must.
#[must_use]
pub fn alone(links: &Path, machine: &str) -> Option<String> {
    marked(links, ALONE, &format!("holds the build to {machine}"))
}

/// Why the mark beside the link in `links` has this machine take no
/// build one beside it passes on or asks by naming it, if one
/// stands there ([`STAYS`]). It fails closed as [`alone`] does, and
/// holds nothing the machine that made this one asks of it, nor what
/// is asked at its own socket: each of those chose the machine, and the
/// first is who lays the mark. It names the machine kept, `machine`:
/// whoever passed the build on, or asked the mark laid, reads it on
/// another machine.
#[must_use]
pub fn stays(links: &Path, machine: &str) -> Option<String> {
    let keeps = format!(
        "keeps {machine} on the build it runs until its maker or its own socket asks one of it"
    );
    marked(links, STAYS, &keeps)
}

/// Why `take` isn't taken here where a machine beside this one `passed`
/// it on, or asked it by naming this one, and the mark stands
/// ([`stays`]), in the words that machine and this one's log are given.
/// A take its maker or its own socket asks is held by nothing here.
#[must_use]
pub fn held_here(given: &Given, take: &Take, passed: bool) -> Option<String> {
    let stays = passed
        .then(|| stays(&given.links, &given.machine))
        .flatten()?;
    let path = take.path.display();
    Some(format!("{path} is passed on and not taken: {stays}"))
}

/// Refuses `take` as [`held_here`] does, read again after a step
/// that took a while. The read before that step held nothing, and the
/// refusal says so, naming the step as `before`, which tells each
/// read from the others in a log and is so of a mark that only can't
/// be looked at now.
///
/// # Errors
///
/// When the mark holds the take.
pub fn held_since(given: &Given, take: &Take, passed: bool, before: &str) -> Result<(), String> {
    held_here(given, take, passed).map_or(Ok(()), |stays| {
        Err(format!("{stays}; nothing held the build before {before}"))
    })
}

/// What the mark `name` beside the link in `links` says where it
/// stands, which is that it stands and `holds`, or why it holds
/// though it can't be read for what it is.
fn marked(links: &Path, name: &str, holds: &str) -> Option<String> {
    let mark = links.join(name);
    let stands = mark.display();
    match std::fs::symlink_metadata(&mark) {
        Ok(found) if found.is_file() => Some(format!("{stands} stands, and {holds}")),
        Ok(_) => Some(format!(
            "{stands} stands, as no file: a hold that can't be read for what it is holds"
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => Some(format!(
            "{stands} can't be looked at, and a hold that can't be read holds: {error}"
        )),
    }
}

/// A declaration that stands where a machine keeps it and can't be
/// read, which is no word that the machine declares nothing, and why
/// it can't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread(pub String);

/// Why a look passes a build on to no machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unpassed {
    /// For good, so the passing ends: the build is none to pass, this
    /// machine is no worker machine, or one's trial of the build failed.
    Never(String),
    /// For now: what the look goes by couldn't be read, which may pass
    /// in seconds, as for a node out of descriptors just after it
    /// restarts. It asks nobody, and the next look reads again.
    Unread(String),
}

impl Unpassed {
    /// Why, in the words a log line ends with.
    #[must_use]
    pub fn why(&self) -> &str {
        match self {
            Self::Never(why) | Self::Unread(why) => why,
        }
    }
}

/// The machine a proof ended on, as its node reads it then.
pub struct Here<'a> {
    /// Its name.
    pub name: &'a str,
    /// What it declares of itself, if it declares anything, or that
    /// what it declares can't be read.
    pub declared: Result<Option<&'a Declared>, &'a Unread>,
    /// The machine that made it, if one is kept as having, or why the
    /// record of it can't be read.
    pub maker: Result<Option<String>, String>,
    /// The kind of system and the architecture the build it proved
    /// runs on, which are its own, as a machine's facts name them.
    pub built_for: (&'a str, &'a str),
    /// The networks its node guards, by which it and each machine
    /// beside it is judged a worker machine or not.
    pub guarded: &'a Guards,
}

/// How a take of mycelium a machine beside this one passed on ended where
/// the build is another of the revision this node runs: nothing moved,
/// and no `taken` fact is kept of it.
pub const KEPT_ITS_OWN: &str = "kept its own";

/// How a machine answers a take of mycelium one beside it passed on
/// while that very build is on trial there: nothing is taken, and its
/// `taken` fact says how the trial ends, as after a restart
/// ([`super::asked::outcome`]).
pub const ON_TRIAL: &str = "on trial";

/// What a machine answers a take one beside it passed on, the build
/// being the one on trial there ([`ON_TRIAL`]).
#[must_use]
pub fn on_trial(take: &Take) -> serde_json::Value {
    let why = format!(
        "{} is on trial here already: the `taken` fact says how that ends",
        take.path.display()
    );
    super::Taken::now(take, ON_TRIAL, Some(why)).value()
}

/// What a machine answers a take one beside it passed on, the build
/// being another of the revision it runs, as `same` says
/// ([`KEPT_ITS_OWN`]).
#[must_use]
pub fn kept_its_own(take: &Take, same: &str) -> serde_json::Value {
    let why =
        format!("{same}: a machine passed another build of the revision it runs keeps its own");
    super::Taken::now(take, KEPT_ITS_OWN, Some(why)).value()
}

/// The machines `here` passes `take` on to, of the `others` it knows and
/// the machines its links have `reached`, in the order of their names;
/// or why it passes it to none.
///
/// A machine beside this one declares itself a worker, as this machine
/// must, is in reach, didn't make this machine and isn't a worker of
/// its own by its way in. It is of this machine's kind of system and
/// architecture too, by its own word: a build is one kind's, and a
/// machine of another would fetch it whole to refuse it; one too old to
/// say its system is left out as another. One whose last take was of
/// this build is left out, however that ended: it was asked it
/// already.
///
/// # Errors
///
/// For good ([`Unpassed::Never`]) when `take` is no build of mycelium,
/// `here` is no worker machine, or one beside it, in reach or not, ended
/// its last take of this build as one whose trial failed: a build that
/// failed one machine's health is passed on by none that knows of it.
/// For now ([`Unpassed::Unread`]) when what `here` declares can't be
/// read, or which machine made it can't be, so that any machine in
/// reach might be the one.
pub fn whom(
    take: &Take,
    here: &Here<'_>,
    others: &[Machine],
    reached: &[String],
) -> Result<Vec<String>, Unpassed> {
    let name = here.name;
    if take.kind != Kind::Mycelium {
        return Err(Unpassed::Never(format!(
            "a worker machine passes on only a build of mycelium, and this is a {}",
            take.kind
        )));
    }
    // Said for what it is: a machine whose declaration fails to read
    // passes to none, and isn't told that it is no worker machine.
    let declared = here.declared.map_err(|Unread(why)| {
        Unpassed::Unread(format!(
            "what {name} declares can't be read ({}), so whether it is a worker machine, which \
             alone passes a build on, can't be said",
            told::plain(why)
        ))
    })?;
    if !declared.is_some_and(|said| said.is_worker(here.guarded)) {
        return Err(Unpassed::Never(format!(
            "{name} doesn't declare itself a worker, and only a worker machine passes a build on \
             to the worker machines beside it"
        )));
    }
    let maker = here.maker.as_ref().map_err(|error| {
        Unpassed::Unread(format!(
            "which machine made {name} can't be read, so any machine in reach may be it: {error}"
        ))
    })?;
    let asked_already = |machine: &Machine| {
        let path = machine.taken.as_ref().and_then(|taken| taken.get("path"));
        path.and_then(serde_json::Value::as_str)
            .is_some_and(|path| Path::new(path) == take.path)
    };
    let beside = |machine: &&Machine| {
        maker.as_deref() != Some(machine.name.as_str())
            && !machine.worker
            && (machine.declared.as_ref()).is_some_and(|said| said.is_worker(here.guarded))
    };
    let failed = others
        .iter()
        .filter(beside)
        .filter_map(|machine| failed_at(machine, &take.path));
    if let Some((machine, ended)) = failed.min() {
        return Err(Unpassed::Never(format!(
            "{}'s last take was of it and ended {ended}, and a build whose trial failed on one \
             machine is passed on by no machine that knows of it",
            told::plain(machine)
        )));
    }
    let mut machines: Vec<String> = others
        .iter()
        .filter(beside)
        .filter(|machine| {
            reached.contains(&machine.name)
                && take.onward.reaches(&machine.name)
                && (machine.system.as_deref(), machine.arch.as_str())
                    == (Some(here.built_for.0), here.built_for.1)
                && !asked_already(machine)
        })
        .map(|machine| machine.name.clone())
        .collect();
    machines.sort_unstable();
    Ok(machines)
}

/// `machine`'s name and how its last take ended, where that take was of
/// the build at `path` and its trial failed ([`failed`]).
fn failed_at<'a>(machine: &'a Machine, path: &Path) -> Option<(&'a str, &'static str)> {
    let taken = machine.taken.as_ref()?;
    let named = taken.get("path").and_then(serde_json::Value::as_str)?;
    (Path::new(named) == path).then_some((machine.name.as_str(), failed(taken)?))
}

/// How `ended`, a take's ending as its machine says it, says a trial
/// of the build failed, where it does: the node pointed back from it,
/// or should have and couldn't.
fn failed(ended: &serde_json::Value) -> Option<&'static str> {
    [super::POINTED_BACK, super::UNPROVED]
        .into_iter()
        .find(|&how| ended["ended"] == how)
}

/// How an ask a passing made came back.
enum Came {
    /// The machine answered, or this node did for it: it took the build,
    /// refused it before any trial, or never said how its take ended.
    Answered,
    /// The machine's trial of the build failed, ended as this says.
    Failed(&'static str),
    /// The ask never left this node, so the machine heard nothing.
    NeverLeft,
}

/// Whose turn a passing has come to, and what it came to so far.
#[derive(Default)]
struct Turns {
    /// Every machine a look named.
    found: BTreeSet<String>,
    /// The machines the last look that read named.
    last: BTreeSet<String>,
    /// How often each machine was asked.
    asks: BTreeMap<String, usize>,
    /// Those asked whose ask is out or didn't come back as one that
    /// never left.
    settled: BTreeSet<String>,
    /// Those whose ask never left since the machines last moved: each
    /// is asked at the next move, not now, as its link has only just
    /// dropped.
    dropped: BTreeSet<String>,
    /// Whether an ask is out, so that no other is made.
    out: bool,
    /// How many looks couldn't read what they go by, and why the last
    /// of them couldn't.
    unread: Option<(usize, String)>,
}

impl Turns {
    /// The one of `machines`, which a look named in the order of their
    /// names, whose turn it is now: the first not asked already, or
    /// asked fewer than [`ASKS_MOST`] times where no ask of it left,
    /// and none while an ask is out.
    fn next(&mut self, machines: Vec<String>) -> Option<String> {
        self.found.extend(machines.iter().cloned());
        self.last = machines.iter().cloned().collect();
        if self.out {
            return None;
        }
        let machine = machines.into_iter().find(|machine| {
            self.asks.get(machine).copied().unwrap_or_default() < ASKS_MOST
                && !self.settled.contains(machine)
                && !self.dropped.contains(machine)
        })?;
        *self.asks.entry(machine.clone()).or_default() += 1;
        self.settled.insert(machine.clone());
        self.out = true;
        Some(machine)
    }

    /// Hears that the ask of `machine` came back, as one that never left
    /// this node where `never_left`.
    fn came(&mut self, machine: String, never_left: bool) {
        self.out = false;
        if never_left {
            self.settled.remove(&machine);
            self.dropped.insert(machine);
        }
    }

    /// Counts a look that couldn't read what it goes by, and `why`.
    fn unread(&mut self, why: String) {
        let looks = self.unread.take().map_or(0, |(looks, _)| looks);
        self.unread = Some((looks + 1, why));
    }

    /// Why the build is passed no further as [`WITHIN`] of its proof
    /// ends ([`window_over`]), and what its looks couldn't read.
    fn over(&self) -> String {
        let asked = self.settled.len();
        let unleft = self.asks.len() - asked;
        let waits =
            |machine: &&String| !self.asks.contains_key(*machine) && self.last.contains(*machine);
        let waited = self.found.iter().filter(waits).count();
        let gone = self.found.len() - self.asks.len() - waited;
        let over = window_over(asked, unleft, waited, gone);
        match &self.unread {
            None => over,
            Some((1, why)) => format!("{over}; 1 look in them asked no machine, since {why}"),
            Some((looks, why)) => {
                format!("{over}; {looks} looks in them asked no machine, the last since {why}")
            }
        }
    }
}

/// Passes `take`, which this node proved, on to the machines `whom`
/// names, one at a time in the order `whom` names them: each is asked
/// by `ask` only once the one before it answered, and each ask and how
/// it ended is said in the log. The machines are looked at again each
/// time the machines `moved` and each time an ask comes back, for
/// [`WITHIN`] of now, and each is asked once, or again where its ask
/// never left this node, [`ASKS_MOST`] times at most and never before
/// the machines moved again.
///
/// A machine whose trial of the build failed ends the passing, which is
/// said with its name. So does a look that says for good why there is
/// none to ask ([`Unpassed::Never`]); one that couldn't read what it
/// goes by asks nobody, and the next look reads again. As the window
/// ends the log says how many machines it asked, each but one whose every
/// ask never left this node, how many waited a turn that never came,
/// how many a look found that left before their turn,
/// and what its looks couldn't read.
///
/// A passing let go before it ends, as a node's is once it takes no
/// more clients, says so in one line ([`CUT_SHORT`]): its closing line
/// is the one place a log says which machines were found and never asked,
/// and nothing else would say that none of them is asked after.
pub async fn on<A>(
    take: &Take,
    moved: watch::Receiver<u64>,
    whom: impl FnMut() -> Result<Vec<String>, Unpassed>,
    ask: impl Fn(String) -> A,
) where
    A: Future<Output = Result<Reply, Unasked>> + Send + 'static,
{
    let mut passing = Passing { take, over: false };
    turns(take, moved, whom, ask).await;
    passing.over = true;
}

/// Why a build is passed no further where its passing was let go
/// before it ended.
pub const CUT_SHORT: &str = "its node stopped before the passing was over, so a machine it had \
                             yet to ask is asked by no node, until one is asked to take the build";

/// A passing of `take` under way, which says as it is let go whether
/// it was `over`.
struct Passing<'a> {
    take: &'a Take,
    over: bool,
}

impl Drop for Passing<'_> {
    fn drop(&mut self) {
        if !self.over {
            said!("{}", no_further(self.take, CUT_SHORT));
        }
    }
}

/// The turns of [`on`], which says how they ended where they ended
/// before the passing was let go.
async fn turns<A>(
    take: &Take,
    mut moved: watch::Receiver<u64>,
    mut whom: impl FnMut() -> Result<Vec<String>, Unpassed>,
    ask: impl Fn(String) -> A,
) where
    A: Future<Output = Result<Reply, Unasked>> + Send + 'static,
{
    let until = tokio::time::Instant::now() + WITHIN;
    let mut turns = Turns::default();
    let (back, mut answers) = mpsc::unbounded_channel();
    loop {
        let machine = match whom() {
            Ok(machines) => turns.next(machines),
            Err(Unpassed::Never(why)) => {
                said!("{}", no_further(take, &why));
                return;
            }
            Err(Unpassed::Unread(why)) => {
                turns.unread(why);
                None
            }
        };
        if let Some(machine) = machine {
            said!("{}", passing(&machine, take));
            let (asking, take, back) = (ask(machine.clone()), take.clone(), back.clone());
            // Apart, since a machine that restarts on the build answers
            // only once its own proof ends, minutes on: the window may
            // end first, and the passing with it.
            tokio::spawn(async move {
                let came = match asking.await {
                    Ok(reply) => {
                        said!("{}", ended(&machine, &take, &reply));
                        let failed = reply.as_ref().ok().and_then(|said| match said {
                            crate::wire::Response::Taken(ended) => failed(ended),
                            _ => None,
                        });
                        failed.map_or(Came::Answered, Came::Failed)
                    }
                    Err(Unasked(why)) => {
                        said!("{}", never_left_for(&machine, &take, &why));
                        Came::NeverLeft
                    }
                };
                // The passing may be over by now.
                let _ = back.send((machine, came));
            });
        }
        // An answer has the next machine asked, and so does a move of
        // the machines, where the window isn't over: none is asked
        // once it is, whatever came back as it ended. Where nothing
        // tells the machines' moves any more, as once what told them
        // is gone, it asks no more and says nothing.
        tokio::select! {
            biased;
            Some((machine, came)) = answers.recv() => {
                if let Came::Failed(ended) = came {
                    said!("{}", no_further(take, &trial_failed(&machine, ended)));
                    return;
                }
                turns.came(machine, matches!(came, Came::NeverLeft));
                if tokio::time::Instant::now() < until {
                    continue;
                }
            }
            within = tokio::time::timeout_at(until, moved.changed()) => match within {
                Ok(Ok(())) if tokio::time::Instant::now() < until => {
                    turns.dropped.clear();
                    continue;
                }
                Ok(Err(_)) => return,
                _ => {}
            },
        }
        said!("{}", no_further(take, &turns.over()));
        return;
    }
}

/// Why a build is passed no further once `machine`'s trial of it
/// failed, `ended` as that machine said.
fn trial_failed(machine: &str, ended: &str) -> String {
    let machine = told::plain(machine);
    format!("{machine}'s trial of it ended {ended}, so no machine after {machine} is asked")
}

/// Why a build is passed no further once [`WITHIN`] of its proof is
/// over, having `asked` so many machines whose ask didn't come back as
/// one that never left (one that answered, one this node answered
/// for where its link is too old to carry a take, and one yet to
/// answer), had every ask of `unleft` machines never leave, and left
/// `waited` machines that its last look still named waiting a turn that
/// never came. Those are the machines it found. One an earlier look
/// named and the last didn't, asked nothing, is `gone`: out of reach
/// by then, or holding the build as another machine passed it, and it
/// is said apart, so one that could still have been asked isn't
/// counted with one that couldn't. Where some were asked and some
/// heard nothing it says each, so the closing line alone tells a
/// machine that was found and never asked from one that was never
/// found.
fn window_over(asked: usize, unleft: usize, waited: usize, gone: usize) -> String {
    let minutes = WITHIN.as_secs() / 60;
    let machines = |count: usize| match count {
        1 => "1 machine".to_owned(),
        count => format!("{count} machines"),
    };
    let found = asked + unleft + waited;
    let others = |count: usize| if count == 1 { "other" } else { "others" };
    let asked = match (asked, unleft, waited) {
        (0, 0, _) => "it found no machine to ask in them".to_owned(),
        (0, unleft, 0) => format!(
            "no ask of the {} it found in them left this node",
            machines(unleft)
        ),
        (asked, 0, 0) => format!("it asked {} in them", machines(asked)),
        (asked, unleft, 0) => format!(
            "it asked {asked} of the {} it found in them, and no ask of the {} left this node",
            machines(found),
            others(unleft)
        ),
        (asked, 0, waited) => format!(
            "it asked {asked} of the {} it found in them, and the turn of the {} never came, \
             each asked only once the one before it answered",
            machines(found),
            others(waited)
        ),
        (asked, unleft, waited) => format!(
            "it asked {asked} of the {} it found in them, no ask of {unleft} left this node, \
             and the turn of {waited} never came, each asked only once the one before it \
             answered",
            machines(found)
        ),
    };
    let gone = match gone {
        0 => String::new(),
        1 => "; 1 more it found had left its reach, or had the build by another machine, \
              before its turn came"
            .to_owned(),
        gone => format!(
            "; {gone} more it found had left its reach, or had the build by another machine, \
             before their turn came"
        ),
    };
    format!("the {minutes} minutes after its proof are over, and {asked}{gone}")
}

/// The line a node says as it asks `machine` to take `take`, which it
/// proved.
#[must_use]
pub fn passing(machine: &str, take: &Take) -> String {
    format!(
        "take passed on to {}: {}",
        told::plain(machine),
        build(take)
    )
}

/// The line a node says as `machine` answers `take`, passed on to it,
/// with `reply`, as any take's ending is said ([`told::outcome`]).
#[must_use]
pub fn ended(machine: &str, take: &Take, reply: &Reply) -> String {
    format!(
        "take passed on to {} ended: {} at {}: {}",
        told::plain(machine),
        take.kind,
        take.path.display(),
        told::outcome(reply)
    )
}

/// The line a node says where its ask of `machine` to take `take`, passed
/// on to it, never left this node, and `why`.
pub(super) fn never_left_for(machine: &str, take: &Take, why: &str) -> String {
    format!(
        "take passed on to {} never left: {} at {}: {}",
        told::plain(machine),
        take.kind,
        take.path.display(),
        told::plain(why)
    )
}

/// The line a node says of `take`, which it proved, where it passes it
/// to no machine, or to none after those it asked, and `why`.
fn no_further(take: &Take, why: &str) -> String {
    format!("take passed on no further: {}: {why}", build(take))
}

/// `take` as a line names the build this node proved.
fn build(take: &Take) -> String {
    format!(
        "{} at {}, which this node proved",
        take.kind,
        take.path.display()
    )
}
