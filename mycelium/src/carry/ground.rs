//! Whether a carry an orchestrator orders lands on ground at least as
//! firm as the session stands on here: a machine of this realm, in reach,
//! that runs sessions in the fence this one runs in, with no door of that
//! fence wider than here's. Both machines say their fences as their built
//! configurations declare them, and the session says its own in its
//! presence; where either can't be told, the carry is refused, never
//! guessed.

use std::collections::BTreeSet;

use crate::declared::{Accepted, Declared, Doors, Effect, Kind, Taint, Unrunnable};
use crate::facts::{Attended, HeldFor, Machine, Readiness};
use crate::guarded::Guarded;
use crate::placement::{Because, LIFTS_FENCE, LOOSER_GROUND, Miss, RUNS_NOTHING};

/// The fence the session `address` is judged to run in: the one its
/// presence `claimed`, refused where its process `shown` it stricter,
/// since a session saying a looser fence than it runs in would be carried
/// as one, onto looser ground. A claim stricter than what is shown stands,
/// as the stricter of the two, since the strict fence leaves nothing
/// lasting to show. A session claiming none is left for [`firm`] to refuse.
///
/// # Errors
///
/// When `claimed` is looser than `shown`.
pub fn as_shown(claimed: Option<Kind>, shown: Kind, address: &str) -> Result<Option<Kind>, String> {
    match claimed {
        Some(kind) if kind < shown => Err(format!(
            "{address} says it runs {kind}, but its process shows it {shown}, so where it may \
             land can't be told"
        )),
        _ => Ok(claimed),
    }
}

/// The fence a carry would judge a session by, `claimed` by its presence
/// and `shown` by its process; none where the carry would refuse it for
/// its fence, a claim missing or looser than what shows.
#[must_use]
pub fn judged_as_carried(claimed: Option<Kind>, shown: Kind) -> Option<Kind> {
    as_shown(claimed, shown, "").ok().flatten()
}

/// The machine that judges a carry's ground: its name, which a refusal
/// says and nothing is judged by, and what it declares of itself.
pub type Judge<'a> = (&'a str, Option<&'a Declared>);

/// Whether a session running in the fence `kind`, as its presence says,
/// may be carried from `here`, this machine by its name and as it
/// declares itself, to `to`, as `there` last said itself where the realm
/// knows it. Refused, saying why and which machine judged, where the
/// ground there is looser or can't be told.
///
/// # Errors
///
/// When `to` isn't one of this realm's machines in reach, or it or this
/// machine declares no fence for `kind`, or its doors for it are wider.
pub fn firm(
    kind: Option<Kind>,
    here: Judge<'_>,
    to: &str,
    there: Option<&Machine>,
    guarded: &Guarded,
) -> Result<(), String> {
    let there = there.ok_or_else(|| {
        format!("{to} isn't one of this realm's machines, so nothing is carried there")
    })?;
    match there.state {
        Readiness::Ready => {}
        Readiness::Unreachable => {
            return Err(format!(
                "{to} is out of reach, so nothing is carried there now"
            ));
        }
        Readiness::Stopped => {
            return Err(format!("{to} is stopped, so nothing is carried there now"));
        }
    }
    worker_takes(kind, to, there, guarded)?;
    stands(kind, here, to, there.declared.as_ref())
}

/// What a machine a carry would go to is: one of the person's own, or a
/// worker, which its link marks it or its own word says it is, that
/// declares it takes carries or takes none. One of the person's own in
/// the cloud is paid for, and a machine its node names for agents is lent,
/// but a carry takes either as it takes any of theirs ([`Lent::at`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lent {
    /// One of the person's own machines, in the cloud or not.
    Not,
    /// A worker that declares it takes carried sessions.
    TakesCarries,
    /// A worker that doesn't.
    TakesNone,
}

impl Lent {
    /// What `machine` is, as the realm last knew it.
    #[must_use]
    pub fn of(machine: &Machine, guarded: &Guarded) -> Self {
        Self::at(machine, jiff::Timestamp::now(), guarded)
    }

