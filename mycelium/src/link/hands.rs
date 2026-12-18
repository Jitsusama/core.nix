//! A lend handed over a link: the end of a machine that lends to the
//! other end's hands it the budget its lend file names for it, the key
//! with it, so the other machine's sessions call their model straight
//! from there rather than through this machine. The handing end sends it
//! as the link comes up and again every [`EVERY`], so a changed file or a
//! new key reaches it within that, and takes it back within
//! [`LOOKED_EVERY`] of a cut, of `hands` leaving its lend file or of
//! spend-watch saying its budget is spent, saying so again every
//! [`EVERY`] while it hands nothing, and within [`LOOKED_EVERY`] where
//! whether it feeds the machine changed since it said so. The
//! handed end takes one only over a link its far key proved, and gives
//! it to its node the way the node's asks come: from the node's own
//! process, for a link it keeps, or over the connection carrying its
//! asks, for one the other machine dialled ([`super::carried`]). The node
//! takes it only from there, and only from the machine it borrows from,
//! and keeps it in memory, and through its own start in a file kept
//! in memory ([`crate::lend::lender`]), for
//! [`crate::lend::lender::HANDED_LASTS`] past the last it was handed
//! while a link reaches its lender, and for up to
//! [`crate::lend::lender::HANDED_APART_MOST`] while none does.
//! To a worker its lend file names and that isn't cut off, each hand, a
//! budget or a take-back alike, carries the tokens the lender feeds too
//! ([`crate::lend::lender::feeds`]), which the worker writes where its
//! node is told to. Feeds ride only a hand said, so while none can be
//! made (its key not had, its lend file unread) none is fed.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use super::runs::RunSaid;
use crate::client::Client;
use crate::lend::Hands;
use crate::lend::lender::{EndedBy, HANDED_LASTS, Hand, Handed, Lender, Looked, Unhanded};
use crate::wire::{Request, Response};

/// How often a lend is handed again over a link that stays up: soon
/// enough that a key turned over at its source reaches every machine
/// within the hour, and seldom enough that running the key's command
/// costs nothing worth counting.
pub const EVERY: Duration = Duration::from_secs(10 * 60);

/// How often the handing end reads whether it still hands the other end
/// a budget, its cuts and its lend file both, without having the key: so
/// a cut, or `hands` dropped from its lend, takes back what was handed
/// within a minute rather than at the next [`EVERY`].
pub const LOOKED_EVERY: Duration = Duration::from_secs(60);

/// Handing a lend to the other end of one link, for as long as it is
/// held: dropping it stops it, as the link ends.
pub(super) struct Handing(tokio::task::JoinHandle<()>);

impl Handing {
    /// Hands `machine` what `lender` says it hands it, through `saying`
    /// to the link's loop, now and every [`EVERY`] after, looking every
    /// [`LOOKED_EVERY`] whether it still does, until the loop is gone or
    /// this is dropped. Where `feeding`, as it is for a worker alone,
    /// each hand carries what the lender feeds. Whether a make
    /// `booked` the machine's name or its link only said it is the
    /// lender's to weigh ([`Lender::looks_at_named`]).
    pub(super) fn start(
        lender: Arc<Lender>,
        (machine, booked): (String, bool),
        saying: mpsc::UnboundedSender<RunSaid>,
        feeding: bool,
    ) -> Self {
        Self::start_paced(
            lender,
            (machine, booked),
            saying,
            feeding,
            (LOOKED_EVERY, EVERY),
        )
    }

