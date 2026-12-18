//! A carried session's scratch laid as its last part lands, as the
//! landing end of a bulk stream tells this machine's node at its
//! socket ([`crate::wire::Request::BulkLanded`]).
//!
//! The parts of a scratch cross after their session started, and
//! the session's harness lays them as a turn of its own begins: one
//! that rests has no turn, so its parts lay unlaid for as long as it
//! rested. The node is told when to look and believes nothing of the
//! telling: it reads the done file this machine holds and the folder
//! its parts lie in itself ([`whole::landed`]), and only then asks
//! the harness's own lay of that session, as a laid run
//! ([`crate::run::laid`]) in the fence the session's arrival was
//! vouched in here ([`Shared::lays_in`]), told that session and
//! bounded by a life. A strictly fenced run writes no scratch, so
//! where the lay would be one, none is asked. Nothing looks on a
//! clock: a word that never came, to a node down or one from before
//! it, costs nothing, since the session's own turn lays what no run
//! did, and the harness keeps the two apart.
//!
//! One lay is asked for one done file's parts: the run is laid under
//! a word made of them, so a second word of the same landing is
//! answered the first's name while that one's record is kept, and
//! finds no part whole once the first took them away. What the node
//! keeps of a lay is that laid run's own record, as any laid run's,
//! and a task that says how it ended, which goes with the node.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use super::super::{Shared, Vouched, laid_run};
use crate::bulk::unlaid::{self, End};
use crate::bulk::whole::{self, Whole};
use crate::carry::easing;
use crate::declared::Kind;
use crate::hold::start::WORKER_SOCKET_SAID;
use crate::placement::{Need, Work};
use crate::run::{self, laid};
use crate::store::Store;
use crate::wire::{BulkLanded, By, Laid, LaidAs, LaidStands, Ran, Response};

/// The variable that tells the harness where each hypha's scratch
/// lies, which a session's hold has of its machine and a run has
/// only where it is said.
const WORKSPACES_SAID: &str = "PI_QUEST_WORKSPACES";

/// How many seconds a lay of no bytes may run: what the harness
/// bounds its own asking of one by.
const LIFE_LEAST: u64 = 600;

/// How many seconds more it may run for each GiB of its parts, begun
/// or whole, as the harness bounds its own. The largest scratch
/// moved yet, 7.14 GB in eight parts, was laid in 10.6 s.
const LIFE_A_GIB: u64 = 120;

/// The laid runs whose end a task of this node waits to say, by
/// name, so a second word of one landing says its end no second
/// time. A name is kept only as long as its task waits.
static AWAITED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// How many seconds the lay of `bytes` bytes of parts may run, a laid
/// run's longest life at the most.
fn life_of(bytes: u64) -> u64 {
    let gibs = bytes.div_ceil(1 << 30);
    LIFE_LEAST
        .saturating_add(gibs.saturating_mul(LIFE_A_GIB))
        .min(laid::LIFE_MOST)
}

/// The command that lays `session`'s scratch: the harness's own, told
/// where the hyphae's scratch lies, `workspaces`, and the worker
/// socket its sessions speak through where this node serves one,
/// neither of which a run's shell has of itself.
fn command(session: &str, workspaces: &Path, worker: Option<&Path>) -> Vec<String> {
    let mut command = vec![
        "env".to_owned(),
        format!("{WORKSPACES_SAID}={}", workspaces.display()),
    ];
    if let Some(worker) = worker {
        command.push(format!("{WORKER_SOCKET_SAID}={}", worker.display()));
    }
    command.extend([crate::carry::PI_CARRY, "lays", "--session", session].map(str::to_owned));
    command
}

/// How a lay given `life` seconds stands by its record, `stands`, or
/// by none kept, once its end was waited for. One that ended 0 is
/// read as that code here, and by the parts it left where its node
/// looks ([`Shared::scratch_lays`]).
fn end_of(stands: Option<&LaidStands>, life: u64) -> End {
    let Some(stands) = stands else {
        return End::NotKept;
    };
    if stands.state == "runs" {
        return End::Runs(life);
    }
    if stands.how.as_deref() == Some(laid::How::ItsLife.word()) {
        return End::ByLife(life);
    }
    let signalled = stands.signal.map(|signal| 128 + signal);
    stands.code.or(signalled).map_or(End::NotKept, End::Code)
}

