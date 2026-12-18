//! Whether the machine a lane was held on confirms its end: its
//! node, asked how the lane's session stands before any cell is told
//! of it.
//!
//! On 10 December 2026 a node told a lane as ended whose session ran
//! yet on the room it was held on, at a prompt that wrote no
//! presence, and a second of it was started beside the first. The
//! finding has said since what to read before anything is started
//! ([`super::finding`]); here the node reads it first itself. Only
//! the node of the machine a lane was held on reads its holds, so
//! that node is asked ([`crate::wire::Request::Stands`]) over the
//! link that reaches it, and what it answers decides what is told:
//!
//! - a session it says runs, is parked or was carried on is told to
//!   nobody, and the log says once what hushed it;
//! - one it says ended as asked, or by its program's exit with code
//!   0, ended well, as such a lane held here did: it is told to
//!   nobody, the log saying once which and who asked;
//! - one it says ended any other way, or says exited and no code of,
//!   is told as a loss that machine confirms;
//! - one it can't say of (`unknown`) is asked of once more a settle
//!   on and told as that answer says, whatever it is: a node says so of
//!   an end it saw less than a settle ago, and it sees an end later
//!   than the presence goes, so the one ask landed before it could
//!   say and a session that quit well was told as a lane lost;
//! - one it can't say of a second time, gives no answer of, or can't
//!   be asked of is told as before there was an ask, saying which. An
//!   agents' machine's node answers `unknown` of an end it has yet to
//!   settle and of every end while its park markers can't be read, so a
//!   hush on anything but `ended` would tell such a loss to nobody.
//!
//! One lane is told on `ended` alone: a lane whose session's id a
//! presence naming this machine goes by ([`Lost::shut_out`]). That
//! file keeps every other machine's word of the id out of this
//! node's store, so the lane reads as back nowhere though it may
//! run where it landed, and only its own machine can say. Where
//! no link reaches that machine at a look, nor rests, the lane
//! waits for a look at which one does, for as long as it is due.
//! Once asked, an ask that couldn't be put hushes it as any answer
//! but `ended` does. The hush lasts while the presence stands: the
//! look that finds it gone knows the lane's going anew
//! ([`super::goings::Noticed::shown_again`]), so the lane drops
//! out of those due for its settle, its ask is let go, and it is
//! asked and told as any lane is. One a cell here was told of,
//! under the presence or before it stood, keeps its clock
//! ([`super::goings::Noticed::told_hid`]): known anew, it would
//! outlast the day its telling is kept and be told twice. One
//! told before it stood, on no word that it ended, is not hushed
//! either, since a hush would outlast the presence with the
//! clock and a cell yet to be told would be told nothing: it is
//! left out of each look under the presence, asked nothing, and
//! what is kept of its ask is let go. Once the presence goes it
//! is asked once more where a cell is yet to be told, past the
//! settle any going has ([`SETTLED_AFTER`]), counted from the
//! look that found the presence gone, within which another
//! machine's word of it may land and have it back; and told
//! on that answer, so a session that came to run again while no
//! word of it could land is hushed as any that runs. What a
//! look knew a presence hid, and which of those a cell was told
//! of, is this node's memory alone: a node
//! started again while the presence stands, or before it came to
//! stand, knows anew, when it goes, a going told before it
//! started.
//!
//! What bounds the asking, each said in RETRIES.md too. A lane is
//! asked of once while this node lives and the lane is due, and
//! once more only where it was answered `unknown`, never a third
//! time whatever came of it: each ask more is a chance more to
//! tell a session that runs as lost, or to hold a loss back a
//! settle more, and the finding says what to read by hand. But
//! one a cell was told of that a presence then shut out is asked
//! once more after each such presence goes and stays gone a
//! settle, where a cell is yet to be told, and nothing but the
//! presence and that settle pace it; and where that ask couldn't
//! be put it is asked again over another link to its machine
//! alone, never over the same again nor by dialling a machine at
//! rest, so nothing but a link's coming, and that settle after a
//! presence, paces that. The ask
//! waits as long as a link gives any answer and no longer. One ask
//! names the sessions of one machine, [`Stands::MOST`] at the most,
//! as a node answers. A lane is held back only while its ask is
//! out, which that wait ends: a silence tells it. And a machine no
//! link reaches, nor rests from, is asked nothing and its lane told
//! at that look, so a lane on a machine out of reach waits on
//! nothing. Not so the one left to be asked once more: with a cell
//! yet to be told it waits for a link to its machine for as long
//! as it is due, and so long too under a name its machine would
//! refuse the whole ask for, since what was known of it is from
//! before the presence; the log says once that it waits, and
//! once more where its ask couldn't be put.
//!
//! What a look can't do: a session its machine says runs is hushed
//! for as long as this node lives, so one that dies there later
//! with no presence written is told to nobody by this node; and a
//! node started again asks once more of each lane still due, since
//! what was answered is kept in memory alone.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Mutex, PoisonError};

