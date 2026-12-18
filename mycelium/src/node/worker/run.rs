//! A run a worker's session asks of a worker beside its own, of the machine
//! that made its own ([`maker`]), or through that machine of one this node
//! can name no other way ([`through`]), on the worker socket, since a
//! worker's session has no node socket to ask one through. The node places
//! it as it places any run and hands it to the link reaching that machine,
//! whose end there judges for itself whether the machine that made it said
//! this machine was given the run's quest, or made this one too, and runs
//! it strictly fenced or refuses it in its own words.
//!
//! Only a worker's session asks one: a hold the node itself says it started
//! looser than strict, on a machine whose sessions run as an account of
//! their own and that keeps which machine made it, as a sprout beside is
//! asked ([`sprout::said_looser`]). Anywhere else the far end would take
//! the run as its maker's, or what says the hold's fence and the session's
//! quest would be the asker's to write, so it is refused before any machine
//! is named.
//!
//! Who asks is never what the ask says, as for a sprout
//! ([`super::sprout`]): the kernel names the asking process, the
//! node's own record of the holds names the one it runs below, and
//! the node's own listing names the one session in that hold. The
//! quest is that session's own word, as its presence says, as a
//! lend's is ([`super::lend`]), and never the ask's, so a session
//! asks a run under the quest it says it works on, which the machine asked
//! runs it for only where both workers were given it, and else for no
//! quest, in a scratch it keeps for the asking machine alone; one that says
//! none asks no run. The ask carries a worker and a command, so nothing a
//! session adds names a folder, a fence, a quest or a need, and it runs
//! nothing on this machine: only a worker beside this one, as a sprout may
//! name one ([`sprout::lacking`]), the machine that made this one, or a
//! machine asked through that one, is asked.
//!
//! In place of a command an ask may name an act, which the machine
//! it names declares ([`crate::acts`]): asked by the same session,
//! proved the same way, of the same machines by the same roads, as
//! the act's name, its machine and that session's address alone. A
//! worker's session asks an act on the declaring machine's word and
//! no other: nothing here weighs which acts it may ask, since no
//! word of an asker's reaches what an act runs.
//!
//! Beside its command an ask may name a commit
//! ([`crate::run::at_commit`]): the machine it names lays that commit
//! of a repository it declares and runs the command there. It is
//! asked by the same roads as any run of a session's, as the run the
//! node's own socket takes, its command beside its commit, so a
//! session on a worker machine asks what one on a machine made for
//! the person asks (the person: "cloud machines
//! and non cloud machines need to be treated the same"). Where the
//! commit is fetched from stays the word of the machine that lays
//! it, and the run is strictly fenced there whoever asks.
//!
//! And an ask may say the code it runs is a stranger's
//! ([`crate::run::stranger`]): the session's own mark, which the
//! machine asked runs only through the words it declares for one.
//! It is handed on only to a machine this node keeps as saying those
//! words, and an act said one is refused. One that is laid says so
//! under a key of its own, `laid_stranger`, in `laid`'s place
//! ([`crate::wire::Laid::stranger`]).
//!
//! A worker beside this one that a run names and no link here
//! reaches is waited for where its link is only on its way back
//! ([`awaited`]), and is asked through no other machine.
//!
//! A run may say too the cores it needs and the taints it tolerates
//! ([`Counted`]). Its cores go beside its work ([`Run::cores`]) for
//! the launcher it goes through on the machine it names, whose door
//! counts it by them: this node weighs none, since it holds no
//! fresh word of another machine's queue. Its taints go in its
//! work, as a run's at the node's own socket do. An act, or an ask
//! of a run laid before, that says either is refused, since neither
//! is a run to count.

use std::num::NonZeroU32;
use std::sync::Arc;

use serde::Deserialize;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::mpsc;

