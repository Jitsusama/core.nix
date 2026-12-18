//! A quest asked over a link (PROTOCOL.md, A Link): what this end
//! answers the other of the quests its node holds, pulled when asked
//! and never pushed. The node answers the quest's record, and one
//! document of it where one is named, on its own terms; this end
//! judges who may ask for which, hands the ask to its node's socket,
//! and bounds what crosses.
//!
//! An agents' machine's lanes run unfenced, so what the other end may read
//! is judged by this machine's own marks of what it gave that end, never by
//! the id it asks with alone ([`reaches`]): a quest it was given that is
//! shared still, and one under such a quest, so far as this machine knows
//! no README between them to be a worker's word. Nothing above a quest is
//! answered yet: a quest's parent is its README's word, and the store keeps
//! no lasting record of whose word a README is, so a worker that once wrote
//! one could name any quest above it. A quest that keeps its documents home
//! is reached only where it was itself given, since its record names them,
//! and nothing is reached through it. A session whose hold the asking end's
//! node says, and this machine's own book of starts began as no strict one,
//! reaches more: any quest held here that doesn't keep its documents home,
//! as the same session would here ([`reach`]). Where
//! this machine can't read a quest's ledger, a README on the way up,
//! or whether a worker began a quest on it, the quest is reached by
//! nothing, the end is told what it is told of any quest it doesn't
//! reach, and the log alone says which of them and why
//! ([`Unreached`]). A mark looked at only for whether it is there (a
//! quest given, a ledger's file, a share stopped) says nothing of
//! why it couldn't be looked at: it reads as the share reads it.
//!
//! A machine beside this one, neither its worker nor made by it, is
//! given nothing by this machine, so no mark of this machine's own
//! says what it may read. Where its ask names a hold it is read as
//! a worker's session is, by the book ([`reach`]). First, and where
//! it names none, it is answered by the word of the machine that
//! made this one ([`reaches_beside`]): for a quest this machine
//! shares still which that maker said the asker was given, or
//! reaches without being given it, kept on this machine's disk as
//! the maker last said it, and never by the asker's word of itself.
//! So one reads from another while their maker can't be reached.
//! Unlike the marks above, this one says why it couldn't be looked
//! at, and one this machine last kept with a fault, or whose maker's
//! name it can't read, is no yes either.
//!
//! A view ([`View`]) is asked for by its word where a document's name
//! would stand, and is no document: it is what this machine's node
//! says of a quest in its own bounded words, to any cell of the realm,
//! so a cell that has none of a quest's files can still learn what it
//! leaves open (Joel, 6 December). No mark is asked whether the other
//! end reaches the quest a view is asked of: an end that may ask this
//! machine for a quest at all is answered a view of any quest its node
//! holds, and what a view says of a quest that keeps its documents
//! home is the node's to bound. Every other ask keeps the reach above.
//!
//! A quest asked for by its tag, the six letters or digits its id
//! ends in, is judged by the id this machine's node holds it under,
//! which the end asks that node for first ([`tagged`]).
//!
//! An answer is one line, sent straight: it waits behind no share and
//! no pace holds it, so a link answers [`AT_ONCE`] at a time and
//! refuses an ask past them rather than keep it waiting, and writes no
//! reply longer than [`MOST_WRITTEN`].

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::Semaphore;
use tokio::time::Instant;

pub(super) use self::reach::Reach;
use self::reader::Reader;
use crate::forage;
use crate::node::document::kept_home;
use crate::share::exchange::Places;
use crate::share::ledger::{Ledgers, is_quest};
use crate::wire::{AskedBy, Reply, Response, View};
use crosses::crossing;
pub(super) use judged::reaches_by_marks;
#[cfg(test)]
pub(super) use judged::spend_round;
use marks::{Live, Marks};
use reads::{Reads, Stood};

