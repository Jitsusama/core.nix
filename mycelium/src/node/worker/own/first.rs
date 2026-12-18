//! One hold of a machine follows a newly laid harness first, and the
//! rest wait on what becomes of it.
//!
//! A session's harness sees that another harness is laid, names its
//! hold's start at once ([`super::Naming`]) and quits, to start
//! again on it. Every session of a machine sees the same lay within
//! the same minutes, so a harness that starts nothing would end all
//! of them and leave the machine with none to say so. So of the
//! holds that ask their start at once under one lay, the node names
//! only the first ([`follows`]). Every other is refused with a mark
//! beside its reason, `lay`, which its harness reads in place of the
//! words: `waiting` while nothing is known of the first, so it asks
//! again, and `stopped` once the first didn't come back, so it runs
//! on as it is until a harness is laid anew.
//!
//! The first is back once a session is present in its hold from a
//! program the holder began after the naming, said by another
//! process than the one that asked ([`presented`]): its old program
//! is present until it quits, which proves nothing. From then every
//! hold is named its start. It didn't come back where its hold
//! ended, or where the node's one judge says the session isn't
//! presenting in the program its holder began since ([`settle`]).
//! Nor did it where its holder has kept, since the naming, that a
//! start of its program failed ([`didnt_start`]): a holder that
//! then falls back runs the command it held before, so a session
//! present in the hold while that file stands says nothing of the
//! start that was named. Counted as back, every other hold would be
//! named the same start, to fail the same way.
//! A first that takes its naming back went nowhere, and the next to
//! ask goes first; so does the next where a first still runs the
//! program it ran then a quarter of an hour on, having never quit.
//!
//! A first that didn't come back is begun again on the harness laid
//! before ([`laid_before`]): the node asks its own regrow of a
//! session whose hold ended, and any start of that session names
//! that harness to its launcher while the lay stands as lost. A
//! session that is then present on the laid harness itself, as one a
//! hand began again is, shows it starts after all, and the stop
//! lifts. A session never names a harness in the node's store for
//! itself ([`names_the_store`]): it would choose what fences it.
//!
//! Only a start at once that would otherwise be named is held so: a
//! naming refused for another reason is refused in its own words,
//! one that names a harness tree of its own follows no lay, and a
//! park names nothing at once. Known: holds woken together under a
//! harness that starts nothing each start on it, since a wake is no
//! naming.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;

use super::lay::{self, First, Lay, Verdict};
use super::{HARNESS_TREE, Naming, reopens_a_session, session_of, told_hold};
use crate::declared::Kind;
use crate::hold::Held;
use crate::node::Shared;
use crate::node::regrown::Asks;
use crate::node::worker::{Asked, NotPresenting, Reply, Said, reads};
use crate::store::Store;

/// How the lay stands for a hold refused its start, as its harness
/// reads it beside the reason.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Stands {
    /// Another hold went first and nothing is known of it: ask again.
    Waiting,
    /// The first didn't come back: ask no more until a harness is
    /// laid anew.
    Stopped,
}

/// What a connection that asks of its own hold is answered: as the
/// ask itself answers, or refused for the lay, with how it stands.
/// It is read by its `Err` field and never as a typed [`Reply`],
/// whose reader refuses a refusal with a word beside it.
#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum Answer {
    /// As the ask answers.
    As(Reply),
    /// Refused for the lay.
    ForTheLay {
        #[serde(rename = "Err")]
        why: String,
        lay: Stands,
    },
}

/// How long a first that still runs the program it ran as it was
/// named is waited on before the next hold goes first: it never
/// quit, so it says nothing of the harness. No bound of a wait that
/// works: a first that quits is judged by what becomes of it.
const NEVER_WENT: Duration = Duration::from_secs(15 * 60);

/// Why a first whose holder began a program since is lost.
pub(in crate::node::worker::own) const NOT_PRESENT: &str =
    "its session wasn't present from its new program";

/// How the reason opens of a first whose hold ended.
pub(in crate::node::worker::own) const ENDED: &str = "the hold ended";

/// How the reason opens of a first whose holder couldn't start it.
pub(in crate::node::worker::own) const UNSTARTED: &str = "its program didn't start";

/// What a first that didn't come back is left as.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Left {
    /// Its hold ended, so the node asks its session begun again.
    Ended,
    /// Its hold runs a program its session isn't presenting in, which
    /// the node's judge begins again once that stands still.
    ToItsJudge,
    /// Its holder couldn't start what was named, and the hold stands
    /// as the holder left it: on the command it held, or parked.
    ToItsHolder,
}

