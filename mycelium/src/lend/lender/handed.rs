//! A lender of what it is handed: how one is made, how it sees the
//! machine that handed it its lend, and the taking of a hand, each
//! change of what it holds said once in the log.

use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::lend::Hands;

use super::answering::spelt;
use super::drain::Lends;
use super::held::{Finds, HANDED_LASTS, Held, clock, held_again};
use super::spend::usd;
use super::written::handed_written;
use super::{Lender, Source, folder, kept};

/// What a hand changed of what a lender handed its lend holds
/// ([`Lender::heard`]), which the lender says in the log as it takes
/// the hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// A lend, where none it held stood.
    Lend,
    /// A lend in place of one that stood.
    LendAgain,
    /// A take-back of a lend that stood.
    TakenBack,
    /// A take-back where none stood, the first since the log last said
    /// this machine holds a lend, or since this lender was made.
    NoneAnew,
    /// A take-back where none stood, after the log said it holds none.
    NoneAgain,
    /// No lend, as `why` says, so nothing is held from now, in place
    /// of a lend that `stood` or of none.
    NoLend {
        /// Why it is no lend.
        why: String,
        /// Whether a lend stood that it replaced with nothing.
        stood: bool,
    },
}

/// The machine that handed a lender its lend, as the node holding that
/// lender sees it.
pub(super) struct HandedBy {
    /// Its name, for the log.
    machine: String,
    /// Whether a link reaches it now.
    reached: Box<dyn Fn() -> bool + Send + Sync>,
}

impl Lender {
    /// A lender of what the machine that made this one hands it, lending
    /// nothing until it hands something, keeping its counts and cuts in
    /// `folder`, cut off by the cuts in `cut_beside` too, and finding an
    /// upstream not named whole within `runtime`.
    ///
    /// What it is handed it keeps within `runtime` too, where that
    /// folder is kept in memory ([`kept`]), and it holds from the first
    /// what a lender before it kept there: so a node that starts again
    /// while no link reaches the machine it borrows from, which can't
    /// hand it again, goes on lending what it was handed.
    #[must_use]
    pub fn handed_in(folder: PathBuf, cut_beside: PathBuf, runtime: Option<PathBuf>) -> Self {
        Self::handed_keeping(folder, cut_beside, runtime, true)
    }

    /// A lender as [`Self::handed_in`] makes, keeping what it is handed
    /// through its node's start only where `keeps` says.
    fn handed_keeping(
        folder: PathBuf,
        cut_beside: PathBuf,
        runtime: Option<PathBuf>,
        keeps: bool,
    ) -> Self {
        let kept = runtime
            .as_deref()
            .filter(|_| keeps)
            .map(kept::Keeps::within);
        let held = kept
            .as_ref()
            .and_then(|kept| held_again(kept, runtime.as_deref()));
        Self {
            source: Source::Handed(Mutex::new(held)),
            folder,
            cut_beside: Some(cut_beside),
            runtime,
            lasts: HANDED_LASTS,
            from: OnceLock::new(),
            kept,
            unkept: OnceLock::new(),
            counted_for: OnceLock::new(),
            told_none: std::sync::atomic::AtomicBool::new(false),
            hearing: Mutex::new(()),
            noted: Mutex::default(),
            counting: Mutex::new(()),
            lends: Lends::default(),
            feeds: None,
            halved: Mutex::default(),
            passes_on: super::passes_on::Kept::default(),
        }
    }

    /// Tells it how the machine that handed it its lend is seen:
    /// `machine`, which a link reaches whenever `reached` says so. The
    /// node holding it says so before it lends, and the first telling
    /// stands. Until it is told, a link is taken to reach that machine,
    /// as a lender no node holds has no link to lose, and nothing it
    /// weighs ends what it was handed for good ([`Self::held_at`]).
    pub fn sees(&self, machine: &str, reached: impl Fn() -> bool + Send + Sync + 'static) {
        self.from.get_or_init(|| HandedBy {
            machine: machine.to_owned(),
            reached: Box::new(reached),
        });
    }

    /// Whether a link reaches the machine that handed it its lend now.
    pub(super) fn reached(&self) -> bool {
        self.from.get().is_none_or(|from| (from.reached)())
    }

    /// The machine that handed it its lend, as a line of the log names
    /// it.
    pub(crate) fn from(&self) -> &str {
        self.from
            .get()
            .map_or("its lender", |from| from.machine.as_str())
    }