    /// Hands as [`Self::start`] does, looking and handing again at the
    /// paces `(looked, every)`. Where the lender hands `machine` nothing
    /// now, as a cut, its file or its spend-watch says, it takes back what
    /// it handed, and says so again every `every` while it still hands
    /// nothing, as it would hand a budget again, so a take-back the other
    /// end lost is said anew, and at the next look where whether the
    /// machine is fed over this link changed since ([`taken_back`]).
    /// A file that can't be read leaves what was
    /// handed standing until it lapses, as a key not had does, since it
    /// says nothing of whether the machine is handed one ([`unhanded`]).
    /// Why is said in the log each time it changes, never once a turn
    /// nor again at each link-up, since the lender notes what was said
    /// of the machine last ([`Lender::notes_anew`]),
    /// where a cut or the file hands it nothing as where one refuses;
    /// this handing keeps what its look last found too, so a machine the
    /// lender forgot, past the most it notes, is said once a link-up,
    /// never once a look.
    /// Each look reads the cuts and the file once for its hand, its
    /// reason and whether it is fed ([`Lender::looks_at_named`]), and
    /// once more for a machine fed, for what its lender would feed.
    /// A lender that reads no lend file hands no machine a lend, and
    /// says nothing of it: one that lends what it was handed passes
    /// on to `machine`, a machine beside it, what its own lender fed
    /// it ([`super::asks::lends::passes_on`]).
    pub(super) fn start_paced(
        lender: Arc<Lender>,
        (machine, booked): (String, bool),
        saying: mpsc::UnboundedSender<RunSaid>,
        feeding: bool,
        (looked, every): (Duration, Duration),
    ) -> Self {
        // A lender of what it was handed hands no machine a lend: it
        // passes on to one beside it the tokens its own lender fed it.
        if lender.lends_a_hand() {
            let passing = super::asks::lends::passes_on(lender, machine, saying, (looked, every));
            return Self(tokio::spawn(passing));
        }
        Self(tokio::spawn(async move {
            let mut looking = tokio::time::interval(looked);
            // When it last said something, and whether that handed a
            // budget or took one back, so a link that comes up with
            // nothing to hand takes back what an older link handed.
            let mut said_last: Option<Said> = None;
            // Why this handing's last look found the machine handed
            // nothing, said or not.
            let mut noted = Noted::of(lender.clone(), &machine);
            // The machines it last said it would feed: a hand to a
            // machine fed says them, read apart from the look, and a
            // look that finds them changed, as by a cut of another
            // machine, hands at once, so a worker passes on by them
            // ([`Lender::passes_on`]) within a look of the change.
            let mut said_would = None;
            loop {
                looking.tick().await;
                let looked = lender.looks_at_named(&machine, booked).over_a_link(feeding);
                let fed = looked.is_fed();
                let would = fed.then(|| lender.would_feed()).flatten();
                let pace = if would == said_would {
                    every
                } else {
                    Duration::ZERO
                };
                let said = to_say(looked, &mut noted, &mut said_last, pace).await;
                if let Some(mut said) = said {
                    said.would_feed.clone_from(&would);
                    said_would = would;
                    // A mint runs only when a token is due, within its
                    // command's 30 s, and the hand waits for it. A cut
                    // machine's take-back is fed nothing, as is any
                    // hand of a link that feeds nothing.
                    if fed && let Some(feeds) = lender.feeds() {
                        said.feeds = feeds.fed(jiff::Timestamp::now().as_second()).await;
                    }
                    if saying.send(RunSaid::Hands(said)).is_err() {
                        return;
                    }
                }
            }
        }))
    }
}

/// What a handing says of what one look found, `looked`, given what it
/// said last and what it noted: the budget, its key had, where one is
/// the machine's and none was handed within `every`; a take-back where
/// it is handed nothing; and nothing where what was handed stands.
async fn to_say(
    looked: Looked,
    noted: &mut Noted,
    said_last: &mut Option<Said>,
    every: Duration,
) -> Option<Hands> {
    let handing_now = |said: &Said| said.handed && said.at.elapsed() < every;
    let fed = looked.is_fed();
    if looked.hand() == Ok(Hand::Budget) && said_last.as_ref().is_some_and(handing_now) {
        // Its budget was handed within the pace and is its still, so no
        // key is had and nothing is sent. A reason a look sees is over
        // all the same, so one that comes back is said again.
        noted.none_a_look_sees();
        return None;
    }
    match looked.handing().await {
        Ok(Handed::Budget(hands)) => {
            noted.none();
            *said_last = Some(Said::now(true));
            Some(hands)
        }
        // A key not had leaves what was handed standing, and is asked
        // again at the next look.
        Ok(Handed::Keyless(why)) => {
            noted.note_standing(&why, EndedBy::AKeyHad, said_last.as_ref());
            None
        }
        // A lender that reads no lend file says no reason.
        Ok(Handed::Nothing(why)) => {
            if let Some(why) = why {
                noted.note(&why, EndedBy::ALook);
            }
            taken_back(said_last, every, fed)
        }
        Err(why) => unhanded(noted, why, said_last, every, fed),
    }
}