use super::super::{Shared, Vouched, hand_on_run, run_asked, write};
use super::{Reply, own, sprout};
use crate::acts;
use crate::declared::Kind;
use crate::placement::{Need, Work};
use crate::run::at_commit::{self, At};
use crate::share::exchange::Places;
use crate::share::ledger::is_quest;
use crate::store::Store;
use crate::wire::{Act, By, Laid, OfLaid, Ran, Run};

/// The most bytes of a command a run takes, its words joined by
/// spaces, as a sprout's are measured: what to run, not a file sent
/// as one, nor words without end.
const COMMAND_MOST: usize = 8192;

/// A run as the worker socket takes it: the worker beside this one it runs
/// on and its command, the commit it runs that command at where it names
/// one, or the act it names in a command's place, the cores it needs and
/// the taints it tolerates, nothing else. Any other field refuses the ask,
/// so nothing a session adds can name a folder, a quest, a fence or what
/// else a machine must be.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Running {
    /// The worker beside this one it runs on.
    on: String,
    /// The command and its arguments; none where it names an act.
    #[serde(default)]
    command: Vec<String>,
    /// The act it asks in a command's place, by the name the machine
    /// it runs on declares it under.
    #[serde(default)]
    act: Option<String>,
    /// The one word that act is asked with, where its machine says
    /// it takes one ([`acts::takes`]): an act's alone, and handed on
    /// as it was said for the machine that declares the act to judge.
    #[serde(default)]
    with: Option<String>,
    /// How many bytes of input follow its ask, for that act, where
    /// its machine says it is fed ([`acts::input`]): an act's
    /// alone, in the lines a fed run's input comes by
    /// ([`run_asked`]), and handed on by its count for the machine
    /// that declares the act to judge.
    #[serde(default)]
    fed: Option<u64>,
    /// Whether this node keeps that act: writes it down, answers
    /// its name at once and asks its machine until its program has
    /// run to an end there ([`kept`]). An act's alone.
    #[serde(default)]
    kept: bool,
    /// The commit its command runs at, which the machine it runs on
    /// lays first: none beside an act.
    #[serde(default)]
    commit: Option<At>,
    /// Whether the code it runs is not the person's own.
    #[serde(default)]
    stranger: bool,
    /// The command it lays in a command's place, where it is laid
    /// ([`Laid`]): held on the machine it names, so it outlives its
    /// asker.
    #[serde(default)]
    laid: Option<Laid>,
    /// The stranger's command it lays, in `laid`'s place: a node
    /// from before the key refuses the ask, where it would lay a
    /// run said a stranger's beside `laid` in a scratch it takes
    /// away under it. Said, it is a laying meant: null is no ask.
    #[serde(default, deserialize_with = "laying_said")]
    laid_stranger: Option<Laid>,
    /// The run laid before that it asks of, in a command's place
    /// ([`OfLaid`]): one whose name says the machine it names.
    #[serde(default)]
    ran: Option<OfLaid>,
    /// The cores it needs, where it says some: a run's alone.
    #[serde(default)]
    cores: Option<NonZeroU32>,
    /// Each taint it tolerates, by its key: a run's alone.
    #[serde(default)]
    tolerates: Vec<String>,
}

/// What a run says of how it is counted: the cores it needs, where
/// it says some, and each taint it tolerates.
type Counted = (Option<NonZeroU32>, Vec<String>);

/// Why an act, or an ask of a run laid before, that says cores or a
/// taint is asked nothing: neither is dropped, as no word of an
/// ask is.
const ONLY_A_RUNS: &str = "only a run says the cores it needs or what it tolerates, and this \
                           ask names an act or a run laid before, so nothing is asked: ask it \
                           without them";

/// Why an ask that lays a run under both its keys is asked nothing.
const LAYS_TWICE: &str = "a run lays one command, under `laid` or under `laid_stranger`, and \
                          this ask says both, so nothing is asked: ask again with one of \
                          them alone";

/// Reads a laying that is said: one, or no ask.
fn laying_said<'de, D: serde::Deserializer<'de>>(written: D) -> Result<Option<Laid>, D::Error> {
    Laid::deserialize(written).map(Some)
}