    /// This lender, what is handed it standing `lasts` in place of
    /// [`HANDED_LASTS`], so a test sees it end without waiting.
    #[cfg(test)]
    #[must_use]
    pub fn lasting(self, lasts: Duration) -> Self {
        Self { lasts, ..self }
    }

    /// A lender of what the machine that made this one hands it, keeping
    /// its counts and cuts in a folder of their own within this machine's
    /// [`folder`], apart from a lend file's, though cut off by the cuts
    /// kept there, which `mycelium lend cut` writes; and finding an
    /// upstream within the login's runtime folder.
    ///
    /// There it keeps what it is handed through its node's start too,
    /// but only on a machine no person works on (`unattended`) whose
    /// sessions run as another account than its node's (`apart`): what
    /// is kept holds the key and is held again unasked, and only there
    /// can nothing but the node have written it or read it. Anywhere
    /// else a process of the node's own account could put its own
    /// budget and upstream in place by writing one, which a client of
    /// the node's socket is refused, so nothing is kept and what is
    /// found kept is removed unread, the log saying why.
    ///
    /// A test's build keeps nothing there, and neither reads nor removes
    /// what is kept there: that folder is the login's own, where this
    /// machine's node may be keeping its lend.
    #[must_use]
    pub fn handed(unattended: bool, apart: bool) -> Self {
        let runtime = crate::place::login_runtime();
        let unkept = match (unattended, apart) {
            (true, true) => None,
            (false, _) => Some("a person works on this machine"),
            (true, false) => Some("its sessions run as its own account"),
        };
        if !cfg!(test)
            && let (Some(why), Some(runtime)) = (unkept, runtime.as_deref())
        {
            let before = kept::Keeps::within(runtime);
            if fs::symlink_metadata(before.file()).is_ok() {
                before.removed(why);
            }
        }
        Self::handed_keeping(
            folder().join("handed"),
            folder(),
            runtime,
            unkept.is_none() && !cfg!(test),
        )
    }

    /// Takes `hands` as what may be lent from now on, in place of all it
    /// was handed before, so a key and the budget it came with are never
    /// mixed with another's; a lend taken back ([`Hands::taken_back`])
    /// leaves nothing handed, and so does one that is no lend, which
    /// can't stand in for what was handed before but can't leave it
    /// standing either, since it may have been sent to take it back.
    /// Where lends were made of what it replaces past the time that
    /// stands with a link ([`Self::lent_past`]), the log says how many
    /// and what they were charged by now, since only now can the machine
    /// that handed it have its say. Refused by a lender reading a file.
    ///
    /// What it takes it keeps through its node's start, in place of what
    /// it kept before, and what it is left holding nothing it keeps no
    /// more ([`kept`]); where it can't keep it, the log says why, once.
    ///
    /// It answers what the hand changed, and says it in the log before
    /// another hand or a look that ends a lend has its turn: judged
    /// from one look at what stood, so the log's word is of a state
    /// this lender was in and its lines come in the order the changes
    /// did. A take-back is said apart from a lend handed, and once:
    /// the machine it borrows from says one again every ten minutes
    /// while it hands nothing. No lend is one this lender reading its
    /// file is handed, or `hands` that is none, as where a budget runs
    /// a key command or reaches an upstream outside this login's
    /// runtime folder: it replaces what was handed with nothing, so it
    /// fails closed, said once as it goes rather than each time after.
    pub fn heard(&self, hands: Hands) -> Heard {
        self.heard_after(hands, |_| ())
    }