    /// What `machine` is at `now`, as the realm last knew it.
    #[must_use]
    pub fn at(machine: &Machine, now: jiff::Timestamp, guarded: &Guarded) -> Self {
        let declared = machine.declared.as_ref();
        if !(machine.worker || declared.is_some_and(|said| said.held_as_worker(guarded)))
            || in_cloud(machine, now, guarded)
        {
            Self::Not
        } else if declared.is_some_and(|said| said.takes_carries) {
            Self::TakesCarries
        } else {
            Self::TakesNone
        }
    }
}

/// How long a machine in the cloud must yet stay for a carry to take it
/// as one of the person's own, since a carried session lasts.
pub(crate) const STAYS_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24 * 30);

/// Whether `machine` is cloud ground a carry takes as one of the person's
/// own at `now`, as the realm last knew it: a machine its node names for
/// agents ([`for_agents`]), or a machine a provider's link didn't lend
/// that says it is paid for or leaves, and is one of the person's own in
/// the cloud ([`in_the_cloud`]). Easing carries to these and to none of
/// the person's other machines, since it is there to keep those light.
pub(crate) fn in_cloud(machine: &Machine, now: jiff::Timestamp, guarded: &Guarded) -> bool {
    machine.declared.as_ref().is_some_and(|said| {
        for_agents(machine, said, guarded)
            || ((said.costs_money || said.leaves_at.is_some())
                && in_the_cloud(machine, said, now, guarded))
    })
}

/// Whether `machine`, as it `said` itself, is one of the person's own in
/// the cloud at `now`: paid for, perhaps, but linked as one of theirs
/// rather than lent by a provider's link, reaching no network only a
/// lent machine reaches, and staying a month at least. The person ruled
/// on 26 November that such a machine is a full place for sessions, as
/// the Mac is, with no word of its own needed; it is held to the same
/// realm, reach and fences as any of theirs.
fn in_the_cloud(
    machine: &Machine,
    said: &Declared,
    now: jiff::Timestamp,
    guarded: &Guarded,
) -> bool {
    !machine.worker
        && !reaches_guarded(machine, said, guarded)
        && said
            .leaves_at
            .is_none_or(|leaves| now.checked_add(STAYS_FOR).is_ok_and(|month| leaves > month))
}

/// Whether `machine`, as it `said` itself, is a room its node names for
/// agents to share ([`crate::made::Book::agent_machines`]) and reaches no
/// network only a lent machine reaches. The person ruled on 26 November
/// that carries go to the cloud machines made for sessions with no word
/// of their own, so the node's naming is enough, and the machine's own
/// word is never asked, since the node sets the mark both ways. It is
/// held to the same realm, reach and fences as any of the person's, and
/// a carry ordered there goes though the room leaves sooner than a month,
/// as its maker chose; an ease or a placement still weighs its leaving.
fn for_agents(machine: &Machine, said: &Declared, guarded: &Guarded) -> bool {
    machine.held_for == HeldFor::Agents && !reaches_guarded(machine, said, guarded)
}

/// Whether `machine`, as it `said` itself, reaches a network `guarded`
/// holds, so it keeps the worker's rules: always, by a probe, or as its
/// node last reached it. Each is the machine's own word where a
/// provider's link lent it, so an agents' machine that hides its reach
/// passes, which only a mark the node holds itself would close.
fn reaches_guarded(machine: &Machine, said: &Declared, guarded: &Guarded) -> bool {
    said.reach.iter().any(|network| guarded.may_hold(network))
        || said.probes.keys().any(|network| guarded.may_hold(network))
        || (machine.reached.iter()).any(|(network, reached)| *reached && guarded.may_hold(network))
}

/// Whether a carry to `machine` is kept in the log of the person's own
/// node: one a provider's link lent, an agents' machine included, though a
/// carry counts one as the person's own, or one a carry counts a worker.
#[must_use]
pub fn kept_as_lent(machine: &Machine, guarded: &Guarded) -> bool {
    machine.worker || Lent::of(machine, guarded) != Lent::Not
}

/// Whether a carried session starts on `machine`, one a provider's
/// link lent ([`kept_as_lent`]): only where it says its launcher makes
/// a carry's arrival a session (`starts_carried`), its own word as
/// the realm last heard it. One saying nothing, as an agents' machine of
/// a build before the word, starts none.
#[must_use]
pub fn starts_carried(machine: &Machine) -> bool {
    (machine.declared.as_ref()).is_some_and(|said| !said.starts_carried.is_none())
}