/// Answers a connection whose first ask is the run `asked`, for the
/// process `client`: why it isn't asked, in one line ([`asking`]); or
/// where it runs and then what it says as it goes, each as the node's
/// own socket writes it, until it ends ([`hand_on_run`]). An asker
/// that hangs up, or says anything more on `lines`, stops it, but
/// for the input of an act that is fed, which `lines` carry as
/// they do at the node's own socket; and so does this node's stop,
/// which its asker is told.
pub(super) async fn run<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Running,
    lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    // What this node keeps, or is asked to, waits on no link.
    if kept::is_asked(shared, &asked) {
        return kept::asked(shared, client, asked, lines, writing).await;
    }
    awaited::link(shared, client, &asked.on).await;
    match asking(shared, client, asked) {
        Ok((node, run, None)) => hand_on_run(&node, run, lines, writing).await,
        Ok((node, run, Some((maker, named)))) if run.fed.is_some() => {
            let stops = node.hears_stop(&run);
            let runs = |run, input| async move {
                through::asked(&node, (&maker, &named), run, Some(input)).await
            };
            run_asked::fed_by(run, lines.into_inner(), writing, stops, runs).await;
        }
        Ok((node, run, Some((maker, named)))) => {
            let mut stops = node.hears_stop(&run);
            let placing = Box::pin(through::asked(&node, (&maker, &named), run, None));
            let running = stops.unless_stopped(placing).await;
            run_asked::told(running, lines, writing, stops).await;
        }
        Err(why) => {
            // An asker that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(why)).await;
        }
    }
}

/// The run `asked` of the worker beside this one it names, or of the
/// machine that made this one ([`maker::names_it`]), as the node is asked
/// it, and the node as it asks it of itself; and, where it is asked through
/// the machine that made this one ([`through::machine`]), that machine and
/// the one named, which the run then needs: for the session in the hold the
/// process `client` runs in, while it is still the one that connected
/// ([`own::asker_hold`]), and for the quest the node's listing of that
/// session says, which goes with the run so the machine asked may judge it.
/// It needs that machine and nothing else of a machine, names no folder,
/// and is asked as an agent in the agent fence, which is as loose as a hold
/// that may ask one was started, and the machine asked runs it strictly
/// fenced whatever this says; one asked of the machine that made this one,
/// or through it, is asked as a strictly fenced agent's, and says so itself
/// where it is asked through it, since this node then places nothing. The
/// hold is held to no count of its runs here: the machine asked counts what
/// it runs for this one, and for all the workers beside it
/// ([`super::super::run_beside`]), and refuses past that in its own words,
/// so a count here would only refuse a run on a worker with none of this
/// hold's going.
///
/// # Errors
///
/// In one line, with nothing placed, counted, logged or asked of any
/// machine: where the command is empty or longer than
/// [`COMMAND_MOST`]; where it names an act and a command too, or an
/// act by what is no act's name; where it says a word with no act,
/// or one in no shape a word has; where it says input follows with
/// no act; where it names a commit beside an
/// act, or one in no shape a machine lays a commit by; where it
/// says a stranger's beside an act; where the
/// process runs in no hold here; where
/// that hold is none a worker's node itself says it started looser than
/// strict ([`sprout::said_looser`]), which is told nothing of the machines
/// here; where this machine keeps none as having made it, so is no agents'
/// machine; where the node lists no one session in the hold; where that
/// session says no quest, or one that is no quest's id; where the machine
/// named is none beside this one that a run may name ([`sprout::lacking`]),
/// this machine among them, isn't the machine that made this one and is
/// asked through it by nothing; where it is that machine, and no link here
/// reaches it now.
fn asking<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    mut asked: Running,
) -> Result<Asking<S>, String> {
    let (command, counted) = named_as_one_may(&mut asked)?;
    let Running {
        on: named,
        act,
        with,
        fed,
        commit,
        stranger,
        laid,
        ran,
        ..
    } = asked;
    let (hold, session, quest) = proved(shared, client)?;
    let (its_maker, through) = reached_by(shared, &hold, &named)?;
    // Who asked, where and for which quest: the record of runs keeps
    // the command, as it keeps any run's.
    let which = match &through {
        Some(maker) => format!(" through {maker}, which made {},", shared.machine),
        None if its_maker => format!(", which made {},", shared.machine),
        None => String::new(),
    };
    let what = asked_as(act.as_deref(), commit.is_some(), stranger);
    let what = what_is_asked(what, laid.as_ref(), ran.as_ref());
    said!(
        "{} in {hold} asks {what} on {named}{which} for {quest}",
        session.address
    );
    // Strict where a person's things may be, so placement sends it
    // to no looser ground than it asks as.
    let strict = its_maker || through.is_some();
    let by = By::Agent(if strict { Kind::Strict } else { Kind::Fence });
    let through = through.map(|maker| (maker, named.clone()));
    // One asked through another machine is placed by none here, so
    // it says for itself who asks, which that machine says again.
    let said_by = through.is_some().then_some(by);
    let run = if let Some(name) = act {
        an_act((name, with, fed), named, session.address.clone(), said_by)
    } else {
        Run {
            quest: Some(quest),
            by: said_by,
            stranger: stranger.into(),
            ..a_run((named, counted), commit, command, (laid, ran))
        }
    };
    // Asked as the node, vouched for as the session the kernel named,
    // as a sprout is, since no client of the node's own socket asks.
    let node = vouching(shared, by, Some(session.id));
    Ok((node, run, through))
}

