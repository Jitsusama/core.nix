//! Where a sprout begins, and the fence it declares there: here, in a
//! folder within its asker's tree, or on a worker beside this one, in a
//! tree that machine cuts for a zone. Which machines are such workers
//! ([`Known::lacks`]) and whether the asking hold may sprout a lane looser
//! than strict ([`said_looser`]) are judged from what this node holds
//! itself, never from what the ask says. A lane begun beside is
//! answered once a session of it is present there ([`present`]), and
//! ended there for its cell ([`ended`]). The wait ends nothing.

use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, no_repository, write};
use super::super::{Reply, Said, own, reads};
use super::{Sprouting, ended_first};
use crate::declared::Kind;
use crate::facts::{Attended, Machine};
use crate::hold::end::{Asker, Ending};
use crate::node::ended::Unended;
use crate::placement::FenceKind;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Response, Started};

/// Where a sprout begins.
pub(super) enum Begins {
    /// On this machine, in a folder within its asker's tree.
    Here(PathBuf),
    /// On a machine, beside this one or this one, in a tree it cuts
    /// for a zone or of a repository ([`super::repository`]).
    Beside { machine: String, zone: PathBuf },
    /// On this machine, with no repository: below no tree, in a folder
    /// of its own the node makes ([`crate::node::no_repository`]).
    Own,
    /// On the worker machine named, beside this one, with no
    /// repository: in a folder of its own that machine makes.
    OwnBeside(String),
}

/// What a machine lacks to be a worker beside this one that a sprout here
/// may name: what its asker is told, and what only this node's log is, a
/// fault reading its state naming files there and quests the asker may have
/// nothing to do with.
struct Lacks {
    told: String,
    logged: Option<String>,
}

impl Lacks {
    /// One its asker is told whole.
    fn told(told: impl Into<String>) -> Self {
        Self {
            told: told.into(),
            logged: None,
        }
    }
}

/// What asks of a worker beside this one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::node::worker) enum Asks {
    /// A sprout, which begins a lane there.
    Sprout,
    /// A run of a command there. A worker only its own node's word of its
    /// maker tells of ([`Known::unproved`]) is named for one as it is for a
    /// sprout: the machine named lets a run on that same word, held against
    /// its own record of its maker ([`crate::link`]), where it once let one
    /// only for a quest its maker said the asking machine was given.
    Run,
}

impl Asks {
    /// As this node's log names it.
    const fn named(self) -> &'static str {
        match self {
            Self::Sprout => "a sprout",
            Self::Run => "a run",
        }
    }
}

/// What this node holds of the machines a sprout here may name: the
/// one kept as having made this machine ([`Places::maker`]), each
/// machine's record, and the machines a link here reaches now; and
/// what `asks`, a sprout or a run.
pub(super) struct Known {
    maker: Option<String>,
    machines: Vec<Machine>,
    reached: Vec<String>,
    asks: Asks,
}

impl Known {
    /// What `shared` holds now, for what `asks`.
    ///
    /// # Errors
    ///
    /// Where which machine made this one can't be read, so no worker is
    /// told from it: the log says why, as it names this node's files.
    pub(super) fn of<S: Store>(shared: &Shared<S>, asks: Asks) -> Result<Self, String> {
        let maker = match shared.shares.as_deref().map(Places::maker) {
            Some(Ok(maker)) => maker,
            Some(Err(error)) => {
                said!(
                    "which machine made {} can't be read, so {} names no room \
                     beside it: {error}",
                    shared.machine,
                    asks.named()
                );
                return Err(format!(
                    "which machine made {} can't be read now, as this node's log says why, \
                     so no room beside it is told from that one: asking again reads it again",
                    shared.machine
                ));
            }
            None => None,
        };
        Ok(Self {
            maker,
            machines: shared.store.machines(),
            reached: shared.asks.reached(),
            asks,
        })
    }

    /// The workers beside this one that a sprout here may name
    /// ([`Self::lacks`]), in the order of their names.
    pub(super) fn worker_machines<S: Store>(&self, shared: &Shared<S>) -> Vec<String> {
        let lacks_nothing = |one: &&String| self.lacks(shared, one).is_none();
        self.reached.iter().filter(lacks_nothing).cloned().collect()
    }