/// Why the hold `id` in `dir` is no hold back on a laid harness
/// though a session be present in it: its holder has kept, at or
/// after `named`, when a hold was named its start, that a start of
/// its program failed ([`crate::hold::outcome::unstarted`]). A
/// start named for the hold that succeeds takes that file away.
///
/// It says the node's own words and the system's number, where the
/// holder kept one, and never the error the holder kept: that names
/// a folder where the folder is what failed, a word of the session
/// that asked for it, and this goes out to every other hold.
fn didnt_start(dir: &Path, id: &str, named: &str) -> Option<String> {
    let tried = crate::hold::outcome::unstarted::read(dir, id)?;
    let at = |said: &str| said.parse::<jiff::Timestamp>().ok();
    let since = (at(&tried.at).zip(at(named))).is_some_and(|(failed, named)| failed >= named);
    let number = tried.errno.map(|number| format!(" (os error {number})"));
    since.then(|| format!("{UNSTARTED}{}", number.unwrap_or_default()))
}

/// The most bytes a refusal for the lay says.
const MOST: usize = 240;

/// The folders of holds whose lay awaits nothing: no hold went
/// first, or the first is back. A presence there settles nothing,
/// so none reads what is kept.
static SETTLED: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// Held by whoever reads what is kept of a lay and may keep it anew,
/// so of two holds that ask in one instant one goes first, and no
/// verdict is written over another. Nothing is awaited under it, and
/// what it guards takes no lock that is held around it.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// The one turn at what is kept of a lay ([`ONE_AT_A_TIME`]).
fn turn() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Says whether the lay kept in `held` `awaits` something.
fn awaits(held: &Path, awaits: bool) {
    let mut settled = SETTLED.lock().unwrap_or_else(PoisonError::into_inner);
    if awaits {
        settled.remove(held);
    } else if !settled.contains(held) {
        settled.insert(held.to_owned());
    }
}

/// Whether the lay kept in `held` is known to await nothing.
fn settled(held: &Path) -> bool {
    SETTLED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(held)
}

/// Whether nothing kept of a lay is read or kept for `shared`: its
/// lay awaits nothing, or its sessions don't run apart. Only where
/// they do is the folder of holds the node's account's alone; a Mac
/// keeps it where a fenced command may write
/// ([`crate::node::fences`]), and a lay read there would be an
/// agent's word of which harness a session starts on.
fn reads_nothing<S>(shared: &Shared<S>) -> bool {
    !shared.starts_apart || settled(&shared.held)
}

/// What a connection that asks `asked` of its own hold is answered
/// ([`super::named`]), a start at once held to the lay as this file
/// opens by saying, and a naming taken back by the first freeing its
/// place.
pub(super) fn follows<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Asked,
) -> Answer {
    let names = || super::named(shared, client, asked);
    match asked {
        Asked::AgainOwn(naming) => {
            if let Some(why) = names_the_store(shared, &naming.command) {
                return Answer::As(Err(why));
            }
            match held_to_the_lay(shared, client, naming) {
                Some(record) => goes(shared, client, (naming, &record), names),
                None => Answer::As(names()),
            }
        }
        Asked::UnnameOwn {} => {
            let reply = names();
            if let Ok(Said::Unnamed { held }) = &reply {
                taken_back(shared, held);
            }
            Answer::As(reply)
        }
        _ => Answer::As(names()),
    }
}

/// Why `command` is named for no hold, where it names a harness tree
/// within this node's store, by its words or once its links are
/// followed: a harness there is one root took once, an older one
/// among them, and a session that named one would choose what fences
/// it. The node alone names one ([`laid_before`]).
fn names_the_store<S>(shared: &Shared<S>, command: &[String]) -> Option<String> {
    let at = command.iter().position(|word| word == HARNESS_TREE)?;
    let tree = Path::new(command.get(at + 1)?);
    let store = &shared.builds.store;
    let real = std::fs::canonicalize(store).unwrap_or_else(|_| store.clone());
    let within = |path: &Path| path.starts_with(store) || path.starts_with(&real);
    let named = within(tree) || std::fs::canonicalize(tree).is_ok_and(|real| within(&real));
    named.then(|| {
        format!(
            "{} starts a session on a harness in its store only by its node's own word, \
             where the one laid didn't come back: ask again with `pi --session` and the \
             session's id alone",
            shared.machine
        )
    })
}