/// How many quests a link answers at once. A turn is held from the ask
/// until the answer's line is written ([`Answering::crossed`]), or
/// until the node lets go of an ask it was slow to answer, so two
/// replies of [`MOST_WRITTEN`] are the most a link holds to write, and
/// two asks the most it holds at its node.
pub(super) const AT_ONCE: usize = 2;

/// The longest reply an answer is written as, in bytes: the most a
/// document is sent whole at, 256 KiB, and a quarter again for its
/// quest's record and what JSON's escapes add to both. A document
/// that would write a longer one is kept, as one too long is. The
/// frame's own few words, its kind and the ask's number, go over it.
pub(super) const MOST_WRITTEN: usize = 320 * 1024;

/// How long this end waits on its node for one answer, the reach's
/// judging and the connecting counted: past the node's own waits, ten
/// seconds for a turn and ten for the read, and inside the 90 seconds
/// the asking end waits, which cover this and the lines this end may
/// write before it hears an ask and before that ask's answer crosses.
const NODE_WITHIN: Duration = Duration::from_secs(25);

/// How many lines a minute a link's log says of the asks its node
/// heard. The other end chooses what it asks for and for whom, so
/// what it can have written here is bounded by count, not by what it
/// names.
const SAID_A_MINUTE: usize = 30;

/// How many lines a minute a link's log says of the asks refused
/// before its node heard of their quest, which cost their asker
/// nothing: a count of their own, so none of them takes a line from
/// an ask that was answered.
const REFUSED_A_MINUTE: usize = 10;

/// How many lines a minute a link's log says of the marks this
/// machine couldn't read to judge a reach by: a count of their own,
/// so no end's refused asks, which it sends for nothing, keep a fault
/// of this machine's own out of the log.
const UNREAD_A_MINUTE: usize = 10;

/// How many letters the log says of why a mark couldn't be read. A
/// ledger that can't be parsed is quoted in the error that says so,
/// at whatever length the ledger wrote.
const WHY_SAID: usize = 200;

/// `why` as the log says it: on one line, [`WHY_SAID`] letters at
/// the most.
fn one_lined(why: &str) -> String {
    forage::one_line(why).chars().take(WHY_SAID).collect()
}

/// How long a line said is remembered, so the same ask is said once.
const SAID_AGAIN: Duration = Duration::from_secs(60);

/// How many letters of who asked there the log says.
const BY_SAID: usize = 64;

/// A quest the other end asked for.
pub(super) struct Asked {
    /// The quest's id, as the other end said it.
    pub(super) quest: String,
    /// The document's name, where one is asked for.
    pub(super) document: Option<String>,
    /// Who asked the other end's node, in its words, for the log alone.
    pub(super) by: String,
}

/// The two ends of the link an ask crossed: this machine and the one
/// that asked.
#[derive(Clone)]
pub(super) struct Between {
    /// This machine.
    pub(super) here: String,
    /// The machine at the link's other end.
    pub(super) other: String,
}

/// What a link holds of the quests asked over it: the turns its answers
/// take, those of the answers it has yet to write, and what its log
/// said of them lately.
#[derive(Clone)]
pub(super) struct Answering {
    turns: Arc<Semaphore>,
    crossing: Arc<Mutex<Vec<chemosense::Turn>>>,
    told: Arc<Mutex<Told>>,
    /// How long its node is waited on for one answer.
    within: Duration,
    /// Whether the other end reads a view's answer.
    views: bool,
    /// What it holds of the chemosenses asked over it.
    sensing: chemosense::Sensing,
    /// Where a quest it refuses an end that doesn't reach it is counted.
    unlike: Option<PathBuf>,
}