/// What a link's handing said last, and when.
struct Said {
    at: tokio::time::Instant,
    /// Whether it handed a budget, rather than took one back.
    handed: bool,
    /// Whether a take-back was said of a machine fed then, one a lend
    /// named and no cut stopped, over a link that feeds its far end;
    /// never read of a budget.
    fed: bool,
}

impl Said {
    fn now(handed: bool) -> Self {
        Self {
            at: tokio::time::Instant::now(),
            handed,
            fed: false,
        }
    }

    /// Whether it handed a budget that may stand yet: a handing lives
    /// as long as its link, and with a link a hand ends
    /// [`HANDED_LASTS`] after it was made.
    fn may_stand(&self) -> bool {
        self.handed && self.at.elapsed() < HANDED_LASTS
    }
}

/// What takes back what was handed: where nothing was said yet, a budget
/// was handed, it was last taken back `every` ago or more, or whether
/// the machine is `fed` changed since it was; none where a take-back
/// was said since. A take-back carries what the machine is fed, and one
/// that carries nothing ends each token fed before it: so a machine
/// handed nothing and then cut off, or named by no lend, is told at
/// the next look, as one whose cut is lifted is fed again then.
fn taken_back(said_last: &mut Option<Said>, every: Duration, fed: bool) -> Option<Hands> {
    let due = said_last
        .as_ref()
        .is_none_or(|said| said.handed || said.fed != fed || said.at.elapsed() >= every);
    due.then(|| {
        *said_last = Some(Said {
            fed,
            ..Said::now(false)
        });
        Hands::taken_back()
    })
}

/// What a look says where the lender hands the machine `noted` is of
/// nothing it can tell, as `why` says, given what was `said` last: a
/// lend file that can't be read says nothing of this machine, so what
/// was handed stands until it lapses, and a bad edit on the maker never
/// stops every machine's model calls at once; one that reads and refuses
/// takes it back.
fn unhanded(
    noted: &mut Noted,
    why: Unhanded,
    said_last: &mut Option<Said>,
    every: Duration,
    fed: bool,
) -> Option<Hands> {
    match why {
        Unhanded::Unread(why) => {
            noted.note_standing(&why, EndedBy::ALook, said_last.as_ref());
            None
        }
        Unhanded::Refused(why) => {
            noted.note(&why, EndedBy::ALook);
            taken_back(said_last, every, fed)
        }
    }
}

/// Why one link's handing last found its machine handed nothing,
/// said by it or not.
struct Noted {
    lender: Arc<Lender>,
    machine: String,
    /// The reason its last look found, said or not, none once a
    /// budget is handed or a look finds it standing.
    why: Option<String>,
}

impl Noted {
    /// What a handing of `lender`'s to `machine` notes, nothing found
    /// yet.
    fn of(lender: Arc<Lender>, machine: &str) -> Self {
        Self {
            lender,
            machine: machine.to_owned(),
            why: None,
        }
    }

    /// Says in the log why the machine is handed nothing, where it
    /// differs from what this handing's last look found, said or not,
    /// and from what the lender last said of it. The lender notes only
    /// so many machines
    /// ([`crate::lend::lender::NOTED_MOST`]) and past them forgets the
    /// one it was asked of longest ago, so what this handing found last
    /// is all that keeps the reason of a machine forgotten from every
    /// look.
    fn note(&mut self, why: &str, ended_by: EndedBy) {
        if self.anew(why, ended_by) {
            said!("mycelium: {} is handed no lend: {why}", self.machine);
        }
    }

    /// Says in the log why the machine is handed nothing new, as
    /// [`Self::note`] does, where what it was handed is left standing:
    /// its lend can't be read, or more than one names it, or its key
    /// can't be had. So nobody reads a hand as taken back that its
    /// sessions still call with until it lapses. Only a link that
    /// `said_last` a budget, less than a hand lasts with a link ago
    /// ([`HANDED_LASTS`]), knows it sent one that may stand yet: after
    /// a take-back, before this link said anything, or once its hand
    /// has lapsed as a fault outlasts it, the machine may hold none or
    /// what another link handed, so the log says only that nothing is
    /// taken back. The lender notes what the reason is `ended_by`, a
    /// key not had being one no look sees ([`Lender::notes_anew`]).
    fn note_standing(&mut self, why: &str, ended_by: EndedBy, said_last: Option<&Said>) {
        if !self.anew(why, ended_by) {
            return;
        }
        if said_last.is_some_and(Said::may_stand) {
            said!(
                "mycelium: {} is handed nothing new, and what it holds stands until it \
                 lapses: {why}",
                self.machine
            );
        } else {
            said!(
                "mycelium: {} is handed nothing, and nothing it may hold is taken back: {why}",
                self.machine
            );
        }
    }