use super::super::Shared;
use super::lost::{Lost, SETTLED_AFTER};
use crate::link::starts::{Asks, Unsent};
use crate::node::idle::Stretch;
use crate::store::Store;
use crate::wire::{Reply, Response, Stands};

/// What the node of the machine a lane was held on said of its
/// session, as its finding says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum There {
    /// It ended there: a loss that machine confirms, and since when
    /// where it said a time that reads.
    Ended(Option<jiff::Timestamp>),
    /// Its node couldn't say how it stands.
    Unknown,
    /// Its node was asked and gave no answer of it: none in time, a
    /// refusal, or an answer that names no word for it.
    Unanswered,
    /// Its node couldn't be asked: the link that reaches it carries
    /// no such ask, or went before one was put to it.
    Unasked,
}

impl There {
    /// Whether the lane's machine confirms it as a loss. Nothing
    /// else told of a lane is one: a count or a word that reads a
    /// lane as lost asks this.
    #[must_use]
    pub const fn confirmed(&self) -> bool {
        matches!(self, Self::Ended(_))
    }
}

/// How a lane's one ask stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    /// Put to its machine's link, and not yet answered.
    Out,
    /// Put once more, of a lane left to be asked so, and not yet
    /// answered.
    Again,
    /// Answered that its session may run yet, or with no word that
    /// it ended of a lane told on that word alone
    /// ([`Lost::shut_out`]), which a look has said in the log: it
    /// is told to nobody.
    Hushed,
    /// Answered, or come back with nothing: what is told of it.
    Told(There),
    /// Answered, and no look has read it yet.
    In(Stands),
    /// Answered `unknown` once, which the look made then read: its
    /// node may be yet to settle the end, so it is asked of once
    /// more a settle after that look, and told as that answer says.
    Unsettled(jiff::Timestamp),
    /// To be asked once more: a cell was told of it, a presence
    /// then shut it out, and what was kept of its ask, no word
    /// that it ended, was let go. It is told on nothing until
    /// that ask is answered.
    Anew(Anew),
}

/// How a lane left to be asked once more waits for that ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anew {
    /// For the first look at which its machine can be asked, and
    /// no look has said in the log that it waits.
    First,
    /// For the same, and a look said that it waits.
    Waits,
    /// For a link other than the one numbered so, or for any where
    /// none is, which the log said: an ask of it couldn't be put,
    /// and one more over the same link, or by dialling a machine
    /// at rest again, would be a retry nothing paces. The number
    /// is of the link that reached its machine as what came back
    /// was read, the one a dial made among them, and not what the
    /// link itself says the ask went over: one that took over in
    /// the instant between is taken for the one that carried
    /// none, and the lane waits for the next.
    Unput(Option<u64>),
}