    /// What `named` lacks to be a worker beside this one that a sprout here
    /// may name, the first of them, or nothing where it is one: a machine
    /// other than this and the one kept as having made it, which is its
    /// home whatever it declares; whose record declares it a worker and a
    /// way to cut a tree, since one that cuts none would begin the lane in
    /// its sessions' home, where its guard ends it, its asker told it
    /// sprouted; that is told from a machine a person works at
    /// ([`Self::unproved`]). Whether a link here reaches it now is
    /// [`lacking`]'s to say, past all of these.
    fn lacks<S: Store>(&self, shared: &Shared<S>, named: &str) -> Option<Lacks> {
        if named == shared.machine {
            // A run's alone: a sprout that names its own machine is
            // judged as one that names none ([`begins`]).
            return Some(Lacks::told(
                "it is this machine, where its session runs a command itself",
            ));
        }
        if self.maker.as_deref() == Some(named) {
            return Some(Lacks::told(format!(
                "it made {}, whose home it is and no room beside it",
                shared.machine
            )));
        }
        let Some(record) = self.machines.iter().find(|one| one.name == named) else {
            return Some(Lacks::told("this node keeps no record of such a machine"));
        };
        let declares = record.declared.as_ref();
        if !declares.is_some_and(|said| said.is_worker(&shared.guarded)) {
            return Some(Lacks::told(
                "its record doesn't declare it a worker, as one lent or paid for is declared",
            ));
        }
        if declares.is_none_or(|said| said.trees.is_none()) {
            return Some(Lacks::told("its record declares no way to cut a tree"));
        }
        if let Some(unproved) = self.unproved(shared, record) {
            return Some(unproved);
        }
        None
    }

    /// Why the worker `record` tells of isn't told from a machine a
    /// person works at, or nothing where it is, by any of three
    /// words. Its own node's, that no person works there
    /// ([`Attended::ByNone`]): such a worker judges a start for itself, by
    /// what its link proved ([`crate::link`]). Or the word of the machine
    /// that made this one, which names it among the machines it gave a
    /// quest or that reach one ([`Places::sibling_named`]), under a quest
    /// this machine is served or reaches, whatever its node says of who
    /// works there. That record tells no worker from a machine lent where a
    /// person works, since it keeps any machine a quest was given, so one
    /// it names must also declare, in the record this node keeps of it, an
    /// agent fence that holds nothing of a person's ([`Self::opens`]). A
    /// machine named so that says a person works there takes its link's
    /// relay as theirs until its node judges a sibling's as an agent's: it
    /// keeps the fence the start declares, counts the lane toward no cell
    /// and books it as the person's, so the lane runs in that agent fence
    /// and every bound on it is this node's, which sends a strict start
    /// declaring the agent fence from a hold no stricter and counts it
    /// here. Or its own node's word of which machine made it
    /// ([`Machine::made_by`]), where that is the machine this node reads
    /// for itself as the one that made this one ([`Self::made_unlike`]):
    /// two machines one machine made are workers beside each other,
    /// whatever that maker said of quests. It is the far machine's own
    /// say-so, so it buys what the maker's word does and no more: the same
    /// agent fence opening nothing, declared in the record kept here, and a
    /// start the machine asked judges as it judges any. A machine that lies
    /// of its maker takes an agent's lane into its own agent fence and
    /// nothing of a person's. A worker none of the three tells of is named
    /// by no sprout and no run, and the refusal says what each of the last
    /// two lacked.
    fn unproved<S: Store>(&self, shared: &Shared<S>, record: &Machine) -> Option<Lacks> {
        let says = match record.attended {
            Attended::ByNone => return None,
            Attended::ByAPerson => "its node says a person works there",
            Attended::Untold => "its node doesn't say whether a person works there",
        };
        let Some(Lacks {
            told: unmade,
            logged: unread,
        }) = Self::made_unlike(shared, record)
        else {
            return Self::opens(record).map(|opens| {
                Lacks::told(format!(
                    "{says}, and though it says the machine that made this one made it \
                     too, {opens}"
                ))
            });
        };
        let Some(places) = shared.shares.as_deref() else {
            return Some(Lacks::told(format!(
                "{says}, and this node shares nothing, so keeps no word of the machine \
                 that made it"
            )));
        };
        match places.sibling_named(&record.name) {
            Ok(true) => Self::opens(record).map(|opens| {
                Lacks::told(format!(
                    "{says}, and though the machine that made this one names it, {opens}"
                ))
            }),
            Ok(false) => Some(Lacks {
                told: format!(
                    "{says}, and what the machine that made this one said of those beside \
                     it names it under no hypha this machine is served or reaches, {unmade}"
                ),
                logged: unread.map(|why| self.unread_said(shared, record, &why)),
            }),
            Err(error) => {
                let unkept = format!(
                    "what the machine that made {} said of those beside it can't be read, \
                     so {} names {:?} as no room: {error}",
                    shared.machine,
                    self.asks.named(),
                    record.name
                );
                let unread = unread.map(|why| self.unread_said(shared, record, &why));
                Some(Lacks {
                    told: format!(
                        "{says}, and what the machine that made this one said of those \
                         beside it can't be read now, as this node's log says why, \
                         {unmade}: asking again reads it again"
                    ),
                    logged: Some(
                        unread.map_or(unkept.clone(), |unread| format!("{unkept}; and {unread}")),
                    ),
                })
            }
        }
    }

