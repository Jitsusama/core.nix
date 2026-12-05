//! A quest asked over a link (PROTOCOL.md, A Link): what this end
//! answers the other of the quests its node holds, pulled when asked
//! and never pushed. The node answers the quest's record, and one
//! document of it where one is named, on its own terms; this end
//! judges who may ask for which, hands the ask to its node's socket,
//! and bounds what crosses.
//!
//! A room's lanes run unfenced, so what the other end may read is
//! judged by this machine's own marks of what it gave that end, never
//! by the id it asks with alone ([`reaches`]): a quest it was given,
//! one under such a quest, and one above a quest it was given and may
//! not write. A quest it may write names its own parent, so nothing is
//! answered above one. Any quest of the realm is a wider reach, a rule
//! to loosen by its own ruling and not where this one ends.
//!
//! An answer is one line, sent straight: it waits behind no share and
//! no pace holds it, so a link answers [`AT_ONCE`] at a time and
//! refuses an ask past them rather than keep it waiting, and writes no
//! line longer than [`MOST_WRITTEN`].

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::Semaphore;
use tokio::time::Instant;

use crate::client::Client;
use crate::forage;
use crate::share::exchange::Places;
use crate::wire::{Document, Kept, Reply, Request, Response};

/// How many quests a link answers at once. Each answer holds the
/// link's one writer for as long as its line takes to cross, so two
/// lines of [`MOST_WRITTEN`] are the most a link is ever behind by.
pub(super) const AT_ONCE: usize = 2;

/// The longest line an answer is written as, in bytes: the most a
/// document is sent whole at, 256 KiB, and a quarter again for its
/// quest's record and what JSON's escapes add to both. A document
/// that would write a longer line is kept, as one too long is.
pub(super) const MOST_WRITTEN: usize = 320 * 1024;

/// How long this end waits on its node for one answer: past the
/// node's own waits, ten seconds for a turn and ten for the read, and
/// inside the half minute the asking end waits.
const NODE_WITHIN: Duration = Duration::from_secs(25);

/// How many lines a link's asks for quests write to the log a minute.
/// The other end chooses what it asks for and for whom, so what it
/// can have written here is bounded by count, not by what it names.
const SAID_A_MINUTE: usize = 30;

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
pub(super) struct Between {
    /// This machine.
    pub(super) here: String,
    /// The machine at the link's other end.
    pub(super) other: String,
}

/// What a link holds of the quests asked over it: the turns its answers
/// take, and what its log said of them lately.
#[derive(Clone)]
pub(super) struct Answering {
    turns: Arc<Semaphore>,
    told: Arc<Mutex<Told>>,
}

impl Answering {
    /// A link that has answered nothing yet.
    pub(super) fn new() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(AT_ONCE)),
            told: Arc::new(Mutex::new(Told::default())),
        }
    }

    /// Answers `asked` through `reply`, away from the link's own work:
    /// refused at once in the words `hands` refuses with, or where
    /// [`AT_ONCE`] are being answered, and else by this machine's node
    /// at the socket `hands` names, for a quest the other end reaches
    /// by the marks in its places ([`reaches`]). The log says which
    /// end asked for which quest, for whom and how it went, never what
    /// was answered.
    pub(super) fn answer(
        &self,
        hands: Result<(PathBuf, Places), String>,
        between: Between,
        asked: Asked,
        reply: impl FnOnce(Reply) + Send + 'static,
    ) {
        let held = hands.and_then(|hands| {
            let turn = Arc::clone(&self.turns).try_acquire_owned();
            turn.map(|turn| (hands, turn)).map_err(|_| {
                format!(
                    "{} answers {} {AT_ONCE} quests at a time; ask again",
                    between.here, between.other
                )
            })
        });
        let ((node, places), turn) = match held {
            Ok(held) => held,
            Err(why) => {
                self.tell(said(&between, &asked, &Went::Refused));
                return reply(Err(why));
            }
        };
        let telling = self.clone();
        tokio::spawn(async move {
            let (answer, went) = answered(node, places, &between, &asked).await;
            telling.tell(said(&between, &asked, &went));
            // A link that dropped meanwhile has nobody to answer.
            reply(answer);
            drop(turn);
        });
    }

    /// Says `line` on the log unless it said the same within the last
    /// minute, or has said [`SAID_A_MINUTE`] lines within it: what it
    /// left unsaid is counted, and the count said once a line is said
    /// again.
    fn tell(&self, line: String) {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        told.recent.retain(|(_, at)| at.elapsed() < SAID_AGAIN);
        if told.recent.iter().any(|(said, _)| *said == line) {
            return;
        }
        if told.recent.len() >= SAID_A_MINUTE {
            told.unsaid += 1;
            return;
        }
        if told.unsaid > 0 {
            said!(
                "mycelium: {} more asks for quests over this link went unsaid, past \
                 {SAID_A_MINUTE} lines a minute",
                told.unsaid
            );
            told.unsaid = 0;
        }
        said!("{line}");
        told.recent.push_back((line, Instant::now()));
    }
}

/// What a link's log said of the quests asked over it lately.
#[derive(Default)]
struct Told {
    /// Each line said within the last minute, and when.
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
    /// This machine's node answered it.
    Answered,
    /// This machine's node refused it, in words of its own.
    Kept,
    /// This machine's node gave no answer, or one too long to cross.
    Unanswered,
}