impl<S: Store> Shared<S> {
    /// Takes the word that every part of a session's scratch landed
    /// here: reads for itself that they did, and answers that it is
    /// noted once the session's lay is taken in hand, which then
    /// goes on apart from the asker ([`Self::scratch_lays`]).
    ///
    /// # Errors
    ///
    /// In words that ask no lay and fail nothing: a name that is no
    /// plain name, a node that shares no hyphae, and no done file
    /// held from that machine with every part of that session whole.
    pub(super) async fn bulk_landed(&self, asked: BulkLanded) -> Result<Response, String> {
        if !asked.bounded() {
            return Err(unlaid::no_landing_said(&self.machine));
        }
        let Some(shares) = self.keeps()?.shares else {
            return Err(unlaid::shares_none(&self.machine));
        };
        let (scratch, of) = (shares.scratch.clone(), asked.clone());
        let read = tokio::task::spawn_blocking(move || {
            whole::landed(&scratch, &of.quest, &of.from, &of.session)
        });
        let Some(whole) = read.await.ok().flatten() else {
            let (from, session) = (&asked.from, &asked.session);
            return Err(unlaid::not_whole(&self.machine, from, session));
        };
        let life = life_of(whole.bytes);
        said!(
            "{}",
            unlaid::asks(&asked.session, &asked.from, &whole, life)
        );
        let node = self.clone();
        let scratch = shares.scratch;
        tokio::spawn(async move { node.scratch_lays(asked, scratch, &whole, life).await });
        Ok(Response::Noted)
    }

    /// Asks the lay of the scratch `asked` names, read `whole` under
    /// `workspaces`, and says in the log the run it is, and how that
    /// run ended once it has, by its code, the parts it left and its
    /// last line; or why none was asked. A node that stops meanwhile
    /// says no end: the run's own record keeps it.
    async fn scratch_lays(self, asked: BulkLanded, workspaces: PathBuf, whole: &Whole, life: u64) {
        let session = asked.session.clone();
        let name = match (self.scratch_lay_asked(&asked, &workspaces, whole, life)).await {
            Ok(name) => name,
            Err(why) => {
                said!("{}", unlaid::unasked(&session, &why));
                return;
            }
        };
        said!("{}", unlaid::laid_as(&session, &name));
        let Some((machine, letters)) = laid::named(&name) else {
            return;
        };
        let awaited = || AWAITED.lock().unwrap_or_else(PoisonError::into_inner);
        if !awaited().insert(name.clone()) {
            return;
        }
        let kept = laid::kept_in(&self.runs.journal);
        let within = Duration::from_secs(life) + run::GRACE * 3;
        let stands = laid::stands_once_ended(&kept, machine, letters, within).await;
        awaited().remove(&name);
        let mut end = end_of(stands.as_ref(), life);
        if end == End::Code(0) {
            let left = tokio::task::spawn_blocking(move || {
                whole::left(&workspaces, &asked.quest, &asked.from, &asked.session)
            });
            end = match left.await {
                Ok(0) | Err(_) => end,
                Ok(left) => End::Left(left),
            };
        }
        let last = laid::said_last(&kept, letters);
        said!("{}", unlaid::ended(&session, &name, end, last.as_deref()));
    }

    /// The fence this node's book says the arrival of `asked`'s
    /// session was vouched in here: the strictest an agent's start
    /// it keeps began a hold in that stands here and whose command
    /// is that session's arrival from the machine `asked` names.
    /// The book names no session on an arrival's line until one
    /// listed here names its hold, and a scratch of one part lands
    /// before that, so the start is found by its hold. None where
    /// no such hold stands or the book keeps no agent's start of
    /// it: a start kept as the person's says no fence it began in.
    fn arrival_vouched_in(&self, asked: &BulkLanded) -> Option<Kind> {
        let arrives = |one: &&crate::hold::Held| {
            crate::carry::arrives(&one.command)
                .is_some_and(|its| its.session == asked.session && its.from == asked.from)
        };
        let vouched = |line: super::super::starts::Kept| match line.by {
            By::Agent(kind) => {
                Some((line.declared).map_or(kind, |declared| kind.max(declared.kind.into())))
            }
            By::Person => None,
        };
        let held = crate::hold::kept::held(&self.held);
        (held.iter().filter(arrives))
            .filter_map(|one| self.starts.started(&one.id, &self.machine))
            .filter_map(vouched)
            .max()
    }