/// An ask that came back with a reason, which no look has said in
/// the log yet.
#[derive(Debug)]
struct Silent {
    /// The machine whose node was asked.
    machine: String,
    /// Why it said nothing.
    why: String,
    /// The lanes the ask named, by stretch, but those that wait.
    lanes: Vec<Stretch>,
    /// The lanes it named that were asked once more, where it
    /// couldn't be put: each waits for another link.
    wait: Vec<Stretch>,
}

/// How each lane's ask stands, and the asks a look has yet to say
/// came back with a reason.
#[derive(Debug, Default)]
struct Kept {
    lanes: HashMap<Stretch, Asked>,
    silent: Vec<Silent>,
    /// When a look first found gone the presence that shut out
    /// each lane left to be asked once more: its going settles
    /// from then, as any going does from when the node knew it.
    clear: HashMap<Stretch, jiff::Timestamp>,
    /// The lanes asked of a second time, which are asked no third.
    twice: BTreeSet<Stretch>,
}

/// Whether what is kept of the ask of a lane a cell was told of,
/// which a presence now shuts out, is let go, the lane left to be
/// asked once more after that presence. It is not where its ask
/// is out, where what came back says it ended, which is told
/// under the presence, or where a look is yet to say, or said,
/// that its session may run.
fn let_go(stood: Option<&Asked>) -> bool {
    match stood {
        None | Some(Asked::Anew(_) | Asked::Unsettled(_)) => true,
        Some(Asked::Told(there)) => !there.confirmed(),
        Some(Asked::In(stands)) => read_as(stands).is_ok_and(|there| !there.confirmed()),
        Some(Asked::Out | Asked::Again | Asked::Hushed) => false,
    }
}

/// What a node keeps of the lanes it asked of, by each lane's
/// stretch: in memory alone, and only of lanes still due.
#[derive(Debug, Default)]
pub struct Confirming {
    kept: Mutex<Kept>,
    /// The machines asked the same for whoever asked at this
    /// node's socket, one ask each ([`super::asked_there`]).
    pub(super) out: super::asked_there::Out,
    /// The machines asked what sessions use there, one ask each and
    /// apart from those above ([`super::asked_there::uses`]).
    pub(super) uses_out: super::asked_there::Out,
}