    /// Whether `why` is to be said: it differs from what this handing
    /// found last, said or not, and from what the lender last said of
    /// the machine.
    /// One that stands as this handing last found it is counted by the
    /// lender
    /// as a look all the same ([`Lender::notes_still`]), so the machine
    /// keeps its place among those the lender notes while its link
    /// stands.
    fn anew(&mut self, why: &str, ended_by: EndedBy) -> bool {
        if self.why.as_deref() == Some(why) {
            self.lender.notes_still(&self.machine);
            return false;
        }
        self.why = Some(why.to_owned());
        self.lender.notes_anew(&self.machine, why, ended_by)
    }

    /// Forgets the reason, here and at the lender, as a budget is
    /// handed, so one that comes back is said again.
    fn none(&mut self) {
        self.why = None;
        self.lender.notes_none(&self.machine);
    }

    /// Forgets the reason a look sees over, here and at the lender,
    /// whichever link noted it: as a look finds the budget the
    /// machine's own with no key asked, its lend is read and one lend
    /// names it. A key not had, which no look sees, stays noted at the
    /// lender for the link that asked it until a key is had or another
    /// reason is said in its place: a handing that asked one is past
    /// its pace until a key is had, so none it noted itself is
    /// forgotten here.
    fn none_a_look_sees(&mut self) {
        self.why = None;
        self.lender.notes_none_a_look_sees(&self.machine);
    }
}