/// This node as it asks itself a run for the session `charged`,
/// judged `by`: with no client of its own socket, vouching who
/// asks.
fn vouching<S: Store>(shared: &Shared<S>, by: By, charged: Option<String>) -> Shared<S> {
    let mut node = shared.clone();
    (node.client, node.client_started) = (None, None);
    node.vouched = Some(Arc::new(Vouched {
        by,
        charged,
        unfenced: None,
        sprouted_from: None,
    }));
    node
}

/// Who asks a run on this socket, as this node proves them: the
/// hold the process `client` runs in, the one session the node
/// lists there, and the hypha that session's presence says it
/// works on.
///
/// # Errors
///
/// In one line, as [`asking`] says of each: where the process runs
/// in no hold here, that hold is none this node says it started
/// looser than strict, this machine keeps none as having made it,
/// the node lists no one session in the hold, or that session says
/// no hypha or what is no hypha's id.
fn proved<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
) -> Result<(String, crate::record::Session, String), String> {
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    // Judged before any machine is named, so a hold that asks none is
    // told nothing of the machines here.
    sprout::said_looser(shared, &hold).map_err(|why| {
        super::unlike::counted(shared, crate::unlike::Kind::RunFence, None);
        format!(
            "{why}, so {hold} asks no run on a room beside {}: only a hold its node says \
             it started looser than strict asks one",
            shared.machine
        )
    })?;
    // A machine keeping none as having made it is no agents' machine: one
    // it made would take its run as its maker's, unjudged.
    if matches!(
        shared.shares.as_deref().map(Places::maker),
        None | Some(Ok(None))
    ) {
        return Err(format!(
            "{} keeps no machine as having made it, so it is no room and none stands \
             beside it: {hold} asks no run",
            shared.machine
        ));
    }
    let session = sprout::listed_in(shared, &hold).map_err(|several| {
        if several {
            format!("more than one session is listed in {hold}, so whose run it is can't be told")
        } else {
            format!("no session is listed in {hold}, so no cell is there to ask a run")
        }
    })?;
    let Some(quest) = session.quest.clone() else {
        return Err(format!(
            "{} in {hold} says no hypha it works on, and a run asked of a room beside {} \
             names the hypha its session works on, so it asks no run",
            session.address, shared.machine
        ));
    };
    if !is_quest(&quest) {
        return Err(format!(
            "{} in {hold} says it works on what is no hypha's id, so it asks no run",
            session.address
        ));
    }
    Ok((hold, session, quest))
}

