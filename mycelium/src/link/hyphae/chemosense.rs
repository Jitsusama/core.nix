//! A chemosense asked over a link: which of this machine's quests
//! say a need's words ([`crate::wire::Chemosense`]), answered by its
//! node to a session of the machine that asks.
//!
//! It is answered only down the judge a quest asked for such a
//! session is ([`super::reach`]): the asking end is this machine's
//! worker or a machine its node made, its node says the hold the
//! session runs in, or the session it proved asks in none, this end
//! takes that word of it, and this machine's node says of its own
//! book of starts that it reads as here. A worker beside this one,
//! its name proved by its link, is answered the same way for a
//! session its node says so, since a worker asks those beside it
//! while the machine that made them all says nothing. Any other end
//! its link proves is answered for a session its node says so too,
//! and this machine gave such an end nothing: its
//! node is asked of the quests whose README names this machine's
//! realm and of no other (`of_realm`), whatever the ask itself said
//! of that. Who asks, and the ask's own bounds, are judged before
//! the node hears of it, in words that are the same whatever this
//! machine holds. The node then answers as its own socket does: it
//! matches no quest that keeps its documents home, for anybody.
//!
//! One is answered at a time, one asked meanwhile waiting for its
//! turn ([`TURN_WITHIN`]), and it takes one of the turns quests
//! are answered in ([`super::AT_ONCE`]), so a quest asked meanwhile
//! still has a turn; so many a minute are taken for the node and no
//! more ([`A_MINUTE`]); and the answer crosses whole inside
//! [`MOST_WRITTEN`] or not at all. The log says which quests an
//! answer named, by their ids, and no line of it says a word asked.

use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Instant;

use super::reach::unreadable;
use super::{Answering, BY_SAID, Between, NODE_WITHIN, Went, one_lined};
use crate::client::Client;
use crate::forage;
use crate::link::asks::chemosense::Sought;
use crate::link::membership::Hello;
use crate::wire::{
    Chemosense, Chemosensed, OneMachine, ReadsAs, ReadsAsHere, Reply, Request, Response,
};

/// How many chemosenses a minute a link takes for its node: the
/// other end chooses how often it asks, and each costs the node a
/// reading of its records, or waits here for its turn at one.
pub(in crate::link) const A_MINUTE: usize = 30;

/// How long a chemosense waits for the one turn they are answered
/// in, as one waits at the node's own socket, and no longer than
/// its node is waited on: two a session asks together are answered
/// one after the other, and one behind a node that hangs is told to
/// ask again.
const TURN_WITHIN: Duration = Duration::from_secs(10);

/// The minute [`A_MINUTE`] is counted over.
const MINUTE: Duration = Duration::from_secs(60);

/// The longest reply a chemosense's answer is written as, in bytes:
/// five rows of a passage, a title, a document's name and a quest's
/// id at their longest, twice over for what JSON's escapes add. An
/// answer that would write a longer one is refused whole.
pub(in crate::link) const MOST_WRITTEN: usize = 32 * 1024;

/// The turn an answer holds until its line is written: one of the
/// turns quests are answered in, and the one a chemosense has where
/// the answer is of one.
pub(super) type Turn = (OwnedSemaphorePermit, Option<OwnedSemaphorePermit>);

/// What a link holds of the chemosenses asked over it.
#[derive(Clone)]
pub(super) struct Sensing {
    /// Whether the other end said it reads the answer to one.
    said: bool,
    /// The one answered at a time.
    one: Arc<Semaphore>,
    /// When each handed to the node within the last minute was.
    handed: Arc<Mutex<VecDeque<Instant>>>,
}

impl Default for Sensing {
    fn default() -> Self {
        Self {
            said: false,
            one: Arc::new(Semaphore::new(1)),
            handed: Arc::new(Mutex::new(VecDeque::new())),
        }
    }
}

