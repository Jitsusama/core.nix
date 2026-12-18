//! A sprout as the node takes it: judged where its asker stands,
//! started as any start is, and answered once a session of it is
//! present, its log saying by the sprout's id where it went and how
//! the proof of its session ended.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use super::feeding::DeskStart;
use super::proved::Unproved;
use super::{
    Processes, SPROUT_PRESENT_WITHIN, Shared, asking_hold, at_home, cut, document, sprouted,
};
use crate::declared::{Declared, NotKnown, controls_escaped};
use crate::flow;
use crate::guarded::Guarded;
use crate::placement::{DeclaredFence, FenceFrom, FenceKind, Need};
use crate::sprout;
use crate::store::Store;
use crate::wire::{Answer, By, Response, Sprout, Start};

pub(in crate::node) mod extended;
mod its_cell;
mod off_home;
mod stays;

/// `start`, sprouted by `by`, declaring the fence it runs in where it
/// goes: a worker machine takes a start relayed to it as an agent's,
/// strict where it declares none, and a strict session there can't
/// work in a repository. A worker machine keeps the agent fence a
/// start declares ([`super::asker::relayed_to_a_machine`]), so the
/// person's sprout to the cloud declares it, and runs there as an
/// agent's session here runs. An agent's sprout, one naming a fence
/// and one staying here keep theirs.
pub(super) fn fenced_for_the_cloud(by: By, mut start: Start) -> Start {
    let cloud = start.work.needs.contains(&Need::Cloud);
    if by == By::Person && cloud && start.work.fence.is_none() {
        start.work.fence = Some(DeclaredFence {
            kind: FenceKind::Fence,
            from: FenceFrom::Spawn,
        });
    }
    start
}

/// The one fence a sprout may ask for.
const STRICT: &str = "strict";

/// What refuses a sprout that says `fence`, at either socket of the
/// node on `machine`, where it is a fence other than the strict one
/// ([`STRICT`]): a word that could loosen a lane is no word a sprout
/// says, so it is told the one fence it may ask for.
pub(in crate::node) fn looser_refused(fence: Option<&str>, machine: &str) -> Option<String> {
    fence.is_some_and(|fence| fence != STRICT).then(|| {
        format!(
            "{machine} starts a sprout in the strict fence or in its asker's, never a \
             looser one, so nothing was started: ask again with --fence strict or without \
             the option"
        )
    })
}

/// Whether the sprout `by` asks at the own socket of the node on
/// `machine`, saying `fence`, asks for the strict fence.
///
/// # Errors
///
/// In the words its asker hears: where it asks for another fence
/// ([`looser_refused`]), and where the person asks for the strict
/// one, whose own starts the node begins in no fence, so his sprout
/// is begun nowhere rather than looser than it asked.
fn strict_asked(fence: Option<&str>, by: By, machine: &str) -> Result<bool, String> {
    if let Some(other) = looser_refused(fence, machine) {
        return Err(other);
    }
    if fence.is_some() && by == By::Person {
        return Err(format!(
            "{machine} starts the person's own sprout in no fence, so one that asks for the \
             strict fence was started nowhere: ask again without --fence, or ask from a \
             cell's session, whose sprout it starts strictly"
        ));
    }
    Ok(fence.is_some())
}

/// `start`, declaring the strict fence where its sprout asked for it
/// (`strictly`): the node raises an agent's start to the fence it
/// declares ([`super::asker::declaring`]), here and on a machine it
/// relays the start to, so the lane is a strict agent's whatever
/// fence its asker runs in.
fn fenced_as_asked(strictly: bool, mut start: Start) -> Start {
    if strictly {
        start.work.fence = Some(DeclaredFence {
            kind: FenceKind::Strict,
            from: FenceFrom::Spawn,
        });
    }
    start
}