impl Answering {
    /// A link that has answered nothing yet.
    pub(super) fn new() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(AT_ONCE)),
            crossing: Arc::new(Mutex::new(Vec::new())),
            told: Arc::new(Mutex::new(Told::default())),
            within: NODE_WITHIN,
            views: true,
            sensing: chemosense::Sensing::default(),
            unlike: None,
        }
    }

    /// It, for an other end that reads a view's answer where `views`,
    /// as its hello said: one from before a quest's view can't read
    /// one and ends its link at the frame, so it is answered none.
    pub(super) fn reading_views(self, views: bool) -> Self {
        Self { views, ..self }
    }

    /// It, waiting on its node no longer than `within` for an answer.
    #[cfg(test)]
    fn within(self, within: Duration) -> Self {
        Self { within, ..self }
    }

    /// Answers `asked` through `reply`, away from the link's own work:
    /// refused at once in the words `hands` refuses with, or where
    /// [`AT_ONCE`] are being answered, and else by this machine's node
    /// at the socket `hands` names, for a quest the other end reaches
    /// by the marks in its places ([`reaches`]). The log says which
    /// end asked for which quest, for whom and how it went, never what
    /// was answered. An answer the node gave keeps its turn until the
    /// link says its line is written ([`Self::crossed`]).
    pub(super) fn answer(
        &self,
        hands: Result<(PathBuf, Places), String>,
        between: Between,
        asked: Asked,
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        self.answer_by(Reach::Given, hands, between, asked, reply);
    }

    /// Answers `asked` as [`Self::answer`] does, for a session the
    /// other end's node says runs where `reader` says: for a quest
    /// that end reaches, and else for any this machine would read to
    /// the same session here ([`Reach::Held`]); or, where this end
    /// takes no such word of the other and `reader` is why, for a
    /// quest that end reaches alone ([`Reach::Untaken`]).
    pub(super) fn answer_held(
        &self,
        hands: Result<(PathBuf, Places), String>,
        between: Between,
        (asked, reader): (Asked, Result<Reader, String>),
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        let reach = reader.map_or_else(Reach::Untaken, Reach::Held);
        self.answer_by(reach, hands, between, asked, reply);
    }

    /// Answers `asked` as [`Self::answer`] does, for an end that is a
    /// machine beside this one, neither its worker nor made by it:
    /// for a quest it reaches by what the machine that made this one
    /// said the asker was given or reaches ([`reaches_beside`]), and
    /// no other.
    pub(super) fn answer_beside(
        &self,
        hands: Result<(PathBuf, Places), String>,
        between: Between,
        asked: Asked,
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        self.answer_by(Reach::Beside, hands, between, asked, reply);
    }

    /// Answers `asked` for a quest the other end reaches by `reach`.
    pub(super) fn answer_by(
        &self,
        reach: Reach,
        hands: Result<(PathBuf, Places), String>,
        between: Between,
        asked: Asked,
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        let view = (asked.document.as_deref()).and_then(View::named);
        let viewed = view.is_some();
        let held = hands.and_then(|hands| {
            if viewed && !self.views {
                let other = &between.other;
                return Err(format!("{other}'s link is too old to read a hypha's view"));
            }
            // How cells stand is said to this machine's own workers
            // and the machines it made, which hang from it: never to
            // a machine beside it, which would learn of every cell
            // here what only the machine above both is to say.
            if matches!(view, Some(View::Cell | View::Cells)) && reach.beside() {
                let Between { here, other } = &between;
                return Err(format!(
                    "{here} says how cells stand to its own workers and the machines it made, \
                     never to a machine beside it, as {other} is"
                ));
            }
            let turn = Arc::clone(&self.turns).try_acquire_owned();
            turn.map(|turn| (hands, turn)).map_err(|_| {
                format!(
                    "{} answers {} {AT_ONCE} hyphae at a time; ask again",
                    between.here, between.other
                )
            })
        });
        let ((node, places), turn) = match held {
            Ok(held) => held,
            Err(why) => {
                self.tell(said(&between, &asked, &Went::Refused), &Went::Refused);
                return reply(Err(why));
            }
        };
        let (telling, quests) = (self.clone(), places.quests.clone());
        tokio::spawn(async move {
            let (quest, document) = (asked.quest.clone(), asked.document.clone());
            let (end, ends) = (between.other.clone(), between.clone());
            let judged = reach.clone();
            // Its node is told who asked, for its own log: the kernel
            // names this end to it, never the machine it answers for.
            let asked_by = Some(AskedBy {
                machine: end.clone(),
                by: asked.by.clone(),
            });
            // A view is the node's own bounded words of a quest, said
            // to any end that may ask here at all.
            let named = (quest, document, asked_by);
            let mut read = tokio::task::spawn_blocking(move || {
                tagged::read(&judged, (&node, &places, &ends), named, viewed)
            });
            let (answer, went) =
                if let Ok(read) = tokio::time::timeout(telling.within, &mut read).await {
                    let answered = answered(read, &between, (&reach, &asked.quest), view);
                    if answered.0.is_ok() {
                        // Its line is the link's to write, and its turn is
                        // held until that is done.
                        let mut crossing =
                            (telling.crossing.lock()).unwrap_or_else(PoisonError::into_inner);
                        crossing.push((turn, None));
                    }
                    answered
                } else {
                    // The ask is still with the node, which is waited on
                    // no longer: its turn is let go only once the node
                    // does, so a node that hangs is asked no more than
                    // the turns there are.
                    tokio::spawn(async move {
                        let _ = read.await;
                        drop(turn);
                    });
                    (
                        Err(format!(
                            "{}'s node gave no answer for the hypha in time; ask again",
                            between.here
                        )),
                        Went::Late,
                    )
                };
            let held = (quests.as_path(), asked.quest.as_str());
            telling.tell_judged(said(&between, &asked, &went), &went, held);
            // A link that dropped meanwhile has nobody to answer.
            reply(answer);
        });
    }

    /// Lets go of the turn of an answer the link has now written: the
    /// link calls it once for each answer it writes of a quest.
    pub(super) fn crossed(&self) {
        let mut crossing = (self.crossing.lock()).unwrap_or_else(PoisonError::into_inner);
        let last = crossing.iter().rposition(|(_, one)| one.is_none());
        drop(last.map(|last| crossing.remove(last)));
    }

    /// Says `line` on the log, of an ask that went as `went`, unless
    /// it said the same within the last minute, or has said its most
    /// within it: [`SAID_A_MINUTE`] of the asks the node heard or was
    /// meant to, [`REFUSED_A_MINUTE`] of those refused ahead of that, and
    /// [`UNREAD_A_MINUTE`] of the marks this machine couldn't read. A
    /// mark unread is this machine's fault and no asker's word, so it
    /// is said once a minute whoever asks and for whichever quest.
    /// What it left unsaid is counted, and the count said with the
    /// next line of its kind, or as the link ends.
    fn tell(&self, line: String, went: &Went) {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        let (lately, most, mark) = match went {
            Went::Unread(why) => (&mut told.unread, UNREAD_A_MINUTE, Some(why)),
            Went::Refused | Went::Unreached | Went::UnreachedSo(_) | Went::NotAsHere(_) => {
                (&mut told.refused, REFUSED_A_MINUTE, None)
            }
            Went::Answered | Went::Kept(_) | Went::Long | Went::Gone(_) | Went::Late => {
                (&mut told.heard, SAID_A_MINUTE, None)
            }
        };
        lately.recent.retain(|(_, at)| at.elapsed() < SAID_AGAIN);
        let once = mark.unwrap_or(&line);
        if lately.recent.iter().any(|(said, _)| said == once) {
            return;
        }
        if lately.recent.len() >= most {
            lately.unsaid += 1;
            return;
        }
        match std::mem::take(&mut lately.unsaid) {
            0 => said!("{line}"),
            1 => said!("{line}; 1 more such ask went unsaid before it, past {most} lines a minute"),
            unsaid => said!(
                "{line}; {unsaid} more such asks went unsaid before it, past {most} lines a \
                 minute"
            ),
        }
        let once = mark.cloned().unwrap_or(line);
        lately.recent.push_back((once, Instant::now()));
    }
}

