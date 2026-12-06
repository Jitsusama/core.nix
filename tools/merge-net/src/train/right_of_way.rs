//! The train's right of way over changes that would merge alone. On 16
//! November two riders ran five times from 20:27, 22 to 30 minutes each,
//! and every time main moved beside them before the run ended, as changes
//! merged alone about every ten minutes: nothing landed off the train for
//! two hours. Once main moves beside a candidate that passed, the train
//! holds the right of way, `train/right-of-way` saying since when, and a
//! change `ready` would merge alone boards it instead, so main stays where
//! the train's next run is cut. A landing that leaves riders aboard, those
//! that boarded meanwhile, holds on to it for their run, from when it
//! began. It ends when the train goes red, can't reach main, lands the
//! last of its riders or stops for any reason, a train starting afresh
//! holding none, and `RIGHT_OF_WAY` after it began whatever happens: it's
//! given again only by a miss after a landing, so neither a train that
//! can't land nor one that lands under steady traffic holds main back for
//! longer than that at a time.
//!
//! Apart from the right of way, a train running a candidate with riders
//! aboard takes a change `ready` would merge alone too (`yields`), since
//! that merge would move main beside its run, unless the change shares
//! nothing with any rider (`beside`). It does so only while the
//! run is clear, searching no red and waiting on no builder, as
//! `train/runs` says from when it began, and for `RIGHT_OF_WAY` of the
//! run at most: a change boarding a red's search could fall for a red not
//! its own, and a run that hangs lets changes merge alone again once that
//! time is up. Each run begins its time afresh, so a train that keeps
//! running clear holds main for as long as it keeps running; that's what
//! keeps main still under it, since a miss happens only when main moves.
//! A clear run whose gate still writes its log holds main past
//! `RIGHT_OF_WAY` too, for as long as `LONGEST_RUN`: on 3 December a run
//! of seven riders began at 11:10 and passed at 12:21 on a builder shared
//! with gates, and #7848 merged alone at 12:00, 49 minutes in, so all
//! seven ran again. One whose log has been still for `STILL` has hung.
//! Beside either, a change still merges alone when the train can't take
//! it (`gives_way`), as before. A `ready` asked from no branch, as a merge
//! gate asks it in a checkout on no branch, can't board one, and is
//! refused rather than told it may merge alone: on 27 November #7011,
//! #7195 and #7196 merged so beside a clear run of 29 riders that had
//! passed, which then ran again.

use std::fs;
use std::path::{Path, PathBuf};

use super::Offered;
use super::manager::Failed;

/// How long the train holds the right of way it was given, and how long
/// one clear run of it holds main: longer than the 22 to 30 minutes its
/// runs took on 16 November, short enough that one that never lands, or
/// a run that hangs, keeps changes from merging alone for less than an
/// hour at a time.
pub const RIGHT_OF_WAY: u64 = 45 * 60;

/// How long a clear run whose gate still writes holds main at most: past
/// the 70 minutes one took on a shared builder on 3 December, and short
/// enough that a run writing in a loop lets changes merge alone again
/// within the afternoon.
pub const LONGEST_RUN: u64 = 3 * 60 * 60;

/// How long a clear run's log may go unwritten before the run counts as
/// hung: a gate's log is written as each build starts and ends, and the
/// longest VM test the train builds writes within ten minutes.
pub const STILL: u64 = 15 * 60;

/// How a run of the train ended, as the right of way reads it.
#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    /// Main moved beside a candidate that passed.
    Moved,
    /// It landed, and riders that boarded meanwhile are still aboard, or
    /// none are.
    Landed { left: bool },
    /// It failed, main refused it, or the train stopped.
    Otherwise,
}

/// What the end of a run does to the right of way.
#[derive(Debug, PartialEq, Eq)]
pub enum Way {
    /// The train holds it from now, unless it already held one since it
    /// last landed.
    Give,
    /// The train holds on to it from when it began, for the riders still
    /// aboard, and it's taken back once its time is up.
    Keep,
    /// Changes merge alone again.
    TakeBack,
}