/// The start a sprout makes on `here`, judged as [`sprouted`] judges
/// it, by what this machine declares where that is `known`. While
/// it isn't known, its file having given no answer, no rule it
/// declares for where a sprout's work begins can be applied. An
/// agent's sprout is then refused before anything of it is judged,
/// in words that say so and how to go on
/// ([`sprout::rules_not_known`]), rather than begun where a rule
/// might have moved it with nobody told. The person's is judged as
/// on a machine that declares nothing, since he named where it
/// begins, and keeps for the log, once it has started, that no rule
/// moved it ([`sprout::LeftOut::judged_unruled`]). One that nothing
/// says a machine for, on one of the person's own machines outside
/// the cloud with a cloud machine `reached` from it, is judged again
/// as needing the cloud ([`off_home::needing_the_cloud`]), so it
/// begins on that machine only where it names it, and what it is
/// refused then says so.
pub(super) fn sprouted_known(
    asked: &Sprout,
    by: By,
    connected: Option<(i32, u64)>,
    processes: &Processes,
    home: &Path,
    here: &str,
    (known, guarded, reached): (&Result<Option<Declared>, NotKnown>, &Guarded, bool),
) -> Result<(sprout::Sprouted, Option<String>), Answer> {
    let declared = match (known, by) {
        (Ok(declared), _) => (declared.as_ref(), guarded),
        (Err(NotKnown), By::Agent(_)) => {
            return Err(Answer::Err(sprout::rules_not_known(here)));
        }
        (Err(NotKnown), By::Person) => (None, guarded),
    };
    let (judged, moved) = sprouted(asked, by, connected, processes, home, here, declared)?;
    let cloud = off_home::needing_the_cloud(asked, &judged, declared, reached);
    let (mut judged, moved) = match cloud {
        Some(cloud) => {
            let judged = sprouted(&cloud, by, connected, processes, home, here, declared);
            off_home::asked_of_the_cloud(judged, here)?
        }
        None => (judged, moved),
    };
    if known.is_err() {
        judged.left_out.judged_unruled(here);
    }
    Ok((judged, moved))
}

/// A disk nothing is read of: no folder, no checkout, no place. What
/// an agent's sprout is judged on where its asker's folders can't be
/// read, so nothing the node alone can reach is found for it.
struct Unread;

impl sprout::Disk for Unread {
    fn is_folder(&self, _: &Path) -> bool {
        false
    }

    fn is_checkout(&self, _: &Path) -> bool {
        false
    }

    fn is_cut_tree(&self, _: &Path) -> bool {
        false
    }

    fn resolved(&self, folder: &Path) -> PathBuf {
        sprout::lexical(folder)
    }

    fn origin(&self, _: &Path) -> Option<String> {
        None
    }

    fn folders(&self, _: &Path) -> Vec<PathBuf> {
        Vec::new()
    }

    fn read(&self, _: &Path, _: u64) -> Option<String> {
        None
    }

    fn is_bare(&self, _: &Path) -> bool {
        false
    }

    fn trunk(&self, _: &Path) -> Option<PathBuf> {
        None
    }
}

/// What an agent's sprout `asked` on `here` makes where its asker's
/// folders can't be read, as `unseen` says why. Its view is the bound
/// on where its work may begin, so one into a folder, or one that
/// names nothing and so is judged from where its asker stands, is
/// refused, in words that end on what begins. One that asks for no
/// repository ([`sprout::NONE`]) begins in a folder its node makes
/// and asks nothing of any disk, so it is judged on one nothing is
/// read of ([`Unread`]), from home, its asker's word of where it
/// stands counting for nothing: no folder is found for it and no rule
/// moves it, on a Mac, whose node reads no asker's folders, as
/// anywhere.
pub(super) fn unseen(
    asked: &Sprout,
    (home, here): (&Path, &str),
    unseen: &str,
    declared: (Option<&Declared>, &Guarded),
) -> Result<(sprout::Sprouted, Option<String>), Answer> {
    let none = asked.folder.as_deref().and_then(Path::to_str);
    if !none.is_some_and(|word| word.eq_ignore_ascii_case(sprout::NONE)) {
        return Err(Answer::Err(format!(
            "{here} judges an agent's sprout into a folder as its asker sees the disk, and \
             {unseen}; nothing was started: `--in none` begins it with no repository"
        )));
    }
    super::judged_on(asked, home, (home, here), &Unread, declared)
}