    /// Why the word `record`'s own node says of which machine made it
    /// ([`Machine::made_by`]) doesn't tell it a worker beside this one, or
    /// nothing where it does: it names the machine this node reads for
    /// itself as the one that made this one ([`Shared::reads_its_maker`]),
    /// on the reading this node grants its maker's relay by and no looser
    /// one. A node too old to say the word says none, so nothing but the
    /// other two words tells of its machine, as before there was a third.
    /// Why this node reads no maker for itself names its files, so it is
    /// for its log alone.
    fn made_unlike<S: Store>(shared: &Shared<S>, record: &Machine) -> Option<Lacks> {
        let Some(said) = record.made_by.as_deref() else {
            return Some(Lacks::told("nor does its node say which machine made it"));
        };
        match shared.reads_its_maker() {
            Ok(own) if own == said => None,
            Ok(own) => Some(Lacks::told(format!(
                "and its node says {said:?} made it, where {own:?} made this one"
            ))),
            Err(why) => Some(Lacks {
                told: format!(
                    "and though its node says {said:?} made it, this node reads no \
                     machine for itself as the one that made this one, as its log says \
                     why"
                ),
                logged: Some(why),
            }),
        }
    }

    /// The line this node's log is told where it reads no maker for
    /// itself, `why`, so `record`'s word of its own names it no worker.
    fn unread_said<S>(&self, shared: &Shared<S>, record: &Machine, why: &str) -> String {
        format!(
            "{} reads no machine for itself as the one that made it, so {} names {:?} \
             as no room on its node's word that {:?} made it: {why}",
            shared.machine,
            self.asks.named(),
            record.name,
            record.made_by.as_deref().unwrap_or_default()
        )
    }

    /// What the agent fence in `record` opens of a person's, or
    /// nothing where it holds none of it, read as a worker reads its own
    /// ([`Shared::opens_nothing`]): it declares the agent fence with the
    /// words that launch it, opening no forge and no secret, there or on a
    /// machine it accepts more from. Whether that launcher is sealed, and
    /// whether its sessions run as an account of their own, only that
    /// machine's node can tell, and no record says.
    fn opens(record: &Machine) -> Option<&'static str> {
        type Names = std::collections::BTreeSet<String>;
        let shut = |forges: &Names, secrets: &Names| forges.is_empty() && secrets.is_empty();
        let fence = (record.declared.as_ref())
            .and_then(|declared| declared.fence.as_ref())
            .and_then(|fences| fences.get(&Kind::Fence))
            .filter(|doors| !doors.runs.is_empty());
        let Some(doors) = fence else {
            return Some("its record declares no agent fence it can launch");
        };
        let more = |more: &crate::declared::Accepted| shut(&more.forges, &more.secrets);
        if shut(&doors.forges, &doors.secrets) && doors.accepts.values().all(more) {
            None
        } else {
            Some(
                "the agent fence its record declares opens a forge or a secret, there or \
                 on a machine it accepts more from",
            )
        }
    }
}

