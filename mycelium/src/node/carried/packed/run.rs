//! The run that packs a claimed session ([`super`]), laid as a
//! scratch's lay is ([`crate::node::bulk_landed`]), and what the node
//! does of the claim while that run goes.
//!
//! The run is the harness's own pack word and nothing else: in the
//! fence the node's own word of the hold says, never one the session
//! says, vouched as and charged to the session, pinned to this
//! machine, bounded by a life, and laid under the word the claim
//! names, so asking it twice answers the first. It writes the
//! session's done file last, by one rename, and the carry that waits
//! on that file goes on from there as it does for a session that
//! packed itself.
//!
//! Until that rename the wake wins: a word for the session, or the
//! run's own end without a done file, lifts the claim and tells the
//! session its carry as it would have been told, so it is woken and
//! packs itself. Nothing was sent and nothing removed by then. From
//! the rename on the claim holds until the carry has ended.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use super::super::super::worker::carry::holds_fence;
use super::super::super::{Shared, Vouched, laid_run};
use super::{LIFE, Packing};
use crate::carry::through;
use crate::declared::Kind;
use crate::hold::holder::claimed::{self, Answer};
use crate::hold::start::WORKER_SOCKET_SAID;
use crate::placement::{Need, Work};
use crate::record::Session;
use crate::run::{self, laid};
use crate::store::Store;
use crate::wire::{By, Laid, LaidAs, LaidStands, Ran};

#[cfg(test)]
mod tests;

/// The variable that tells the harness where each hypha's scratch
/// lies, which a run has only where it is said.
const WORKSPACES_SAID: &str = "PI_QUEST_WORKSPACES";

/// The variable that names the run's temporary folder. The fence a
/// run is laid in keeps the scratches' root read-only once that
/// root is named, and leaves writable only the hypha's scratch this
/// names a folder of: with none, a pack can't write the handover.
const TEMPORARY_SAID: &str = "TMPDIR";

/// The folder of a hypha's scratch its temporary files lie in.
const TEMPORARY: &str = "tmp";

/// The variable that tells the harness the fence its session ran in.
const FENCE_SAID: &str = "PI_SANDBOX";

/// The word that has the harness pack a session at rest.
const PARKED: &str = "--parked";

/// The word that has that pack carry what no session of the hypha
/// holds too, so the carry runs no second program for it.
const HYPHA: &str = "--hypha";

/// How often the node looks at a claimed hold and its run.
pub(super) const LOOKS_EVERY: Duration = Duration::from_millis(50);

/// How long a holder has to answer a claim laid on its hold. One
/// that honours claims answers as the mark lands, and looks each
/// second where nothing told it.
const ANSWERS_WITHIN: Duration = Duration::from_secs(10);

/// What the pack of a session is asked with.
struct Asked<'a> {
    quest: &'a str,
    to: &'a str,
    /// Where the hyphae's scratch lies.
    workspaces: &'a Path,
    /// Whether it carries what no session holds too.
    hypha: bool,
}

/// What `env` is told so the harness reads `fence` as the one its
/// session ran in: the word it names the fence by, or the variable
/// taken away where the session ran in none, since the run itself
/// is fenced and would say its own.
fn fence_said(fence: Kind) -> Vec<String> {
    match fence {
        Kind::None => vec!["-u".to_owned(), FENCE_SAID.to_owned()],
        Kind::Fence => vec![format!("{FENCE_SAID}=fence")],
        Kind::Strict => vec![format!("{FENCE_SAID}=strict")],
    }
}

/// The command that packs `session`, which ran in `fence` here, as
/// `asked` says, told the worker socket its sessions speak through
/// where this node serves one.
fn command(session: &str, fence: Kind, asked: &Asked<'_>, worker: Option<&Path>) -> Vec<String> {
    // What `env` takes away is said before what it sets.
    let mut command = vec!["env".to_owned()];
    command.extend(fence_said(fence));
    command.push(format!("{WORKSPACES_SAID}={}", asked.workspaces.display()));
    let temporary = asked.workspaces.join(asked.quest).join(TEMPORARY);
    command.push(format!("{TEMPORARY_SAID}={}", temporary.display()));
    if let Some(worker) = worker {
        command.push(format!("{WORKER_SOCKET_SAID}={}", worker.display()));
    }
    let words = [
        crate::carry::PI_CARRY,
        asked.quest,
        "--to",
        asked.to,
        "--session",
        session,
        PARKED,
    ];
    command.extend(words.map(str::to_owned));
    if asked.hypha {
        command.push(HYPHA.to_owned());
    }
    command
}