/// What follows why no session of a named sprout's start was present.
/// Its name stays held to that start ([`super::once`]), so asking again
/// under it begins no session; its asker is told so, and what begins
/// one.
const NAME_STAYS: &str = "; its name stays held to that start for the hour it counts, so asking \
                          again under it begins nothing more, and a sprout under another name \
                          begins anew";

/// What a sprout that named no start can do where its program ended
/// on the machine it started on: asked again there it would end the
/// same.
const ELSEWHERE: &str = "; a sprout asked again naming another machine begins it elsewhere";

/// What a sprout whose session wasn't present is answered: why, then
/// what its asker can do, under a name if `named`, and last the one
/// line its program drew, where one is told. The line is the program's
/// words, so it stands in quotes after a lead of the node's own, each
/// quote and each letter that would turn or end a line escaped, and a
/// reader cut short loses only the end of it.
pub(super) fn told(unproved: Unproved, named: bool) -> String {
    let can = match (named, unproved.early) {
        (true, _) => NAME_STAYS,
        (false, true) => ELSEWHERE,
        (false, false) => "",
    };
    let line = unproved.line.map_or_else(String::new, |line| {
        let quoted = controls_escaped(&format!("{line:?}"));
        format!("; its last line: {quoted}")
    });
    format!("{}{can}{line}", unproved.why)
}

/// What a sprout is answered for `reply`, its start's that began no
/// session to prove: as it is, but one `asking` marks as refused
/// since no machine takes it and none is made for it, which is told
/// apart by its code, in the refusal's own words, so a program that
/// asked for the cloud may begin it elsewhere.
fn unbegun(reply: Result<Response, String>, asking: &asking_hold::Asking) -> Answer {
    match reply {
        Err(why) if asking.no_machine.load(Ordering::Relaxed) => {
            Answer::Refused(flow::Refusal::new(flow::Code::NoMachine, why))
        }
        other => other.into(),
    }
}

impl<S: Store> Shared<S> {
    /// Starts a session of new work held in no window, as `mycelium
    /// sprout` asks, in the folder its asker would find: judged on the
    /// disk as the asker sees it, so an agent never has a session begun
    /// where it couldn't reach itself. Where the asker's view can't be
    /// read, the person's ask is judged on the node's disk and an agent's
    /// is refused. It starts as a [`Start`] does, under the same limits.
    ///
    /// [`Start`]: crate::wire::Start
    pub(in crate::node) async fn sprout(&self, asked: Sprout) -> Answer {
        self.sprouted_within(asked, SPROUT_PRESENT_WITHIN).await
    }

    /// Sprouts as [`Self::sprout`] does, waiting `patience` for a session
    /// of its start to be present. The person's own that no cloud
    /// machine took is asked again naming this machine
    /// ([`Self::or_here_for_the_person`]).
    pub(in crate::node) async fn sprouted_within(
        &self,
        asked: Sprout,
        patience: Duration,
    ) -> Answer {
        // Each ask is boxed, so what waits on a sprout holds little
        // for it, though its ask is kept to be asked again.
        let answered = Box::pin(self.sprouted_fed(asked.clone(), patience, None)).await;
        self.or_here_for_the_person(asked, answered, patience).await
    }

    /// Who asks the sprout `asked`, whether it asks for the strict
    /// fence, whose word is taken from it, and the node's home folder.
    /// The fence is held to the strict one, and to an agent's sprout,
    /// before anything more of it is judged. An agent's that says
    /// nothing of who asks it is laid the cell that does
    /// ([`Self::names_its_cell`]), but for one the node asks itself
    /// for a desk, `fed`, whose session is told its feeding.
    ///
    /// # Errors
    ///
    /// In the words its asker hears, where its asker can't be judged,
    /// its fence is refused ([`strict_asked`]), no cell is known to
    /// ask it or the node has no home folder.
    async fn sprouts_asker(
        &self,
        asked: &mut Sprout,
        fed: bool,
    ) -> Result<(By, bool, PathBuf), String> {
        let (by, _) = self.judged().await?;
        let strictly = strict_asked(asked.fence.take().as_deref(), by, &self.machine)?;
        if !fed {
            self.names_its_cell(asked, by).await?;
        }
        let home = std::env::home_dir().ok_or("the node has no home folder")?;
        Ok((by, strictly, home))
    }