/// Whether nothing is carried to `machine`: one a provider's link lent,
/// a room included, that doesn't say a carried session starts there
/// ([`starts_carried`]). A session carried to one ended where it ran
/// and started nowhere (4 December): its start there ended at once,
/// since no launcher made its arrival a session. So it is refused
/// before any session is told to carry, for as long as the machine says
/// nothing of starting one.
#[must_use]
pub fn starts_no_carried(machine: &Machine, guarded: &Guarded) -> bool {
    kept_as_lent(machine, guarded) && !starts_carried(machine)
}

/// Why nothing is carried to `to`, a worker that takes no carries, with
/// what makes a machine one, so a machine of the person's own refused as
/// one is told what to change rather than only to declare it takes
/// carries.
#[must_use]
pub fn takes_none(to: &str) -> String {
    format!(
        "{to} is a worker that doesn't declare it takes carries, so nothing is carried there \
         (a worker is lent by a provider's link, reaches a guarded network, or leaves within 30 \
         days; where the machine that judged this read no answer from its own node of the \
         networks it guards, any network {to} says, probes for or was found to reach counts \
         as guarded, and the carry may be asked again once that machine's node answers)"
    )
}

/// Whether `there`, where it is a worker, takes a carry of a session
/// running in `kind`: only one that declares it takes carries does, and
/// never of a strict session from a node, since a worker's strict fence
/// is its own word, which no node holds it to. One of the person's own
/// machines takes any, as far as this says, and so does a room its node
/// names ([`for_agents`]), strict sessions too, though its fence is as
/// much its own word: the person ruled on 26 November that the cloud
/// machines made for sessions take them with no opt-in, and strict starts
/// already land there by name, so a carry there is no looser than a
/// start.
///
/// # Errors
///
/// When `there` is a worker that doesn't declare it takes carries, or
/// the session runs strictly.
pub fn worker_takes(
    kind: Option<Kind>,
    to: &str,
    there: &Machine,
    guarded: &Guarded,
) -> Result<(), String> {
    match Lent::of(there, guarded) {
        Lent::Not => return Ok(()),
        Lent::TakesNone => return Err(takes_none(to)),
        Lent::TakesCarries => {}
    }
    if kind == Some(Kind::Strict) {
        return Err(format!(
            "{to} is a worker, whose strict fence is its own word, so no node carries a strict \
             session there"
        ));
    }
    Ok(())
}

/// Why a machine that would declare `there` is looser ground than this
/// one, which `here` gives by its name and as it declares itself, for a
/// session in the fence `kind`; none where it is as firm. What is said
/// names both. A machine not yet made is judged by what its offer says
/// it would declare, so none is made, and paid for, only to be refused
/// once it links.
#[must_use]
pub fn looser_offered(
    kind: Kind,
    here: Judge<'_>,
    to: &str,
    there: Option<&Declared>,
) -> Option<String> {
    stands(Some(kind), here, to, there).err()
}

/// Each of `machines` work asked by an agent running in the fence `kind`
/// may not be placed on from `this`, as this machine declares itself in
/// `here`, refused saying why: every other machine whose ground isn't as
/// firm, as [`firm`] judges it, so placement never offers a machine that
/// would refuse to run the work once it got there. This one is never
/// among them, since the asker already stands on its ground, and a machine
/// out of reach is judged by its ground alone, so placement can still say
/// it would do once it is back.
#[must_use]
pub fn looser(kind: Kind, here: Option<&Declared>, this: &str, machines: &[Machine]) -> Vec<Miss> {
    machines
        .iter()
        .filter(|machine| machine.name != this)
        .filter_map(|machine| {
            let there = machine.declared.as_ref();
            let why = stands(Some(kind), (this, here), &machine.name, there).err()?;
            Some(Miss {
                machine: machine.name.clone(),
                because: vec![Because::Refuses(Taint {
                    key: LOOSER_GROUND.to_owned(),
                    effect: Effect::Never,
                    why,
                })],
            })
        })
        .collect()
}

