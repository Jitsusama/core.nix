//! The runs this node turned away for want of cores or memory: which
//! it counts, how long one waits, and what it says of them with its
//! machine's facts ([`facts::Waited`]).
//!
//! A run no machine in reach has the cores or the memory for now is
//! sent nowhere, in words its asker reads to end 75
//! ([`CORES_TAKEN_NOW`], [`MEMORY_HELD_NOW`]); a run a machine's queue
//! turned away is asked anew needing another machine than that one
//! ([`Need::Other`]). The node answers no 75 itself, so what it
//! counts is each run asked of it by a client of its own that it sent
//! nowhere, either in those words or carrying such a need. One a link
//! handed on is its asking node's to count, so a run is counted by
//! one node. One that names its machine ([`Need::Machine`]) is
//! counted by none: it waits for that machine alone, which one more
//! machine wouldn't mend, and its asker asks no other.
//!
//! A wait is one asker's run: its sessions, its command and its
//! folder. It stands from when the run is first turned away, and an
//! asker that asks again within [`ASKS_AGAIN_WITHIN`] is the same
//! wait. One placed is said no more and kept that long still, so a
//! queue that turns it away at once goes on the wait it was. One
//! asked no more is let go as long after it was last turned away.
//!
//! It is kept in memory alone: a node that starts again has forgotten
//! it. A run that ended 75 because no node answered is seen by none.
//! And a run a far machine's node refused, after this node placed it
//! there, is counted only once its asker asks again and is sent
//! nowhere.

use std::collections::HashMap;
use std::hash::{Hash as _, Hasher as _};
use std::sync::{Mutex, PoisonError};

use tokio::sync::mpsc;

use super::super::{CORES_TAKEN_NOW, MEMORY_HELD_NOW, Shared, run_asked};
use super::Demand;
use crate::facts;
use crate::placement::Need;
use crate::store::Store;
use crate::wire::{Ran, Run};

/// How long after a run was last turned away, in seconds, its asker
/// asking again is the same wait, and how long it is said with no
/// asking: a minute and a half, so a reader that looks each minute
/// sees each wait once at the least.
pub(super) const ASKS_AGAIN_WITHIN: i64 = 90;

/// The most waits kept at once, a few dozen bytes each. One more lets
/// go of the one turned away longest ago.
const MOST: usize = 256;

/// One run that waits.
struct Wait {
    /// The second it was first turned away.
    first: i64,
    /// The second it was last turned away.
    last: i64,
    /// The cores it named, none where it named none.
    cores: u32,
    /// Whether it was last turned away for memory and not for cores.
    for_memory: bool,
    /// Whether it was placed since, and so is said no more.
    placed: bool,
}

/// How a run asked of this node went, as its waits take it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Went {
    /// It was sent nowhere, for memory where the flag says so and
    /// else for cores.
    Turned { for_memory: bool },
    /// A machine's queue had turned it away, and it was placed anew.
    PlacedAnew { for_memory: bool },
    /// It was placed, having been turned away by none.
    Placed,
}

/// The waits a node keeps, each by its asker ([`Asking::asker`]).
#[derive(Default)]
pub(super) struct Waits(Mutex<HashMap<u64, Wait>>);

impl Waits {
    /// Takes in how the run of `asker` that named `cores` cores
    /// `went` at the second `now`: one turned away begins a wait, or
    /// goes on the one its asker began within [`ASKS_AGAIN_WITHIN`];
    /// one placed ends being said. A wait last turned away longer ago
    /// than that is let go first, and one past [`MOST`] lets go of
    /// the one turned away longest ago.
    pub(super) fn take(&self, asker: u64, cores: u32, went: Went, now: i64) {
        let mut waits = self.lock();
        waits.retain(|_, wait| stands(wait, now));
        let (for_memory, placed) = match went {
            Went::Turned { for_memory } => (for_memory, false),
            Went::PlacedAnew { for_memory } => (for_memory, true),
            Went::Placed => {
                if let Some(wait) = waits.get_mut(&asker) {
                    wait.placed = true;
                }
                return;
            }
        };
        let first = waits.get(&asker).map_or(now, |wait| wait.first);
        let wait = Wait {
            first,
            last: now,
            cores,
            for_memory,
            placed,
        };
        waits.insert(asker, wait);
        if waits.len() > MOST {
            let oldest = waits.iter().min_by_key(|(_, wait)| wait.last);
            if let Some(oldest) = oldest.map(|(asker, _)| *asker) {
                waits.remove(&oldest);
            }
        }
    }