/// How the end that asks stands to this one, as its link knows it.
pub(in crate::link) struct Stands {
    /// Why it is answered none by what it is, where it is neither
    /// this machine's worker, a machine its node made, nor a worker
    /// beside it whose link proved its name.
    pub(in crate::link) unanswered: Option<String>,
    /// Why this end takes no word of its node's of where a session
    /// runs, where it takes none; none of a worker beside it, whose
    /// hold this machine's node judges by its own book.
    pub(in crate::link) untaken: Option<String>,
    /// Whether it is answered only of the quests whose README names
    /// this machine's realm: an end its link proves that this
    /// machine gave nothing.
    pub(in crate::link) of_realm: bool,
    /// This machine's node's socket, where this link reaches one.
    pub(in crate::link) node: Option<PathBuf>,
}

#[cfg(test)]
impl Stands {
    /// As a worker of this machine stands whose word of a hold is
    /// taken, over a link that reaches its node at `node`.
    pub(in crate::link) const fn of_a_worker(node: PathBuf) -> Self {
        Self {
            unanswered: None,
            untaken: None,
            of_realm: false,
            node: Some(node),
        }
    }
}

/// Whether a link's answer `reply` held a turn that is let go as its
/// line is written ([`Answering::crossed`]), and whether it is a
/// chemosense's.
pub(in crate::link) const fn turn_of(reply: &Reply) -> Option<bool> {
    match reply {
        Ok(Response::Hypha(_)) => Some(false),
        Ok(Response::Chemosense(_)) => Some(true),
        _ => None,
    }
}

impl Answering {
    /// It, for an other end that said `other` in its hello: one that
    /// reads no view's answer is answered none
    /// ([`Self::reading_views`]), and one that reads no chemosense's
    /// answer has each it asks dropped.
    pub(in crate::link) fn heard(self, other: &Hello) -> Self {
        let sensing = Sensing {
            said: other.chemosense,
            ..self.sensing.clone()
        };
        Self {
            sensing,
            ..self.reading_views(other.views)
        }
    }

    /// Answers `sought` through `reply`, away from the link's own
    /// work: refused at once where `stands` or the ask's own bounds
    /// say why, or past [`A_MINUTE`]; refused where its turn doesn't
    /// come in time ([`Self::turn`]); and else by this machine's
    /// node, asked first whether the hold reads as here and then
    /// the ask its own socket takes, which reads the quests that
    /// name this machine's realm alone where `stands` says so and
    /// only there. One from an end
    /// that never said it reads the answer is dropped unanswered: it
    /// couldn't have asked, and an answer it can't read would end
    /// its link. The log says which end asked, how many words and for
    /// whom, how it went, why where it was refused here, and which
    /// quests an answer named, never a word, a title or a passage. An
    /// answer the node gave keeps its turn until the link says its
    /// line is written ([`Self::crossed`]).
    pub(in crate::link) fn chemosense(
        &self,
        stands: &Stands,
        between: Between,
        mut sought: Sought,
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        // By how the end stands, never by what its frame said.
        sought.asked.of_realm = stands.of_realm;
        if !self.sensing.said {
            let Between { here, other } = &between;
            let dropped = format!(
                "mycelium: {other} asked {here} a chemosense though it never said it reads the \
                 answer to one, which is dropped"
            );
            return self.tell(dropped, &Went::Refused);
        }
        let taken =
            lets(stands, &between, &sought).and_then(|node| self.paced(&between).map(|()| node));
        let node = match taken {
            Ok(node) => node,
            Err((why, went)) => {
                self.tell(unanswered(&between, &sought, &went, &why), &went);
                return reply(Err(why));
            }
        };
        let telling = self.clone();
        tokio::spawn(async move {
            let turn = match telling.turn(&between).await {
                Ok(turn) => turn,
                Err((why, went)) => {
                    telling.tell(unanswered(&between, &sought, &went, &why), &went);
                    return reply(Err(why));
                }
            };
            let (ends, asked) = (between.clone(), sought.clone());
            let mut read = tokio::task::spawn_blocking(move || of_node(&node, &ends, &asked));
            let (answer, went) =
                if let Ok(read) = tokio::time::timeout(telling.within, &mut read).await {
                    let answered = answered(read, &between);
                    if answered.0.is_ok() {
                        // Its line is the link's to write, and its
                        // turn is held until that is done.
                        let mut crossing =
                            (telling.crossing.lock()).unwrap_or_else(PoisonError::into_inner);
                        crossing.push(turn);
                    }
                    answered
                } else {
                    // The ask is still with the node: its turn is
                    // let go only once the node lets go of it.
                    tokio::spawn(async move {
                        let _ = read.await;
                        drop(turn);
                    });
                    let late = format!(
                        "{}'s node gave no answer for the chemosense in time; ask again",
                        between.here
                    );
                    (Err(late), Went::Late)
                };
            let line = said(&between, &sought, &went);
            telling.tell(format!("{line}{}", naming(&answer)), &went);
            // A link that dropped meanwhile has nobody to answer.
            reply(answer);
        });
    }