impl Confirming {
    /// Keeps that the ask of the lane `stretch` stands as `asked`.
    fn keep(&self, stretch: Stretch, asked: Asked) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.lanes.insert(stretch, asked);
    }

    /// Keeps that the lane `stretch` is asked of a second time, that
    /// ask standing as `asked`: it is asked no third.
    fn keep_twice(&self, stretch: Stretch, asked: Asked) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.twice.insert(stretch.clone());
        kept.lanes.insert(stretch, asked);
    }

    /// Whether the lane `stretch` was asked of a second time.
    fn twice(&self, stretch: &Stretch) -> bool {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.twice.contains(stretch)
    }

    /// What `stands`, the answer come in of `lane`'s `session`, has
    /// the look made at `now` tell of the lane. Nothing where it is
    /// told to nobody, which is kept and said in the log: for good
    /// of a session that may run yet or ended well, and until it is
    /// asked of once more of one its node couldn't say of, which
    /// may be yet to settle the end, unless the lane is shut out or
    /// was asked of twice.
    fn read(
        &self,
        lane: &Lost,
        session: &str,
        stands: &Stands,
        now: jiff::Timestamp,
    ) -> Option<There> {
        let (stretch, machine) = (lane.stretch(), lane.machine.escape_debug());
        let (session, held) = (session.escape_debug(), lane.held.escape_debug());
        match read_as(stands) {
            Ok(There::Unknown) if !lane.shut_out && !self.twice(&stretch) => {
                said!(
                    "{machine}'s node couldn't say how the session {session} stands there, as \
                     a node can't of an end it saw less than ten minutes ago, so its lane, \
                     held {held}, is asked of once more ten minutes on and told as that \
                     answer says"
                );
                self.keep(stretch, Asked::Unsettled(now));
                None
            }
            Ok(there) => Some(there),
            Err(stands) => {
                said!(
                    "{machine}'s node says the session {session} {stands}, so its lane, held \
                     {held}, is told as ended to nobody"
                );
                self.keep(stretch, Asked::Hushed);
                None
            }
        }
    }

    /// Lets go of every lane that is not among `due`: one that came
    /// back, or aged past telling, is judged afresh should it go
    /// again. Answers how the ask of each lane left stands as this
    /// look begins, and the asks that came back with a reason since
    /// the look before, taken as one: an answer that lands while
    /// the look runs is read whole by the next, so no lane is told
    /// of an ask before the log says why it came back with nothing.
    /// That holds for a lane whose ask is out as the look begins,
    /// which the look leaves as it is: what the look keeps of any
    /// other it writes over what it read as it began.
    fn at_look(&self, due: &[Lost]) -> (HashMap<Stretch, Asked>, Vec<Silent>) {
        let due: BTreeSet<Stretch> = due.iter().map(Lost::stretch).collect();
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.lanes.retain(|stretch, _| due.contains(stretch));
        kept.clear.retain(|stretch, _| due.contains(stretch));
        kept.twice.retain(|stretch| due.contains(stretch));
        (kept.lanes.clone(), std::mem::take(&mut kept.silent))
    }

    /// Keeps that a presence shuts the lane `stretch` out at this
    /// look: its going is yet to come, and to settle.
    fn stands_yet(&self, stretch: &Stretch) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.clear.remove(stretch);
    }

    /// Whether, at `now`, the presence that shut the lane `stretch`
    /// out has been gone for [`SETTLED_AFTER`], counted from the
    /// first look that found it gone, which is this one where none
    /// did before. A lane left to be asked once more is asked only
    /// then: the going of a presence lets another machine's word
    /// of its session into the store, and one that lands within
    /// the settle has the lane back and asked of nobody.
    fn settled(&self, stretch: &Stretch, now: jiff::Timestamp) -> bool {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let since = *kept.clear.entry(stretch.clone()).or_insert(now);
        now.duration_since(since) >= SETTLED_AFTER
    }

    /// Takes in what came back for the ask of `machine`'s node how
    /// `asked` stand, each a session's id and its lane's stretch,
    /// and keeps why it said nothing of any for the next look to
    /// say in the log ([`said_nothing`]). A lane let go meanwhile
    /// is left let go. `over` is the number of the link that
    /// reaches `machine` as this is read, none where none does:
    /// a lane asked once more whose ask couldn't be put waits for
    /// another than it.
    fn answered(
        &self,
        machine: &str,
        asked: &[(String, Stretch)],
        answered: Result<Reply, Unsent>,
        over: Option<u64>,
    ) {
        let (stands, why) = match answered {
            Ok(Ok(Response::Stands(stands))) => (Ok(stands), None),
            Ok(Ok(_)) => (
                Err(There::Unanswered),
                Some("it answered something else".to_owned()),
            ),
            // This machine's own word that a build from before the
            // ask carries none: that node was asked nothing.
            Ok(Err(why)) if crate::link::stands::from_before(machine, &why) => {
                (Err(There::Unasked), Some(why))
            }
            Ok(Err(why)) | Err(Unsent { why, sent: true }) => (Err(There::Unanswered), Some(why)),
            Err(Unsent { why, sent: false }) => (Err(There::Unasked), Some(why)),
        };
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let (mut lanes, mut wait) = (Vec::new(), Vec::new());
        for (session, stretch) in asked {
            let Some(lane) = kept.lanes.get_mut(stretch) else {
                lanes.push(stretch.clone());
                continue;
            };
            // Asked once more and the ask couldn't be put: no word
            // came of it since the presence, so it waits on.
            if let (Asked::Again, Err(There::Unasked)) = (&*lane, &stands) {
                *lane = Asked::Anew(Anew::Unput(over));
                wait.push(stretch.clone());
                continue;
            }
            lanes.push(stretch.clone());
            *lane = match &stands {
                Ok(stands) => stands
                    .get(session)
                    .map_or(Asked::Told(There::Unanswered), |one| {
                        Asked::In(one.stands.clone())
                    }),
                Err(there) => Asked::Told(there.clone()),
            };
        }
        if let Some(why) = why {
            kept.silent.push(Silent {
                machine: machine.to_owned(),
                why,
                lanes,
                wait,
            });
        }
    }
}