    /// What this node says at the second `now` of the runs that wait:
    /// those turned away within [`ASKS_AGAIN_WITHIN`] and placed
    /// nowhere since, or none where none does.
    pub(super) fn said(&self, now: i64) -> Option<Box<facts::Waited>> {
        let waits = self.lock();
        let mut waiting = (waits.values())
            .filter(|wait| !wait.placed && stands(wait, now))
            .peekable();
        let since = waiting.peek()?.first;
        let none = facts::Waited {
            since,
            ..facts::Waited::default()
        };
        Some(Box::new(waiting.fold(none, |said, wait| facts::Waited {
            runs: said.runs.saturating_add(1),
            cores: said.cores.saturating_add(wait.cores),
            since: said.since.min(wait.first),
            for_memory: said.for_memory.saturating_add(u32::from(wait.for_memory)),
        })))
    }

    /// Whether any wait is kept, said or not.
    fn keeps_any(&self) -> bool {
        !self.lock().is_empty()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Wait>> {
        // A panic while holding the lock leaves the waits as they were
        // before the change that panicked, so carrying on with them is
        // sound.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether `wait` was last turned away within [`ASKS_AGAIN_WITHIN`]
/// of `now`, or after it, as where the clock was set back.
fn stands(wait: &Wait, now: i64) -> bool {
    now.saturating_sub(wait.last) <= ASKS_AGAIN_WITHIN
}

/// What a run says of itself that its waits are counted by, read
/// before it is placed.
pub(super) struct Asking {
    /// Its command and its folder, hashed.
    what: u64,
    /// The cores it names, none where it names none.
    cores: u32,
    /// Whether it carries a need for another machine than one, as a
    /// run a machine's queue turned away does.
    turned_away: bool,
}

impl Asking {
    /// What `asked` says, or none where its waits are no count of
    /// this node's: a link handed it on, so the node it was asked of
    /// counts it, or it names its machine, so no other would take it.
    pub(super) fn of(asked: &Run) -> Option<Self> {
        let needs = &asked.work.needs;
        let named = needs.iter().any(|need| matches!(need, Need::Machine(_)));
        if asked.from.is_some() || named {
            return None;
        }
        let cores = needs.iter().find_map(|need| match need {
            Need::Cores(cores) => Some(cores.get()),
            _ => None,
        });
        let mut what = std::hash::DefaultHasher::new();
        (&asked.command, &asked.folder).hash(&mut what);
        Some(Self {
            what: what.finish(),
            cores: cores.unwrap_or(0),
            turned_away: needs.iter().any(|need| matches!(need, Need::Other(_))),
        })
    }

    /// How it went, by `refused`, why it was sent nowhere, or none
    /// where it was placed: none where it was sent nowhere for
    /// anything but cores or memory busy now, having been turned
    /// away by no machine. One a machine's queue turned away waited
    /// for its cores, or for its memory where it names no cores.
    pub(super) fn went(&self, refused: Option<&str>) -> Option<Went> {
        let for_memory = self.cores == 0;
        match refused {
            Some(why) if why.starts_with(CORES_TAKEN_NOW) => {
                Some(Went::Turned { for_memory: false })
            }
            Some(why) if why.starts_with(MEMORY_HELD_NOW) => {
                Some(Went::Turned { for_memory: true })
            }
            Some(_) if self.turned_away => Some(Went::Turned { for_memory }),
            Some(_) => None,
            None if self.turned_away => Some(Went::PlacedAnew { for_memory }),
            None => Some(Went::Placed),
        }
    }

    /// Whose wait it is: what it says, asked by `sessions`, those
    /// that claim its asker.
    pub(super) fn asker(&self, sessions: &[String]) -> u64 {
        let mut asker = std::hash::DefaultHasher::new();
        (self.what, sessions).hash(&mut asker);
        asker.finish()
    }
}

impl Demand {
    /// `here`, this machine as measured, saying the runs its node
    /// turned away that wait still ([`Waits::said`]).
    pub(in crate::node) fn saying_waits(&self, mut here: facts::Machine) -> facts::Machine {
        here.waited = self.waits.said(jiff::Timestamp::now().as_second());
        here
    }
}

impl<S: Store> Shared<S> {
    /// Runs `asked` as [`Self::run_placed`] does, fed `fed`, and
    /// takes how it went into this node's waits ([`Waits::take`]),
    /// answering as that does. Who asks is judged once more only for
    /// a run turned away, or while a wait is kept that its placing
    /// may end; one whose asker can't be judged is counted as asked
    /// by no session.
    pub(in crate::node) async fn run_counted(
        &self,
        asked: Run,
        fed: Option<run_asked::Input>,
    ) -> Result<(String, mpsc::Receiver<Ran>), String> {
        let asking = Asking::of(&asked);
        let ran = self.run_placed(asked, fed).await;
        let waits = &self.demand.waits;
        let went = asking.as_ref().and_then(|asking| {
            let went = asking.went(ran.as_ref().err().map(String::as_str))?;
            (went != Went::Placed || waits.keeps_any()).then_some((asking, went))
        });
        if let Some((asking, went)) = went {
            let judged = self.judged().await;
            let sessions = judged.map(|(_, sessions)| sessions).unwrap_or_default();
            let now = jiff::Timestamp::now().as_second();
            waits.take(asking.asker(&sessions), asking.cores, went, now);
        }
        ran
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::path::PathBuf;

    use super::{ASKS_AGAIN_WITHIN, Asking, MOST, Waits, Went};
    use crate::facts::Waited;
    use crate::node::{CORES_TAKEN_NOW, MEMORY_HELD_NOW};
    use crate::placement::{Need, Work};
    use crate::wire::Run;

    /// A second of 2026 the cases count from.
    const THEN: i64 = 1_797_454_000;

    /// A run turned away for cores.
    const FOR_CORES: Went = Went::Turned { for_memory: false };

    /// A run turned away for memory.
    const FOR_MEMORY: Went = Went::Turned { for_memory: true };

    /// What `waits` say at `now`, each part of it, or none.
    fn said(waits: &Waits, now: i64) -> Option<(u32, u32, i64, u32)> {
        let Waited {
            runs,
            cores,
            since,
            for_memory,
        } = *waits.said(now)?;
        Some((runs, cores, since, for_memory))
    }

    /// A run of `command` in `/work`, asked here, with `needs`.
    fn run(command: &str, needs: Vec<Need>) -> Run {
        let work = Work {
            needs,
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        };
        let command = vec![command.to_owned()];
        crate::run::asked(work, Some(PathBuf::from("/work")), command)
    }

    /// A need for `cores` cores free.
    fn cores(cores: u32) -> Need {
        Need::Cores(NonZeroU32::new(cores).expect("some cores"))
    }

    /// A need for another machine than tern, as the command adds for a
    /// machine whose queue turned its run away.
    fn other() -> Need {
        Need::Other("tern".to_owned())
    }

    // A run turned away is said with its cores and the second it was
    // turned away; one more is summed with it, the older's second kept,
    // and one turned away for memory is counted among them and apart.
    #[test]
    fn runs_turned_away_are_said_summed_since_the_oldest() {
        let waits = Waits::default();
        assert_eq!(said(&waits, THEN), None, "none turned away yet");
        waits.take(1, 7, FOR_CORES, THEN);
        assert_eq!(said(&waits, THEN), Some((1, 7, THEN, 0)));
        waits.take(2, 9, FOR_CORES, THEN + 10);
        waits.take(3, 0, FOR_MEMORY, THEN + 20);
        assert_eq!(
            said(&waits, THEN + 20),
            Some((3, 16, THEN, 1)),
            "three runs, the cores two of them named, since the first, one for memory"
        );
    }

    // An asker that asks again inside the bound is the same wait: one
    // run, since the second it was first turned away. One that asks
    // again past it begins a wait anew.
    #[test]
    fn an_asker_that_asks_again_within_the_bound_is_one_wait() {
        let waits = Waits::default();
        waits.take(1, 7, FOR_CORES, THEN);
        let again = THEN + ASKS_AGAIN_WITHIN;
        waits.take(1, 7, FOR_CORES, again);
        assert_eq!(
            said(&waits, again),
            Some((1, 7, THEN, 0)),
            "asked again at the bound, it waits since it was first turned away"
        );
        let late = again + ASKS_AGAIN_WITHIN + 1;
        waits.take(1, 7, FOR_CORES, late);
        assert_eq!(
            said(&waits, late),
            Some((1, 7, late, 0)),
            "asked again a second past the bound, it waits anew"
        );
    }

    // A wait nobody asks again is said for the bound from when it was
    // last turned away, and no longer.
    #[test]
    fn a_wait_asked_no_more_is_said_for_the_bound_and_then_let_go() {
        let waits = Waits::default();
        waits.take(1, 7, FOR_CORES, THEN);
        let last = THEN + ASKS_AGAIN_WITHIN;
        assert_eq!(said(&waits, last), Some((1, 7, THEN, 0)), "at the bound");
        assert_eq!(said(&waits, last + 1), None, "a second past it");
    }

    // A run placed is said no more at once. Its wait is kept for the
    // bound all the same, so a run placed and then turned away again,
    // as by a queue that was full after all, waits since it first did.
    #[test]
    fn a_run_placed_is_said_no_more_and_waits_on_where_it_is_turned_away_again() {
        let waits = Waits::default();
        waits.take(1, 7, FOR_CORES, THEN);
        waits.take(2, 9, FOR_CORES, THEN + 5);
        waits.take(1, 7, Went::Placed, THEN + 30);
        assert_eq!(
            said(&waits, THEN + 30),
            Some((1, 9, THEN + 5, 0)),
            "the one placed is said no more, and the other since its own second"
        );
        waits.take(1, 7, FOR_CORES, THEN + 60);
        assert_eq!(
            said(&waits, THEN + 60),
            Some((2, 16, THEN, 0)),
            "turned away again, it waits since it first was"
        );
        // A run placed that never waited begins no wait.
        waits.take(3, 4, Went::Placed, THEN + 60);
        assert_eq!(said(&waits, THEN + 60), Some((2, 16, THEN, 0)));
    }

    // A run a machine's queue turned away that is placed anew is said by
    // no reading, since it waits on nothing; sent nowhere inside the
    // bound, it has waited since that asking.
    #[test]
    fn a_run_placed_anew_after_a_queue_turned_it_away_waits_only_once_sent_nowhere() {
        let waits = Waits::default();
        waits.take(1, 7, Went::PlacedAnew { for_memory: false }, THEN);
        assert_eq!(said(&waits, THEN), None, "placed anew, it waits on nothing");
        waits.take(1, 7, FOR_CORES, THEN + 40);
        assert_eq!(
            said(&waits, THEN + 40),
            Some((1, 7, THEN, 0)),
            "sent nowhere after, it has waited since a queue first turned it away"
        );
    }

    // No more waits are kept than the most: one more lets go of the one
    // turned away longest ago.
    #[test]
    fn one_wait_past_the_most_lets_go_of_the_one_turned_away_longest_ago() {
        let waits = Waits::default();
        let most = u64::try_from(MOST).expect("a count");
        for asker in 0..most {
            let at = THEN + i64::try_from(asker % 60).expect("under a minute");
            waits.take(asker, 1, FOR_CORES, at);
        }
        let all = u32::try_from(MOST).expect("a count");
        assert_eq!(said(&waits, THEN + 60), Some((all, all, THEN, 0)));
        waits.take(most, 1, FOR_CORES, THEN + 60);
        // Askers 0, 60, 120, 180 and 240 were turned away at the first
        // second; one of those five went.
        let (runs, cores, _, _) = said(&waits, THEN + 60).expect("they wait");
        assert_eq!((runs, cores), (all, all), "as many as the most, still");
        for asker in [0, 60, 120, 180, 240] {
            waits.take(asker, 1, Went::Placed, THEN + 60);
        }
        assert_eq!(
            said(&waits, THEN + 60).map(|(runs, ..)| runs),
            Some(all - 4),
            "four of the five oldest were still kept to be placed, so one had gone"
        );
    }

    // What a run says of itself: a refusal that opens with either of the
    // words its asker ends 75 by is a turning away, for cores or for
    // memory as the words say; any other refusal is none, unless the run
    // carries a need for another machine, as one a queue turned away
    // does, which waited whatever the words; and a run placed is placed
    // anew where it carries that need.
    #[test]
    fn a_run_is_turned_away_by_the_words_its_refusal_opens_with_or_the_need_it_carries() {
        let plain = Asking::of(&run("make", vec![cores(7)])).expect("asked here");
        let taken = format!("{CORES_TAKEN_NOW}nowhere: osprey lacks 7 cores free");
        let held = format!("{MEMORY_HELD_NOW}nowhere: osprey lacks 8 GiB of memory free");
        assert_eq!(plain.went(Some(&taken)), Some(FOR_CORES));
        assert_eq!(plain.went(Some(&held)), Some(FOR_MEMORY));
        assert_eq!(
            plain.went(Some("nowhere: osprey is not linux")),
            None,
            "refused for what no run ending mends, it waits on nothing"
        );
        assert_eq!(plain.went(None), Some(Went::Placed));
        assert_eq!(plain.cores, 7, "the cores it names");

        let bounced = Asking::of(&run("make", vec![cores(7), other()])).expect("asked here");
        assert_eq!(
            bounced.went(Some("nowhere: tern is the machine it asks another than")),
            Some(FOR_CORES),
            "a queue turned it away and no other machine takes it"
        );
        assert_eq!(bounced.went(Some(&held)), Some(FOR_MEMORY));
        assert_eq!(
            bounced.went(None),
            Some(Went::PlacedAnew { for_memory: false })
        );
        let no_cores = Asking::of(&run("make", vec![other()])).expect("asked here");
        assert_eq!(
            no_cores.went(Some("nowhere: tern is the machine it asks another than")),
            Some(FOR_MEMORY),
            "one that names no cores waited for its memory"
        );
    }

    // A run a link handed on is its asking node's to count, and one
    // that names its machine is no node's. A wait is
    // its asker's sessions, its command and its folder: the need the
    // command adds as it asks anew makes no other wait of it, and
    // another command, folder or session does.
    #[test]
    fn a_wait_is_known_by_its_askers_sessions_its_command_and_its_folder() {
        let mut handed_on = run("make", vec![cores(7)]);
        handed_on.from = Some("osprey".to_owned());
        assert!(
            Asking::of(&handed_on).is_none(),
            "a run from another machine is counted where it was asked"
        );
        let named = vec![cores(7), Need::Machine("osprey".to_owned())];
        assert!(
            Asking::of(&run("make", named)).is_none(),
            "a run that names its machine waits for no other"
        );
        let cell = ["TERN01".to_owned()];
        let asker =
            |run: &Run, sessions: &[String]| Asking::of(run).expect("asked here").asker(sessions);
        let first = asker(&run("make", vec![cores(7)]), &cell);
        assert_eq!(
            asker(&run("make", vec![cores(7), other()]), &cell),
            first,
            "asked anew needing another machine, it is the same wait"
        );
        assert_ne!(asker(&run("check", vec![cores(7)]), &cell), first);
        assert_ne!(asker(&run("make", vec![cores(7)]), &[]), first);
        let mut elsewhere = run("make", vec![cores(7)]);
        elsewhere.folder = Some(PathBuf::from("/other"));
        assert_ne!(asker(&elsewhere, &cell), first);
    }
}