    /// Lets go of the turn of an answer the link has now written, a
    /// chemosense's where `sensed` and a quest's where not: the
    /// link calls it once for each such answer it writes.
    pub(in crate::link) fn written(&self, sensed: bool) {
        if !sensed {
            return self.crossed();
        }
        let mut crossing = (self.crossing.lock()).unwrap_or_else(PoisonError::into_inner);
        let last = crossing.iter().rposition(|(_, one)| one.is_some());
        drop(last.map(|last| crossing.remove(last)));
    }

    /// The turn of one more chemosense handed to the node, waited
    /// on while another holds it for [`TURN_WITHIN`] at the most,
    /// or why it has none: the one turn didn't come in that time,
    /// or the turns quests are answered in are taken as it does.
    async fn turn(&self, between: &Between) -> Result<Turn, (String, Went)> {
        let Between { here, other } = between;
        let refused = |why: String| (why, Went::Refused);
        let one = Arc::clone(&self.sensing.one).acquire_owned();
        let within = self.within.min(TURN_WITHIN);
        let Ok(Ok(one)) = tokio::time::timeout(within, one).await else {
            return Err(refused(format!(
                "{here} answers {other} one chemosense at a time; ask again"
            )));
        };
        let quests = super::AT_ONCE;
        let turn = Arc::clone(&self.turns).try_acquire_owned().map_err(|_| {
            refused(format!(
                "{here} answers {other} {quests} hyphae at a time, a chemosense among them; ask \
                 again"
            ))
        })?;
        Ok((turn, Some(one)))
    }

    /// Counts one more chemosense taken for the node in this
    /// minute, before it waits for its turn, so no more than
    /// [`A_MINUTE`] wait at once; or why it is one too many.
    fn paced(&self, between: &Between) -> Result<(), (String, Went)> {
        let Between { here, other } = between;
        let refused = |why: String| (why, Went::Refused);
        let mut handed = (self.sensing.handed.lock()).unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        while (handed.front()).is_some_and(|at| now.duration_since(*at) >= MINUTE) {
            handed.pop_front();
        }
        if let Some(first) = handed.front().filter(|_| handed.len() >= A_MINUTE) {
            let left = MINUTE.saturating_sub(now.duration_since(*first));
            return Err(refused(format!(
                "{here} answers {other} {A_MINUTE} chemosenses a minute, and this is one more; \
                 ask again in {} s",
                left.as_secs().max(1)
            )));
        }
        handed.push_back(now);
        Ok(())
    }
}

/// This machine's node's socket, where `stands` and the ask's own
/// bounds let `sought` be handed to it; else what its asker is told
/// and how it went, for the log. Nothing here looks at what this
/// machine holds, so no refusal tells of it.
fn lets(stands: &Stands, between: &Between, sought: &Sought) -> Result<PathBuf, (String, Went)> {
    let Between { here, other } = between;
    let refused = |why: String| (why, Went::Refused);
    if let Some(why) = &stands.unanswered {
        return Err(refused(why.clone()));
    }
    if !sought.reader.judged() {
        return Err(refused(format!(
            "{here} answers a chemosense for a session of {other}'s that its ask names, and \
             this ask names none"
        )));
    }
    if let Some(why) = &stands.untaken {
        let told = format!(
            "{here} takes no word of {other}'s of the hold a session runs in over this link, so \
             it answers it no chemosense"
        );
        return Err((told, Went::NotAsHere(one_lined(why))));
    }
    sought.asked.bounded().map_err(refused)?;
    let node = stands.node.clone();
    node.ok_or_else(|| refused(format!("{here} answers no chemosense over this link")))
}