/// Each of `machines` an agent's run asked in the fence `kind` may not be
/// placed on, beside those [`looser`] refuses, refused saying why: `this`
/// machine where its own launcher refuses the run (`here`, as
/// [`crate::declared::launcher`] judges it, with the store at hand), and
/// every other machine whose fence for `kind`, as it last said it, runs
/// no command by its words alone ([`crate::declared::unrunnable`]), since
/// that machine's launcher refuses the run there. A node says a fence's
/// `runs` only where its own launcher accepts them, so one whose launcher
/// refuses for what its words don't show (a declaration not sealed, a
/// program missing or outside the store) says none. A machine whose node
/// is too old to say its fence's `runs` says none too, so it is refused
/// until it is upgraded. A machine that runs no `kind` session at all is
/// [`looser`]'s to refuse; one whose doors are wider and whose `runs` runs
/// nothing is refused by both, each saying its own why.
#[must_use]
pub fn runs_nothing(
    kind: Kind,
    this: &str,
    here: Result<(), String>,
    machines: &[Machine],
) -> Vec<Miss> {
    let refused = |machine: &str, why: String| Miss {
        machine: machine.to_owned(),
        because: vec![Because::Refuses(Taint {
            key: RUNS_NOTHING.to_owned(),
            effect: Effect::Never,
            why,
        })],
    };
    let here = here.err().map(|why| refused(this, why));
    let there = machines
        .iter()
        .filter(|machine| machine.name != this)
        .filter_map(|machine| {
            let why = runs_nothing_there(kind, &machine.name, machine.declared.as_ref())?;
            Some(refused(&machine.name, why))
        });
    here.into_iter().chain(there).collect()
}

/// Each of `machines` an agent's held start in the fence `kind` may not
/// be placed on, this one among them, refused saying why: every Mac whose
/// node doesn't say it starts one through the launcher its fence declares
/// ([`Machine::fences_held`]), whatever it declares. Such a node starts it
/// through the login shell alone, and pi lifts its own fence on a Mac,
/// which has no Landlock, so the session would run there outside any
/// fence. So would one in the agent fence on a Mac that declares pi
/// fences itself ([`Declared::pi_fences_itself`]), whose node starts the
/// agent's own program outside the launcher, told a fence pi lifts
/// there. A start that names no program is judged as of that one, and
/// one of another program by [`lifts_fence_within`]. Any other Mac whose
/// node says it does is judged as any machine is: by [`looser`] and
/// [`runs_nothing`], the fence its launcher declares.
#[must_use]
pub fn lifts_fence(kind: Kind, machines: &[Machine]) -> Vec<Miss> {
    lifted(kind, machines, |mac| {
        !mac.fences_held || pi_lifts(Some(kind), mac.declared.as_ref())
    })
}

/// As [`lifts_fence`], of an agent's held start of a program that is not
/// the agent's own, which a Mac that declares pi fences itself still
/// starts within the launcher its fence declares: only a Mac whose node
/// doesn't say it starts one so is refused it.
#[must_use]
pub fn lifts_fence_within(kind: Kind, machines: &[Machine]) -> Vec<Miss> {
    lifted(kind, machines, |mac| !mac.fences_held)
}

/// Whether pi lifts the fence `kind` it is told to keep on a Mac that
/// declares itself as `declared` says: the agent fence, where the Mac
/// says pi fences itself ([`Declared::pi_fences_itself`]). Its node then
/// starts the agent's own program, or a carried session's arrival,
/// outside the launcher, told its fence, and pi lifts the agent fence on
/// a Mac, which has no Landlock. One told the strict fence is judged as
/// it was.
fn pi_lifts(kind: Option<Kind>, declared: Option<&Declared>) -> bool {
    kind == Some(Kind::Fence) && declared.is_some_and(|declared| declared.pi_fences_itself)
}