/// What a link's log said of the quests asked over it lately: of the
/// asks its node heard, of those refused ahead of that, and of the marks
/// this machine couldn't read.
#[derive(Default)]
struct Told {
    heard: Lately,
    refused: Lately,
    unread: Lately,
}

impl Drop for Told {
    /// A link that ends with asks unsaid says how many, so none goes
    /// uncounted.
    fn drop(&mut self) {
        match self.heard.unsaid + self.refused.unsaid + self.unread.unsaid {
            0 => {}
            1 => said!("mycelium: 1 ask for hyphae over a link went unsaid as it ended"),
            unsaid => {
                said!("mycelium: {unsaid} asks for hyphae over a link went unsaid as it ended");
            }
        }
    }
}

/// The lines of one kind a link's log said lately.
#[derive(Default)]
struct Lately {
    /// Each line said within the last minute, and when; of a mark
    /// unread, why it couldn't be read, which its line is said once
    /// by.
    recent: VecDeque<(String, Instant)>,
    /// How many lines went unsaid since the last one said.
    unsaid: u64,
}

/// How an ask went, for the log.
enum Went {
    /// Refused before the quest was looked for: by who asks, or since
    /// as many as the link answers at once were under way.
    Refused,
    /// The other end doesn't reach the quest.
    Unreached,
    /// The other end doesn't reach the quest, and what more the log
    /// says of why ([`Reach::refused`]).
    UnreachedSo(String),
    /// The other end doesn't reach the quest, and the session that
    /// asked there isn't read as one here, and why.
    NotAsHere(String),
    /// This machine can't say whether the other end reaches the
    /// quest, and why, as the log says it: a ledger, a README or a
    /// record of its own it couldn't read, or a worker's mark of a
    /// quest it began that it couldn't look at.
    Unread(String),
    /// This machine's node answered it.
    Answered,
    /// This machine's node refused it, and the words it refused in.
    Kept(String),
    /// This machine's node answered it past what a link writes.
    Long,
    /// This machine's node gave no answer, and why.
    Gone(String),
    /// This machine's node gave no answer in the time it has.
    Late,
}