/// The record of the hold `client` runs in, where `naming` is a
/// start at once that follows the laid harness and would be named
/// ([`Naming::name`]): on a machine whose sessions run apart, pi
/// reopening a session with no harness tree of its own, for a hold
/// this node said the agent fence of whose holder begins a start as
/// the node does. Anything else is answered by the naming itself, in
/// its own words. The fence is read as the naming reads it, and
/// nothing is marked.
fn held_to_the_lay<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    naming: &Naming,
) -> Option<Held> {
    let follows = shared.starts_apart
        && naming.at_once
        && reopens_a_session(&naming.command)
        && !naming.command.iter().any(|word| word == HARNESS_TREE);
    if !follows {
        return None;
    }
    let record = told_hold(&shared.held, client, &shared.processes).ok()?;
    let fence = reads::nodes_word(shared, &record.id).ok()?;
    let bounded = fence == Some(Kind::Fence)
        && super::launched::bounds(&record, fence, &shared.processes).is_ok();
    bounded.then_some(record)
}

/// What the hold of `record`, whose `naming` is held to the lay, is
/// answered: named as `names` names it where no hold went first,
/// which it then is, where it is the first itself, asking again, or
/// where the first is back; refused as waiting while nothing is
/// known of the first, and as stopped once it didn't come back.
fn goes<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    (naming, record): (&Naming, &Held),
    names: impl FnOnce() -> Reply,
) -> Answer {
    let _one = turn();
    let mut lay = lay::read(shared);
    settle(shared, &mut lay);
    let first = lay.first.as_ref().filter(|first| first.hold != record.id);
    let lost = lay.first.as_ref().and_then(|first| match &first.verdict {
        Some(Verdict::Lost { why }) => Some((first, why)),
        _ => None,
    });
    if let Some((first, why)) = lost {
        return Answer::ForTheLay {
            why: stopped(&shared.machine, first, why),
            lay: Stands::Stopped,
        };
    }
    match first {
        Some(first) if first.verdict.is_none() => Answer::ForTheLay {
            why: waiting(&shared.machine, first),
            lay: Stands::Waiting,
        },
        Some(_) => Answer::As(names()),
        None => {
            let reply = names();
            let back = lay
                .first
                .as_ref()
                .is_some_and(|first| first.verdict.is_some());
            if reply.is_ok() && !back {
                goes_first(shared, lay, client, (naming, record));
            }
            Answer::As(reply)
        }
    }
}

/// Keeps that the hold of `record`, named its start as `naming` asked
/// by the process `client`, went first on the harness `lay` says is
/// laid.
fn goes_first<S: Store>(
    shared: &Shared<S>,
    mut lay: Lay,
    client: (i32, Option<u64>),
    (naming, record): (&Naming, &Held),
) {
    let session = naming.command.get(2).map_or("", |word| session_of(word));
    lay.first = Some(First {
        hold: record.id.clone(),
        session: session.to_owned(),
        at: jiff::Timestamp::now().to_string(),
        process: client.0,
        started: client.1,
        program: record.pid,
        verdict: None,
    });
    lay::keep(&shared.held, &lay);
    awaits(&shared.held, true);
    said!(
        "{} goes first on the harness laid as {}",
        record.id,
        shown(lay.laid.as_deref())
    );
}

/// A harness's path as a line says it, or that there is none.
fn shown(harness: Option<&Path>) -> String {
    harness.map_or_else(|| "none".to_owned(), |path| path.display().to_string())
}

/// When `first` went, to the minute, as a refusal says it.
fn went_at(first: &First) -> String {
    (first.at.parse::<jiff::Timestamp>().ok())
        .map_or_else(|| first.at.clone(), |at| at.strftime("%H:%MZ").to_string())
}

/// What a hold is told while `first`, another, isn't back.
fn waiting(machine: &str, first: &First) -> String {
    let (hold, at) = (&first.hold, went_at(first));
    format!(
        "{machine} starts one hold first on a newly laid harness, and {hold} went at {at} \
         and isn't back: ask again once {hold}'s session is present"
    )
}

/// What a hold is told once `first` didn't come back, for `why`,
/// which is cut where the whole would pass [`MOST`] bytes.
fn stopped(machine: &str, first: &First, why: &str) -> String {
    let (hold, at) = (&first.hold, went_at(first));
    let said = format!(
        "{machine} starts no other hold on the harness as laid: {hold} went first at {at} \
         and didn't come back, so this hold runs on as it is until a harness is laid anew: "
    );
    let mut left = MOST.saturating_sub(said.len());
    let fits = |one: &char| {
        left = left.saturating_sub(one.len_utf8());
        left > 0
    };
    let why: String = why.chars().take_while(fits).collect();
    format!("{said}{why}")
}