/// Why the node was asked no chemosense: what it said of the hold.
enum Unheld {
    /// Its book of starts doesn't read the hold as one of its own,
    /// and its reason.
    No(String),
    /// It gave no yes and no such no, and what it said.
    NoWord(String),
}

/// What the node at `node` answers `sought`: asked first whether the
/// hold its asker runs in reads as here, once, and only on its yes
/// the ask its own socket takes.
///
/// # Errors
///
/// When the node gave no answer: it wasn't there, hung up, or said
/// nothing in [`NODE_WITHIN`].
fn of_node(node: &Path, between: &Between, sought: &Sought) -> io::Result<Result<Reply, Unheld>> {
    let reads = Request::ReadsAsHere(ReadsAsHere {
        machine: between.other.clone(),
        held: sought.reader.hold().unwrap_or_default().to_owned(),
        session: sought.reader.session.clone(),
    });
    let said = Client::connect_within(node, NODE_WITHIN).and_then(|mut node| node.ask(&reads));
    match said {
        Ok(Ok(Response::ReadsAsHere(ReadsAs::Yes))) => {}
        Ok(Ok(Response::ReadsAsHere(ReadsAs::No(why)))) => return Ok(Err(Unheld::No(why))),
        Ok(Ok(_)) => {
            let no_answer = "what it said is no answer to that ask";
            return Ok(Err(Unheld::NoWord(no_answer.to_owned())));
        }
        Ok(Err(why)) => return Ok(Err(Unheld::NoWord(why))),
        // A whole line this build can't read is a word it doesn't
        // know, which is no yes; any other failure is no answer.
        Err(error) if unreadable(&error) => return Ok(Err(Unheld::NoWord(error.to_string()))),
        Err(error) => return Err(error),
    }
    let ask = Request::Chemosense(sought.asked.clone());
    Client::connect_within(node, NODE_WITHIN)?.ask(&ask).map(Ok)
}

/// What `read`, the asks of this machine's node, came to: the node's
/// answer as a link lets it cross, or why there is none, in words
/// that say nothing of where the node is; and how it went, for the
/// log.
fn answered(
    read: Result<io::Result<Result<Reply, Unheld>>, tokio::task::JoinError>,
    between: &Between,
) -> (Reply, Went) {
    let Between { here, other } = between;
    let none = || {
        Err(format!(
            "{here}'s node gave no answer for the chemosense; ask again"
        ))
    };
    match read {
        Ok(Ok(Ok(Ok(Response::Chemosense(said))))) => match crossing(here, said) {
            Ok(said) => (Ok(Response::Chemosense(said)), Went::Answered),
            Err(why) => (Err(why), Went::Long),
        },
        Ok(Ok(Ok(Ok(_)))) => (
            none(),
            Went::Gone("what it said is no answer to a chemosense".to_owned()),
        ),
        Ok(Ok(Ok(Err(why)))) => (
            Err(format!("{here}'s node refused it: {why}")),
            Went::Kept(why),
        ),
        Ok(Ok(Err(Unheld::No(why)))) => (
            Err(format!(
                "{here} answers a chemosense for a session of {other}'s as it would for the \
                 same session here, by the fence {here}'s own book of starts wrote for its \
                 hold, and no hold of {other}'s in that book reads so: {why}"
            )),
            Went::NotAsHere(one_lined(&why)),
        ),
        Ok(Ok(Err(Unheld::NoWord(why)))) => (
            Err(format!(
                "{here}'s node didn't say whether a hold of {other}'s reads as here, so it \
                 answers it no chemosense"
            )),
            Went::NotAsHere(one_lined(&why)),
        ),
        Ok(Err(error)) => (none(), Went::Gone(error.to_string())),
        Err(error) => (
            Err(format!(
                "{here}'s answer for the chemosense stopped; ask again"
            )),
            Went::Gone(error.to_string()),
        ),
    }
}