/// The log's line for `asked`, which went as `went`. A quest is named
/// only by an id or a tag shaped as one, a document never, and who
/// asked there only as a quote cut short.
fn said(between: &Between, asked: &Asked, went: &Went) -> String {
    let Between { here, other } = between;
    let quest = if is_quest(&asked.quest) || tagged::is_tag(&asked.quest) {
        asked.quest.as_str()
    } else {
        "a hypha named as none is"
    };
    let which = match asked.document.as_deref().map(View::named) {
        Some(Some(View::Open)) => format!("{quest}'s open view"),
        // What is named with a cell's view is no quest, and the
        // asker's to choose, so the log names none of it.
        Some(Some(View::Cell)) => "the view of a cell".to_owned(),
        Some(Some(View::Cells)) => "the view of a machine's cells".to_owned(),
        Some(None) => format!("a document of {quest}"),
        None => format!("{quest}'s record"),
    };
    let by: String = forage::one_line(&asked.by).chars().take(BY_SAID).collect();
    let went = match went {
        Went::Refused => "and was refused".to_owned(),
        Went::Unreached => "which it doesn't reach, and was refused".to_owned(),
        Went::UnreachedSo(so) => format!("which it doesn't reach, and {so}, and was refused"),
        Went::NotAsHere(why) => format!(
            "which it doesn't reach and its session doesn't read as here ({why}), and was refused"
        ),
        Went::Unread(why) => format!("which it can't say it reaches ({why}), and was refused"),
        Went::Answered => "which its node answered".to_owned(),
        Went::Kept(why) => format!("which its node refused: {}", forage::one_line(why)),
        Went::Long => "which its node answered past what a link writes".to_owned(),
        Went::Gone(why) => format!("which its node didn't answer: {}", forage::one_line(why)),
        Went::Late => "which its node didn't answer in time".to_owned(),
    };
    format!("mycelium: {other} asked {here} for {which}, for {by:?}, {went}")
}