/// What a run that `ended` so does to the right of way.
#[must_use]
pub fn after(ended: &Ended) -> Way {
    match ended {
        Ended::Moved => Way::Give,
        Ended::Landed { left: true } => Way::Keep,
        Ended::Landed { left: false } | Ended::Otherwise => Way::TakeBack,
    }
}

/// Do to the right of way of the train under `root`, at `now`, what a
/// run that `ended` so does, saying what that was for the train's log.
pub fn follow(root: &Path, ended: &Ended, now: u64) -> Option<String> {
    let held = fs::metadata(file(root)).is_ok();
    match after(ended) {
        Way::Give if !held => {
            give(root, now);
            Some(format!(
                "the train holds the right of way for {} minutes, so changes that would \
                 merge alone board it",
                RIGHT_OF_WAY / 60
            ))
        }
        Way::Keep if holds(root, now).is_some() => {
            Some("the train holds on to the right of way for the riders still aboard".into())
        }
        Way::TakeBack | Way::Keep if held => {
            take_back(root);
            Some("the train gives back the right of way".into())
        }
        // Given while held, or taken back while not, nothing changes.
        Way::Give | Way::TakeBack | Way::Keep => None,
    }
}

/// Why a change that would merge alone boards the train instead.
#[derive(Debug, PartialEq, Eq)]
pub enum Yields {
    /// The train has held the right of way since then.
    Held(u64),
    /// The train runs a clear candidate with this many riders aboard.
    Runs(usize),
    /// The train runs a clear candidate, and nothing among its riders
    /// reads as one, so who rides it isn't known.
    Unread,
}

/// Whether a change that would merge alone boards the train instead, by
/// the right of way the train holds since `held`, the clear run it began
/// at `runs` and the `aboard` riders: while a train runs with riders, a
/// change merged alone moves main beside its run, and once main moves
/// files a rider reads the train runs again. On 25 November the right of
/// way given at 05:19 ran out at 06:04 while the train still ran, so
/// #6593 merged alone at 07:31 and the train, 18 riders aboard, ran again
/// at 4b0fe54b742f. Velocity's ruling of that morning already had no
/// change merge alone while a train ran; this makes `ready` hold to it.
#[must_use]
pub fn yields(held: Option<u64>, runs: Option<u64>, aboard: usize) -> Option<Yields> {
    match (held, runs) {
        (Some(since), _) => Some(Yields::Held(since)),
        (None, Some(_)) if aboard > 0 => Some(Yields::Runs(aboard)),
        (None, _) => None,
    }
}

/// Why a change that would merge alone boards the train under `root`
/// instead, at `now`, if it does, as its files say and whether its unit
/// goes: a run marked by a train that was killed isn't running.
///
/// Whether the unit goes is asked of `going` only where the answer
/// bears, a run marked with riders aboard and no right of way held: a
/// `ready` beside no train asks the user's manager nothing. Where
/// `going` couldn't be heard the run's mark stands, and what kept it
/// unheard is given beside why: a manager that gave no answer hasn't
/// said the train was killed, and it answers slowest while a run
/// builds. A mark left by a train that was killed ends by itself, as
/// `runs` bounds it.
fn why_heard(
    root: &Path,
    now: u64,
    going: impl FnOnce() -> Result<bool, Failed>,
) -> Option<(Yields, Option<Failed>)> {
    let (riders, unread) = super::riders_read(root);
    // Riders none of whom reads may well ride the run: counted as
    // none aboard, a change merged alone beside it, told nothing.
    let aboard = riders.len().max(usize::from(unread.any()));
    let held = holds(root, now);
    let marked = runs(root, now).filter(|_| held.is_none() && aboard > 0);
    let (going, unheard) = match marked.map(|_| going()) {
        Some(Ok(going)) => (going, None),
        Some(Err(refused)) => (true, Some(refused)),
        None => (false, None),
    };
    let why = yields(held, marked.filter(|_| going), aboard)?;
    let unread = riders.is_empty() && matches!(why, Yields::Runs(_));
    Some((if unread { Yields::Unread } else { why }, unheard))
}