    /// Sprouts as [`Self::sprouted_within`] does. Where the node asks
    /// it itself for a desk that had no cell, `fed` is what it was
    /// fed: its session is told the feeding first, not that the
    /// person sprouted it, and its start's line of the book keeps
    /// what was fed. One whose first words can't be told so is
    /// refused, and starts nothing, as is one that says why its
    /// session stays whose start lands on no machine a person works
    /// at ([`Self::start_refused`]).
    pub(in crate::node) async fn sprouted_fed(
        &self,
        mut asked: Sprout,
        patience: Duration,
        fed: Option<DeskStart>,
    ) -> Answer {
        if let Some(refused) = self.refused_unread(&asked, fed.is_some()) {
            return refused;
        }
        let (by, strictly, home) = match self.sprouts_asker(&mut asked, fed.is_some()).await {
            Ok(judged) => judged,
            Err(why) => return self.refused_said(Answer::Err(why)),
        };
        let (here, reached) = (self.machine.clone(), self.reaches_a_cloud());
        let (declared_at, guarded) = (self.declared.clone(), self.guarded.word().clone());
        let (client, started, processes) =
            (self.client, self.client_started, self.processes.clone());
        let says = asking_hold::Words {
            typed: asked.typed.take(),
            behind: std::mem::take(&mut asked.behind),
            models: std::mem::take(&mut asked.persons_model),
            ask: asking_hold::Ask::Sprout,
        };
        let (surface, held) = (asked.surface.take(), self.held.clone());
        // Its name is laid on the start it makes once that is judged,
        // and read as that start is counted, so an ask again is judged
        // as any sprout is before it is answered the first's start.
        let (once, to_stay) = (asked.once.take(), asked.stays.is_some());
        let among = self.asked_among();
        // What's declared is read, and its folders resolved, beside the
        // judging, off the node's serving thread, so a folder that hangs
        // holds up only this sprout; and how its asker's hold stood,
        // which is read of that hold's record and kept only where the
        // sessions standing here claim it for one alone.
        let judged = tokio::task::spawn_blocking(move || {
            // Read as it starts, so a switch's new word counts from then.
            let known = crate::declared::known(&declared_at);
            let (peer, asks) = ((client, started), (client, &*processes));
            let surface = super::asker::surface::of_a_sprout(surface, by, peer, &processes, &known);
            let login = super::marks::started::Login::of(&asked, by, asks, surface.as_ref());
            let connected = client.zip(started);
            let known = (&known, &guarded, reached);
            let judged = sprouted_known(&asked, by, connected, &processes, &home, &here, known);
            let judged = judged.and_then(|judged| login.refused().map_or(Ok(judged), Err));
            let asking = client.map(|client| (client, started));
            let stood = asking_hold::of_client(&held, asking, (&processes, &among), says);
            ((surface, login), (judged, stood))
        })
        .await
        .map(|((surface, login), judged)| {
            // Said whether the sprout starts or not: what is proved
            // is its asker, and a word dropped is dropped either way.
            if let Some(surface) = &surface {
                said!("{}", surface.line());
            }
            let surface = surface.and_then(super::asker::surface::OfASprout::proved);
            ((surface, login), judged)
        });
        let (
            (
                sprout::Sprouted {
                    mut start,
                    left_out,
                    ..
                },
                moved,
            ),
            (stood, dropped),
            (surface, login),
        ) = match judged {
            Ok((surface, (Ok(sprouted), stood))) => (sprouted, stood, surface),
            Ok((_, (Err(refused), _))) => return self.refused_said(refused),
            Err(error) => {
                let why = format!("the sprout couldn't be judged: {error}");
                return self.refused_said(Answer::Err(why));
            }
        };
        if let Some(why) = self.start_refused(fed.as_ref(), &mut start, to_stay, once.as_deref()) {
            return self.refused_said(Answer::Err(why));
        }
        // Its start's mark is laid before the start is asked, of the
        // first words as its command now hands them.
        let laid = (self.marks).start_laid(&login, surface.clone(), &start.command);
        // Said once the sprout is judged one that starts, so a sprout
        // refused says nothing of what it would have kept.
        if let Some(dropped) = dropped {
            said!("{dropped}");
        }
        // The move is logged before the start, so a refusal naming the
        // rule's folder, logged as it goes, follows what explains it.
        if let Some(moved) = moved {
            self.logs(|log| io::Write::write_all(log, format!("{moved}\n").as_bytes()));
        }
        // What it tolerates is logged before its start is asked, so it
        // stands whether that start begins or is refused.
        self.logs(|log| left_out.tell_tolerating(&start.work.tolerates, log));
        // Where it went and what its seed left out are logged as it
        // starts, so one left running far, though not proved, still
        // says them. One carrying a zone waits for a machine to cut its
        // tree too.
        let patience = cut::waits_for(&start, patience);
        // Asked as this client, saying how its hold stood, the
        // surface proved to ask it and, of a cell's, which session
        // the node proves asks.
        let session = self.asking_cell(by).await;
        let mut asking = self.clone();
        let read = Arc::new(asking_hold::Asking {
            stood,
            surface,
            session,
            no_machine: false.into(),
            fed: fed.map(|fed| fed.fed),
        });
        asking.sprout_asking = Some(Arc::clone(&read));
        let named = once.is_some();
        let start = Start { once, ..start };
        let start = fenced_as_asked(strictly, fenced_for_the_cloud(by, start));
        // Its asker asked a sprout, so a machine that won't begin its
        // start at home is said to name the sprout's call.
        let reply = asking.start(start).await.map_err(at_home::a_sprouts);
        (self.marks.start_asked(laid, &reply, &self.machine)).await;
        self.logs(|log| left_out.tell_began(&reply, log));
        match reply.map_err(|why| left_out.unbegun(why)) {
            Ok(Response::Started(started)) => {
                // The proof takes the start, and its line is said of
                // that start whichever way the proof ends.
                // The log says why alone: a line the program drew is
                // told its asker and kept in no log.
                let began = started.clone();
                let proved = self.proved(*started, patience).await;
                let logged = proved.clone().map_err(|unproved| unproved.why);
                self.logs(|log| left_out.tell_proved(&began, &logged, log));
                proved.map_err(|unproved| told(unproved, named)).into()
            }
            other => unbegun(other, &read),
        }
    }