/// The road a run `hold` asks of the machine `named` goes by:
/// whether `named` is the machine that made this one
/// ([`maker::names_it`]), and, where it is asked through that
/// machine ([`through::machine`]), which machine that is. Neither,
/// and it is a worker beside this one that a run here may name.
///
/// # Errors
///
/// In one line, as [`asking`] says of each: where `named` is none
/// beside this one that a run may name, isn't the machine that
/// made this one and is asked through it by nothing; and where it
/// is that machine, and no link here reaches it now.
fn reached_by<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    named: &str,
) -> Result<(bool, Option<String>), String> {
    let its_maker = maker::names_it(shared, hold, named)?;
    // Read before what the machine lacks, which counts each refusal:
    // one asked through the machine that made this one is refused
    // nothing here.
    let through = (!its_maker).then(|| through::machine(shared, named));
    let through = through.flatten();
    let lacks = if its_maker || through.is_some() {
        None
    } else {
        sprout::lacking(shared, named, sprout::Asks::Run)?
    };
    if let Some((lacks, could_be)) = lacks {
        return Err(format!(
            "{named:?} is no room beside {} that a run here may name, since {lacks}, so \
             {hold} runs nothing there: {could_be}",
            shared.machine
        ));
    }
    Ok((its_maker, through))
}

/// Asks again the act `run` is, which this node kept for the
/// session `session` that asked it in `hold` ([`kept`]), fed
/// `input` where it is fed: by the road an act that session asked
/// now would go ([`reached_by`]), as a strictly fenced agent's
/// where it is asked of or through the machine that made this one,
/// the node vouching for the session it proved as it kept the act.
///
/// # Errors
///
/// Where no road reaches the machine it names now, as
/// [`reached_by`] says, and as the road it goes by refuses it.
pub(in crate::node) async fn asked_again<S: Store>(
    shared: &Shared<S>,
    (hold, session): (&str, Option<String>),
    mut run: Run,
    input: Option<run_asked::Input>,
) -> Result<(String, mpsc::Receiver<Ran>), String> {
    let named = run.work.needs.iter().find_map(|need| match need {
        Need::Machine(name) => Some(name.clone()),
        _ => None,
    });
    let named = named.unwrap_or_default();
    let (its_maker, through) = reached_by(shared, hold, &named)?;
    let strict = its_maker || through.is_some();
    let by = By::Agent(if strict { Kind::Strict } else { Kind::Fence });
    run.by = through.is_some().then_some(by);
    let node = vouching(shared, by, session);
    match through {
        Some(maker) => through::asked(&node, (&maker, &named), run, input).await,
        None => node.act(run, input).await,
    }
}