/// The word a node says of a hold ended as asked, and of one whose
/// program exited by itself ([`super::every::Ending`]).
const ASKED: &str = "asked";
const EXITED: &str = "exited";

/// The words the log says of a session its machine's node says ended
/// well, where it did: as asked, by whoever asked, or by its
/// program's own exit with code 0, as a pi that quits of its own
/// accord leaves. A lane held here that ended so is no loss
/// ([`super::lost`]), and one held elsewhere is none either. One
/// that exited and says no code, as a node from before the code
/// says it, may have fallen over, and is told.
fn ended_well(how: Option<&str>, code: Option<i32>, asked_by: Option<&str>) -> Option<String> {
    match (how, code) {
        (Some(ASKED), _) => Some(asked_by.map_or_else(
            || "was ended there as asked".to_owned(),
            |by| format!("was ended there as asked, by {}", by.escape_debug()),
        )),
        (Some(EXITED), Some(0)) => Some("ended there as its program exited 0".to_owned()),
        _ => None,
    }
}

/// What is told of a session that stands as `stands` on the machine
/// its lane was held on, or the words the log says of one that may
/// run yet or that ended well, which is told to nobody.
fn read_as(stands: &Stands) -> Result<There, String> {
    match stands {
        Stands::Runs => Err("runs there".to_owned()),
        Stands::Parked => Err("is parked there".to_owned()),
        Stands::Carried { to } => Err(format!("was carried on to {}", to.escape_debug())),
        Stands::Ended {
            since,
            how,
            code,
            asked_by,
            ..
        } => ended_well(how.as_deref(), *code, asked_by.as_deref())
            .map_or_else(|| Ok(There::Ended(since.parse().ok())), Err),
        Stands::Unknown => Ok(There::Unknown),
    }
}

/// What the log says is told of `asked` lanes whose machine's node
/// said nothing of them, `shut` of them shut out: each as before it
/// was asked, but for those shut out, which are told to nobody.
/// Where every lane is shut out it says so of all, rather than
/// `each` and then all of them taken back, as it read until our
/// council of 10 December 2026; and where none of the lanes asked
/// of is a lost lane any longer, that nothing is told of them.
fn told_of(asked: usize, shut: usize) -> String {
    let each = "so each is told as before it was asked, saying so";
    match shut {
        _ if asked == 0 => "and at this look none of them is a lost lane to tell of".to_owned(),
        0 => each.to_owned(),
        shut if shut >= asked => "and a presence that names this machine shuts each of them \
                                  out, so none is told to anybody"
            .to_owned(),
        shut => format!(
            "{each}, but the {shut} of them a presence that names this machine shuts out, \
             told to nobody"
        ),
    }
}