/// `said`, the node's answer, as it crosses: of this machine alone,
/// under the name this link knows it by, and written in no more than
/// [`MOST_WRITTEN`] bytes.
fn crossing(here: &str, said: Chemosensed) -> Result<Chemosensed, String> {
    let mut machines = said.machines;
    let one = machines.pop().filter(|_| machines.is_empty());
    let Some(own) = one.and_then(OneMachine::only_said) else {
        return Err(format!(
            "{here}'s node answered the chemosense of other than its own records alone"
        ));
    };
    let said = Chemosensed {
        machines: vec![OneMachine::said(here.to_owned(), own)],
    };
    let written = serde_json::to_string(&said).map_or(usize::MAX, |written| written.len());
    if written > MOST_WRITTEN {
        return Err(format!(
            "{here}'s answer to the chemosense is past what a link answers in one line"
        ));
    }
    Ok(said)
}

/// Which quests `answer` names, to end the log's line of an ask that
/// was answered, and nothing for one that wasn't. Which of a
/// machine's quests another machine's session was told of can be read
/// afterwards only here, so each is said by its id, the ids a node
/// writes and [`Chemosense::ROWS`] of them at most, and never a
/// title or a passage.
fn naming(answer: &Reply) -> String {
    let Ok(Response::Chemosense(said)) = answer else {
        return String::new();
    };
    let rows = || (said.machines.iter()).flat_map(|one| one.said.iter().flat_map(|own| &own.rows));
    let most = usize::try_from(Chemosense::ROWS).unwrap_or(usize::MAX);
    let named: Vec<&str> = rows()
        .map(|row| row.quest.as_str())
        .filter(|quest| forage::is_quest_id(quest))
        .take(most)
        .collect();
    match (named.len(), rows().count().saturating_sub(named.len())) {
        (0, 0) => ", naming no hypha".to_owned(),
        (0, more) => format!(", naming no hypha by an id in its {more} rows"),
        (_, 0) => format!(", naming {}", named.join(", ")),
        (_, more) => format!(", naming {} and {more} rows more", named.join(", ")),
    }
}

/// The log's line for `sought`, answered nothing here for `why`
/// and so gone as `went`: [`said`]'s line, and after it the why its
/// asker is told, where the line holds none. A refusal said with
/// no why can't be told from a fault by whoever reads this log.
fn unanswered(between: &Between, sought: &Sought, went: &Went, why: &str) -> String {
    let line = said(between, sought, went);
    if matches!(went, Went::NotAsHere(_)) {
        return line;
    }
    format!("{line}: {}", forage::one_line(why))
}

/// The log's line for `sought`, which went as `went`: how many words
/// it asked and never one of them, and who asked there only as a
/// quote cut short. Why its node refused one is said in that node's
/// words, which count the ask's words and quote none.
fn said(between: &Between, sought: &Sought, went: &Went) -> String {
    let Between { here, other } = between;
    let words = match sought.asked.words.len() {
        1 => "1 word".to_owned(),
        words => format!("{words} words"),
    };
    let by: String = forage::one_line(&sought.by).chars().take(BY_SAID).collect();
    let went = match went {
        Went::NotAsHere(why) => {
            format!("whose session doesn't read as here ({why}), and was refused")
        }
        Went::Answered => "which its node answered".to_owned(),
        Went::Kept(why) => format!("which its node refused: {}", forage::one_line(why)),
        Went::Long => "which its node answered past what a link writes".to_owned(),
        Went::Gone(why) => format!("which its node didn't answer: {}", forage::one_line(why)),
        Went::Late => "which its node didn't answer in time".to_owned(),
        Went::Refused | Went::Unreached | Went::UnreachedSo(_) | Went::Unread(_) => {
            "and was refused".to_owned()
        }
    };
    format!("mycelium: {other} asked {here} a chemosense of {words}, for {by:?}, {went}")
}