    /// Takes `hands` as [`Self::heard`] does, doing `first` within the
    /// same turn before it: what else a hand carries, as the tokens
    /// fed with it, is taken so in the order the hands are, and no
    /// hand's lend is kept beside another's feeds. A lender that reads
    /// its own file takes no turn, and does `first` all the same.
    ///
    /// `first` is done whatever the hand turns out to be, with the turn
    /// held: it asks this lender nothing, since a look that finds the
    /// lend past its time waits for the turn it is done in, and it is
    /// kept as short as writing those tokens, since each such look
    /// waits behind it.
    ///
    /// The tokens the hand carries and the machines its lender says it
    /// would feed are kept apart from the lend, in memory alone, for
    /// the machines beside this one ([`Self::passes_on`]), and
    /// `first` is told the names of the tokens a machine beside passed
    /// on that this hand ends ([`Self::fed_by_its_lender`]). A hand
    /// that is what a machine beside passed on keeps none of them: a
    /// loan is never lent on.
    pub fn heard_after(&self, mut hands: Hands, first: impl FnOnce(Vec<String>)) -> Heard {
        use std::sync::atomic::Ordering::Relaxed;

        let beside = hands.is_passed_on();
        let fed = std::mem::take(&mut hands.feeds);
        let said = hands.would_feed.take();
        let Source::Handed(held) = &self.source else {
            first(Vec::new());
            return Heard::NoLend {
                why: "this machine lends as its own file says, and is handed nothing".to_owned(),
                stood: false,
            };
        };
        let _one_at_a_time = self
            .hearing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let fed = if beside { &[][..] } else { &fed[..] };
        first(self.fed_by_its_lender(fed, said.as_ref()));
        let now = Instant::now();
        let (handed, refused) = if hands.is_taken_back() {
            (None, None)
        } else {
            match handed_written(&hands, self.runtime.as_deref()) {
                Ok(_) => (Some(Held::of(hands, Duration::ZERO, clock())), None),
                Err(why) => (None, Some(why)),
            }
        };
        let lend = handed.is_some();
        // Weighed first, so what is said of a lend past its time is
        // true of the hand that found it.
        let finds = if lend { Finds::ALend } else { Finds::NoHand };
        let stood = self.stands_in_turn(now, finds).is_some();
        let (was, unkept) = {
            // Kept as it is held, so what is kept is never other than
            // what was handed last.
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let unkept = self.keep(handed.as_ref());
            (std::mem::replace(&mut *held, handed), unkept)
        };
        if let Some(why) = unkept
            && self.unkept.set(()).is_ok()
        {
            said!(
                "mycelium: what {} hands this machine isn't kept through its node's start, \
                 so a node started again holds nothing until it is handed again: {why}",
                self.from()
            );
        }
        if let Some(was) = was.filter(|was| was.past.lends > 0) {
            let from = self.from();
            said!(
                "mycelium: this machine heard from {from} again, {} after {from} last handed \
                 it a lend: with no link reaching {from} it lent {} past when that lend \
                 stands with a link, charged ${} by now",
                spelt(was.ago(now)),
                was.past.lends,
                usd(was.past.charged)
            );
        }
        // The flag moves only beside the word it stands for: each arm
        // that leaves it holding none says so, or said so before.
        let from = self.from();
        match (refused, lend, stood) {
            (Some(why), _, stood) => {
                if stood {
                    self.told_none.store(true, Relaxed);
                    said!(
                        "mycelium: what {from} handed this machine isn't a lend, so it \
                         holds none and borrows each from {from}: {why}"
                    );
                }
                Heard::NoLend { why, stood }
            }
            (None, true, true) => Heard::LendAgain,
            (None, true, false) => {
                self.told_none.store(false, Relaxed);
                said!(
                    "mycelium: {from} handed this machine a lend of its own, so its sessions' \
                     calls go straight up"
                );
                Heard::Lend
            }
            (None, false, true) => {
                self.told_none.store(true, Relaxed);
                said!(
                    "mycelium: {from} took back the lend it handed this machine, so it holds \
                     none and borrows each from {from}"
                );
                Heard::TakenBack
            }
            (None, false, false) if self.told_none.swap(true, Relaxed) => Heard::NoneAgain,
            (None, false, false) => {
                said!(
                    "mycelium: {from} hands this machine no lend of its own, so it borrows each \
                     from {from}"
                );
                Heard::NoneAnew
            }
        }
    }

    /// Takes `hands` as [`Self::heard`] does, for a test that asks only
    /// whether it was a lend.
    ///
    /// # Errors
    ///
    /// When it is no lend, saying why.
    #[cfg(test)]
    pub fn hand(&self, hands: Hands) -> Result<(), String> {
        match self.heard(hands) {
            Heard::NoLend { why, .. } => Err(why),
            _ => Ok(()),
        }
    }

    /// Whether what it lends is what it was handed, which alone is
    /// lent a worker beside its machine, and never a file's.
    #[must_use]
    pub const fn lends_a_hand(&self) -> bool {
        matches!(self.source, Source::Handed(_))
    }
}