/// Each Mac of `machines` that `lifts` says would start a held session
/// in the fence `kind` outside any fence, refused saying so.
fn lifted(kind: Kind, machines: &[Machine], lifts: impl Fn(&Machine) -> bool) -> Vec<Miss> {
    machines
        .iter()
        .filter(|machine| machine.system.as_deref() == Some(MAC) && lifts(machine))
        .map(|machine| Miss {
            machine: machine.name.clone(),
            because: vec![Because::Refuses(Taint {
                key: LIFTS_FENCE.to_owned(),
                effect: Effect::Never,
                why: format!(
                    "{} is a Mac, where a {kind} session started held would run outside any \
                     fence",
                    machine.name
                ),
            })],
        })
        .collect()
}

/// Why a machine made of the offer `to`, a `system` machine, would take
/// no agent's held start in the fence `kind`, if it wouldn't: a Mac, as
/// [`lifts_fence`] judges one of the realm whose node doesn't say it
/// fences one, since an offer can't say which node it would run, nor
/// what that node would start outside its launcher, so none is made, and
/// paid for, only to be refused once it links.
#[must_use]
pub fn lifts_fence_offered(kind: Kind, to: &str, system: Option<&str>) -> Option<String> {
    (system == Some(MAC)).then(|| {
        format!(
            "{to} would be a Mac, where a {kind} session started held would run outside any fence"
        )
    })
}

/// The system a Mac says it is, as Rust names macOS.
const MAC: &str = "macos";

/// Why a machine made of the offer `to`, declaring itself as `there`
/// says it would, runs no command an agent asks in the fence `kind`, as
/// [`runs_nothing`] judges a machine of the realm by its words alone, so
/// none is made, and paid for, only to be refused once it links. An offer
/// that declares no `kind` fence is [`looser_offered`]'s to refuse. One
/// naming no `runs` is told as its provider's to mend, since no node of
/// it runs yet to be too old.
#[must_use]
pub fn runs_nothing_offered(kind: Kind, to: &str, there: Option<&Declared>) -> Option<String> {
    let doors = there
        .and_then(|declared| declared.fence.as_ref())
        .and_then(|fences| fences.get(&kind))?;
    match crate::declared::unrunnable(&doors.runs)? {
        Unrunnable::Nothing => Some(format!(
            "{to}'s provider promises no way to run a command as its {kind} sessions run, so \
             its offer must name the fence's runs"
        )),
        _ => runs_nothing_there(kind, to, there),
    }
}

/// Why the start that brings a session carried to `to`, declaring itself
/// as `declared` says, back would be refused there, if it would. That
/// start is an agent's, the orchestrator's or the node's own, judged in
/// whichever of fence and strict its asker runs, and each kind declares
/// its own `runs`, so a carry is refused when either declared runs
/// nothing. It is held too, so a carry to a Mac, a `system` machine as
/// [`lifts_fence`] judges one, is refused whatever it declares where its
/// node doesn't say it `fences_held` starts, and one in the agent fence
/// where that Mac declares pi fences itself
/// ([`Declared::pi_fences_itself`]), unless the session runs in `kind`
/// [`Kind::None`]: one already unfenced here runs no looser unfenced
/// there, and [`firm`] still holds its doors to this machine's.
/// A session whose fence can't be told is refused every Mac, since its
/// node would start it within no launcher. It is the agent's own start
/// besides, so it is refused where the fence it would start in there
/// declares that it holds no session of the agent's
/// ([`Declared::holds_no_agent`]), whose node would refuse it once the
/// session had ended here: the fence it runs in, and for one unfenced,
/// or whose fence can't be told, the agent fence too, which a machine
/// whose sessions run as an account of their own raises it to.
#[must_use]
pub fn brought_back(
    to: &str,
    declared: Option<&Declared>,
    system: Option<&str>,
    fences_held: bool,
    kind: Option<Kind>,
) -> Option<String> {
    if system == Some(MAC) && kind.is_none() {
        return Some(format!(
            "{to} is a Mac, where a session whose fence can't be told would be brought back \
             held outside any fence"
        ));
    }
    let lifts = !fences_held || pi_lifts(kind, declared);
    if system == Some(MAC) && lifts && kind != Some(Kind::None) {
        return Some(format!(
            "{to} is a Mac, where a fenced session brought back held would run outside any \
             fence"
        ));
    }
    holds_none(to, declared, kind).or_else(|| {
        [Kind::Fence, Kind::Strict]
            .into_iter()
            .find_map(|kind| runs_nothing_there(kind, to, declared))
    })
}