/// What the train under the asker's state folder does that a change
/// merging alone yields to, if it does, by its own files alone: a
/// marked run is taken to go, and no manager is asked. For a boarder
/// no door reached a manager for, whose run of its own may end held
/// beside such a train (`boarding.rs`).
#[must_use]
pub fn yields_by_its_files() -> Option<String> {
    yields_at(&crate::state::State::from_env().root, crate::state::now())
}

/// As `yields_by_its_files`, of the train under `root` at `now`.
fn yields_at(root: &Path, now: u64) -> Option<String> {
    why_heard(root, now, || Ok(true)).map(|(why, _)| since(&why, now))
}

/// What `ready` says of the change at `head`, which would merge alone,
/// while the train holds the right of way or runs with riders aboard:
/// that it boards the train instead, so main stays where the train's run
/// is cut, or, asked on no branch, that it waits to board from its own;
/// nothing while the train neither holds the way nor runs, or can't take
/// the change, or the change waits on a run of its own, as `ready` boards
/// none then either.
#[must_use]
pub fn gives_way(head: &str) -> Option<String> {
    let root = crate::state::State::from_env().root;
    let manager = super::manager::Manager::of_the_user();
    let asked = Asked {
        now: crate::state::now(),
        kit_held: || crate::turn::kit_hold(head).is_some(),
        branch: || crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default(),
    };
    gives_way_as(&root, &manager, head, asked)
}

/// What a change that would merge alone is asked beside the train, at
/// `now`: whether it waits on a run of its own for the kit, read only
/// where the train yields, and the branch it was asked from, read only
/// where it may board.
pub(super) struct Asked<K: FnOnce() -> bool, B: FnOnce() -> String> {
    pub(super) now: u64,
    pub(super) kit_held: K,
    pub(super) branch: B,
}

/// As `gives_way`, of the train under `root` and the manager `manager`
/// reaches. The manager is asked twice at most, whether the run marked
/// still goes and then for the boarding, and either may be the one it
/// gives no answer to: the change is held and told the same after
/// both, whichever the train yields by.
pub(super) fn gives_way_as<K: FnOnce() -> bool, B: FnOnce() -> String>(
    root: &Path,
    manager: &super::manager::Manager,
    head: &str,
    asked: Asked<K, B>,
) -> Option<String> {
    let now = asked.now;
    let (why, unheard) = why_heard(root, now, || super::going::going_with(root, manager))?;
    if (asked.kit_held)() {
        return None;
    }
    if let Some(refused) = unheard {
        return Some(waits_unheard(head, &why, now, &refused));
    }
    // A head that gives way would merge as it stands, so main shares none
    // of its files.
    boards(head, &why, now, &(asked.branch)(), |branch| {
        super::offered(root, manager, head, branch, false)
    })
}

/// What `ready` says of the change at `head`, asked from `branch`, which
/// would merge alone while the train yields `why` at `now`: that it rides
/// the train, as `offer` puts it on from its branch, or, asked from no
/// branch, that it may not merge alone but rides once asked from its own;
/// nothing when `offer` can't take it, which then merges alone. Where
/// the user's manager gave `offer` no answer, or its place on the
/// train couldn't be written, the change neither boards nor merges
/// alone, as the train that yields may well go on.
fn boards(
    head: &str,
    why: &Yields,
    now: u64,
    branch: &str,
    offer: impl FnOnce(&str) -> Offered,
) -> Option<String> {
    let since = since(why, now);
    if branch.is_empty() {
        return Some(format!(
            "the merge train {since}, so {} rides it rather than merge alone and move main \
             beside it, but this was asked on no branch, so it can't board: ask merge-net \
             ready from a checkout on its pull request's branch",
            crate::state::short(head)
        ));
    }
    let boarded = match offer(branch) {
        Offered::Rides(said) => said,
        Offered::Unheard(unheard) => return Some(waits_unheard(head, why, now, &unheard)),
        Offered::Unwritten(unwritten) => {
            let head = crate::state::short(head);
            return Some(format!(
                "the merge train {since}, and a place on it for {head} couldn't be written \
                 ({unwritten}): {head} neither merges alone, which would move main beside \
                 the train, nor boards; ask merge-net ready again once that folder can be \
                 written"
            ));
        }
        Offered::Off => return None,
    };
    Some(format!(
        "the merge train {since}, so {} rides it rather than merge alone and move main \
         beside it: {boarded}",
        crate::state::short(head)
    ))
}