/// Whether this node's own word says it started `hold` looser than
/// strict, or why that can't be taken: its sessions run as an account
/// of their own, so none of them writes what says a hold's fence, and
/// what says it is the node's word alone ([`reads::nodes_word`]).
/// No fence said, as of a hold from before nodes said one or one
/// whose word couldn't be written, and one this build can't read are
/// no such word, as every other judge on this socket takes them.
pub(in crate::node::worker) fn said_looser<S>(
    shared: &Shared<S>,
    hold: &str,
) -> Result<(), String> {
    if !shared.starts_apart {
        return Err(format!(
            "this node's sessions run as its own account, which may write what says \
             {hold}'s fence"
        ));
    }
    match reads::nodes_word(shared, hold) {
        Ok(Some(Kind::None | Kind::Fence)) => Ok(()),
        Ok(Some(Kind::Strict)) => Err(format!("this node says {hold} runs strictly fenced")),
        Ok(None) => Err(format!("this node said no fence it started {hold} in")),
        Err(why) => Err(format!(
            "what says the fence {hold} started in isn't this node's word alone: {why}"
        )),
    }
}

/// The fence a lane sprouted from `hold` declares, begun `beside` on
/// another machine or here. Strict wherever a person's things may be, as a
/// child of an agent's session always is. A worker's image starts no
/// session strict, its fence level being a lane's there, so a lane that
/// begins on a worker declares the agent fence: beside, where a worker
/// whose node says no person works there keeps it only as one opening
/// nothing of the person's over a link its key proved, and one its maker's
/// record names declares that fence opening nothing ([`Known::lacks`]); and
/// here, where this machine is such a worker ([`is_a_worker_machine`]) and
/// its agent fence opens nothing of the person's
/// ([`Shared::opens_nothing`]). Only a hold this node itself says it
/// started looser than strict sprouts so ([`said_looser`]), and only
/// by a sprout that asks for no strict fence itself, which `looser`
/// says of both: no lane is looser than its asker's or than it asked.
/// Any other sprouts strict here, and the log says what held it so,
/// since a refusal that follows may name the strict fence alone.
///
/// # Errors
///
/// Where such a hold names a worker beside this one, since its lane would
/// be strict and a strict start naming no folder begins nowhere: refused
/// here, so no machine is asked and no start spent.
pub(super) fn fenced_as<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    beside: bool,
    looser: Result<(), String>,
) -> Result<FenceKind, String> {
    if beside {
        return looser.map(|()| FenceKind::Fence).map_err(|why| {
            super::super::unlike::counted(shared, crate::unlike::Kind::SproutFence, None);
            format!(
                "{why}, so its lane would be strict, which no room begins in a tree it \
                 cuts: {hold} sprouts nothing beside {}, only below itself",
                shared.machine
            )
        });
    }
    Ok(strict_here(shared, looser).map_or(FenceKind::Fence, |why| {
        said!("a lane sprouted below {hold} is declared strict: {why}");
        FenceKind::Strict
    }))
}

/// Why a lane begun here below a hold, which may be `looser` than
/// strict or not, is strict, as [`fenced_as`] judges it; none where
/// it declares the agent fence.
pub(super) fn strict_here<S: Store>(
    shared: &Shared<S>,
    looser: Result<(), String>,
) -> Option<String> {
    match looser {
        Err(why) => Some(why),
        Ok(()) if !shared.opens_nothing() => Some(format!(
            "the agent fence {} declares opens something of the person's, or no \
             launcher it declares starts it",
            shared.machine
        )),
        Ok(()) if !is_a_worker_machine(shared) => Some(format!(
            "no word of {} or its node tells a room",
            shared.machine
        )),
        Ok(()) => None,
    }
}