    /// The fence the lay of `asked`'s scratch runs in, never looser
    /// than the agent fence, and whether the book's start of the
    /// session's arrival said one ([`Self::arrival_vouched_in`]).
    /// Where it did, that fence is the least, and what the session
    /// claims once it is listed here and the strictest it was seen
    /// in each raise it only where it can be read: a session listed
    /// claims none for a moment, and is looked at only now and
    /// then. Where it didn't, it is the fence a session here is
    /// carried in ([`Self::carried_in`]): strict for one not listed
    /// and where a claim or what was seen can't be read.
    fn lays_in(&self, asked: &BulkLanded) -> (Kind, bool) {
        let sessions = self.lock().state.sessions();
        let here = (sessions.iter())
            .find(|one| one.machine == self.machine && easing::id(one) == asked.session);
        let Some(vouched) = self.arrival_vouched_in(asked) else {
            return (self.carried_in(here).max(Kind::Fence), false);
        };
        let claims = here
            .and_then(|one| one.presence.get("fence").cloned())
            .and_then(|said| serde_json::from_value::<Kind>(said).ok());
        let seen = self.fences.strictest(&asked.session).ok();
        let raised = [claims, seen].into_iter().flatten().fold(vouched, Kind::max);
        (raised.max(Kind::Fence), true)
    }

    /// Lays the run that lays `asked`'s scratch and answers its name:
    /// asked as the node, vouching the session whose scratch it is,
    /// in the fence that session's arrival was vouched in here
    /// ([`Self::lays_in`]), so through that fence's launcher as any
    /// agent's run, pinned to this machine, for the hypha `asked`
    /// names. A run laid before for the same parts is answered in
    /// the new one's place.
    ///
    /// # Errors
    ///
    /// Where the lay would run strictly fenced, which writes no
    /// scratch, so none is asked ([`unlaid::strict`]); and where the
    /// run wasn't laid, as its laying says.
    async fn scratch_lay_asked(
        &self,
        asked: &BulkLanded,
        workspaces: &Path,
        whole: &Whole,
        life: u64,
    ) -> Result<String, String> {
        let (fence, vouched) = self.lays_in(asked);
        if fence == Kind::Strict {
            return Err(unlaid::strict(&self.machine, vouched));
        }
        let worker = (self.starter.as_ref()).and_then(|starter| starter.worker_socket.as_deref());
        let work = Work {
            needs: vec![Need::Machine(self.machine.clone())],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        };
        let mut run = run::asked(work, None, Vec::new());
        run.quest = Some(asked.quest.clone());
        run.laid = Some(Box::new(Laid {
            command: command(&asked.session, workspaces, worker),
            life: Some(life),
            word: Some(format!("lays-{}", &whole.named[..32])),
            stranger: run::stranger::Whose::Own,
        }));
        laid_run::named(&mut run)?;
        let mut node = self.clone();
        node.client = None;
        node.client_started = None;
        node.vouched = Some(Arc::new(Vouched {
            by: By::Agent(fence),
            charged: Some(asked.session.clone()),
            unfenced: None,
            sprouted_from: None,
        }));
        let (_, mut said) = node.run(run).await?;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        loop {
            match said.recv().await {
                Some(Ran::Out(piece)) => out.extend(run::bytes(&piece).unwrap_or_default()),
                Some(Ran::Err(piece)) => err.extend(run::bytes(&piece).unwrap_or_default()),
                Some(Ran::Exited(0)) => break,
                Some(Ran::Exited(code)) => {
                    let err = String::from_utf8_lossy(&err);
                    return Err(format!("its laying ended {code}: {}", err.trim_end()));
                }
                Some(Ran::Failed(why)) => return Err(why),
                None => return Err("its laying said nothing of how it went".to_owned()),
            }
        }
        let laid: LaidAs = serde_json::from_slice(&out)
            .map_err(|error| format!("its laying said no name: {error}"))?;
        Ok(laid.laid)
    }
}