    /// What refuses `asked` before who asks is read, where anything
    /// does: the quest it names where that is no quest's id, or is
    /// one a session this node holds extends and the node doesn't
    /// ask the sprout itself for a desk, `fed`
    /// ([`Self::sprout_extended`]); the gift it asks, which this
    /// socket makes none of ([`extended::gives_none`]); and what it
    /// names past a bound.
    fn refused_unread(&self, asked: &Sprout, fed: bool) -> Option<Answer> {
        // One refused before who asks is read says its line here,
        // since no line after says it: the quest's by a clause that
        // says no letter of the word, the taints' whole.
        let here = sprout::RefusedAt::Node;
        if let Some((refused, said)) = sprout::quest_refused(asked, &self.realm, &self.machine) {
            self.logs(|log| here.tell(said, log));
            return Some(Answer::Refused(refused));
        }
        if let Some(extended) = self.sprout_extended(asked, fed) {
            return Some(extended);
        }
        if asked.give {
            let why = extended::gives_none(&self.machine);
            self.logs(|log| here.tell(&why, log));
            return Some(Answer::Err(why));
        }
        // Held to what a sprout may name before who asks is read, so
        // one that names too much costs no reading and logs no key.
        let typed = || super::marks::started::of_a_link(asked).map(str::to_owned);
        let why = sprout::keys_refused(&asked.tolerates, &self.realm).or_else(typed)?;
        self.logs(|log| here.tell(&why, log));
        Some(Answer::Err(why))
    }