/// Says in the log, of each of `silent`, that its machine's node
/// said nothing of the lanes its ask named, and what is told of
/// them at this look, whose lost lanes elsewhere `due` are: each
/// as before it was asked, but for those a presence that names
/// this machine shuts out now ([`Lost::shut_out`]), which are told
/// to nobody and counted apart, or all of which are said to be
/// where every one is. A lane the ask named that is among `due` no
/// longer is left out of the count, and the line says so where
/// none is left.
///
/// Until 11 December 2026 the line was said as the ask came back
/// and counted the lanes shut out as the ask was put, up to its
/// whole wait before the look that reads the answer judges each
/// lane afresh: a presence come or gone between made the line say
/// other than what that look then did.
fn said_nothing(silent: Vec<Silent>, due: &[Lost]) {
    let lost: HashMap<Stretch, &Lost> = due.iter().map(|lane| (lane.stretch(), lane)).collect();
    for Silent {
        machine,
        why,
        lanes,
        wait,
    } in silent
    {
        let why = crate::forage::one_line(&why);
        for lane in wait.iter().filter_map(|lane| lost.get(lane)) {
            said_waits(
                lane,
                ", over a link that comes after its ask couldn't be put",
                &why,
            );
        }
        if lanes.is_empty() {
            continue;
        }
        let left: Vec<bool> = lanes
            .iter()
            .filter_map(|lane| lost.get(lane).map(|lane| lane.shut_out))
            .collect();
        let shut = left.iter().filter(|out| **out).count();
        said!(
            "{}'s node said nothing of how the sessions of {} lanes stand there, {}: {why}",
            machine.escape_debug(),
            if left.is_empty() {
                lanes.len()
            } else {
                left.len()
            },
            told_of(left.len(), shut),
        );
    }
}

/// Why a lane left to be asked once more is never asked, where its
/// session's id is longer than an ask may name
/// ([`Stands::named_within`]).
const NAMED_TOO_LONG: &str = "an ask names no id as long as its session's, so none is put";

/// Says in the log that `lane`, left to be asked once more, waits
/// for that ask, `over` what where that is not any way its machine
/// can be asked, in words that follow "until it is", and `why`:
/// no cell is told of it on what was known before the presence
/// that shut it out, so the line is all that says where its
/// finding is.
fn said_waits(lane: &Lost, over: &str, why: &str) {
    let session = lane.session.as_ref().map_or("", |(id, _)| id.as_str());
    said!(
        "{}'s node is yet to be asked once more how the session {} stands there, so its \
         lane, held {}, is told to nobody more until it is{over}: {why}",
        lane.machine.escape_debug(),
        session.escape_debug(),
        lane.held.escape_debug()
    );
}

/// Asks `machine`'s node, through `asks`, how the sessions of
/// `lanes` stand there, each a session's id and its lane's stretch,
/// and keeps what it answers in `telling` for the next look, which
/// says in the log where it came back with a reason
/// ([`said_nothing`]).
async fn ask(
    asks: Asks,
    telling: std::sync::Arc<super::lost::Telling>,
    machine: String,
    lanes: Vec<(String, Stretch)>,
) {
    let sessions: BTreeSet<String> = lanes.iter().map(|(session, _)| session.clone()).collect();
    let answered = asks.stands(&machine, sessions.into_iter().collect()).await;
    let reached = asks.reached_by();
    let over = (reached.iter()).find_map(|(one, link)| (*one == machine).then_some(*link));
    telling.there.answered(&machine, &lanes, answered, over);
}

impl<S: Store> Shared<S> {
    /// Whether the node of `machine` can be asked anything now: a
    /// link reaches it, or the node let its link rest, which an ask
    /// dials again; and this look runs where an ask can be made
    /// apart from it.
    fn asks_reach(&self, machine: &str) -> bool {
        let reached = || self.asks.reached().iter().any(|one| one == machine);
        tokio::runtime::Handle::try_current().is_ok()
            && (reached() || self.asks.at_rest().rests(machine))
    }

    /// Whether the node of `machine` can be asked once more of a
    /// lane whose ask couldn't be put: a link reaches it that is
    /// not the one numbered `not`, any where that is none. It is
    /// asked over another link alone, never the same again and
    /// never by dialling a machine at rest, so nothing but a
    /// link's coming paces it.
    fn reached_past(&self, machine: &str, not: Option<u64>) -> bool {
        let reached = self.asks.reached_by();
        tokio::runtime::Handle::try_current().is_ok()
            && (reached.iter()).any(|(one, link)| one == machine && Some(*link) != not)
    }