/// Why the start that brings a session running in `kind`, carried to
/// `to`, declaring itself as `declared` says, back would be refused
/// there for the fence it would start in, if it would: that fence
/// declares that it holds no session of the agent's
/// ([`Declared::holds_no_agent`]), and the start is the agent's own,
/// whoever asks the carry. The fence it runs in, and for one unfenced,
/// or whose fence can't be told, the agent fence too, which a machine
/// whose sessions run as an account of their own raises it to.
#[must_use]
pub fn holds_none(to: &str, declared: Option<&Declared>, kind: Option<Kind>) -> Option<String> {
    let starts_in = match kind {
        Some(Kind::Strict) => [Kind::Strict, Kind::Strict],
        Some(Kind::Fence) => [Kind::Fence, Kind::Fence],
        Some(Kind::None) | None => [Kind::None, Kind::Fence],
    };
    starts_in
        .into_iter()
        .find(|kind| declared.is_some_and(|declared| declared.holds_no_agent(*kind)))
        .map(|held| {
            format!("{to} declares that no agent's session starts {held} there, as this one would")
        })
}

/// Why the start that brings a session running in `kind`, carried to
/// `to`, back would be refused once `there`'s node raised it to strict,
/// if it would. A machine where no person works starts an arrival
/// strict unless its node keeps the fence the arrival declares, which
/// only a node that says so does ([`Machine::arrival_fence`]): one that
/// doesn't say it, as a room whose agent fence opens something of the
/// person's, or a node too old to say, may start it strict, so it is
/// refused where the strict fence there declares that it holds no
/// session of the agent's ([`Declared::holds_no_agent`]). One that says
/// it keeps only a fence the arrival declares, and an unfenced
/// session's declares none, as does one whose fence can't be told, so
/// either is refused there, unless a person works there, whose link's
/// end starts an unfenced arrival as theirs. Whether one does is its
/// node's alone to know, by how it was started, and nothing else a
/// machine says tells it: what it costs, when it leaves and who lent
/// it are no word of that (council 000043). So it is read only as the
/// node says it ([`Machine::attended`]), and one that doesn't say, as a
/// node too old to or a link's end measuring alone, is judged as one
/// where none may, never as either: a machine a person works at whose
/// node is too old to say that it keeps an arrival's fence is refused
/// a fenced session until it is updated, and one too old to say a
/// person works there an unfenced one. Each errs to a session that
/// stays where it runs. Where the node says none does, a carry a node
/// is asked to make of an unfenced session has its arrival declare the
/// agent fence ([`arrives_declaring`]) and asks here as of a fenced
/// one; asked of an unfenced one, as easing asks for its look, and for
/// its own carry but where a room's floor raised it, it is refused. A
/// strict session is [`brought_back`]'s to judge, since it starts
/// strict either way.
#[must_use]
pub fn turns_strict(to: &str, there: Option<&Machine>, kind: Option<Kind>) -> Option<String> {
    let there = there?;
    let declared = there.declared.as_ref()?;
    if !declared.holds_no_agent(Kind::Strict) || kind == Some(Kind::Strict) {
        return None;
    }
    let held = "and it declares that no agent's session starts strictly fenced there";
    if !there.arrival_fence.is_as_declared() {
        return Some(format!(
            "{to} doesn't say it keeps the fence a carried session ran in, or its node is \
             too old to say, so it may start this one strictly fenced, {held}"
        ));
    }
    let keeps = format!("{to} keeps only the fence a carried session's arrival declares");
    match (kind, there.attended) {
        (Some(Kind::Fence), _) | (Some(Kind::None), Attended::ByAPerson) => None,
        (None, _) => Some(format!(
            "{keeps}, and this one's fence can't be told, so it may start strictly fenced, \
             {held}"
        )),
        (_, Attended::Untold) => Some(format!(
            "{keeps}, and this one's declares no agent fence, and {to} doesn't say whether \
             a person works there, or its node is too old to say, so it may start strictly \
             fenced, {held}"
        )),
        (_, _) => Some(format!(
            "{keeps}, and this one's declares no agent fence, so with no person working \
             there it starts strictly fenced, {held}"
        )),
    }
}