/// What the train does that a change yields to, for `why` at `now`.
fn since(why: &Yields, now: u64) -> String {
    match *why {
        Yields::Held(since) => format!(
            "has held the right of way for {} minutes, since main moved beside a run of it \
             that passed",
            now.saturating_sub(since) / 60
        ),
        Yields::Runs(1) => "runs with 1 rider aboard".to_owned(),
        Yields::Runs(aboard) => format!("runs with {aboard} riders aboard"),
        Yields::Unread => "runs with riders aboard that can't be read".to_owned(),
    }
}

/// What `ready` says of the change at `head`, which would merge alone
/// beside a train its files say yields `why` at `now`, while the
/// user's manager wasn't heard, `unheard` saying what kept it so: it
/// neither merges alone, as the train may well go on, nor boards, as no
/// train could be asked of or started for it. It is told the step
/// that ends its wait: to ask again after a silence, and from a shell
/// that reaches the manager where every door refused, since asking
/// again from this one never would.
fn waits_unheard(head: &str, why: &Yields, now: u64, unheard: &Failed) -> String {
    format!(
        "the merge train {}, by its own files, and {}, so whether it still goes isn't known \
         ({unheard}): {} neither merges alone, which would move main beside the train, nor \
         boards; {}",
        since(why, now),
        unheard.of_the_manager(),
        crate::state::short(head),
        unheard.step()
    )
}

fn file(root: &Path) -> PathBuf {
    super::folder(root).join("right-of-way")
}

/// Give the train under `root` the right of way at `now`, keeping when it
/// began while it holds one, and leaving one whose time is up ended until
/// it's taken back.
pub fn give(root: &Path, now: u64) {
    if holds(root, now).is_none() {
        let _ = fs::write(file(root), format!("{now}\n"));
    }
}

/// Take the right of way back from the train under `root`.
pub fn take_back(root: &Path) {
    let _ = fs::remove_file(file(root));
}

fn runs_file(root: &Path) -> PathBuf {
    super::folder(root).join("runs")
}

/// Where the train under `root` names its clear run's gate log: a file of
/// its own, since `runs` holds when the run began alone. A `ready` from a
/// build before this one reads `runs` as a bare number, and one given more
/// would find no run and let its change merge alone, as `train.rs` says an
/// asker may be.
fn runs_log_file(root: &Path) -> PathBuf {
    super::folder(root).join("runs-log")
}

/// Say that the train under `root` began a clear run at `began`, its gate
/// writing to `log`, each whole, since a `ready` reading a file half
/// written would find no run and let its change merge alone beside it.
/// The log goes first, so a `ready` that finds the run finds its log.
pub fn run_begins(root: &Path, began: u64, log: &Path) {
    let _ = crate::whole::write(&runs_log_file(root), &format!("{}\n", log.display()));
    let _ = crate::whole::write(&runs_file(root), &format!("{began}\n"));
    super::beside::run_begins(root, began);
}

/// What marks the clear run of the train under `root`, as it reads.
pub(super) fn marked(root: &Path) -> std::io::Result<String> {
    fs::read_to_string(runs_file(root))
}

/// Say that the train under `root` runs nothing clear.
pub fn run_ends(root: &Path) {
    let _ = super::beside::closes(root);
    let _ = fs::remove_file(runs_file(root));
    let _ = fs::remove_file(runs_log_file(root));
}

/// Since when the train under `root` has run a clear candidate, at `now`,
/// if it still runs, as `still_runs` judges by its log: one said to begin
/// after `now` isn't running, as for the right of way.
#[must_use]
pub fn runs(root: &Path, now: u64) -> Option<u64> {
    // No runs file is the train running nothing clear, which run_ends
    // says by removing it; one that can't be read or parsed is taken as
    // the same, as before a run kept main, so a change merges as it would.
    let began: u64 = marked(root).ok()?.trim().parse().ok()?;
    // A run whose log can't be named is still a run for its right of way,
    // only never one still writing, so it can't keep main past that.
    let written = fs::read_to_string(runs_log_file(root))
        .ok()
        .and_then(|log| written(Path::new(log.trim())));
    still_runs(began, written, now).then_some(began)
}