    /// Why a lane of `machine`, left to be asked once more of its
    /// `session`, can't be asked now, in words, or none where it
    /// can: over a link, or by dialling the machine at rest. The
    /// name is read first, since a link may come and a name too
    /// long stays so.
    fn unasked_anew(&self, machine: &str, session: &str) -> Option<String> {
        if !Stands::named_within(&[session.to_owned()]) {
            return Some(NAMED_TOO_LONG.to_owned());
        }
        if tokio::runtime::Handle::try_current().is_err() {
            return Some("this look runs where no ask can be made".to_owned());
        }
        (!self.asks_reach(machine)).then(|| format!("no link reaches {}", machine.escape_debug()))
    }

    /// Of `lanes`, those held elsewhere that are due at this look,
    /// the ones to tell of now, each with what the node of its
    /// machine said of it where it was asked
    /// ([`Lost::there`]). `untold` says whether a lane has a cell
    /// running here that is yet to be told of it: no other is asked
    /// of, since no finding of it waits on the answer.
    ///
    /// A lane not yet asked of whose machine can be asked
    /// ([`Self::asks_reach`]) is asked of apart from this look, one
    /// ask a machine, and left out until a later look reads the
    /// answer; so is one whose ask is out, and one answered as a
    /// session that may run yet, for good. Every other is passed on:
    /// one whose machine can't be asked as it was before there was
    /// an ask, and one answered with what was said. But a lane shut
    /// out ([`Lost::shut_out`]) is passed on only where its machine
    /// answered that it ended: one whose machine can't be asked is
    /// left out of this look, and one answered otherwise, or whose
    /// ask couldn't be put once out, for as long as the presence
    /// that shuts it out stands. Such a lane is hushed, which the
    /// log says, but one a cell was told of before the presence
    /// stood ([`super::lost::Telling::told_a_cell`]): that one is
    /// left out, asked nothing, and what is kept of its ask let
    /// go, so that it is asked once more after the presence goes
    /// where a cell is yet to be told, and told on that answer;
    /// until then it waits, as the log says once
    /// ([`Self::asks_anew`]). It is asked no sooner than `now`,
    /// when this look is made, is a settle past the look that
    /// found the presence gone ([`Confirming::settled`]).
    pub(in crate::node) fn lanes_asked_there(
        &self,
        lanes: Vec<Lost>,
        untold: &dyn Fn(&Lost) -> bool,
        now: jiff::Timestamp,
    ) -> Vec<Lost> {
        let asking = &self.lost.there;
        let (kept, silent) = asking.at_look(&lanes);
        said_nothing(silent, &lanes);
        let mut told = Vec::new();
        let mut asked: BTreeMap<String, Vec<(String, Stretch)>> = BTreeMap::new();
        for mut lane in lanes {
            let Some((session, _)) = lane.session.clone() else {
                told.push(lane);
                continue;
            };
            let stretch = lane.stretch();
            // A cell was told of it before the presence that shuts
            // it out stood. A hush would outlast the presence, since
            // a going told keeps its clock and its ask with it, and
            // the answer kept is from before words of the session
            // were shut out: it is asked nothing and told nothing
            // while the presence stands, and asked once more after.
            let stood = kept.get(&stretch).cloned();
            // Whatever is kept of its ask, one out as any other, a
            // look that sees the presence stand lets go when one was
            // last found gone: its going is yet to come.
            if lane.shut_out {
                asking.stands_yet(&stretch);
            }
            if lane.shut_out
                && self.lost.told_a_cell(&lane.machine, &session)
                && let_go(stood.as_ref())
            {
                // How it waited is kept through a presence that
                // comes again: a link paces its ask, and the settle
                // after the presence.
                if !matches!(stood, Some(Asked::Anew(_))) {
                    asking.keep(stretch, Asked::Anew(Anew::First));
                }
                continue;
            }
            let there = match stood {
                Some(Asked::Anew(waits)) => {
                    let asks = asking.settled(&stretch, now) && untold(&lane);
                    if asks && self.asks_anew(&lane, &session, waits) {
                        let of_machine = asked.entry(lane.machine.clone()).or_default();
                        of_machine.push((session, stretch));
                    }
                    continue;
                }
                None => {
                    // Each read once, so no arm below sees a link
                    // another saw differently.
                    let asks = untold(&lane) && self.asks_reach(&lane.machine);
                    let named = Stands::named_within(std::slice::from_ref(&session));
                    if asks && named {
                        asking.keep(stretch.clone(), Asked::Out);
                        let of_machine = asked.entry(lane.machine.clone()).or_default();
                        of_machine.push((session, stretch));
                        continue;
                    }
                    if !asks {
                        if !lane.shut_out {
                            told.push(lane);
                        }
                        continue;
                    }
                    // Its machine would refuse the whole ask for it.
                    There::Unasked
                }
                Some(Asked::Out | Asked::Again | Asked::Hushed) => continue,
                Some(Asked::Told(there)) => there,
                Some(Asked::Unsettled(since)) => {
                    if now.duration_since(since) < SETTLED_AFTER {
                        continue;
                    }
                    if untold(&lane) && self.asks_reach(&lane.machine) {
                        asking.keep_twice(stretch.clone(), Asked::Out);
                        let of_machine = asked.entry(lane.machine.clone()).or_default();
                        of_machine.push((session, stretch));
                        continue;
                    }
                    // No cell is left to tell, or no link reaches
                    // its machine: it stands as its node answered.
                    There::Unknown
                }
                Some(Asked::In(stands)) => match asking.read(&lane, &session, &stands, now) {
                    Some(there) => there,
                    None => continue,
                },
            };
            if lane.shut_out && !there.confirmed() {
                said!(
                    "{}'s node didn't say the session {} ended there, and a presence that \
                     names this machine keeps any other machine's word of it out, so its \
                     lane, held {}, is told as ended to nobody",
                    lane.machine.escape_debug(),
                    session.escape_debug(),
                    lane.held.escape_debug()
                );
                asking.keep(stretch, Asked::Hushed);
                continue;
            }
            asking.keep(stretch, Asked::Told(there.clone()));
            lane.there = Some(there);
            told.push(lane);
        }
        self.put_stands(asked);
        told
    }