impl<S: Store> Shared<S> {
    /// Lays the run that packs each of `sessions` this node claimed,
    /// before the carry of them to `to` in `quest` waits on its done
    /// file, and has each watched until that file stands or the
    /// wake takes it ([`Self::pack_watched`]). The pack carries what
    /// no session of the hypha holds too only where the carry is
    /// `whole` and tells one session. A session whose holder answers
    /// no claim, or whose run can't be laid, is told and woken as it
    /// would have been. It waits on the holder's answer, so it is
    /// for the blocking task a carry runs on.
    pub(in crate::node) fn packs_laid(
        &self,
        sessions: &[Session],
        (quest, to): (&str, &str),
        (workspaces, whole, began): (&Path, bool, jiff::Timestamp),
        runtime: &tokio::runtime::Handle,
    ) {
        let hypha = whole && sessions.len() == 1;
        let asked = Asked {
            quest,
            to,
            workspaces,
            hypha,
        };
        for packing in self.packs_taken(sessions) {
            let shown = packing.session.address.escape_debug().to_string();
            let laid = (self.claim_answered(&packing))
                .and_then(|()| runtime.block_on(self.pack_asked(&packing, &asked)));
            match laid {
                Ok(name) => {
                    said!(
                        "{shown}, at rest here, is packed for {to} by the run {name}, laid as \
                         {}; its hold {} is claimed until the carry ends",
                        packing.word,
                        packing.hold
                    );
                    if hypha {
                        self.rest_asked(quest, &name);
                    }
                    let handover = through::handover(workspaces, quest, &self.machine);
                    let watching = self.clone();
                    let places = (handover, to.to_owned(), began);
                    runtime
                        .spawn(async move { watching.pack_watched(packing, name, places).await });
                }
                // A node that stops tells nothing: the one started
                // again lifts the claim it finds.
                Err(_) if self.node_stops() => {}
                Err(why) => self.woken_instead(&packing, (to, began), &why),
            }
        }
    }