/// The command `asked` is held to a run's bounds by and what it
/// says of how it is counted, each taken out of it, where it names
/// what it asks as one may: what it runs
/// ([`names_what_is_laid`], [`names_what_runs`]), no act as a
/// stranger's run, cores and taints only with a run, a word only
/// with an act and in a word's shape ([`acts::takes::worded`]),
/// input only with an act, and where it runs
/// ([`names_where_it_runs`]).
///
/// # Errors
///
/// In one line, as each of those says.
fn named_as_one_may(asked: &mut Running) -> Result<(Vec<String>, Counted), String> {
    let acts = asked.act.is_some();
    // A stranger's laying is read as the laying it is, and both say
    // whose code it runs, whichever said so.
    if let Some(strangers) = asked.laid_stranger.take() {
        if asked.laid.is_some() {
            return Err(LAYS_TWICE.to_owned());
        }
        (asked.laid, asked.stranger) = (Some(strangers), true);
    }
    if let Some(laid) = asked.laid.as_mut().filter(|_| asked.stranger) {
        laid.stranger = crate::run::stranger::Whose::Strangers;
    }
    let counted = (asked.cores.take(), std::mem::take(&mut asked.tolerates));
    // What counts a run is never dropped: said of what is none,
    // nothing is asked.
    if (acts || asked.ran.is_some()) && (counted.0.is_some() || !counted.1.is_empty()) {
        return Err(ONLY_A_RUNS.to_owned());
    }
    // A word is never dropped: said with no act, nothing is asked.
    match asked.with.as_deref() {
        Some(_) if !acts => return Err(acts::takes::ONLY_AN_ACTS.to_owned()),
        Some(word) if !acts::takes::worded(word) => {
            return Err(acts::takes::SHAPELESS.to_owned());
        }
        Some(_) | None => {}
    }
    // Nor is input: this socket feeds an act alone.
    if asked.fed.is_some() && !acts {
        return Err(crate::run::fed::not_by_a_worker_socket());
    }
    let said = (std::mem::take(&mut asked.command), acts);
    let lays = (asked.laid.as_ref(), asked.ran.as_ref());
    let command = names_what_is_laid(said, lays, &asked.on)?;
    if asked.ran.is_none() {
        names_what_runs(&command, asked.act.as_deref())?;
    }
    if asked.stranger && acts {
        return Err(crate::run::stranger::no_act(&asked.on));
    }
    names_where_it_runs(asked.commit.as_ref(), acts, &asked.on)?;
    Ok((command, counted))
}

/// What the log says is asked: the `act` by its name, a run at a
/// `commit`, a `stranger`'s run, or a run.
fn asked_as(act: Option<&str>, commit: bool, stranger: bool) -> String {
    match act {
        Some(name) => format!("the act {name}"),
        None if commit => "a run at a commit".to_owned(),
        None if stranger => "a stranger's run".to_owned(),
        None => "a run".to_owned(),
    }
}

/// Whether an ask names what it runs as one may: a `command` of
/// [`COMMAND_MOST`] bytes at most, or an `act` by its name alone.
///
/// # Errors
///
/// In one line: where it names an act and a command too, an act by
/// what is no act's name, no command and no act, or a command too
/// long.
fn names_what_runs(command: &[String], act: Option<&str>) -> Result<(), String> {
    match act {
        Some(_) if !command.is_empty() => return Err(acts::NAMES_A_COMMAND.to_owned()),
        Some(name) if !acts::named(name) => return Err(acts::UNNAMED.to_owned()),
        None if command.is_empty() => return Err("nothing to run: name a command".to_owned()),
        Some(_) | None => {}
    }
    // Each word and the space before the next, so words of nothing
    // count too.
    if command.iter().map(|word| word.len() + 1).sum::<usize>() > COMMAND_MOST + 1 {
        return Err(format!(
            "a run's command may be {COMMAND_MOST} bytes at most, its words joined by \
             spaces, so nothing was asked"
        ));
    }
    Ok(())
}

/// Whether an ask names a `commit` as one may, of the machine
/// `named`: none, or one a machine lays a commit by, beside a
/// command and no act.
///
/// # Errors
///
/// In one line: where it names a commit beside an act, or one whose
/// repository or id is in no shape a machine lays a commit by, in
/// the words the machine named would refuse it with.
fn names_where_it_runs(commit: Option<&At>, acts: bool, named: &str) -> Result<(), String> {
    match commit {
        Some(_) if acts => Err(at_commit::BESIDE_AN_ACT.to_owned()),
        Some(at) if !at.shaped() => Err(at_commit::unshaped(named)),
        Some(_) | None => Ok(()),
    }
}

/// What the log says an ask is of: a run to lay, the laid run it
/// asks of, or `otherwise`, what it says of any other.
fn what_is_asked(otherwise: String, laid: Option<&Laid>, ran: Option<&OfLaid>) -> String {
    match (laid, ran) {
        (Some(laid), _) if laid.stranger.is_strangers() => "a stranger's run to lay".to_owned(),
        (Some(_), _) => "a run to lay".to_owned(),
        (_, Some(of)) => format!("of the laid run {}", of.name.escape_debug()),
        _ => otherwise,
    }
}