/// The log's line for `asked`, which went as `went`. A quest is named
/// only by an id shaped as one, a document never, and who asked there
/// only as a quote cut short.
fn said(between: &Between, asked: &Asked, went: &Went) -> String {
    let Between { here, other } = between;
    let quest = if forage::is_quest_id(&asked.quest) {
        asked.quest.as_str()
    } else {
        "a quest named as none is"
    };
    let which = if asked.document.is_some() {
        format!("a document of {quest}")
    } else {
        format!("{quest}'s record")
    };
    let by: String = forage::one_line(&asked.by).chars().take(BY_SAID).collect();
    let went = match went {
        Went::Refused => "and was refused",
        Went::Unreached => "which it doesn't reach, and was refused",
        Went::Answered => "which its node answered",
        Went::Kept => "which its node refused",
        Went::Unanswered => "which its node didn't answer",
    };
    format!("mycelium: {other} asked {here} for {which}, for {by:?}, {went}")
}

/// This machine's node's answer to `asked`, bounded to the line a link
/// writes, or why there is none; and how it went, for the log.
async fn answered(
    node: PathBuf,
    places: Places,
    between: &Between,
    asked: &Asked,
) -> (Reply, Went) {
    let Between { here, other } = between;
    let (quest, document, end) = (asked.quest.clone(), asked.document.clone(), other.clone());
    let read = tokio::task::spawn_blocking(move || {
        if !reaches(&places, &end, &quest) {
            return Ok(None);
        }
        Client::connect_within(&node, NODE_WITHIN)?
            .ask(&Request::Hypha { quest, document })
            .map(Some)
    })
    .await;
    match read {
        Ok(Ok(Some(Ok(response)))) => match written(response) {
            Ok(response) => (Ok(response), Went::Answered),
            Err(why) => (Err(why), Went::Unanswered),
        },
        Ok(Ok(Some(Err(why)))) => (Err(why), Went::Kept),
        Ok(Ok(None)) => (Err(unreached(here, other)), Went::Unreached),
        Ok(Err(error)) => (
            Err(format!(
                "{here}'s node gave no answer for the quest: {error}; ask again"
            )),
            Went::Unanswered,
        ),
        Err(error) => (
            Err(format!(
                "{here}'s answer for the quest stopped: {error}; ask again"
            )),
            Went::Unanswered,
        ),
    }
}

/// Why `other` is answered nothing of a quest it doesn't reach, in
/// words that name no quest: which quests it reaches, and how it comes
/// by another.
fn unreached(here: &str, other: &str) -> String {
    format!(
        "{here} answers {other} for a quest it was given, one under such a quest, and one \
         above a quest it was given and may not write, and this is none of them: what a \
         quest {other} may write names above it is {other}'s own word. Ask for a share of it"
    )
}

/// The node's `response` as a link writes it: one written past
/// [`MOST_WRITTEN`] keeps its document, as one too long, and one past
/// it still is refused. The frame's own few words aren't counted.
fn written(response: Response) -> Result<Response, String> {
    let fits = |response: &Response| {
        serde_json::to_vec(response).is_ok_and(|line| line.len() <= MOST_WRITTEN)
    };
    match response {
        response if fits(&response) => Ok(response),
        Response::Hypha(mut hypha) if hypha.document.is_some() => {
            hypha.document = Some(Document::Kept(Kept::Long));
            Some(Response::Hypha(hypha))
                .filter(fits)
                .ok_or_else(|| LONG.to_owned())
        }
        _ => Err(LONG.to_owned()),
    }
}

/// What an answer too long to cross, even with its document kept, is
/// refused with.
const LONG: &str = "the quest's record is past what a link answers in one line";

/// Whether the end `other` reaches the quest `quest`, by this machine's
/// own marks in `places`: one it was given ([`Places::given`]), one
/// under such a quest, as the READMEs here name each one's parent
/// ([`Places::above`]), and one above a quest it was given and may not
/// write. A quest `other` may write ([`Places::given_to_write`]), as
/// one it began is, carries a README of `other`'s own writing, so the
/// parent it names is `other`'s word and nothing is reached through
/// it. The chain from a quest up to one given is read from READMEs
/// `other` can't write unless a quest on the chain is itself given.
/// An id that is no quest's reaches nothing, and is never looked for.
pub(super) fn reaches(places: &Places, other: &str, quest: &str) -> bool {
    if !forage::is_quest_id(quest) {
        return false;
    }
    if places.given(other, quest) {
        return true;
    }
    if (places.above(quest).iter()).any(|above| places.given(other, above)) {
        return true;
    }
    let read_alone =
        |given: &&String| places.given(other, given) && !places.given_to_write(other, given);
    let shared = places.ledgers().quests().unwrap_or_default();
    (shared.iter().filter(read_alone)).any(|given| places.above(given).iter().any(|a| a == quest))
}

#[cfg(test)]
mod tests;

/// What the tests of a turn held until its line is written, and of a
/// node waited on no longer than a time, are written against: neither
/// does anything yet.
impl Answering {
    /// Lets go of the turn of an answer the link has now written.
    pub(super) fn crossed(&self) {
        let _ = self;
    }

    /// It, waiting on its node no longer than `within` for an answer.
    #[cfg(test)]
    fn within(self, within: Duration) -> Self {
        let _ = within;
        self
    }
}