    /// Whether this node was told to stop.
    fn node_stops(&self) -> bool {
        self.stopped.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// How the run `letters` name on `machine` stands once it has
    /// ended or `within` has passed, looked at each [`LOOKS_EVERY`],
    /// since a second's look would be a second of the move; nothing
    /// where no record is kept.
    pub(super) async fn pack_ended(
        kept: &Path,
        (machine, letters): (&str, &str),
        within: Duration,
    ) -> Option<LaidStands> {
        let until = tokio::time::Instant::now() + within;
        loop {
            let stands = laid::stands(kept, machine, letters)?;
            if stands.state != "runs" || tokio::time::Instant::now() >= until {
                return Some(stands);
            }
            tokio::time::sleep(LOOKS_EVERY).await;
        }
    }

    /// Waits for the holder of the hold `packing` claims to answer
    /// that it honours this claim.
    ///
    /// # Errors
    ///
    /// Why no pack is laid: its holder answered that it honours
    /// none, another run than this one, or nothing in time.
    fn claim_answered(&self, packing: &Packing) -> Result<(), String> {
        let until = std::time::Instant::now() + ANSWERS_WITHIN;
        loop {
            match claimed::answered(&self.held, &packing.hold) {
                Answer::Run(run) if run == packing.word => return Ok(()),
                Answer::Run(run) => {
                    return Err(format!("its holder answered the claim of {run}"));
                }
                Answer::Never => return Err("its holder honours no claim".to_owned()),
                Answer::Waits if self.node_stops() || std::time::Instant::now() >= until => {
                    return Err("its holder didn't answer the claim".to_owned());
                }
                Answer::Waits => std::thread::sleep(LOOKS_EVERY),
            }
        }
    }

    /// Lays the run that packs the session of `packing` and answers
    /// its name: asked as the node, vouching the session, in the
    /// fence this node's own word of its hold says and the agent
    /// fence at the least, pinned to this machine, for the hypha
    /// `asked` names. A run laid before under the same word is
    /// answered in the new one's place.
    async fn pack_asked(&self, packing: &Packing, asked: &Asked<'_>) -> Result<String, String> {
        let ran = holds_fence(self, &packing.hold)?;
        let session = crate::carry::easing::id(&packing.session);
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
        run.quest = Some(asked.quest.to_owned());
        run.laid = Some(Box::new(Laid {
            command: command(session, ran, asked, worker),
            life: Some(LIFE),
            word: Some(packing.word.clone()),
            stranger: run::stranger::Whose::Own,
        }));
        laid_run::named(&mut run)?;
        let mut node = self.clone();
        node.client = None;
        node.client_started = None;
        node.vouched = Some(Arc::new(Vouched {
            by: By::Agent(ran.max(Kind::Fence)),
            charged: Some(session.to_owned()),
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

    /// Watches the run `name` that packs the session of `packing`
    /// until its done file stands in `handover`, written since
    /// `began`, from when the claim holds until the carry ends. Until
    /// then the wake wins: where the run ended and left no done
    /// file, or a word came that would wake the hold
    /// ([`Self::wakes_claimed`]), which has the run stopped and seen
    /// ended first, the session is told and woken instead
    /// ([`Self::woken_instead`]). It ends with the node.
    async fn pack_watched(
        self,
        packing: Packing,
        name: String,
        (handover, to, began): (PathBuf, String, jiff::Timestamp),
    ) {
        let Some((machine, letters)) = laid::named(&name) else {
            return;
        };
        let kept = laid::kept_in(&self.runs.journal);
        let session = crate::carry::easing::id(&packing.session).to_owned();
        let left = || through::left(&handover, &session, began);
        let ended = || laid::stands(&kept, machine, letters).is_none_or(|run| run.state != "runs");
        let why = loop {
            if left() {
                return;
            }
            if self.node_stops() {
                return;
            }
            if ended() {
                break "its pack ended and left no done file";
            }
            if self.wakes_claimed(&packing) {
                // Seen ended before its session is woken: a pack
                // and a session packing itself stage the same names.
                laid::end(&kept, letters);
                let within = run::GRACE * 3;
                let stands = Self::pack_ended(&kept, (machine, letters), within).await;
                if stands.is_none_or(|run| run.state != "runs") {
                    break "a word for it came before it was packed";
                }
            }
            tokio::time::sleep(LOOKS_EVERY).await;
        };
        // Read again: the rename may have come as the run ended.
        if !left() {
            self.woken_instead(&packing, (&to, began), why);
        }
    }

    /// Whether something would wake the hold `packing` claims, were
    /// it not claimed: a wake written, a steer unread in an inbox of
    /// its session, a line a look owes it, or its own time come.
    fn wakes_claimed(&self, packing: &Packing) -> bool {
        let wake = crate::hold::wake(&self.held, &packing.hold);
        let id = crate::carry::easing::id(&packing.session);
        !self.nothing_wakes(&packing.session, &wake)
            || self.owes(id) == Some(true)
            || self.falls_due(&packing.hold)
    }

    /// Lifts the claim of `packing` and tells its session the carry
    /// to `to` as it would have been told, so it is woken and packs
    /// itself, the log saying `why`. One that then can't be told is
    /// kept as failed at `tell`, as a session told so is.
    fn woken_instead(&self, packing: &Packing, (to, began): (&str, jiff::Timestamp), why: &str) {
        said!(
            "{}, at rest here, is woken to carry itself to {to} (carry {}): {why}",
            packing.session.address.escape_debug(),
            packing.carry.escape_debug()
        );
        self.claim_lifted(&packing.hold);
        let one = std::slice::from_ref(&packing.session);
        if let Err(why) = self.steer_here(&packing.steer, one) {
            let failed = self.keep_failed(one, to, began, ("tell", &why), None);
            self.keep_failed_told(&failed);
        }
    }
}