/// Whether this machine is a room, for the fence a lane sprouted
/// below a hold here declares ([`fenced_as`]), by any of three words,
/// each its node's or its machine's own. Its node was started as one
/// no person works on. Or its node reads for itself the machine that
/// made it ([`Shared::reads_its_maker`]), the reading it grants that
/// maker's relay on, never the stricter one that only denies: no
/// node runs unattended yet, so by the first alone a seat's lane
/// below itself was declared strict on every room, whose image
/// starts none so, and never stood. That reading wants a record
/// with no mark of having been kept on an end's first word and a
/// worker's declaration, and holds the record's name against no
/// link: a worker so made is taken as holding no person's things,
/// whoever its node was started for. Or the machine declares itself
/// a worker whose strict fence holds no session of the agent's
/// ([`crate::declared::Declared::holds_no_agent`]), as a room's image
/// does: a strict lane there is refused every time, so the choice is
/// that or the agent fence, no looser than its asker's hold. The
/// word alone tells no room: any machine whose strict sandbox is too
/// tight for an agent may say it, a person's own among them, and
/// as first written on 8 December 2026 the word alone told one, so
/// a lane below a fenced hold there began in the agent fence among
/// that person's things (our council 000132).
/// A declaration that can't be read says no such thing.
fn is_a_worker_machine<S: Store>(shared: &Shared<S>) -> bool {
    shared.processes.is_unattended()
        || shared.reads_its_maker().is_ok()
        || crate::declared::kept(&shared.declared).is_some_and(|said| {
            said.is_worker(&shared.guarded) && said.holds_no_agent(Kind::Strict)
        })
}

/// What `named` lacks to be a worker beside this one that what `asks` here
/// may name ([`Known::lacks`]), counted as a difference from a machine made
/// for the person, or that no link reaches it now; with the machines it
/// could be, or nothing where it is one. What only this node's log is told
/// of why is said there.
///
/// # Errors
///
/// Where which machine made this one can't be read ([`Known::of`]).
pub(in crate::node::worker) fn lacking<S: Store>(
    shared: &Shared<S>,
    named: &str,
    asks: Asks,
) -> Result<Option<(String, String)>, String> {
    let known = Known::of(shared, asks)?;
    let counted = |_: &Lacks| super::super::unlike::counted(shared, asks.into(), None);
    let unlike = known.lacks(shared, named).inspect(counted);
    let reached = known.reached.iter().any(|one| one == named);
    let unreached = || (!reached).then(|| Lacks::told("no link here reaches it now"));
    let Some(Lacks { told, logged }) = unlike.or_else(unreached) else {
        return Ok(None);
    };
    if let Some(logged) = logged {
        said!("{logged}");
    }
    let could_be = match known.worker_machines(shared).as_slice() {
        [] => "no such room is in reach".to_owned(),
        beside => format!("it could be {}", beside.join(", ")),
    };
    Ok(Some((told, could_be)))
}