    /// Whether `lane`, left to be asked once more of its `session`
    /// and waiting as `waits`, a cell yet to be told of it, is
    /// asked at this look, which is then kept of it. Where it
    /// can't be, the first such look says in the log that it
    /// waits, and why: no word from before the presence tells a
    /// cell of it, and none can be had of a name its machine
    /// would refuse the whole ask for. Of one whose ask couldn't
    /// be put the look that read that said so already
    /// ([`said_nothing`]).
    fn asks_anew(&self, lane: &Lost, session: &str, waits: Anew) -> bool {
        let why = match waits {
            Anew::Unput(not) if self.reached_past(&lane.machine, not) => None,
            Anew::Unput(_) => return false,
            Anew::First | Anew::Waits => self.unasked_anew(&lane.machine, session),
        };
        let Some(why) = why else {
            (self.lost.there).keep_twice(lane.stretch(), Asked::Again);
            return true;
        };
        if waits == Anew::First {
            said_waits(lane, "", &why);
            (self.lost.there).keep(lane.stretch(), Asked::Anew(Anew::Waits));
        }
        false
    }

    /// Puts each machine's ask of `asked`, its lanes by machine,
    /// apart from the look, [`Stands::MOST`] lanes an ask.
    fn put_stands(&self, asked: BTreeMap<String, Vec<(String, Stretch)>>) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        for (machine, lanes) in asked {
            for lanes in lanes.chunks(Stands::MOST) {
                let (asks, telling) = (self.asks.clone(), self.lost.clone());
                let put = ask(asks, telling, machine.clone(), lanes.to_vec());
                drop(runtime.spawn(put));
            }
        }
    }
}