/// The run of `command` on the machine `named` and nowhere else,
/// saying beside its work the `cores` its asker said and tolerating
/// what that one said it `tolerates`, as the node's own socket takes
/// each: at `commit` where the ask names one, and with no command of
/// its own where it lays one, which a laying names inside itself, or
/// asks of a run laid before. One that says a commit and a laying
/// both is the node's to refuse, as it refuses one asked at its own
/// socket.
fn a_run(
    (named, (cores, tolerates)): (String, Counted),
    commit: Option<At>,
    command: Vec<String>,
    (laid, ran): (Option<Laid>, Option<OfLaid>),
) -> Run {
    let command = if laid.is_some() { Vec::new() } else { command };
    let work = a_machine(named, tolerates);
    let run = match commit {
        Some(at) => at.run(work, command),
        None => crate::run::asked(work, None, command),
    };
    Run {
        laid: laid.map(Box::new),
        ran: ran.map(Box::new),
        cores: cores.map(Into::into),
        ..run
    }
}

/// The command an ask is held to a run's bounds by: its own, or the
/// one it lays where it says `laid`, and none where it asks of a run
/// laid before, `ran`.
///
/// # Errors
///
/// In one line: where it lays a run or asks of one and names a
/// command of its own or an act too, or both; and where the run it asks of
/// isn't named as one laid on the machine `named`.
fn names_what_is_laid(
    (command, act): (Vec<String>, bool),
    (laid, ran): (Option<&Laid>, Option<&OfLaid>),
    named: &str,
) -> Result<Vec<String>, String> {
    if laid.is_none() && ran.is_none() {
        return Ok(command);
    }
    if !command.is_empty() || act || (laid.is_some() && ran.is_some()) {
        return Err(
            "a run that is laid names its command inside its laying, and an ask of one laid \
             before names none: this names a command of its own, an act, or both, so nothing \
             was asked"
                .to_owned(),
        );
    }
    if let Some(of) = ran {
        let on = crate::run::laid::named(&of.name).map(|(machine, _)| machine);
        if on != Some(named) {
            return Err(format!(
                "{:?} names no run laid on {named:?}: a laid run's name opens with its \
                 machine, and it is asked of that machine",
                of.name
            ));
        }
    }
    Ok(laid.map(|laid| laid.command.clone()).unwrap_or_default())
}

/// The act `name` on the machine `named` as the run it crosses as:
/// its name, the word it is asked `with` where one was said, the
/// bytes it is `fed` where its ask said some follow, its machine
/// and `asker`, the address this node proved of the session that
/// asks, said to be asked `by` where another machine places it; no
/// quest, as no command.
fn an_act(
    (name, with, fed): (String, Option<String>, Option<u64>),
    named: String,
    asker: String,
    by: Option<By>,
) -> Run {
    let mut run = Act {
        name,
        on: named,
        with,
        fed,
        kept: false,
    }
    .run();
    run.by = by;
    if let Some(act) = run.act.as_deref_mut() {
        act.asker = Some(asker);
    }
    run
}

/// Work that needs the machine `named` and nothing else of one, and
/// tolerates what its run said it `tolerates`.
fn a_machine(named: String, tolerates: Vec<String>) -> Work {
    Work {
        needs: vec![Need::Machine(named)],
        prefers: Vec::new(),
        tolerates,
        may_wait: false,
        lasts: None,
        fence: None,
    }
}

/// A run as [`asking`] answers it: the node as it asks it, the run,
/// and, where it is asked through the machine that made this one,
/// that machine and the machine named.
type Asking<S> = (Shared<S>, Run, Option<(String, String)>);

mod awaited;
mod kept;
mod maker;
mod through;

#[cfg(test)]
mod tests;