/// Where the sprout `asked` from `hold` begins: in the folder it names
/// within that hold's tree here ([`super::folder_within`]); with no
/// repository, where it names the word for none and that tree holds
/// nothing so named ([`super::asks_none`]); or, where it names
/// a worker beside this one ([`Known::lacks`]), in a tree that machine cuts
/// for the zone it names, since the hold's tree isn't there and a folder
/// named there could be another session's. A zone that is the word for no
/// repository names none: the lane begins there in a folder of its own that
/// machine makes. Its own machine named is where it begins with none named,
/// so it is taken as that. A zone named so begins a tree here and is judged
/// before this ([`super::cut_here::begins`]). Refused in a line where it
/// names a machine that is no such worker, saying which it could be; a
/// folder with one; a zone named here that begins no tree
/// ([`super::cut_here::refused`]); or no zone a cut may be given
/// ([`super::repository::zone_beside`]).
pub(super) fn begins<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
) -> Result<Begins, String> {
    let here = |named: &&str| *named == shared.machine;
    let Some(named) = asked.on.as_deref().filter(|named| !here(named)) else {
        if let Some(zone) = asked.zone.as_deref() {
            let folder_too = asked.folder.is_some();
            return Err(super::cut_here::refused(shared, hold, zone, folder_too));
        }
        let tree = crate::hold::held(&shared.held)
            .into_iter()
            .find(|one| one.id == hold)
            .map(|one| one.folder)
            .ok_or_else(|| format!("{hold} is no longer held here, so it sprouts nothing"))?;
        if super::asks_none(&tree, asked.folder.as_deref()) {
            return Ok(Begins::Own);
        }
        return super::folder_within(&tree, asked.folder.as_deref())
            .map(Begins::Here)
            .map_err(|why| why.said_to(shared, hold));
    };
    // Judged before the machine it names, so a hold that sprouts
    // nothing beside is told that, and nothing of the machines here.
    fenced_as(shared, hold, true, asked.looser(shared, hold))?;
    if let Some((lacks, could_be)) = lacking(shared, named, Asks::Sprout)? {
        return Err(format!(
            "{named:?} is no room beside {} that a sprout here may name, since {lacks}, so \
             {hold} sprouts nothing there: {could_be}",
            shared.machine
        ));
    }
    if asked.folder.is_some() {
        return Err(format!(
            "a sprout on {named} names no folder, since {hold}'s tree isn't there: it names \
             a zone, which {named} cuts a tree of its own for"
        ));
    }
    let none = no_repository::is_the_word(asked.zone.as_deref());
    if let Some(on) = asked.on.clone().filter(|_| none) {
        return Ok(Begins::OwnBeside(on));
    }
    let zone = super::repository::zone_beside(shared, hold, named, asked.zone.as_deref())?;
    let machine = named.to_owned();
    Ok(Begins::Beside { machine, zone })
}

/// An end of a lane the asker's cell sprouted, below its own hold or
/// on a worker beside this one, as the worker socket takes it: the hold it
/// was begun in, as its sprout was answered, and nothing else.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::node::worker) struct EndStarted {
    held: String,
}

/// The lane ended: the machine and the hold this node asked or ended
/// here, and how it ended, as its machine said where it was beside.
#[derive(Debug, Serialize)]
pub(in crate::node::worker) struct Ended {
    machine: String,
    held: String,
    ending: Ending,
}

/// Answers, on `writing`, the end `asked` by the process `client`
/// ([`end_started`]).
pub(in crate::node::worker) async fn ended<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &EndStarted,
    mut writing: OwnedWriteHalf,
) {
    let reply: Reply = end_started(shared, client, &asked.held)
        .await
        .map(Said::Ended);
    // A client that hung up already hears nothing either way.
    let _ = write(&mut writing, &reply).await;
}