/// When `log` was last written, in seconds since the epoch.
fn written(log: &Path) -> Option<u64> {
    let modified = fs::metadata(log).ok()?.modified().ok()?;
    let since = modified.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(since.as_secs())
}

/// Whether a clear run that began at `began`, its log last `written` then,
/// still runs at `now`: within `RIGHT_OF_WAY` whatever its log says, and
/// up to `LONGEST_RUN` while its log was written within `STILL`.
fn still_runs(began: u64, written: Option<u64>, now: u64) -> bool {
    let Some(running) = now.checked_sub(began) else {
        return false;
    };
    let writing = written.is_some_and(|at| now.saturating_sub(at) < STILL);
    running < RIGHT_OF_WAY || (running < LONGEST_RUN && writing)
}

/// Since when the train under `root` has held the right of way, at `now`,
/// if it still does: one said to begin after `now`, as a clock stepped
/// back would make it, isn't held.
#[must_use]
pub fn holds(root: &Path, now: u64) -> Option<u64> {
    // No right-of-way file is none held; one unread or unparsed is taken
    // as none, since a hold no one can read can't be ended either.
    let since: u64 = fs::read_to_string(file(root)).ok()?.trim().parse().ok()?;
    let held = now.checked_sub(since)?;
    (held < RIGHT_OF_WAY).then_some(since)
}

#[cfg(test)]
mod unheard;

#[cfg(test)]
mod tests {
    use super::*;

    /// As `why_heard`, of a manager that said whether the train is
    /// `going`.
    fn why(root: &Path, now: u64, going: bool) -> Option<Yields> {
        why_heard(root, now, || Ok(going)).map(|(why, _)| why)
    }