/// Frees the first place where `held`, whose naming was taken back,
/// is the hold that went first and nothing became of it yet: it
/// runs on, so the next hold to ask goes first.
fn taken_back<S: Store>(shared: &Shared<S>, held: &str) {
    if reads_nothing(shared) {
        return;
    }
    let _one = turn();
    let mut lay = lay::read(shared);
    let its =
        (lay.first.as_ref()).is_some_and(|first| first.hold == held && first.verdict.is_none());
    if !its {
        return;
    }
    lay.first = None;
    lay::keep(&shared.held, &lay);
    awaits(&shared.held, false);
    said!(
        "{held} took its naming back, so the next hold to ask goes first on {}",
        shown(lay.laid.as_deref())
    );
}

/// Judges what became of the hold that went first, where nothing is
/// kept of that yet, and keeps it: lost where its hold ended or its
/// session isn't presenting in a program its holder began since, as
/// this file opens by saying, and its place freed where it never
/// quit. A folder of holds that can't be read says nothing, since
/// every hold would read as ended.
fn settle<S: Store>(shared: &Shared<S>, lay: &mut Lay) {
    let dir = &shared.held;
    let Some(first) = lay.first.as_ref().filter(|first| first.verdict.is_none()) else {
        awaits(dir, lay.first.as_ref().is_some_and(lost));
        return;
    };
    if !crate::hold::can_be_read(dir) {
        return;
    }
    let holds = crate::hold::held(dir);
    let one = holds.iter().find(|one| one.id == first.hold);
    if let Some(why) = didnt_start(dir, &first.hold, &first.at) {
        let left = one.map_or(Left::Ended, |_| Left::ToItsHolder);
        return loses(shared, lay, left, &why);
    }
    let runs_the_same = one.is_some_and(|one| !one.parked && one.pid == first.program);
    let long = (first.at.parse::<jiff::Timestamp>().ok())
        .and_then(|at| jiff::Timestamp::now().duration_since(at).try_into().ok())
        .is_some_and(|waited: Duration| waited >= NEVER_WENT);
    let why = match one {
        None => Some(ended(dir, &first.hold)),
        Some(_) if runs_the_same => None,
        Some(one) => {
            let judged =
                (one.program()).map(|_| shared.not_presenting(&first.hold, &first.session));
            let lost = matches!(judged, Some(NotPresenting::For { .. })) || long;
            lost.then(|| NOT_PRESENT.to_owned())
        }
    };
    match why {
        Some(why) => {
            let left = one.map_or(Left::Ended, |_| Left::ToItsJudge);
            loses(shared, lay, left, &why);
        }
        None if runs_the_same && long => {
            said!(
                "{} was named its start on the harness laid as {} and runs on the program it \
                 ran when named, so the next hold to ask goes first",
                first.hold,
                shown(lay.laid.as_deref())
            );
            lay.first = None;
            lay::keep(dir, lay);
            awaits(dir, false);
        }
        None => {}
    }
}

/// Whether `first` didn't come back.
fn lost(first: &First) -> bool {
    matches!(first.verdict, Some(Verdict::Lost { .. }))
}

/// How the hold `id`, kept in `dir` no longer, ended, as its outcome
/// says where one is kept.
fn ended(dir: &Path, id: &str) -> String {
    let kept = crate::hold::outcome::kept(dir);
    let outcome = kept.iter().find(|outcome| outcome.id == id);
    match outcome.map(|outcome| (outcome.code, outcome.signal)) {
        Some((Some(code), _)) => format!("{ENDED}, code {code}"),
        Some((_, Some(signal))) => format!("{ENDED}, signal {signal}"),
        _ => ENDED.to_owned(),
    }
}