/// Ends the lane held as `held`, here or on a room beside this one,
/// for the cell of the hold the process `client` runs in, while it
/// is still the one that connected ([`own::asker_hold`]): only where
/// this node's own book names that cell the start's starter and that
/// hold the one it was sprouted from, as it does a sprout
/// ([`super::sprout`]), or one the session this node itself began
/// again in that hold stood in before ([`Shared::came_back_from`]),
/// so a session ends no hold but a lane its cell sprouted, none the
/// person started and none another cell did, whatever it names, and
/// no lane that more than one session on its machine claims, which is
/// refused in words that say so and name the person, who alone ends
/// it then, and said in the log with the sessions that claim it. A
/// cell's address is what the one session in a hold says of itself,
/// and the hold is the kernel's word, so the address alone, said
/// from another hold, ends nothing: a cell in a new hold ends its
/// earlier lanes only where the node's own book and what it kept of
/// the old hold say its session came back, and a lane this node
/// began again here as it did the cell is held to the hold the cell
/// sprouted the same way ([`Shared::sprouted_whence`]). A lane held
/// here ends as
/// the node's own socket ends one for its starter, that lane and none
/// with it ([`super::ends_with::for_its_starter`]): until 11 December
/// 2026 it was refused, and ended only once its asker's hold had
/// gone. One beside ends through the
/// link reaching that room for the cell as the start's starter
/// ([`Asker::Starter`]), and that room's node ends it only where its
/// own book let the start go ahead as relayed from this machine. One
/// refusal answers every hold that is no such start, so an asker
/// learns nothing of another cell's, but the hold it runs in, which
/// it knows and is its own to end: named by its id it is told the
/// ask that ends it. What that room answers is its
/// own word, so the cell is answered of the room and the hold this
/// node asked, never in the names that room gave, and an answer of
/// another hold is refused, since the lane asked may still run:
/// until 8 December 2026 it went back as that lane ended, naming
/// the other hold. Why that room refused is its own word as much,
/// and until the same day went back whole as this node's refusal,
/// so a room said what it liked to a cell by refusing: it is said
/// as that room's, after this node's words of the room and the hold
/// asked, plain and bounded as a refusal passed on is, and what the
/// link to that room says where no answer came is said as this
/// node's ([`crate::node::ended::Unended::to_a_session`]), the
/// words the node's own socket answers a session in. A lane whose
/// session a carry moved is asked to end where this node hears it
/// stand now ([`super::moved_on::stands_now`]), and answered of the
/// id asked and the machine it ended on.
async fn end_started<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    held: &str,
) -> Result<Ended, String> {
    let below = own::asker_hold(&shared.held, client, &shared.processes)?;
    let address = super::asking_in(shared, &below)?.address;
    if held == below {
        said!("{address} in {below} asked to end {held:?}, refused: its own hold");
        return Err(format!(
            "{held} is the hold this cell runs in, and no lane it sprouted, so this ask \
             ends nothing: a cell ends its own hold with `mycelium holds self end`"
        ));
    }
    // Read once: what it names this cell and what it names alone,
    // below, are of one reading of the book.
    let booked = shared.starts.starters();
    let its = |on: &String| {
        let whence = || shared.sprouted_whence(&booked, on, held, &address);
        (booked.of(on, held)).is_some_and(|one| one.eq_ignore_ascii_case(&address))
            && whence().is_some_and(|from| from == below || shared.came_back_from(&from, &below))
    };
    let landed = Some(held).filter(|id| super::is_an_id(id));
    let Some(on) = landed
        .and_then(|id| shared.starts.landed_on(id))
        .filter(its)
    else {
        said!("{address} in {below} asked to end {held:?}, refused: no sprout of its");
        return Err(format!(
            "this node's book names no lane held as {held}, here or on a room beside {}, \
             that {address} sprouted from {below}, so nothing is ended: a cell ends a \
             lane it sprouted from the hold it still runs in with `mycelium holds <id> \
             end`, the id its sprout was answered; any other hold isn't this cell's to \
             end: tell your orchestrator, as a finding",
            shared.machine
        ));
    };
    // The book can't say which of two sessions in a hold its starter
    // started, so a lane more than one session there claims, by what
    // this node last heard of that room's sessions, is ended for no
    // starter, as a hold held here is
    // ([`crate::node::Shared::end`]): until 9 December 2026 the book
    // was read here without that (G2E0EI, 30cc017b). Said to the
    // cell whose lane it is, and to no other. Only the person ends
    // it then, whom a room's cell doesn't reach, so the refusal
    // names the person and the log says who asked and which sessions
    // claim it (KP0L6A, f67a8843).
    let sessions = shared.lock().state.sessions();
    let alone = booked.but_shared(crate::node::claims(&sessions));
    if alone.of(&on, held).is_none() {
        said!(
            "{address} in {below} asked to end {held} on {on}, refused: {}, so only the \
             person ends it",
            crate::node::claimants(&sessions, &on, held)
        );
        return Err(format!(
            "{held} is held on {on}, and more than one session there claims it, so this \
             node's book can't say which of them {address} started, and nothing is ended: \
             only the person ends it, from a machine they work on"
        ));
    }
    let moved = super::moved_on::stands_now(shared, &sessions, (&on, held));
    if on == shared.machine && moved.is_none() {
        let ending = super::ends_with::for_its_starter(shared, (&address, &below), held).await?;
        let held = held.to_owned();
        return Ok(Ended {
            machine: on,
            held,
            ending,
        });
    }
    let (on, ends) = moved.unwrap_or_else(|| (on, held.to_owned()));
    said!("{address} in {below} asks {on} to end {ends}, whose start it is");
    let by = Asker::Starter(address.clone());
    match shared.ask_end(&on, &ends, by).await {
        Ok(Response::Ended {
            machine,
            held: ended,
            ending,
        }) => {
            // An end this node relayed is no loss to tell its cell of:
            // the one it asked, where its machine answers of that hold. Its
            // word of another hold is noted of neither.
            if !shared.lost.end_answered((&on, &ends), (&machine, &ended)) {
                said!("{on} answered {address} in {below} of another hold than {ends}, refused");
                return Err(crate::node::ended::answered_another(&on, &ends));
            }
            said!("{on} ended {ends} for {address} in {below}, {ending:?}");
            Ok(Ended {
                machine: on,
                held: held.to_owned(),
                ending,
            })
        }
        // Nothing else is answered as an end ([`Shared::ask_end`]).
        Ok(_) | Err(Unended::NoEnd) => {
            said!("{on} answered the end of {ends} for {address} with no end");
            Err(Unended::NoEnd.to_a_session(&on, &ends))
        }
        Err(why) => {
            let told = why.to_a_session(&on, &ends);
            said!("{on} didn't end {ends} for {address}: {told}");
            Err(told)
        }
    }
}