/// What `read`, the ask of this machine's node, came to: the node's
/// answer bounded to the reply a link writes, or why there is none,
/// in words that say nothing of where the node is; and how it went,
/// for the log.
fn answered(
    read: Result<std::io::Result<Result<Reply, Unreached>>, tokio::task::JoinError>,
    between: &Between,
    (reach, quest): (&Reach, &str),
    view: Option<View>,
) -> (Reply, Went) {
    let here = &between.here;
    match read {
        // What the node answered crosses only as a link lets it.
        Ok(Ok(Ok(Ok(response @ Response::Hypha(_))))) => match crossing(here, response, view) {
            Ok(response) => (Ok(response), Went::Answered),
            Err((why, went)) => (Err(why), went),
        },
        // Only a quest's answer crosses, and only one keeps a turn
        // until the link writes it.
        Ok(Ok(Ok(Ok(_)))) => (
            Err(format!(
                "{here}'s node gave no answer for the hypha; ask again"
            )),
            Went::Gone("what it said is no answer to a hypha's ask".to_owned()),
        ),
        Ok(Ok(Ok(Err(why)))) => (Err(why.clone()), Went::Kept(why)),
        Ok(Ok(Err(unreached))) => reach.refused(unreached, between, quest),
        Ok(Err(error)) => (
            Err(format!(
                "{here}'s node gave no answer for the hypha; ask again"
            )),
            Went::Gone(error.to_string()),
        ),
        Err(error) => (
            Err(format!("{here}'s answer for the hypha stopped; ask again")),
            Went::Gone(error.to_string()),
        ),
    }
}

/// Why `other` is answered nothing of a quest it doesn't reach, in
/// words that name no quest and are the same whether this machine
/// holds the quest or not: which quests it reaches, and how it comes
/// by another.
fn unreached(here: &str, other: &str) -> String {
    format!(
        "{here} answers {other} for a hypha it was given that is shared still, and for one \
         under such a hypha, and this is neither. Nothing above a hypha is answered yet. Ask \
         for a share of it"
    )
}

/// Whether `other`, a machine beside this one, reaches the quest
/// `quest`: one this machine shares still in its own right, as
/// [`reaches`] reads that of a quest given, which the machine that
/// made this one said `other` was given too
/// ([`Places::sibling_given`]), or reaches without being given it
/// ([`Places::sibling_reaches`]). That record is the maker's word,
/// kept on this machine's disk, and never the asker's: a machine
/// named in it for no quest, or for another, reaches nothing, and
/// nothing under or above the quest is reached through it. A machine given
/// a quest holds it whole, so the record that the asker was given it too is
/// all that is weighed; a quest that keeps its documents home is answered
/// by its record alone, as its node answers any.
///
/// Who reaches a quest is the maker's judgement by [`reaches`],
/// carried here as it last said it, and this machine adds none. A
/// machine named only so is answered nothing the maker wouldn't
/// answer it: none of a quest this machine's own copy marks to keep
/// its documents home ([`kept_home`]), which the maker answers to no
/// machine that only reaches it.
///
/// # Errors
///
/// When `other` doesn't reach `quest`, or this machine can't say:
/// the record, or the quest's ledger, couldn't be looked at, said as
/// [`Unreached::Unread`] for the log.
pub(super) fn reaches_beside(places: &Places, other: &str, quest: &str) -> Result<(), Unreached> {
    if !is_quest(quest) {
        return Err(Unreached::ByMarks);
    }
    let unread = |error: std::io::Error| {
        Unreached::Unread(format!(
            "the record of which machines were given a hypha can't be looked at: {error}"
        ))
    };
    if !places.sibling_given(other, quest).map_err(unread)?
        && (!places.sibling_reaches(other, quest).map_err(unread)?
            || kept_home(&places.quests, quest))
    {
        return Err(Unreached::ByMarks);
    }
    match shared_in_its_own_right(&places.ledgers(), quest) {
        Ok(true) => Ok(()),
        Ok(false) => Err(Unreached::ByMarks),
        Err(error) => Err(Unreached::Unread(format!(
            "{quest}'s ledger can't be read: {error}"
        ))),
    }
}