    /// `refused`, what a sprout refused here once who asks is read is
    /// answered, said first in one line of the node's log, within the
    /// bound on such lines: its own words where it failed, a task of
    /// the node's that fell saying what it fell by and the rest nothing
    /// its asker named, and its code's clause where the judging refused
    /// it ([`sprout::RefusedAt::coded`]), since those words say back a
    /// folder, a place or a cell. One that refuses nothing says nothing.
    fn refused_said(&self, refused: Answer) -> Answer {
        let why = match &refused {
            Answer::Refused(refusal) => sprout::RefusedAt::coded(refusal.code),
            Answer::Err(why) => why,
            Answer::Ok(_) => return refused,
        };
        self.logs(|log| sprout::RefusedAt::Node.tell(why, log));
        refused
    }

    /// Has `write` write to the node's log. A log that can't be written
    /// takes nothing from the asker, whose session started or didn't as
    /// its reply says, and a write that panicked leaves at most part of
    /// a line behind, which takes nothing from the lines after it.
    fn logs(&self, write: impl FnOnce(&mut (dyn io::Write + Send)) -> io::Result<()>) {
        let mut log = self
            .log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = write(&mut *log);
    }

    /// `command` as this node's own starter is told it. Where the
    /// session that asks it as a sprout, one this node proved at its
    /// own socket ([`asking_hold::Asking`]) or one a worker socket
    /// read below a hold of this node's ([`Vouched::sprouted_from`]),
    /// says in its presence here that a starter chose its realm
    /// ([`document::chosen::by_a_starter`]), the sprout's own command
    /// says a sprout chose its session's ([`sprout::says_chosen`]):
    /// the sprout begins in its asker's realm, and its session says
    /// so. Any other command is as it was: a start relayed here has
    /// no asker this node proved, and what an asker's presence says
    /// is its own machine's to read.
    pub(super) fn tells_its_realm(&self, mut command: Vec<String>) -> Vec<String> {
        let proved = (self.sprout_asking.as_deref()).and_then(|read| read.session.as_ref());
        let below = (self.vouched.as_deref()).filter(|vouched| vouched.sprouted_from.is_some());
        let asker = proved
            .map(|(session, _)| session.as_str())
            .or_else(|| below.and_then(|vouched| vouched.charged.as_deref()));
        // A presence the reading left out says nothing chosen.
        let chosen = asker
            .is_some_and(|session| document::chosen::by_a_starter(&self.store.reading(), session));
        if chosen {
            sprout::says_chosen(&mut command);
        }
        command
    }

    /// The fence a start `from` relayed here, taken as the person's as
    /// `taken` says, begins in: the one it declares
    /// ([`Self::persons_relay_fence`]), but the agent fence for a
    /// sprout the machine that made this one sent declaring strict,
    /// where the strict fence here holds no session of the agent's
    /// ([`crate::declared::Declared::holds_no_agent`]) and the agent
    /// fence opens nothing of the person's ([`Self::opens_nothing`]).
    /// That machine's node declares strict of an asker no session
    /// there claims, as one a timer or a job runs, and strict begins
    /// no session here, so held to it the sprout begins nowhere. The
    /// agent fence here opens no forge and no secret for it to reach,
    /// and a lane sprouted below a session here begins in it just so.
    /// Only a sprout's own command is begun so, since it opens a new
    /// session, where any other may reopen one that ran strict. The
    /// log says each.
    pub(super) fn relayed_begins_in(
        &self,
        from: &str,
        taken: super::Taken,
        asked: &Start,
    ) -> Option<crate::declared::Kind> {
        use crate::declared::Kind;
        let declared = Self::persons_relay_fence(asked);
        let holds_none = || {
            crate::declared::kept(&self.declared)
                .is_some_and(|said| said.holds_no_agent(Kind::Strict))
        };
        let fenced = taken == super::Taken::ItsMakers
            && declared == Some(Kind::Strict)
            && sprout::is_a_sprouts(&asked.command)
            && holds_none()
            && self.opens_nothing();
        if !fenced {
            return declared;
        }
        // Quoted, since its asker names it.
        said!(
            "a sprout relayed from {from:?} declaring strict begins in the agent fence: this \
             machine declares that no agent's session starts strictly fenced here, and its \
             agent fence opens no forge and no secret"
        );
        Some(Kind::Fence)
    }
}