/// How long a lane begun beside has for a session of it to be present
/// before its asker is refused ([`present`]): the two minutes a
/// sprout's session has here, after the three a cold cut of a
/// many-zoned repository's zone took on a worker, which every lane beside
/// waits for, since its machine cuts its tree before pi starts.
const PRESENT_WITHIN: Duration = Duration::from_secs(300);

/// `started`, the lane a worker beside this one began for the cell at
/// `address`, once a session of it is present there within
/// [`PRESENT_WITHIN`], as the person's sprout is proved
/// ([`Shared::proved`]), so its asker is answered only a lane that lives.
/// One no session of which is present by then is refused in a line naming
/// its machine and its hold, and the wait ends nothing: this node sees that
/// machine's sessions only as its link tells them, a table that holds so
/// many and a link that may be down, and a node that merely can't see a
/// lane must never end one that may live. An ask again under its name joins
/// the start and waits again, and the cell ends it by the end the refusal
/// names ([`ended`]). One whose hold this node's book of starts comes to
/// keep the end of first is refused then, saying how it ended and, where
/// it was `named`, that its name stays held ([`ended_first`]).
///
/// The answer says the address that session is present as, where the
/// sessions listed show one alone in the lane's hold, busy or idle,
/// and none where they show more ([`Shared::its_own`]), whatever
/// address the machine's own answer came with: its asker is told whom it
/// began, and which of two that say one hold is the lane's own can't be
/// told here.
///
/// What a worker answers as its hold is that machine's word, and that
/// refusal says it twice, once in a command it tells the cell to
/// run. So the hold is an id a holder could have: one that is none
/// never comes here, its start refused where it was answered
/// ([`crate::node::held_by_an_id`]), and no end here names such a
/// one ([`end_started`]).
pub(super) async fn present<S: Store>(
    shared: &Shared<S>,
    address: &str,
    mut started: Started,
    named: bool,
) -> Result<Started, String> {
    let shown = ended_first::present_before(shared, &started, PRESENT_WITHIN).await;
    if let Some(shown) = shown {
        started.address = shared.its_own(&started, shown);
        return Ok(started);
    }
    let waited = (PRESENT_WITHIN, named);
    if let Some(why) = ended_first::refused(shared, address, &started, waited).await {
        return Err(why);
    }
    let (on, held) = (&started.machine, &started.held);
    let shown = format!(
        "it started on {on} as {held}, but no session of it was present within {} \
         seconds: it may yet be, so asking again under its name waits again, and \
         `mycelium holds {held} end` ends it",
        PRESENT_WITHIN.as_secs()
    );
    said!("{address} sprouted a lane, and {}", shown.escape_debug());
    Err(shown)
}