    pub(super) fn root(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("merge-net-way-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(super::super::folder(&root)).unwrap();
        root
    }

    #[test]
    fn a_train_given_the_right_of_way_holds_it_from_then() {
        let root = root("given");
        assert_eq!(
            holds(&root, 100),
            None,
            "a train given nothing held the right of way"
        );
        give(&root, 100);
        assert_eq!(
            holds(&root, 160),
            Some(100),
            "the train given the right of way didn't hold it"
        );
        give(&root, 200);
        assert_eq!(
            holds(&root, 260),
            Some(100),
            "giving it again moved when the right of way began"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_right_of_way_ends_when_taken_back_or_when_its_time_is_up() {
        let root = root("ends");
        give(&root, 100);
        take_back(&root);
        assert_eq!(
            holds(&root, 160),
            None,
            "a right of way taken back still held"
        );
        give(&root, 100);
        assert_eq!(
            holds(&root, 100 + RIGHT_OF_WAY - 1),
            Some(100),
            "the right of way ended before its time"
        );
        assert_eq!(
            holds(&root, 100 + RIGHT_OF_WAY),
            None,
            "the right of way outlasted its time"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_right_of_way_said_to_begin_later_than_now_isnt_held() {
        let root = root("later");
        give(&root, 1000);
        assert_eq!(
            holds(&root, 400),
            None,
            "a right of way said to begin later than now held"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_train_that_keeps_missing_gets_the_right_of_way_again_only_once_it_lands() {
        let root = root("missing");
        let up = 100 + RIGHT_OF_WAY;
        assert!(
            follow(&root, &Ended::Moved, 100).is_some(),
            "giving it wasn't said"
        );
        assert!(
            follow(&root, &Ended::Moved, up).is_none(),
            "a miss after its time said more"
        );
        assert_eq!(
            holds(&root, up),
            None,
            "a train that kept missing held the right of way past its time"
        );
        follow(&root, &Ended::Landed { left: true }, up + 10);
        assert!(
            follow(&root, &Ended::Moved, up + 20).is_some(),
            "a miss after the train landed didn't give it the right of way again"
        );
        assert_eq!(
            holds(&root, up + 30),
            Some(up + 20),
            "the right of way given again didn't begin at the miss"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_landing_that_leaves_riders_aboard_holds_on_from_when_it_began() {
        let root = root("keeps");
        follow(&root, &Ended::Moved, 100);
        follow(&root, &Ended::Landed { left: true }, 200);
        assert_eq!(
            holds(&root, 300),
            Some(100),
            "a landing began the right of way afresh, so traffic could keep it for ever"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_run_that_ends_otherwise_gives_the_right_of_way_back() {
        let root = root("back");
        follow(&root, &Ended::Moved, 100);
        assert!(
            follow(&root, &Ended::Otherwise, 150).is_some(),
            "giving it back wasn't said"
        );
        assert!(
            !file(&root).exists(),
            "the right of way given back was left on disk"
        );
        assert!(
            follow(&root, &Ended::Otherwise, 160).is_none(),
            "giving back one not held said it was given back"
        );
        let _ = fs::remove_dir_all(&root);
    }

    pub(super) fn aboard(root: &Path, riders: usize) {
        for rider in 0..riders {
            let rider = super::super::Rider {
                head: format!("{rider:040}"),
                branch: format!("rider-{rider}"),
                at: 100,
                shares: false,
                tell: None,
            };
            super::super::board(root, &rider).unwrap();
        }
    }

    // As on 3 December: a run of seven riders began at 11:10 and passed at
    // 12:21, its gate writing all the while, and #7848 merged alone at
    // 12:00, 49 minutes in, so the seven ran again.
    #[test]
    fn a_slow_clear_run_still_writing_its_log_holds_main_past_the_right_of_way() {
        let root = root("slow");
        let log = root.join("candidate.log");
        fs::write(&log, "building\n").unwrap();
        let now = written(&log).unwrap();
        run_begins(&root, now - 49 * 60, &log);
        aboard(&root, 7);
        assert_eq!(
            why(&root, now, true),
            Some(Yields::Runs(7)),
            "a change would merge alone beside a clear run 49 minutes in whose gate still wrote"
        );
        // A `ready` from a build before this one reads the whole file as
        // when the run began, and must still find it.
        let said = fs::read_to_string(runs_file(&root)).unwrap();
        assert_eq!(
            said.trim().parse::<u64>(),
            Ok(now - 49 * 60),
            "an older ready would find no run in {said:?}"
        );
        run_ends(&root);
        assert!(
            !runs_log_file(&root).exists(),
            "a run that ended left its log named"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_run_holds_main_past_the_right_of_way_only_while_writing_and_never_past_its_longest() {
        let began = 10_000;
        let late = began + RIGHT_OF_WAY + 600;
        assert!(
            still_runs(began, Some(late - 60), late),
            "a run writing a minute ago gave main up past the right of way"
        );
        assert!(
            !still_runs(began, Some(late - STILL), late),
            "a run whose log was still for its whole STILL held main as though it wrote"
        );
        assert!(
            !still_runs(began, None, late),
            "a run with no log held main past the right of way"
        );
        assert!(
            still_runs(began, None, began + RIGHT_OF_WAY - 1),
            "a run within the right of way gave main up for want of a log"
        );
        let nearly = began + LONGEST_RUN - 1;
        assert!(
            still_runs(began, Some(nearly - (STILL - 1)), nearly),
            "a run writing within STILL gave main up before its longest"
        );
        let longest = began + LONGEST_RUN;
        assert!(
            !still_runs(began, Some(longest), longest),
            "a run still writing at its longest held main past it"
        );
        assert!(
            !still_runs(began, Some(began), began - 1),
            "a run said to begin after now was running"
        );
    }

    #[test]
    fn a_change_boards_a_clear_run_after_the_right_of_way_ran_out() {
        // As on 25 November: the right of way began at 05:19 and ran out
        // at 06:04, and the train began another clear run, 18 aboard.
        let root = root("runs");
        give(&root, 100);
        let now = 100 + RIGHT_OF_WAY + 600;
        run_begins(&root, now - 300, &root.join("gone.log"));
        aboard(&root, 18);
        assert_eq!(
            why(&root, now, true),
            Some(Yields::Runs(18)),
            "a change would merge alone beside a clear run with riders, once the right of way \
             ran out"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_change_merges_alone_beside_a_run_that_isnt_clear_running_or_ridden() {
        let root = root("alone");
        aboard(&root, 3);
        assert_eq!(
            why(&root, 1000, true),
            None,
            "a change would board a red's search or an outage, which no clear run marks"
        );
        run_begins(&root, 1000, &root.join("gone.log"));
        assert_eq!(
            why(&root, 1000, false),
            None,
            "a change would board a run a train that was killed marked"
        );
        assert_eq!(
            why(&root, 1000 + RIGHT_OF_WAY, true),
            None,
            "a change would board a run that hung past its time"
        );
        run_ends(&root);
        assert_eq!(
            why(&root, 1000, true),
            None,
            "a change would board a run that ended"
        );
        let empty = self::root("empty");
        run_begins(&empty, 1000, &empty.join("gone.log"));
        assert_eq!(
            why(&empty, 1000, true),
            None,
            "a change would board a run with no one aboard"
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&empty);
    }

    // As on 27 November, when a merge gate asked ready in a checkout on no
    // branch beside a clear run of 29 riders, and three changes merged
    // alone: asked on no branch, a change is refused, offered to no train.
    #[test]
    fn a_change_asked_on_no_branch_beside_the_train_is_refused_not_let_merge() {
        let head = "464ae7c55946bdf6cd961a0fc7767d029578deb9";
        let mut offered = Vec::new();
        let said = boards(head, &Yields::Runs(29), 1000, "", |branch| {
            offered.push(branch.to_owned());
            Offered::Rides("aboard".to_owned())
        });
        assert!(
            said.as_deref().is_some_and(|said| said.starts_with(
                "the merge train runs with 29 riders aboard, so 464ae7c55946 rides it"
            ) && said.ends_with(
                "asked on no branch, so it can't board: ask merge-net ready from a checkout \
                 on its pull request's branch"
            )),
            "a change asked on no branch beside the train wasn't refused: {said:?}"
        );
        assert!(
            offered.is_empty(),
            "a change on no branch was offered: {offered:?}"
        );
    }

    // From its branch a change rides the train `offer` puts it on, and one
    // the train can't take merges alone, as before.
    #[test]
    fn a_change_on_its_branch_rides_or_merges_alone_as_the_train_takes_it() {
        let head = "464ae7c55946bdf6cd961a0fc7767d029578deb9";
        let said = boards(head, &Yields::Held(400), 1000, "slack-rows", |branch| {
            Offered::Rides(format!("put on from {branch}"))
        });
        assert_eq!(
            said.as_deref(),
            Some(
                "the merge train has held the right of way for 10 minutes, since main moved \
                 beside a run of it that passed, so 464ae7c55946 rides it rather than merge \
                 alone and move main beside it: put on from slack-rows"
            ),
            "a change on its branch didn't ride the train"
        );
        assert_eq!(
            boards(head, &Yields::Runs(1), 1000, "slack-rows", |_| Offered::Off),
            None,
            "a change the train couldn't take didn't merge alone"
        );
    }

    #[test]
    fn the_right_of_way_is_said_as_why_even_with_no_run() {
        let root = root("held");
        give(&root, 100);
        assert_eq!(
            why(&root, 200, false),
            Some(Yields::Held(100)),
            "a change would merge alone while the train held the right of way"
        );
        run_begins(&root, 150, &root.join("gone.log"));
        aboard(&root, 2);
        assert_eq!(
            why(&root, 200, true),
            Some(Yields::Held(100)),
            "a clear run was said as why while the train held the right of way"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_run_gives_keeps_or_takes_back_the_right_of_way_by_how_it_ended() {
        for (ended, way) in [
            (Ended::Moved, Way::Give),
            (Ended::Landed { left: true }, Way::Keep),
            (Ended::Landed { left: false }, Way::TakeBack),
            (Ended::Otherwise, Way::TakeBack),
        ] {
            assert_eq!(
                after(&ended),
                way,
                "a run that ended {ended:?} did the wrong thing"
            );
        }
    }
}