/// Whether this machine shares `quest` still in its own right: it
/// keeps a ledger of it that no person's stop stands beside, and not
/// one kept only as the quest above another, for its README. What a
/// machine answers a machine beside for goes by it ([`reaches_beside`]),
/// and so does a session of the quest it starts for one.
///
/// # Errors
///
/// When the quest's ledger can't be read.
pub(super) fn shared_in_its_own_right(ledgers: &Ledgers, quest: &str) -> std::io::Result<bool> {
    if ledgers.unshared(quest) || !ledgers.shares(quest) {
        return Ok(false);
    }
    Ok(!ledgers.look(quest)?.above)
}

/// Why an end is answered nothing of a quest before any node is asked.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Unreached {
    /// By this machine's marks, each read, it doesn't reach the quest.
    ByMarks,
    /// By this machine's marks it doesn't reach the quest, its node's
    /// book of starts reads the session that asked as one here, and
    /// the quest keeps its documents home ([`kept_home`]).
    KeptHome,
    /// A ledger or a README on the way couldn't be read, a worker's
    /// mark of a quest it began couldn't be looked at, or, of a
    /// machine beside this one, the record of what it was given, so
    /// this machine can't say that it reaches the quest: which, and
    /// why.
    Unread(String),
    /// By this machine's marks it doesn't reach the quest, and no
    /// word of the hold its asker runs in stood for it: this
    /// machine's node gave no yes or no of the hold, or the end is
    /// one whose word of a hold isn't taken ([`Reach`]). Which, and
    /// why, for the log.
    NoWord(String),
    /// By this machine's marks it doesn't reach the quest, and its
    /// node's book of starts reads the session that asked as none of
    /// its own, or as one it reads no quest to: which, in the node's
    /// words ([`Reach::Held`]), and the mark this machine couldn't
    /// read on the way, where there is one, for the log.
    NotAsHere(String, Option<String>),
}

/// Whether the end `other` reaches the quest `quest`, by this machine's
/// own marks in `places`:
///
/// - a quest it was given ([`Places::given`]) that this machine shares
///   still in its own right: one a person stopped sharing is answered
///   nothing, whatever mark stands and whatever is shared under it,
///   and nor is one whose ledger is kept for its README alone, as the
///   quest above another ([`Stood::above`]);
/// - one under such a quest that no worker began ([`Places::begun`]),
///   as the READMEs here name each one's parent ([`Places::above`]).
///   A quest a worker began is here by that worker's word alone, so it
///   anchors nothing under it. The walk up reads no README this
///   machine knows may be a worker's word: none of a quest `other` was
///   given, which it may write, none of a quest any worker began, none
///   its quest's ledger says a worker wrote ([`Stood::wrote_readme`]), and
///   none of a quest a person stopped sharing here. Nor is a quest
///   reached this way that keeps its documents home, or whose README
///   can't be read to say it doesn't ([`kept_home`]), and nor is one
///   that hangs from the quest given through such a quest: its record
///   names its documents, the share sends that record only where it
///   was given, and a quest answered under it would say by its parent
///   that the one between is kept home. The mark is read only of a
///   README the walk read, once the walk has found the quest given,
///   so an ask that reaches nothing reads no mark. It is this
///   machine's own reading, made before its node is asked: a node of
///   any build is asked only for a quest this end may be answered. A
///   README that can't be read for the mark reads as a mark.
///
/// A ledger that can't be read reaches nothing, and a README on the
/// way up that can't be read ends the walk there, said by the walk
/// with why ([`Places::above_read`]). A worker's mark of a quest it
/// began that can't be looked at ([`Places::begun_read`]) reads as a
/// mark, where the share reads it as none: read so, a quest a worker
/// began would anchor what hangs under it. Each is said as
/// [`Unreached::Unread`], for the log. The marks looked at only for
/// whether they are there ([`Places::given`], a ledger's file, a
/// share stopped) read as the share reads them where they can't be
/// looked at, and nothing says so here.
///
/// Nothing above a quest is reached: its parent is its README's word,
/// and nothing here says for good whose word a README is. What a
/// ledger says of a worker's writing ends with the ledger, and a quest
/// a worker began through another machine has no mark here, so a
/// README of either kind is walked as the person's: that is what
/// keeps the quests above unanswered. Its mark stands as its parent
/// does: a worker that wrote such a README without the mark has its
/// quest answered to an end that reaches it as under, though a
/// person marked it; that worker was given the quest whole. An id
/// that is no quest's reaches nothing, and is never looked for.
///
/// # Errors
///
/// When `other` doesn't reach `quest`, or this machine can't say.
pub(super) fn reaches(places: &Places, other: &str, quest: &str) -> Result<(), Unreached> {
    reaches_reading(places, other, quest, &Reads::default(), &Live)
}