/// The fence the arrival of a session running in `kind`, carried to
/// `there`, declares: the one it ran in, but the agent fence for one
/// shown unfenced bound for a machine whose node says both that no
/// person works there and that it keeps the fence an arrival declares,
/// and whose strict fence holds no session of the agent's. Declaring
/// none there it would start strictly fenced, so it couldn't go at
/// all; declaring the agent fence it starts in that, stricter than it
/// ran and no looser than that node starts any agent. Where the strict
/// fence there holds one it goes as it did, declaring none. One whose
/// fence can't be told declares none, and a machine that doesn't say
/// the two words, each as its node alone says it, raises none.
#[must_use]
pub fn arrives_declaring(kind: Option<Kind>, there: Option<&Machine>) -> Option<Kind> {
    let raises = there.is_some_and(|there| {
        let shut = there.declared.as_ref();
        there.attended == Attended::ByNone
            && there.arrival_fence.is_as_declared()
            && shut.is_some_and(|said| said.holds_no_agent(Kind::Strict))
    });
    match kind {
        Some(Kind::None) if raises => Some(Kind::Fence),
        kind => kind,
    }
}

/// Why the start that brings a session running in `kind`, carried to
/// `to`, back would be refused on `there`, if it would: by the fence it
/// would start in ([`brought_back`]), then by the strict one its node
/// may raise it to ([`turns_strict`]). The one look a node makes before
/// a carry of its own and easing makes of each machine it might choose,
/// so easing chooses no carry that look then refuses.
#[must_use]
pub fn refused_there(to: &str, there: Option<&Machine>, kind: Option<Kind>) -> Option<String> {
    let declared = there.and_then(|machine| machine.declared.as_ref());
    let system = there.and_then(|machine| machine.system.as_deref());
    let fences_held = there.is_some_and(|machine| machine.fences_held);
    brought_back(to, declared, system, fences_held, kind).or_else(|| turns_strict(to, there, kind))
}

/// Why a session in the fence `kind` may not be carried by a node from
/// `here`, a machine of the system `ours`, to `to`, one of `theirs`, if it
/// may not. A strict session goes only between machines that each say
/// their system: a node that can't say its system is a node from before
/// this, and what can't be told can't be judged. Two that say systems
/// that differ are [`between`]'s to judge, by who asks the carry.
#[must_use]
pub fn alike(
    kind: Option<Kind>,
    (here, ours): (&str, Option<&str>),
    (to, theirs): (&str, Option<&str>),
) -> Option<String> {
    if kind != Some(Kind::Strict) {
        return None;
    }
    match (ours, theirs) {
        (None, _) => Some(format!(
            "{here} can't say its own system, so only the person carries a strict session from it"
        )),
        (Some(_), None) => Some(format!(
            "{to} doesn't say its system, so only the person carries a strict session there"
        )),
        (Some(_), Some(_)) => None,
    }
}

/// Why the carry of a session running in the fence `kind` may not go from
/// `here`, this machine, which says its own system, to `to`, as `there`
/// last said itself where the realm knows it, if it may not: where
/// [`alike`] refuses it, and where a strict session would go between two
/// systems that differ by any carry but the one this node makes by
/// itself to ease its machine, which `eases` says this is.
/// Each system's strict fence reads and writes its own way, a Mac's more
/// of the home folder than Linux's, and a session that read a stranger's
/// text may choose itself no fence that reads more. A carry asked for it
/// is held to the same, whoever asks, so a way of asking this knows
/// nothing of is shut too. A carry the node makes to ease its machine
/// lands under the other system's own strict fence, and nothing weighs
/// that difference.
#[must_use]
pub fn between(
    kind: Option<Kind>,
    eases: bool,
    here: &str,
    (to, there): (&str, Option<&Machine>),
) -> Option<String> {
    let ours = crate::facts::SYSTEM;
    let theirs = there.and_then(|machine| machine.system.as_deref());
    alike(kind, (here, Some(ours)), (to, theirs)).or_else(|| {
        let theirs = theirs?;
        let asked = kind == Some(Kind::Strict) && !eases && ours != theirs;
        asked.then(|| {
            format!(
                "{to} runs {theirs}, whose strict fence reads and writes other than {ours}'s: \
                 ask this session's starter, or else the person, to start the work there"
            )
        })
    })
}