/// Keeps that the hold that went first on `lay` didn't come back,
/// for `why`, and asks its session begun again where its hold is
/// `left` ended: one that runs still is regrown by the node's judge,
/// once its program stands still. Either is begun on the harness
/// laid before ([`laid_before`]). One whose holder couldn't start
/// what was named stands as its holder left it, and the log says so.
fn loses<S: Store>(shared: &Shared<S>, lay: &mut Lay, left: Left, why: &str) {
    let Some(first) = lay.first.as_mut() else {
        return;
    };
    let (hold, session) = (first.hold.clone(), first.session.clone());
    first.verdict = Some(Verdict::Lost {
        why: why.to_owned(),
    });
    lay::keep(&shared.held, lay);
    awaits(&shared.held, true);
    let (laid, shown_session) = (shown(lay.laid.as_deref()), session.escape_debug());
    match lay::before(&shared.builds.store, lay) {
        _ if left == Left::ToItsHolder => said!(
            "{hold} went first on the harness laid as {laid} and didn't come back, so no \
             other hold is named a start on it, and it stands as its holder left it: {why}"
        ),
        Some(before) => said!(
            "{hold} went first on the harness laid as {laid} and didn't come back, so no \
             other hold is named a start on it, and its session {shown_session} is begun \
             again on {}: {why}",
            before.display()
        ),
        None => said!(
            "{hold} went first on the harness laid as {laid} and didn't come back, so no \
             other hold is named a start on it, and no harness laid before it is kept on \
             which to begin its session {shown_session} again: {why}"
        ),
    }
    if left != Left::Ended {
        return;
    }
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let shared = shared.clone();
    runtime.spawn(async move {
        if let Err(refused) = shared.regrow(&session, None, Asks::Node).await {
            let shown = session.escape_debug();
            said!("this node's own regrow of {shown} came to nothing: {refused}");
        }
    });
}

/// Judges the lay as a look is made, so a first that didn't come
/// back is found, and its session begun again, though no other hold
/// asks.
pub(in crate::node::worker) fn looked<S: Store>(shared: &Shared<S>) {
    if reads_nothing(shared) {
        return;
    }
    let _one = turn();
    let mut lay = lay::read(shared);
    settle(shared, &mut lay);
}

/// Takes the presence of `session`, said by the process `client` in
/// the hold `wake` names, as the first hold's coming back, where it
/// is: in the hold that went first, from a program its holder began
/// since, by another process than the one that asked. One kept as
/// lost is back too where that session is present so, in any hold:
/// the laid harness started it after all. A session begun on a
/// harness tree, as one begun again on the harness laid before is,
/// says nothing of the one laid, and neither does one in a hold
/// whose holder couldn't start what was named ([`didnt_start`]).
pub(in crate::node::worker) fn presented<S: Store>(
    shared: &Shared<S>,
    wake: &str,
    client: (i32, Option<u64>),
    session: &str,
) {
    if reads_nothing(shared) {
        return;
    }
    let _one = turn();
    let mut lay = lay::read(shared);
    let went = lay
        .first
        .as_mut()
        .filter(|first| first.verdict != Some(Verdict::Back));
    let Some(first) = went else {
        awaits(&shared.held, false);
        return;
    };
    let woken = Path::new(wake)
        .file_stem()
        .and_then(std::ffi::OsStr::to_str);
    let its = match first.verdict {
        None => woken == Some(first.hold.as_str()),
        Some(_) => session == first.session,
    };
    let asker = (first.process, first.started) == client;
    if !its || asker {
        return;
    }
    let holds = crate::hold::held(&shared.held);
    let Some(one) = holds.iter().find(|one| Some(one.id.as_str()) == woken) else {
        return;
    };
    let since = first.verdict.is_some() || one.pid != first.program;
    if !since || one.command.iter().any(|word| word == HARNESS_TREE) {
        return;
    }
    // The next look, or the next hold to ask, keeps it as lost.
    if didnt_start(&shared.held, &one.id, &first.at).is_some() {
        return;
    }
    first.verdict = Some(Verdict::Back);
    let hold = first.hold.clone();
    lay::keep(&shared.held, &lay);
    awaits(&shared.held, false);
    said!(
        "{hold} is back on the harness laid as {}, so every hold here may be named its start",
        shown(lay.laid.as_deref())
    );
}

/// `command` as a session's holder is given it: where it is pi
/// reopening the session that went first on the laid harness and
/// didn't come back, it names the harness laid before, for as long
/// as that stands and the lay is kept as lost, so the launcher loads
/// the harness that last ran the session and not the one that
/// started nothing. Any other command is as it was, and so is every
/// command of a node that keeps nothing of a lay ([`reads_nothing`]).
pub(in crate::node) fn laid_before<S: Store>(
    shared: &Shared<S>,
    mut command: Vec<String>,
) -> Vec<String> {
    let reopens = reopens_a_session(&command) && !command.iter().any(|word| word == HARNESS_TREE);
    if !reopens || reads_nothing(shared) {
        return command;
    }
    let _one = turn();
    let lay = lay::read(shared);
    let session = command.get(2).map(|word| session_of(word));
    let its = (lay.first.as_ref())
        .is_some_and(|first| lost(first) && Some(first.session.as_str()) == session);
    let before = lay::before(&shared.builds.store, &lay);
    if let Some(before) = before.and_then(Path::to_str).filter(|_| its) {
        command.extend([HARNESS_TREE.to_owned(), before.to_owned()]);
    }
    command
}