/// Whether the end `other` reaches the quest `quest` ([`reaches`]),
/// reading this machine's quests through `reads` and asking for its
/// marks through `marks`.
fn reaches_reading(
    places: &Places,
    other: &str,
    quest: &str,
    reads: &Reads,
    marks: &impl Marks,
) -> Result<(), Unreached> {
    if !is_quest(quest) {
        return Err(Unreached::ByMarks);
    }
    let ledgers = places.ledgers();
    let unread = RefCell::new(None);
    let stands = |id: &str, right: fn(Stood) -> bool| {
        !marks.unshared(&ledgers, id)
            && match reads.ledger(&ledgers, id) {
                Ok(stood) => right(stood),
                Err(why) => {
                    unread.replace(Some(why));
                    false
                }
            }
    };
    let given = |id: &str| {
        marks.given(places, other, id) && ledgers.shares(id) && stands(id, |stood| !stood.above)
    };
    // A mark that can't be looked at is read as a mark: a quest a
    // worker began anchors nothing, so reading it as none would
    // answer what the mark is there to keep (KP0L6A fc9e046d). The
    // why names what couldn't be looked at and never the quest asked
    // of, which is the asker's word: a folder of marks unread is one
    // mark to the log, whichever quests are asked for.
    let begun = |id: &str| {
        marks.begun(places, id).unwrap_or_else(|error| {
            unread.replace(Some(format!(
                "a worker's mark of a hypha it began can't be looked at: {error}"
            )));
            true
        })
    };
    let walked = |id: &str| {
        !marks.given(places, other, id) && !begun(id) && stands(id, |stood| !stood.wrote_readme)
    };
    let reached = || {
        if given(quest) {
            return true;
        }
        if !walked(quest) {
            return false;
        }
        let mut under = vec![quest.to_owned()];
        let (above, ended) = reads.above(places, quest);
        for above in above {
            if given(&above) && !begun(&above) {
                return !under.iter().any(|id| reads.kept_home(places, id));
            }
            if !walked(&above) {
                return false;
            }
            under.push(above);
        }
        // The walk ended at a quest whose README names none above
        // it, or at one whose README couldn't be read for the name,
        // which the walk says with why. One that isn't there is a
        // quest this machine doesn't hold.
        if let Some(why) = ended {
            unread.replace(Some(why));
        }
        false
    };
    if reached() {
        return Ok(());
    }
    Err(unread.take().map_or(Unreached::ByMarks, Unreached::Unread))
}

pub(super) mod chemosense;
#[cfg(test)]
mod counted;
mod crosses;
mod judged;
mod marks;
mod reach;
pub(super) mod reader;
mod reads;
pub mod tagged;
#[cfg(test)]
mod tests;