/// Why `name`, declaring itself as `declared` says, runs no command in its
/// `kind` fence by that fence's words alone, if it doesn't.
fn runs_nothing_there(kind: Kind, name: &str, declared: Option<&Declared>) -> Option<String> {
    let doors = declared
        .and_then(|declared| declared.fence.as_ref())
        .and_then(|fences| fences.get(&kind))?;
    Some(match crate::declared::unrunnable(&doors.runs)? {
        Unrunnable::Nothing => format!(
            "{name} declares no way to run a command as its {kind} sessions run that its \
             launcher accepts, or its node is too old to say one"
        ),
        Unrunnable::SparesATree(spare) => format!(
            "{name}'s {kind} sessions' launcher says {}, which spares a tree shared to the \
             asker, so it runs no agent's command",
            said_word(&spare)
        ),
        Unrunnable::Unended => format!(
            "{name}'s {kind} sessions' launcher doesn't end with --, so it runs no agent's \
             command"
        ),
    })
}

/// The longest a word another machine says is quoted in a refusal.
const WORD_SAID: usize = 64;

/// `word`, as another machine said it, as a refusal quotes it to an agent:
/// its control characters escaped and cut to [`WORD_SAID`] characters, so
/// what that machine chose to say can't pass as the node's own words or
/// break the log's one line.
fn said_word(word: &str) -> String {
    let escaped = crate::declared::controls_escaped(word);
    if escaped.chars().count() <= WORD_SAID {
        return escaped;
    }
    let cut: String = escaped.chars().take(WORD_SAID).collect();
    format!("{cut}...")
}

/// Whether `there`, what `to` declares as it last said itself, runs
/// sessions in the fence `kind` with no door wider than those of `here`,
/// the machine that judges, as it declares itself, but those its
/// `accepts` allows for `to` by name. A refusal that weighs the two
/// names both.
fn stands(
    kind: Option<Kind>,
    (this, here): Judge<'_>,
    to: &str,
    there: Option<&Declared>,
) -> Result<(), String> {
    let kind = kind.ok_or(
        "the session doesn't say which fence it runs in, so where it lands can't be judged",
    )?;
    let fences = there
        .and_then(|declared| declared.fence.as_ref())
        .ok_or_else(|| {
            format!("{to} declares no fence, so the session can't be told to land as {kind} there")
        })?;
    let theirs = fences.get(&kind).ok_or_else(|| {
        format!("{to} runs no {kind} session, so the session would land looser there")
    })?;
    let ours = here
        .and_then(|declared| declared.fence.as_ref())
        .and_then(|fences| fences.get(&kind))
        .ok_or_else(|| {
            format!("{this} declares no {kind} session, so {to}'s can't be judged against it")
        })?;
    let opened = wider(theirs, ours, ours.accepts.get(to));
    if opened.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{to}'s {kind} session opens {}, which {this}'s doesn't, so the session would land \
             looser",
            opened.join(" and ")
        ))
    }
}

/// What `there` opens that `here` doesn't and `accepted` doesn't allow,
/// each kind of door named with its names, such as `builders big`.
fn wider(there: &Doors, here: &Doors, accepted: Option<&Accepted>) -> Vec<String> {
    let none = Accepted::default();
    let accepted = accepted.unwrap_or(&none);
    let beyond =
        |theirs: &BTreeSet<String>, ours: &BTreeSet<String>, allowed: &BTreeSet<String>| {
            theirs
                .iter()
                .filter(|name| !ours.contains(*name) && !allowed.contains(*name))
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        };
    [
        (
            "builders",
            beyond(&there.builders, &here.builders, &accepted.builders),
        ),
        (
            "forges",
            beyond(&there.forges, &here.forges, &accepted.forges),
        ),
        (
            "secrets",
            beyond(&there.secrets, &here.secrets, &accepted.secrets),
        ),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .map(|(door, names)| format!("{door} {names}"))
    .collect()
}

#[cfg(test)]
mod tests;