impl Drop for Handing {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Handing what `from`, the machine at the other end, last handed this
/// one on to this machine's node at `node`, from the node's own process,
/// for as long as it is held: dropping it stops it, as the link ends.
pub(super) struct ToNode(pub(super) tokio::task::JoinHandle<()>);

impl Drop for ToNode {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Gives what `from` last `handed` this machine to its node at `node`,
/// for a link the node keeps in its own process, which is the one asker
/// of its socket it takes a lend from. One at a time and the last alone,
/// so an older lend never reaches the node after a newer one; it runs on
/// its own, so the link's loop never waits on the node, and what the node
/// refuses is said in the log.
pub(super) fn to_node(
    node: PathBuf,
    from: &str,
    mut handed: watch::Receiver<Option<Hands>>,
) -> ToNode {
    let from = from.to_owned();
    ToNode(tokio::spawn(async move {
        while handed.changed().await.is_ok() {
            let Some(hands) = handed.borrow_and_update().clone() else {
                continue;
            };
            let asked = Request::Hands {
                from: from.clone(),
                hands,
            };
            let node = node.clone();
            let reply =
                tokio::task::spawn_blocking(move || Client::connect(&node)?.ask(&asked)).await;
            let why = match reply {
                Ok(Ok(Ok(Response::Handed))) => continue,
                Ok(Ok(Ok(other))) => format!("its node answered {other:?}"),
                Ok(Ok(Err(why))) => why,
                Ok(Err(error)) => format!("its node didn't answer: {error}"),
                Err(error) => format!("handing it on stopped: {error}"),
            };
            said!("mycelium: what {from} handed this machine isn't taken: {why}");
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// When a take-back is said again.
    mod fed;
    /// What two links to one machine leave of each other's reasons.
    mod looks;
    /// What a worker passes on, and what a lender says it would feed.
    mod passed_on;

    #[test]
    fn a_lend_that_cant_be_read_leaves_the_hand_and_one_that_refuses_takes_it_back() {
        let every = Duration::from_secs(3600);
        let mut here = Noted::of(Arc::new(Lender::handed(false, false)), "skiff");
        let noted = || {
            crate::lines::said()
                .iter()
                .filter(|said| {
                    **said
                        == "mycelium: skiff is handed nothing new, and what it holds stands \
                            until it lapses: a lend isn't JSON"
                })
                .count()
        };
        let mut said_last = Some(Said::now(true));
        let unread = || Unhanded::Unread("a lend isn't JSON".to_owned());
        assert!(
            unhanded(&mut here, unread(), &mut said_last, every, false).is_none(),
            "a lend that can't be read says nothing"
        );
        assert!(
            said_last.as_ref().is_some_and(|said| said.handed),
            "so what was handed stands"
        );
        assert_eq!(noted(), 1, "and why is said");
        assert!(
            unhanded(&mut here, unread(), &mut said_last, every, false).is_none(),
            "as at the next look"
        );
        assert_eq!(noted(), 1, "where the same why is said no more");
        let refused = Unhanded::Refused("spend-watch won't let room be spent".to_owned());
        let taken = unhanded(&mut here, refused, &mut said_last, every, false);
        assert!(
            taken.is_some_and(|hands| hands.is_taken_back()),
            "a lend that reads and refuses takes it back"
        );
        assert!(
            said_last.as_ref().is_some_and(|said| !said.handed),
            "and that is what was said last"
        );
        assert!(
            crate::lines::said().iter().any(|said| said
                == "mycelium: skiff is handed no lend: spend-watch won't let room be spent"),
            "said as a hand taken back, which it is"
        );
        // A lend that can't be read after a take-back, or before this
        // link said anything, was said as leaving what the machine
        // holds standing, of a machine that may hold nothing.
        let may_hold_none = |machine: &str| {
            let line = format!(
                "mycelium: {machine} is handed nothing, and nothing it may hold is taken \
                 back: a lend isn't JSON"
            );
            crate::lines::said()
                .iter()
                .filter(|said| **said == line)
                .count()
        };
        assert!(unhanded(&mut here, unread(), &mut said_last, every, false).is_none());
        assert_eq!(
            (noted(), may_hold_none("skiff")),
            (1, 1),
            "a why that comes back after a take-back is said again, and of nothing held"
        );
        let mut wren = Noted::of(Arc::new(Lender::handed(false, false)), "wren");
        let mut nothing_said = None;
        assert!(unhanded(&mut wren, unread(), &mut nothing_said, every, false).is_none());
        assert_eq!(
            (nothing_said.is_none(), may_hold_none("wren")),
            (true, 1),
            "as is one found before this link said anything"
        );
    }

    // A fault that outlasts the hand, as a lend file broken a minute
    // after a budget was handed and broken another way half an hour
    // on: the log said what the machine holds stands, of a machine
    // whose hand had lapsed, the link up all the while.
    #[tokio::test(start_paused = true)]
    async fn a_why_that_comes_once_the_hand_has_lapsed_isnt_said_as_one_standing() {
        use crate::lend::lender::HANDED_LASTS;

        let every = Duration::from_secs(3600);
        let mut here = Noted::of(Arc::new(Lender::handed(false, false)), "kestrel");
        let said = |words: &str| {
            crate::lines::said()
                .iter()
                .filter(|said| *said == words)
                .count()
        };
        let stands = |why: &str| {
            said(&format!(
                "mycelium: kestrel is handed nothing new, and what it holds stands until it \
                 lapses: {why}"
            ))
        };
        let mut said_last = Some(Said::now(true));
        tokio::time::advance(HANDED_LASTS.saturating_sub(Duration::from_secs(1))).await;
        let unread = Unhanded::Unread("it isn't a lend at line 3, column 4".to_owned());
        assert!(unhanded(&mut here, unread, &mut said_last, every, false).is_none());
        assert_eq!(
            stands("it isn't a lend at line 3, column 4"),
            1,
            "a hand within its time with a link is said to stand"
        );
        tokio::time::advance(Duration::from_secs(1)).await;
        let unread = Unhanded::Unread("it isn't a lend at line 5, column 6".to_owned());
        assert!(unhanded(&mut here, unread, &mut said_last, every, false).is_none());
        assert_eq!(
            (
                stands("it isn't a lend at line 5, column 6"),
                said(
                    "mycelium: kestrel is handed nothing, and nothing it may hold is taken \
                     back: it isn't a lend at line 5, column 6"
                )
            ),
            (0, 1),
            "one past it has lapsed, the link up since, so nothing is said to stand"
        );
        assert!(
            said_last.as_ref().is_some_and(|said| said.handed),
            "and what was said last is as it was: nothing is sent or taken back"
        );
    }

    // A link that comes up while the lend file is broken, or the key's
    // command fails, has handed nothing: the reason is said through
    // the same look a link's loop makes, and of nothing held.
    #[tokio::test]
    async fn a_link_that_comes_up_to_a_fault_says_nothing_it_may_hold_is_taken_back() {
        use super::super::tests::{handing_tern, rewritten};

        let every = Duration::from_secs(3600);
        let may_hold_none = || {
            crate::lines::said()
                .iter()
                .filter(|said| {
                    said.starts_with(
                        "mycelium: tern is handed nothing, and nothing it may hold is taken \
                         back: ",
                    )
                })
                .count()
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        rewritten(&dir.path().join("lends.json"), "{");
        let (mut noted, mut said_last) = (Noted::of(lender.clone(), "tern"), None);
        let unread = to_say(lender.looks_at("tern"), &mut noted, &mut said_last, every).await;
        assert!(unread.is_none(), "a lend that can't be read sends nothing");
        assert_eq!(
            (may_hold_none(), said_last.is_none()),
            (1, true),
            "and before this link handed anything, it is said of nothing held"
        );
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        rewritten(&dir.path().join("key.sh"), "exit 1\n");
        let (mut noted, mut said_last) = (Noted::of(lender.clone(), "tern"), None);
        let keyless = to_say(lender.looks_at("tern"), &mut noted, &mut said_last, every).await;
        assert!(keyless.is_none(), "a key not had sends nothing");
        assert_eq!(
            (may_hold_none(), said_last.is_none()),
            (2, true),
            "as is a key not had before this link handed anything"
        );
    }

    // Past the most a lender notes it noted no other machine and forgot
    // none: a machine handed no budget held its place for the node's
    // whole run, linked or not, and each machine past them was said at
    // every link-up. The one forgotten is the one asked of longest ago,
    // whenever it was first noted: wren-1, asked of again, outlasts
    // wren-2.
    #[test]
    fn past_the_most_a_lender_forgets_the_reason_it_noted_longest_ago() {
        use crate::lend::lender::NOTED_MOST;

        let lender = Arc::new(Lender::handed(false, false));
        for kept in 0..NOTED_MOST {
            assert!(lender.notes_anew(
                &format!("wren-{kept}"),
                "a lend isn't JSON",
                EndedBy::ALook
            ));
        }
        let (no_budget, most) = ("its lend here names no budget to hand it", NOTED_MOST);
        assert!(
            lender.notes_anew("wren-5", no_budget, EndedBy::ALook)
                && !lender.notes_anew("wren-0", "a lend isn't JSON", EndedBy::ALook),
            "a machine among the most, noted again, takes no other's place"
        );
        assert!(
            lender.notes_anew("wren-0", no_budget, EndedBy::ALook),
            "a machine noted has each new reason noted, which is then the latest"
        );
        let said = || {
            crate::lines::said()
                .iter()
                .filter(|said| **said == "mycelium: skiff is handed no lend: a lend isn't JSON")
                .count()
        };
        assert!(
            !lender.notes_anew("wren-1", "a lend isn't JSON", EndedBy::ALook),
            "a machine asked of again is said nothing new, and is the latest asked of"
        );
        let mut here = Noted::of(lender.clone(), "skiff");
        here.note("a lend isn't JSON", EndedBy::ALook);
        here.note("a lend isn't JSON", EndedBy::ALook);
        assert_eq!(said(), 1, "a machine past the most is said once");
        Noted::of(lender.clone(), "skiff").note("a lend isn't JSON", EndedBy::ALook);
        assert_eq!(
            said(),
            1,
            "and not again at its next link, the lender having noted it"
        );
        assert!(
            lender.notes_anew("wren-2", "a lend isn't JSON", EndedBy::ALook),
            "in place of the machine asked of longest ago, which is said anew when next asked"
        );
        assert!(
            !lender.notes_anew("wren-1", "a lend isn't JSON", EndedBy::ALook)
                && !lender.notes_anew("wren-0", no_budget, EndedBy::ALook)
                && !lender.notes_anew(
                    &format!("wren-{}", most - 1),
                    "a lend isn't JSON",
                    EndedBy::ALook
                ),
            "while those noted later are kept, one whose reason changed among them"
        );
        // Skiff's own turn to be forgotten comes: the handing that said
        // its reason keeps it from every look, and its next link says
        // it once more.
        for later in 0..most {
            assert!(lender.notes_anew(
                &format!("tern-{later}"),
                "a lend isn't JSON",
                EndedBy::ALook
            ));
        }
        here.note("a lend isn't JSON", EndedBy::ALook);
        assert_eq!(
            said(),
            1,
            "forgotten by the lender, it isn't said at a look"
        );
        Noted::of(lender, "skiff").note("a lend isn't JSON", EndedBy::ALook);
        assert_eq!(said(), 2, "and is said once more at its next link");
        here.none();
        here.note("a lend isn't JSON", EndedBy::ALook);
        assert_eq!(
            said(),
            3,
            "and a reason forgotten as a budget is handed is said again"
        );
    }

    // A look that found the budget standing within the pace sent
    // nothing and left the reason last said noted, so a fault that
    // came back after a mend was never said again.
    #[tokio::test]
    async fn a_reason_over_while_a_budget_stands_is_said_again_when_it_comes_back() {
        use super::super::tests::{handing_tern, rewritten};

        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        let file = dir.path().join("lends.json");
        let lend = std::fs::read_to_string(&file).expect("the lend as written");
        let every = Duration::from_secs(3600);
        let mut noted = Noted::of(lender.clone(), "tern");
        let mut said_last = None;
        let standing = || {
            crate::lines::said()
                .iter()
                .filter(|said| {
                    said.starts_with(
                        "mycelium: tern is handed nothing new, and what it holds stands until \
                         it lapses: ",
                    )
                })
                .count()
        };
        let handed = to_say(lender.looks_at("tern"), &mut noted, &mut said_last, every).await;
        assert!(
            handed.is_some_and(|hands| !hands.is_taken_back()),
            "its budget is handed"
        );
        rewritten(&file, "{");
        let unread = to_say(lender.looks_at("tern"), &mut noted, &mut said_last, every).await;
        assert!(unread.is_none(), "a lend that can't be read sends nothing");
        assert_eq!(standing(), 1, "and why is said");
        rewritten(&file, &lend);
        let mended = to_say(lender.looks_at("tern"), &mut noted, &mut said_last, every).await;
        assert!(
            mended.is_none(),
            "its budget its own again within the pace, nothing is sent"
        );
        rewritten(&file, "{");
        let again = to_say(lender.looks_at("tern"), &mut noted, &mut said_last, every).await;
        assert!(again.is_none());
        assert_eq!(standing(), 2, "the fault that came back is said again");
    }

    // A look that found the budget standing within its pace forgot the
    // reason the lender noted, though it had asked no key: so of two
    // links to one machine, a key not had was said once by each.
    #[tokio::test]
    async fn a_key_not_had_is_said_once_though_another_link_finds_the_budget_standing() {
        use super::super::tests::{handing_tern, rewritten};

        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        let (due, within) = (Duration::ZERO, Duration::from_secs(3600));
        let (mut first, mut second) = (
            (Noted::of(lender.clone(), "tern"), None),
            (Noted::of(lender.clone(), "tern"), None),
        );
        let standing = || {
            crate::lines::said()
                .iter()
                .filter(|said| {
                    said.starts_with(
                        "mycelium: tern is handed nothing new, and what it holds stands until \
                         it lapses: ",
                    )
                })
                .count()
        };
        for (noted, said_last) in [&mut first, &mut second] {
            let handed = to_say(lender.looks_at("tern"), noted, said_last, within).await;
            assert!(
                handed.is_some_and(|hands| !hands.is_taken_back()),
                "each link hands its budget"
            );
        }
        rewritten(&dir.path().join("key.sh"), "exit 1\n");
        // The first link's pace is out, so it asks the key; the second
        // is within its own, so its look asks none.
        let keyless = to_say(lender.looks_at("tern"), &mut first.0, &mut first.1, due).await;
        assert!(keyless.is_none(), "a key not had sends nothing");
        assert_eq!(standing(), 1, "and why is said");
        let stands = to_say(
            lender.looks_at("tern"),
            &mut second.0,
            &mut second.1,
            within,
        )
        .await;
        assert!(stands.is_none(), "a budget standing sends nothing");
        let keyless = to_say(lender.looks_at("tern"), &mut second.0, &mut second.1, due).await;
        assert!(keyless.is_none());
        assert_eq!(
            standing(),
            1,
            "the look that asked no key forgot no reason, so the lender says it once"
        );
    }
}
