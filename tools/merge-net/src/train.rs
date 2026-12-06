//! Changes that passed, and that main then moved beside, ride one train to
//! main together rather than each running again alone. Since midnight on
//! 16 November, 167 merges landed, `ready` answered 115 times that a change
//! must run again, and 66 runs again went, a mean 17 minutes each: with 20
//! merges an hour, main moved beside a change again before its run ended,
//! and #4983 missed its time five times so.
//!
//! `ready`, where it would start a change's run again, or send a head
//! behind main to rebase over files main moved, boards it instead:
//! a file under the net's state folder, `train/riders/<head>.json`, says
//! its head, its branch and when it boarded, and `ready` starts the train
//! as a user unit of its own, `merge-net ride`, unless it already goes.
//! The train goes as the build the watch follows, which the watch names in
//! the state folder's `installed` as it starts, never as the build that
//! asked, which may be a tree's or a profile's from before the last
//! switch; and between candidates a ride a switch replaced goes on as the
//! new build, in the same unit.
//! The train cuts a candidate at origin's main in a checkout of its own,
//! merges every rider still its pull request's head into it in the order
//! they boarded, a revert or a rider named urgent first (`order.rs`), as
//! GitHub's merge button words a merge, and runs the gate
//! once there, `nix-offload there --lent-only --changed`, which builds what
//! any of them moved. When it passes, GitHub merges each rider's pull
//! request in the same order through its API, at the head that passed,
//! and signs each merge with the key machines trust main by, which no
//! agent holds; the train pushes nothing to main. Main's tree after those
//! merges must be the candidate's, or the train reverts them on GitHub,
//! the newest first. When GitHub refuses one, those it merged before it
//! stay, as main then holds the candidate's tree just before that merge;
//! the refused one falls to run again alone, and the rest stay aboard,
//! unless GitHub refused the first rider twice in a row, when they fall
//! too (`landing.rs`). A draft never boards. When main moved before the merges, the candidate is
//! cut again on it, and goes when its pass still speaks for it as one for
//! a rebased change would (`earlier/`); otherwise it runs again with
//! whoever has boarded since, holding the right of way meanwhile, so
//! changes that would merge alone board it rather than move main again
//! (`right_of_way.rs`).
//!
//! A candidate whose gate ran whole and failed only checks that report
//! every failure and fail at its base as they fail at it, or that pass
//! there and when built again at the candidate, lands as a pass would,
//! each told to its owner (`flaky.rs`).
//! A candidate of three riders or more that fails otherwise has the checks
//! it failed built for each rider alone on its base, and those whose build
//! fails while another's passes fall, the rest riding on (`apart.rs`).
//! One whose riders weren't told apart so splits: the train takes the first half of its
//! riders to board, and halves again while they fail, so the riders that
//! broke nothing land together and the one that breaks it is found alone,
//! five riders in five runs at most (`Splitting`). A train red for more
//! than its riders gives up, and every rider runs again alone. A candidate
//! no builder or evaluator took says nothing of its riders, unless its
//! words name a failed check: the train cuts again a minute on, keeping
//! its riders and its search, and only once its candidates have gone
//! untaken for half an hour do the last one's riders fall.
//! A rider that conflicts, or that rode a failed candidate alone, falls:
//! `train/fell/<head>` says why, and `ready` runs that head again alone, as
//! before the train. A rider whose pull request moved on, or closed, steps
//! off. What landed, with each rider's pull request and who opened it, and
//! each rider that left unlanded with when it boarded, one that fell with
//! its pull request, who opened it and what became of its merge, is kept
//! a line each in `train/landed.jsonl`, so a day's rides can be counted
//! against the runs again they saved, each to its author. A rider's asker
//! is told on the mesh as it lands or falls (`told.rs`).
//!
//! Long because one ride, from boarding through each run to landing, is
//! read here in order; its parts that stand alone are modules below.

// The ride says its words with `say`, never printed: a print panics
// where the log can't take it, which ended a ride on a full disk.
#![deny(clippy::print_stdout, clippy::print_stderr)]

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::state::short;
use right_of_way::Ended;
pub use right_of_way::yields_by_its_files;

/// What `ready` says of the change at `head`, which would merge
/// alone, where a train says otherwise: the train of this state
/// folder, which it boards or merges beside (`beside::gives_way`),
/// and then any train in another checkout that says on the remote
/// that it runs, which holds it (`elsewhere::holds_alone`).
#[must_use]
pub fn gives_way(head: &str) -> Option<String> {
    beside::gives_way(head).or_else(|| elsewhere::holds_alone(head))
}

/// Say a line in the train's log, written rather than printed: `println`
/// panics when its write fails, and a full disk under the log, which
/// shares a folder with the riders' reasons and the record, ended the
/// ride at a word about a rider before the rider left. A word the log
/// can't take is lost and the ride goes on.
macro_rules! say {
    ($($words:tt)*) => {
        $crate::train::say_line(::std::format_args!($($words)*))
    };
}

mod apart;
mod beside;
mod elsewhere;
mod excused;
mod flaky;
mod gated;
mod going;
mod hub;
mod installed;
mod landed;
mod landing;
pub mod manager;
mod order;
mod pulls;
mod splitting;
mod told;
pub use gated::CHANGED_FAILED;
use gated::{Gated, gated, words_of};
use going::{Rides, rides};
use hub::GitHub;
pub use installed::install;
use installed::{build, hand_over, handed, newer};
use landed::{Fell, Left, Merged, boarded_at, keep_landed, keep_left, rode};
use landing::{Landing, land};
use pulls::aboard;
pub use pulls::{drafted, numbered};
use splitting::{After, Splitting, UNTAKEN_FOR};

/// A change waiting on the train.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rider {
    /// The head that passed, as `ready` was asked about it.
    pub head: String,
    /// The branch its pull request merges from.
    pub branch: String,
    /// When it boarded, in seconds since the epoch.
    pub at: u64,
    /// Whether it boarded because main had moved its files since it
    /// passed, so it rides last (`order.rs`); a file kept before this was
    /// said reads as not.
    pub shares: bool,
    /// The mesh address its asker is told at as it lands or falls, if any
    /// (`told.rs`).
    pub tell: Option<String>,
}

/// What `ready` does with a change main moved beside.
#[derive(Debug, PartialEq, Eq)]
pub enum Seat {
    /// It boards, and the train starts unless it goes.
    Board,
    /// It already rides.
    Rides,
    /// It fell off at this head, for the reason given: it runs again alone.
    Fell(String),
}

/// Write `words` on a line of the train's log, as `say` words them,
/// losing them where the log can't take them.
fn say_line(words: std::fmt::Arguments) {
    let _ = writeln!(io::stdout(), "{words}");
}

/// The train's folder in the net's state folder `root`.
#[must_use]
pub fn folder(root: &Path) -> PathBuf {
    root.join("train")
}

/// The train's checkout in the net's state folder `root`, where it cuts
/// each candidate; its tests take it from here, so they can't drift from
/// where `ride_from` keeps it.
fn checkout_in(root: &Path) -> PathBuf {
    folder(root).join("checkout")
}

fn riders_folder(root: &Path) -> PathBuf {
    folder(root).join("riders")
}

fn fell_folder(root: &Path) -> PathBuf {
    folder(root).join("fell")
}

/// Put `rider` on the train.
///
/// # Errors
///
/// When its file can't be written. It is written whole, by a
/// rename (`whole`), so a write that fails, as on a full disk, or
/// is killed leaves nothing under the rider's name and takes
/// nothing of another's away: a file there that reads as no rider
/// closes every run to a change beside it (`beside`) until somebody
/// takes it away, and one that reads is a rider, another `ready`'s
/// of the same head perhaps. What such a write leaves is named
/// apart, and `riders_read` passes it by.
pub fn board(root: &Path, rider: &Rider) -> io::Result<()> {
    let riders = riders_folder(root);
    fs::create_dir_all(&riders)?;
    let said = json!({
        "head": rider.head,
        "branch": rider.branch,
        "at": rider.at,
        "shares": rider.shares,
        "tell": rider.tell,
    });
    let file = riders.join(format!("{}.json", rider.head));
    crate::whole::write(&file, &format!("{said}\n")).map_err(io::Error::other)
}

/// Every rider, in the order they ride: urgent ones first, then those
/// main moved nothing of theirs since they passed, each in the order they
/// boarded (`order.rs`).
#[must_use]
pub fn riders(root: &Path) -> Vec<Rider> {
    riders_read(root).0
}

/// As `riders`, and beside them the files among them that didn't
/// read as a rider, which the train rides without: both from the one
/// listing, so a reader that must know of every rider can't take a
/// file written between two listings for one that read. Only a file
/// named as a rider's is one, `<head>.json`. Where the listing
/// itself fails, or fails at an entry, the folder stands for what
/// wasn't read, as a rider may be among it; no folder is a train
/// nothing ever boarded. What didn't read is in the order the
/// folder listed it, which is any.
fn riders_read(root: &Path) -> (Vec<Rider>, Vec<PathBuf>) {
    let folder = riders_folder(root);
    let (mut riders, mut unread) = (Vec::new(), Vec::new());
    let listed = match fs::read_dir(&folder) {
        Ok(listed) => Some(listed),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => {
            unread.push(folder.clone());
            None
        }
    };
    for entry in listed.into_iter().flatten() {
        let Ok(entry) = entry else {
            unread.push(folder.clone());
            continue;
        };
        let file = entry.path();
        if file.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        match rider_in(&file) {
            Some(rider) => riders.push(rider),
            None => unread.push(file),
        }
    }
    riders.sort_by(|one, other| (one.at, &one.head).cmp(&(other.at, &other.head)));
    order::order(root, &mut riders);
    (riders, unread)
}

/// The rider `file` holds, where it reads as one.
fn rider_in(file: &Path) -> Option<Rider> {
    // A file that can't be read is no rider the train can ride with,
    // as one written by half: `riders_read` names it.
    let said: Value = serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
    Some(Rider {
        head: said["head"].as_str()?.to_owned(),
        branch: said["branch"].as_str()?.to_owned(),
        at: said["at"].as_u64()?,
        shares: said["shares"].as_bool().unwrap_or(false),
        tell: said["tell"].as_str().map(str::to_owned),
    })
}

/// The rider at `head`, if it rides.
#[must_use]
pub fn rider_at(root: &Path, head: &str) -> Option<Rider> {
    riders(root).into_iter().find(|rider| rider.head == head)
}

/// Why the rider at `head` fell off, if it did. A reason with nothing in
/// it is none: a write stopped short, as on a full disk, leaves one, and
/// its rider boards again rather than being held off the train for a
/// reason nobody can read.
#[must_use]
pub fn fell(root: &Path, head: &str) -> Option<String> {
    fs::read_to_string(fell_folder(root).join(head))
        .ok()
        .map(|why| why.trim().to_owned())
        .filter(|why| !why.is_empty())
}

/// Take the rider at `head` off the train, saying whether it was on it.
fn alight(root: &Path, head: &str) -> bool {
    fs::remove_file(riders_folder(root).join(format!("{head}.json"))).is_ok()
}

/// Take the rider at `head` off the train without landing, as it left
/// `how`, keeping when it boarded. Kept only once it is off, so a rider
/// not aboard keeps nothing, and one whose file stays keeps no line until
/// it truly leaves, which would count it twice.
fn leave(root: &Path, head: &str, how: Left) {
    let boarded = boarded_at(root, &[head.to_owned()]);
    if alight(root, head) {
        keep_left(root, head, &boarded, how);
    }
}

/// Take the rider at `head` off the train as it left `how`, only once
/// its line is kept, saying whether it is off: for a rider whose reason
/// wasn't kept, whose line is then the one trace of its fall. Its line
/// comes first here, so one whose file then stays is counted again when
/// it truly leaves, which a disk that takes a line and no removal isn't
/// known to do.
fn leave_traced(root: &Path, head: &str, how: Left) -> bool {
    let boarded = boarded_at(root, &[head.to_owned()]);
    if !riders_folder(root).join(format!("{head}.json")).exists() {
        return true;
    }
    keep_left(root, head, &boarded, how) && {
        alight(root, head);
        true
    }
}

/// What a fall whose reason wasn't kept, for `error`, says of the rider
/// at `head` that fell as `why`: whether it `left`, and whether a part
/// of its reason `stays` where it couldn't be taken away.
fn unkept_said(head: &str, why: &str, error: &io::Error, left: bool, stays: bool) -> String {
    let then = match (left, stays) {
        (false, _) => {
            "and neither was its line, so it stays aboard rather than leave with no \
             trace, and rides the next run"
        }
        (true, false) => "so a ready of it boards again",
        (true, true) => {
            "and what was written of it couldn't be taken away, so a ready of it reads \
             that part until it is removed"
        }
    };
    format!("why the rider {head} fell wasn't kept, {then}: {error}; it fell as {why}")
}

/// A rider whose fall left no trace, so it stays aboard the train under
/// `root`: its head, why it fell and what its run knew of it.
struct Untraced {
    root: PathBuf,
    head: String,
    why: String,
    fell: landed::InHand,
}

/// The falls of this ride that left no trace, tried again before each
/// run. They are kept in the ride itself, since the disk that refused
/// the trace would refuse a note of it too: a ride that starts again
/// knows none of them, and its rider rides once more.
static UNTRACED: Mutex<Vec<Untraced>> = Mutex::new(Vec::new());

/// The falls that left no trace, whatever a panic left of them.
fn untraced() -> MutexGuard<'static, Vec<Untraced>> {
    UNTRACED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Note whether the fall of the rider at `head` under `root`, for `why`
/// with `fell` kept of it, `left` a trace, saying whether it is newly
/// one that didn't: that one is kept in hand to try again, and one that
/// did is let go.
fn note_untraced(root: &Path, head: &str, why: &str, fell: Fell, left: bool) -> bool {
    let mut falls = untraced();
    let at = falls
        .iter()
        .position(|fall| fall.root == root && fall.head == head);
    match (left, at) {
        (true, Some(at)) => {
            falls.remove(at);
            false
        }
        (false, None) => {
            falls.push(Untraced {
                root: root.to_path_buf(),
                head: head.to_owned(),
                why: why.to_owned(),
                fell: fell.in_hand(head),
            });
            true
        }
        _ => false,
    }
}

/// Try again each fall under `root` that left no trace, saying whether
/// one still leaves none. The ride starts no run while one does: its
/// rider, still aboard, would ride that run and fall from it the same
/// way, a gate run each time on a disk that can keep none of it, and
/// once its pull request read closed it would step off untraced.
fn falls_again(root: &Path) -> bool {
    let again: Vec<(String, String, landed::InHand)> = untraced()
        .iter()
        .filter(|fall| fall.root == root)
        .map(|fall| (fall.head.clone(), fall.why.clone(), fall.fell.clone()))
        .collect();
    for (head, why, fell) in &again {
        let _ = fall(root, head, why, fell.fell());
    }
    untraced().iter().any(|fall| fall.root == root)
}

/// Take the rider at `head` off the train for `why`, so `ready` runs it
/// again alone, the record keeping what its run knew of it (`fell`). It
/// leaves, its line is kept and its asker is told though its reason
/// can't be written, as on a full disk: left aboard it rode the next run
/// too, and once its pull request closed it read as stepped off, naming
/// nobody. A reason not kept whole is taken away. Where its line can't
/// be kept either, it stays aboard: off the train with neither it had
/// left no trace, and its asker, told at boarding to push nothing, had
/// nothing to ask again by. Its asker is told so, once, in place of
/// being told it fell, and its fall is tried again before each run
/// (`falls_again`), which the ride waits on. What wasn't
/// kept is said last of all, written rather than printed: a full disk
/// under the train's log would panic `eprintln` before the rider left.
///
/// # Errors
///
/// When its reason can't be written, saying what became of the rider:
/// a `ready` of it boards again, or reads the part of its reason that
/// couldn't be taken away, or it stays aboard.
fn fall(root: &Path, head: &str, why: &str, fell: Fell) -> io::Result<()> {
    let reason = fell_folder(root).join(head);
    let written =
        fs::create_dir_all(fell_folder(root)).and_then(|()| fs::write(&reason, format!("{why}\n")));
    // Read before leaving, which takes the rider's file.
    let rider = rider_at(root, head);
    let (left, unkept) = match written {
        Ok(()) => {
            leave(root, head, Left::Fell(fell));
            (true, None)
        }
        Err(error) => {
            let _ = fs::remove_file(&reason);
            let stays = fs::symlink_metadata(&reason).is_ok();
            let left = leave_traced(root, head, Left::Fell(fell));
            (left, Some(unkept_said(head, why, &error, left, stays)))
        }
    };
    let newly = note_untraced(root, head, why, fell, left);
    if let Some(rider) = rider.filter(|_| left || newly) {
        let word = if left {
            told::fell_word(head, &rider.branch, why)
        } else {
            told::stays_word(head, &rider.branch, why)
        };
        told::tell(root, rider.tell.as_deref(), &word);
    }
    let Some(said) = unkept else {
        return Ok(());
    };
    let _ = writeln!(io::stderr(), "merge-net: {said}");
    Err(io::Error::other(said))
}

/// Tell the asker of each of `heads`, as they rode under `root` before
/// alighting (`aboard`), that they landed, main then at `landed`.
fn tell_landed(root: &Path, aboard: &[Rider], heads: &[String], landed: &str) {
    for rider in aboard.iter().filter(|rider| heads.contains(&rider.head)) {
        let word = told::landed_word(&rider.head, &rider.branch, landed);
        told::tell(root, rider.tell.as_deref(), &word);
    }
}

/// What `ready` does with the change at `head`, by whether it rides and
/// why it fell, if it did.
#[must_use]
pub fn seat(rides: bool, fell: Option<String>) -> Seat {
    match (fell, rides) {
        (Some(why), _) => Seat::Fell(why),
        (None, true) => Seat::Rides,
        (None, false) => Seat::Board,
    }
}

/// The subject GitHub's merge button gives the merge of pull request
/// `number` from `owner`'s `branch`, which the net's searches read a pull
/// request's number from.
#[must_use]
pub fn subject(number: u64, owner: &str, branch: &str) -> String {
    format!("Merge pull request #{number} from {owner}/{branch}")
}

/// A rider as the candidate merges it: its pull request's number, its
/// head, the merge's subject, its pull request's title and who opened it,
/// where GitHub names one.
#[derive(Clone, Debug)]
pub struct Merging {
    pub number: u64,
    pub head: String,
    pub subject: String,
    pub title: String,
    pub author: Option<String>,
}

/// What cutting a candidate did: the heads it merged and those that
/// conflicted, which it left out.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cut {
    pub merged: Vec<String>,
    pub conflicted: Vec<String>,
}

/// Cut a candidate at `base` by merging each of `riders` in turn, through
/// `git` in the train's checkout, leaving out one that conflicts.
///
/// # Errors
///
/// When the checkout can't be put at `base`.
pub fn cut(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    base: &str,
    riders: &[Merging],
) -> Result<Cut, String> {
    git(&["checkout", "--quiet", "--force", "-B", "train", base])?;
    let mut done = Cut::default();
    for rider in riders {
        if merge_one(git, rider)? {
            done.merged.push(rider.head.clone());
        } else {
            done.conflicted.push(rider.head.clone());
        }
    }
    Ok(done)
}

/// Merge `rider` onto the train's checkout where it stands, through
/// `git`: whether it merged, the merge undone where it conflicted. A
/// candidate and a rider cut apart merge the same way, so building apart
/// tells of the merge the candidate held. An error says a conflicted
/// merge couldn't be undone.
fn merge_one(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    rider: &Merging,
) -> Result<bool, String> {
    let merged = git(&[
        "merge",
        "--quiet",
        "--no-ff",
        "--no-edit",
        "-m",
        &rider.subject,
        "-m",
        &rider.title,
        &rider.head,
    ]);
    if merged.is_err() {
        git(&["merge", "--abort"])?;
    }
    Ok(merged.is_ok())
}

/// The unit the train goes as: one, so a second boarding finds it.
pub const UNIT: &str = "merge-net-train.service";

/// What the unit's description says.
const DESCRIBED: &str = "merge-net's train merges the changes that passed together";

/// Board the change at `head`, asked from `branch`, and start the train
/// unless it goes, saying what was done. It `shares` when main moved
/// its files since it passed. A manager that wasn't heard is kept
/// apart from a train that can't take the change, for the asker to
/// say what each means: a head behind main that the train can't take
/// must rebase, and one whose manager was only slow must not be told
/// to, as the push would send it to the back for a moment's silence.
#[must_use]
pub fn offer(head: &str, branch: &str, shares: bool) -> Offered {
    let root = crate::state::State::from_env().root;
    let manager = manager::Manager::of_the_user();
    offered(&root, &manager, head, branch, shares)
}

/// How an offer of a change to the train ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Offered {
    /// It rides, or stays aboard: with what its asker is told.
    Rides(String),
    /// Whether a train goes for it isn't known, and it boarded none:
    /// with what kept that unknown, the manager's silence, every
    /// door's refusal or a unit still stopping.
    Unheard(manager::Failed),
    /// Its place on the train couldn't be written, so it boarded
    /// none and no manager was asked of a train: with the folder and
    /// why. Nothing was learned of the train here either, so it is
    /// kept apart from a train that can't take the change: read as
    /// one, a change merged alone beside a train holding the right
    /// of way on a disk that was full.
    Unwritten(String),
    /// The train can't take it.
    Off,
}

/// As `offer`, of the train under `root` and the manager `manager`
/// reaches, keeping a manager that gave no answer apart from a train
/// that can't take the change: beside a train that holds main still, a
/// change that would merge alone may not on the first, and may on the
/// second (`right_of_way.rs`).
fn offered(
    root: &Path,
    manager: &manager::Manager,
    head: &str,
    branch: &str,
    shares: bool,
) -> Offered {
    let boarded = rider_at(root, head).is_some();
    match seat(boarded, fell(root, head)) {
        Seat::Fell(_) => return Offered::Off,
        Seat::Rides => {}
        Seat::Board => {
            let rider = Rider {
                head: head.to_owned(),
                branch: branch.to_owned(),
                at: crate::state::now(),
                shares,
                tell: told::asker(),
            };
            if let Err(why) = board(root, &rider) {
                return Offered::Unwritten(format!("{}: {why}", riders_folder(root).display()));
            }
        }
    }
    match rides(root, head, boarded, manager) {
        Rides::Goes => {}
        Rides::Stays(said) => return Offered::Rides(said),
        Rides::Unheard(unheard) => return Offered::Unheard(unheard),
        Rides::Off => return Offered::Off,
    }
    let others = riders(root).len().saturating_sub(1);
    Offered::Rides(format!(
        "merge-net put {} on the merge train with {others} others, which merge to main \
         together once one run of changed-checks over all of them passes, its words going \
         to {}; merge-net started the train, so push nothing to this branch until it lands; \
         a pull request the train merged and then reverted reads merged too, so its fell \
         folder says so, by head, when one does",
        short(head),
        folder(root).display()
    ))
}

/// What `ready` says of the change at `head` while it rides, the train
/// started again if it stopped; nothing when it doesn't ride. Judged as if
/// it didn't, a rider behind a main that moved its files would be told to
/// rebase, and the push would take it off the train and to its back. So
/// a rider stays aboard where the user's manager gave no answer, which
/// says nothing of its train.
#[must_use]
pub fn riding(head: &str) -> Option<String> {
    let root = crate::state::State::from_env().root;
    going::riding_with(&root, head, &manager::Manager::of_the_user())
}

/// What `ready` says of a rider asked of again, among the riders under
/// `root`: that it waits, not that it was just put on the train.
fn rides_said(root: &Path) -> String {
    let waits = elsewhere::waits_on(root, crate::state::now()).map_or_else(String::new, |on| {
        format!(". Its train cuts nothing yet, as {on}")
    });
    format!(
        "it waits on the train, {} riders in all, for one run of changed-checks over them to \
         pass, its words going to {}; push nothing to this branch until it lands; a pull \
         request the train merged and then reverted reads merged too, so its fell folder \
         says so, by head, when one does{waits}",
        riders(root).len(),
        folder(root).display()
    )
}

/// Why the change at `head` fell off the train, as `ready` says it beside
/// running it again alone.
#[must_use]
pub fn fell_said(head: &str) -> Option<String> {
    let root = crate::state::State::from_env().root;
    fell(&root, head).map(|why| format!("it fell off the merge train: {why}"))
}

/// Do to the right of way of the train under `root` what a run that
/// `ended` so does, saying so in the train's log.
fn way(root: &Path, ended: &Ended) {
    let checkout = checkout_in(root);
    way_by(root, ended, &|arguments| run_git(&checkout, arguments));
}

/// As `way`, the run's ref on the remote following the same way out
/// through `git`.
fn way_by(root: &Path, ended: &Ended, git: &dyn Fn(&[&str]) -> Result<String, String>) {
    if let Some(said) = right_of_way::follow(root, ended, crate::state::now()) {
        say!("merge-net: {said}");
    }
    if let Some(said) = elsewhere::follow(root, ended, git) {
        say!("merge-net: {said}");
    }
}

/// How many times a passed candidate is cut again on a main that moved
/// before it goes back to run again.
const RECUTS: usize = 5;

/// How long the train waits after a candidate no builder took before it
/// cuts the next.
const UNTAKEN_PAUSE: Duration = Duration::from_mins(1);

/// Ride the train until no one waits on it: `merge-net ride`, as its unit
/// runs it.
///
/// # Errors
///
/// When its checkout can't be made.
pub fn ride(url: &str) -> Result<ExitCode, String> {
    let root = crate::state::State::from_env().root;
    begin(&root, handed().is_some());
    let checkout = checkout_in(&root);
    let git = |arguments: &[&str]| run_git(&checkout, arguments);
    ride_out(&root, || ride_from(&root, url), &git)
}

/// Ride as `ride` does under `root`, and as each ride ends take the
/// way out of a train that stops, its ref on the remote taken back
/// through `git`. That asks the remote, for as long as a push's
/// bound at worst, while the unit still goes and reads no riders: a
/// change that boards meanwhile hears a train that goes and starts
/// none. So where one is aboard once the ref is back, and the ride
/// didn't fail, the train rides again. That covers the time the
/// take-back takes, not the moment between this reading and the
/// unit's end, where a boarder still hears a train that goes: its
/// next `ready` starts one. A ride that failed isn't ridden again,
/// which would spin on what failed it: who is aboard stays, said.
fn ride_out(
    root: &Path,
    mut ride: impl FnMut() -> Result<ExitCode, String>,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<ExitCode, String> {
    loop {
        let ridden = ride();
        right_of_way::run_ends(root);
        way_by(root, &Ended::Otherwise, git);
        let left = riders(root).len();
        if ridden.is_ok() && left > 0 {
            say!("merge-net: a change boarded as the ride ended, so the train rides on");
            continue;
        }
        if left > 0 {
            say!(
                "merge-net: the ride failed with {left} aboard, who stay aboard: a ready \
                 asked here starts the train again"
            );
        }
        return ridden;
    }
}

/// Begin a ride under `root`. A train that was killed left its right of
/// way behind, so one starting afresh holds none, and however it stops,
/// changes merge alone again; one a ride was `handed_over` from holds
/// what that ride held. A run a killed train marked isn't running either.
fn begin(root: &Path, handed_over: bool) {
    let checkout = checkout_in(root);
    begin_by(root, handed_over, &|arguments| {
        run_git(&checkout, arguments)
    });
}

/// As `begin`, the refs a killed train left on the remote taken back
/// through `git`. No run comes before a ride's beginning to read
/// what is up, so it is read here wherever that push fails
/// (`elsewhere::sweep`).
fn begin_by(root: &Path, handed_over: bool, git: &dyn Fn(&[&str]) -> Result<String, String>) {
    right_of_way::run_ends(root);
    if handed_over {
        return;
    }
    let given_back = right_of_way::follow(root, &Ended::Otherwise, crate::state::now());
    for said in given_back.into_iter().chain(elsewhere::sweep(root, git)) {
        say!("merge-net: {said}");
    }
}

/// A ride started before a switch went on as the build from before it:
/// on 18 November one pushed #5426, #5460 and #5321 to main itself,
/// under Joel's key, after the switch that made the train merge through
/// GitHub. Between candidates it goes on as the build installed instead;
/// when that build won't run, it goes on as it is rather than leave its
/// riders waiting on an asker.
fn go_on_as_installed(root: &Path) {
    if let Some(newer) = newer(root, std::env::current_exe(), handed().as_deref()) {
        say!(
            "merge-net: another merge-net is installed, so the train goes on as {}",
            newer.display()
        );
        say!("merge-net: {}, so it goes on as it is", hand_over(&newer));
    }
}

/// Say in the train's log that it runs changed-checks at `candidate`,
/// which merged the heads `merged`.
fn say_it_runs(candidate: &str, merged: &[String]) {
    say!(
        "merge-net: the train runs changed-checks at {} over {}",
        short(candidate),
        merged
            .iter()
            .map(|head| short(head))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// Let fall each rider whose head in `conflicted` didn't merge onto main at
/// `base` after the riders cut before it, from the train under `root`,
/// saying whether main alone refuses it, as `git` merging it onto `base`
/// tells: at 04:26 on 30 November #7649 fell as conflicting with main,
/// though it merged cleanly onto main alone and landed so after. Each is
/// one of `mergings`, the riders the run could cut.
fn fall_conflicting(
    root: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    mergings: &[Merging],
    conflicted: &[String],
    base: &str,
) {
    for head in conflicted {
        let alone = git(&["merge-tree", "--write-tree", "--quiet", base, head]).is_ok();
        let why = if alone {
            format!(
                "it conflicts with the riders merged before it on main at {}",
                short(base)
            )
        } else {
            format!("it conflicts with main at {}", short(base))
        };
        let _ = fall(root, head, &why, Fell::of(mergings));
    }
}

/// Open the train's run under `root`, `began` then, its gate writing to
/// `log`, to changes that would merge alone. Only a clear run takes them, so none boards a red's search
/// or an outage only to fall with its riders. One that boards rides the
/// next candidate, cut once this one ends.
fn open_the_run(root: &Path, began: u64, log: &Path) {
    right_of_way::run_begins(root, began, log);
    say!(
        "merge-net: the train's run is clear, so a change that would merge alone boards it \
         until the run ends"
    );
}

/// How often a held train looks again for its hold to go.
#[cfg(not(test))]
const HOLD_LOOK: Duration = Duration::from_mins(1);
#[cfg(test)]
const HOLD_LOOK: Duration = Duration::from_millis(1);

/// What holds the net whose state folder is `root`, read as the watch
/// reads it: the pause file there, or a session's hold on the whole
/// machine sent since it booted.
fn net_held(root: &Path) -> Option<crate::holds::Held> {
    crate::world::paused(root).or_else(|| {
        crate::holds::standing(
            &crate::holds::messages(),
            crate::holds::booted().unwrap_or(0),
        )
    })
}

/// Wait while `held` says the net is held, saying whether it waited. On
/// 3 December a pause asked for a switch held the watch alone, since only
/// the watch read it, and the train started a fresh run under it. A
/// held train runs nothing, so the ref the train under `root` left up
/// is taken back through `git` as the hold begins, and asked for again
/// at each look while a name is still kept (`unsays_a_wait`).
fn waits_while_held(
    root: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    held: impl Fn() -> Option<crate::holds::Held>,
) -> bool {
    let Some(first) = held() else {
        return false;
    };
    say!(
        "merge-net: {}, so the train starts no run until it goes",
        first.why
    );
    loop {
        unsays_a_wait(root, git);
        if held().is_none() {
            return true;
        }
        std::thread::sleep(HOLD_LOOK);
    }
}

/// Pause by `pause` as a train does that waits with no run, as while
/// its riders wait on GitHub or a fall can't be kept, the ref the
/// train under `root` left up taken back through `git` first
/// (`unsays_a_wait`).
fn waits_unsaid(
    root: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    pause: &dyn Fn(Duration),
) {
    unsays_a_wait(root, git);
    pause(UNTAKEN_PAUSE);
}

/// What a turn of the ride asks before it cuts: its git, its pause,
/// what holds the net, the hand-over to the build installed, GitHub
/// of a rider, and the repository's owner. The ride gives the real
/// ones, and a case steps a turn with a stand-in for each.
struct Ride<'a> {
    git: &'a dyn Fn(&[&str]) -> Result<String, String>,
    pause: &'a dyn Fn(Duration),
    held: &'a dyn Fn() -> Option<crate::holds::Held>,
    go_on: &'a dyn Fn(),
    ask: &'a dyn Fn(&Rider) -> pulls::Asked,
    owner: &'a str,
}

/// What a turn of the ride comes to before it cuts.
enum Next {
    /// No one waits on the train, so the ride ends.
    Ends,
    /// The train waited, or has no rider to cut: the ride looks again.
    Again,
    /// The riders this turn cuts.
    Cuts(Turn),
}

/// The turn the ride of the train under `root` takes next, asking
/// as `ride` gives, `splitting` and `waits` kept across turns. It
/// waits with no run in three places: while a fall left no trace,
/// while the net is held, and where every rider it could cut waits
/// on GitHub. Each takes back the ref the train left up before it
/// pauses (`waits_unsaid`, `waits_while_held`), as every other
/// checkout's train yields to that ref for as long as it stands.
fn next_turn(
    root: &Path,
    ride: &Ride,
    splitting: &mut Splitting,
    waits: &mut pulls::Waits,
) -> Next {
    // A stand-in for the red: each wait asks a git that does nothing.
    let unasked = |_: &[&str]| Ok(String::new());
    if falls_again(root) {
        say!("merge-net: a fall left no trace, so the train starts no run until one is kept");
        waits_unsaid(root, &unasked, ride.pause);
        return Next::Again;
    }
    let waiting = riders(root);
    if waiting.is_empty() {
        say!("merge-net: no one waits on the train");
        return Next::Ends;
    }
    if waits_while_held(root, &unasked, ride.held) {
        return Next::Again;
    }
    (ride.go_on)();
    let asking = pulls::Asking {
        ask: ride.ask,
        git: ride.git,
        now: crate::state::now(),
    };
    let heads: Vec<String> = waiting.iter().map(|rider| rider.head.clone()).collect();
    splitting.aboard(&heads);
    let aboard = aboard(root, &asking, ride.owner, &waiting, waits);
    let turn = this_run(root, &waiting, aboard.mergings, splitting);
    if turn.takes.is_empty() {
        // Riders left waiting on GitHub are asked again after a pause,
        // rather than at once and over again while it can't answer.
        if aboard.waited {
            waits_unsaid(root, &unasked, ride.pause);
        }
        return Next::Again;
    }
    Next::Cuts(turn)
}

/// Ride the train whose state is under `root` from the repository at
/// `url`, until no one waits on it.
fn ride_from(root: &Path, url: &str) -> Result<ExitCode, String> {
    let root = root.to_path_buf();
    let checkout = checkout_in(&root);
    if !checkout.join(".git").exists() {
        run_git(
            &folder(&root),
            &["clone", "--quiet", url, &checkout.display().to_string()],
        )?;
    }
    let slug = slug_of(url);
    let owner = slug.split('/').next().unwrap_or_default().to_owned();
    let git = |arguments: &[&str]| run_git(&checkout, arguments);
    let mut splitting = Splitting::default();
    let mut waits = pulls::Waits::new();
    let ask = |rider: &Rider| pulls::asked_of(&slug, rider);
    let mut flakes = flaky::Flakes::default();
    let mut unsaid = Unsaid::by(&crate::state::now, &std::thread::sleep);
    let ride = Ride {
        git: &git,
        pause: &std::thread::sleep,
        held: &|| net_held(&root),
        go_on: &|| go_on_as_installed(&root),
        ask: &ask,
        owner: &owner,
    };
    loop {
        let turn = match next_turn(&root, &ride, &mut splitting, &mut waits) {
            Next::Ends => return Ok(ExitCode::SUCCESS),
            Next::Again => continue,
            Next::Cuts(turn) => turn,
        };
        let cut = cut_for_a_run(&root, &git, &turn, &mut unsaid, &mut splitting)?;
        let Some((base, done)) = cut else { continue };
        let candidate = git(&["rev-parse", "HEAD"])?;
        let log = folder(&root).join(format!("{candidate}.log"));
        let began = crate::state::now();
        let run = turn.run(&done.merged, began);
        if splitting.clear() {
            open_the_run(&root, began, &log);
        }
        say_it_runs(&candidate, &done.merged);
        let (ended, code) = gate(&checkout, &log);
        let gated_red = flaky::Red {
            checkout: &checkout,
            base: &base,
            candidate: &candidate,
            log: &log,
        };
        match ended {
            // A red that is main's or a flake's lands as a pass would, and
            // recuts as one (`excused`).
            Gated::Passed => {}
            Gated::Red if red_is_excused(&root, url, code, &gated_red, &mut flakes) => {}
            Gated::Red if turn.ahead.is_some() => {
                fall_ahead(&root, &candidate, &log, &run, &mut splitting);
                continue;
            }
            Gated::Red => {
                after_red(&root, &gated_red, &run, &git, &mut splitting);
                continue;
            }
            Gated::Unsent => {
                after_unsent(&root, &git, &candidate, &log, &run, &mut splitting);
                continue;
            }
        }
        splitting.taken();
        // Said before the first merge, so an outside merge can wait it out:
        // one between the train's merges left main untested on 25 November,
        // reverting all three of a run's. Each line until the one saying it
        // ends is the landing's, and a train stopped between leaves it
        // unended, so an outside merge waits on.
        say!("merge-net: the train lands {} on main", short(&candidate));
        // The run is held through the landing, whose recuts a change
        // merged alone would send back to run again, and ends with it.
        // No change merges beside it from before its first look at
        // main, and a run that can't be closed so lands nothing.
        let landing = landed_closed(&root, |closed| {
            let hub = GitHub { slug: slug.clone() };
            let (cut, merged) = (&turn.takes, &done.merged);
            land(
                closed,
                &checkout,
                &git,
                &hub,
                (&base, &candidate),
                cut,
                merged,
            )
        });
        after_landing(&root, landing, &run, &mut splitting);
        say!("merge-net: the landing of {} ends", short(&candidate));
    }
}

/// What `land` makes of the run of the train under `root`, closed
/// first to a change that would merge beside it. A run that can't be
/// closed lands nothing and is `Landing::Unclosed`, so its riders
/// fall: riding again would spend a gate to meet the same mark.
fn landed_closed(root: &Path, land: impl FnOnce(&beside::Closed) -> Landing) -> Landing {
    beside::landing(root, land).unwrap_or_else(Landing::Unclosed)
}

/// A turn of the ride: every rider it could cut (`known`), those of them
/// its run takes (`takes`), and the urgent rider riding ahead of a
/// search, when one does ([`Splitting::ahead`]).
struct Turn {
    known: Vec<Merging>,
    takes: Vec<Merging>,
    ahead: Option<String>,
}

impl Turn {
    /// This turn's run, begun at `began`, whose candidate merged
    /// `merged`. The ride and its tests both make a run here, so neither
    /// can pair what the run took with other than what its turn knew: a
    /// rider the run left behind falls named all the same.
    fn run<'a>(&'a self, merged: &'a [String], began: u64) -> Run<'a> {
        Run::of(&self.takes, merged, began).knowing(&self.known)
    }
}

/// The turn of the riders the train could cut, `known`, of those
/// `waiting`: the ones this run takes, as `splitting` narrows them.
fn this_run(
    root: &Path,
    waiting: &[Rider],
    known: Vec<Merging>,
    splitting: &mut Splitting,
) -> Turn {
    let mut mergings = known.clone();
    let boarding: Vec<String> = mergings
        .iter()
        .map(|merging| merging.head.clone())
        .collect();
    let ahead = splitting.ahead(&order::urgent_heads(root, waiting), &boarding);
    if let Some(head) = &ahead {
        mergings.retain(|merging| &merging.head == head);
    } else {
        mergings.retain(|merging| splitting.may_ride(&merging.head));
        mergings.truncate(splitting.take());
    }
    Turn {
        known,
        takes: mergings,
        ahead,
    }
}

/// Since when the train couldn't say on the remote that it runs, by
/// the clock `now`, and how it waits before it tries again: both
/// given, so a case steps the one and counts the other. And since
/// when it has `yielded` to the run another train says, time that
/// isn't counted as failing to say: read only where a failure is
/// counted, so one left from before a cut means nothing. And
/// whether it `waited` on such a run since its last cut, with what
/// it then asks `again` of each rider before the next.
struct Unsaid<'a> {
    since: Option<u64>,
    yielded: Option<u64>,
    waited: bool,
    now: &'a dyn Fn() -> u64,
    pause: &'a dyn Fn(Duration),
    again: &'a Again<'a>,
}

/// Why a rider no longer merges, asked again before a cut that
/// follows a yield.
type Again<'a> = dyn Fn(&Rider) -> Option<String> + 'a;

impl<'a> Unsaid<'a> {
    /// A train that has said each run so far.
    fn by(now: &'a dyn Fn() -> u64, pause: &'a dyn Fn(Duration)) -> Self {
        let (since, yielded) = (None, None);
        Self {
            since,
            yielded,
            waited: false,
            now,
            pause,
            again: &held_aboard,
        }
    }

    /// The same train, asking `again` of its riders in place of the
    /// rounds this machine keeps and GitHub.
    #[cfg(test)]
    fn asking(mut self, again: &'a Again<'a>) -> Self {
        self.again = again;
        self
    }

    /// For how long the train has failed to say that it runs, as it
    /// fails at `now`: the time since its first failure, less what it
    /// spent yielding since, which ends here.
    fn failing_for(&mut self, now: u64) -> u64 {
        let yielded = self.yielded.take().map_or(0, |at| now.saturating_sub(at));
        let since = self.since.map_or(now, |since| since + yielded);
        self.since = Some(since);
        now.saturating_sub(since)
    }
}

/// As `cut_on_main` for `turn`, where the cut gives the train under
/// `root` a run: None where it merged no rider, the ref put up for
/// it taken back (`unsays`), and where the train couldn't say on
/// the remote that it runs. It then pauses and tries
/// again, until that has lasted as long as candidates may go untaken
/// (`UNTAKEN_FOR`): a remote that refuses the ref for good would
/// otherwise keep its riders aboard for good, each told to push
/// nothing. Then every rider the turn knew falls with the reason,
/// those a search left out of this cut too, which tells each asker.
/// The right of way is given back and `splitting` starts afresh, as
/// after any run that ends with every rider fallen for a cause not
/// its own. The wait is counted afresh after that, and after each
/// cut. It is the time since the first failure, as the wait for a
/// builder is (`Splitting::untaken`): a hold between two tries
/// counts toward it. A train that yields to the run another says
/// failed at nothing: it pauses and reads again for as long as that
/// run is said, its riders aboard. A yield says nothing of whether
/// the remote takes this train's ref, so it doesn't end the wait
/// either: the count stops for the time yielded and goes on after,
/// and only a cut starts it afresh. The wait for a builder stops
/// with it (`Splitting::yields`), as a yield tries none. That cut asks of each rider
/// again first (`asked_again`), told of the yield by this train or
/// by what an earlier one kept of it.
fn cut_for_a_run(
    root: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    turn: &Turn,
    unsaid: &mut Unsaid,
    splitting: &mut Splitting,
) -> Result<Option<(String, Cut)>, String> {
    let now = (unsaid.now)();
    let again = (unsaid.waited || elsewhere::yielded(root)).then_some(unsaid.again);
    let why = match cut_on_main(root, git, &turn.takes, now, again)? {
        OnMain::Cut(base, done) => {
            unsaid.since = None;
            unsaid.waited = false;
            if done.merged.is_empty() {
                unsays(root, git);
                return Ok(None);
            }
            return Ok(Some((base, done)));
        }
        // The remote answered a listing, which says nothing of its
        // taking this train's ref: the count stops, and isn't
        // forgotten.
        OnMain::Yields(why) => {
            unsaid.yielded.get_or_insert(now);
            unsaid.waited = true;
            splitting.yields(now);
            say!("merge-net: the train cuts nothing, as {why}; it reads again after a pause");
            (unsaid.pause)(UNTAKEN_PAUSE);
            return Ok(None);
        }
        OnMain::Unsaid(why) => why,
    };
    if unsaid.failing_for(now) < UNTAKEN_FOR {
        say!(
            "merge-net: the train cuts nothing, as it couldn't say on the remote that it \
             runs ({why}); it tries again after a pause"
        );
        (unsaid.pause)(UNTAKEN_PAUSE);
        return Ok(None);
    }
    let why = format!(
        "the train couldn't say on the remote that it runs for {} minutes, the last time as \
         {why}, and it cuts no candidate another checkout can't hear of",
        UNTAKEN_FOR / 60
    );
    say!("merge-net: {why}, so its riders fall and it gives back the right of way");
    for rider in &turn.known {
        let _ = fall(root, &rider.head, &why, Fell::of(&turn.known));
    }
    // The ref a miss left up is taken back through the same git: a
    // remote that still refuses keeps it, said with its command.
    way_by(root, &Ended::Otherwise, git);
    elsewhere::yields_no_more(root);
    unsaid.since = None;
    *splitting = Splitting::default();
    Ok(None)
}

/// Why `rider` no longer merges, as `ready` asked before it
/// boarded: a critical finding nobody decided stands for it among
/// this machine's rounds, filed since, or which pull request it is
/// can't be learnt.
fn held_aboard(rider: &Rider) -> Option<String> {
    crate::earlier::critical::held_on(&rider.head, &rider.branch)
}

/// Those of `mergings` the train under `root` still cuts, once each
/// rider aboard is asked `again` what `ready` asked before it
/// boarded, where the train yielded to another's run since its last
/// cut: none where it didn't, and then every one is cut unasked. A
/// change held by a run said elsewhere boards at its first ask and
/// may wait hours of that run aboard. Told to ask again once the
/// ref was gone, it had gone through all of `ready` then, and a
/// critical finding filed meanwhile had held it. So one held falls,
/// told why: off the train it asks `ready` again, which judges it
/// whole. Every rider aboard is asked, those this cut leaves out
/// too, as each waited and no later cut asks. What the train kept
/// of the yield is forgotten here, as it cuts.
fn asked_again(root: &Path, mergings: &[Merging], again: Option<&Again>) -> Vec<Merging> {
    elsewhere::yields_no_more(root);
    let Some(again) = again else {
        return mergings.to_vec();
    };
    let mut held = Vec::new();
    for rider in riders(root) {
        let Some(why) = again(&rider) else {
            continue;
        };
        let why = format!(
            "its train waited on a run said in another checkout, and asked of again before \
             the cut it no longer merges: {why}"
        );
        let _ = fall(root, &rider.head, &why, Fell::of(mergings));
        held.push(rider.head);
    }
    let cut = mergings
        .iter()
        .filter(|merging| !held.contains(&merging.head));
    cut.cloned().collect()
}

/// Take back through `git` the ref the train under `root` put up
/// for a run that didn't follow its cut, or that ended with its
/// candidate untaken: it says a run to every other checkout that
/// this state folder knows nothing of. Not where the train holds
/// the right of way, given after a miss to keep main still for its
/// next run: the ref stays up with it, as it did after the miss.
fn unsays(root: &Path, git: &dyn Fn(&[&str]) -> Result<String, String>) {
    if right_of_way::holds(root, crate::state::now()).is_none() {
        unsays_a_wait(root, git);
    }
}

/// Take back through `git` the ref the train under `root` left up
/// for its next run, as it waits with no run: whatever right of way
/// it holds, since every other checkout's train reads the ref as a
/// run and yields to it, and its `ready` holds each lone merge. The
/// next cut says the run again. What couldn't be taken back is said,
/// and stays kept for the next ask.
fn unsays_a_wait(root: &Path, git: &dyn Fn(&[&str]) -> Result<String, String>) {
    if let Some(said) = elsewhere::take_back(root, git) {
        say!("merge-net: {said}");
    }
}

/// What cutting on main gave: main's head and the cut, or why the
/// train cut nothing, as another train says a run on the remote or
/// as it couldn't say there that it runs.
#[derive(Debug)]
enum OnMain {
    Cut(String, Cut),
    Yields(String),
    Unsaid(String),
}

/// Fetch main and cut a candidate of `mergings` on it, through `git`,
/// those that conflict falling. The run is said on the remote first,
/// as one begun `now`, for every other checkout (`elsewhere`), and a
/// train that can't say so cuts nothing.
fn cut_on_main(
    root: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    mergings: &[Merging],
    now: u64,
    again: Option<&Again>,
) -> Result<OnMain, String> {
    git(&["fetch", "--quiet", "origin", "main"])?;
    let base = git(&["rev-parse", "refs/remotes/origin/main"])?;
    match elsewhere::say(root, git, &base, now) {
        Ok(elsewhere::Said::Up(_)) => {}
        Ok(elsewhere::Said::Yields(why)) => return Ok(OnMain::Yields(why)),
        Err(why) => return Ok(OnMain::Unsaid(why)),
    }
    let mergings = &asked_again(root, mergings, again);
    let done = cut(git, &base, mergings)?;
    fall_conflicting(root, git, mergings, &done.conflicted, &base);
    Ok(OnMain::Cut(base, done))
}

/// After the candidate `candidate` of `run`'s merged riders, its words in
/// `log`, went to no builder: the run ends, and the train stays in its
/// ride rather than waiting for a ready, since a rider is told it needn't
/// ask again.
/// The ref that said the run is taken back through `git`, unless the
/// train holds the right of way.
fn after_unsent(
    root: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    candidate: &str,
    log: &Path,
    run: &Run,
    splitting: &mut Splitting,
) {
    right_of_way::run_ends(root);
    unsays(root, git);
    let now = crate::state::now();
    if unsent(root, candidate, log, run, splitting, now) {
        std::thread::sleep(UNTAKEN_PAUSE);
    }
}

/// The urgent rider `run` merged, who rode the candidate `candidate`
/// ahead of a search and failed it, its words in `log`, falls back to
/// running again alone. The search goes on as it stood, since its red says
/// nothing of the suspects, and the right of way ends as on every red.
fn fall_ahead(root: &Path, candidate: &str, log: &Path, run: &Run, splitting: &mut Splitting) {
    splitting.red_ahead();
    way(root, &Ended::Otherwise);
    say!(
        "merge-net: the candidate {}, an urgent rider ridden ahead of the train's search, \
         failed changed-checks, so it falls back to running again alone and the search \
         goes on",
        short(candidate)
    );
    for head in run.merged {
        let said = format!(
            "the candidate it rode ahead of the train's search, as an urgent rider, {}, \
             failed changed-checks; its words are in {}",
            short(candidate),
            log.display()
        );
        let _ = fall(root, head, &said, run.fell());
    }
}

/// Whether the gate's `red`, which ended with `code`, is main's or a
/// flake's, every part of it run, so it lands as a pass would.
fn red_is_excused(
    root: &Path,
    url: &str,
    code: Option<i32>,
    red: &flaky::Red<'_>,
    flakes: &mut flaky::Flakes,
) -> bool {
    gated::ran_whole(code) && flaky::excuses(root, url, red, flakes, &mut flaky::Lenders)
}

/// A run as its landing leaves it: the riders it could cut, the heads of
/// those its candidate merged, when it began, in seconds since the
/// epoch, and every rider its turn of the ride could cut (`known`), more
/// than it took where a search narrowed it or an urgent rider rode ahead.
struct Run<'a> {
    mergings: &'a [Merging],
    merged: &'a [String],
    began: u64,
    known: &'a [Merging],
}

impl<'a> Run<'a> {
    /// The run begun at `began` that cut `mergings` and merged `merged`,
    /// of a turn that could cut no more than those.
    const fn of(mergings: &'a [Merging], merged: &'a [String], began: u64) -> Self {
        Self {
            mergings,
            merged,
            began,
            known: mergings,
        }
    }

    /// The same run, of a turn that could cut `known`.
    const fn knowing(self, known: &'a [Merging]) -> Self {
        Self { known, ..self }
    }

    /// What the record keeps of a rider this run lets fall unmerged: its
    /// pull request and who opened it, as the turn knew them. A train
    /// that gives up sheds riders its last run left behind, which the
    /// turn had asked GitHub of all the same. Two kinds it sheds the
    /// turn knew nothing of, so their line names neither: a rider that
    /// boarded while the candidate was at its gate, and one GitHub
    /// didn't answer for, or whose head didn't fetch, as the turn began.
    const fn fell(&self) -> Fell<'a> {
        Fell::of(self.known)
    }
}

/// What a landing the train took back for `why` left of its merges: the
/// heads it reverted, each with its revert's pull request, those it left
/// on main, and the one GitHub couldn't say it merged, or left the
/// revert of open.
struct TakenBack<'a> {
    reverted: &'a [(String, u64)],
    kept: &'a [String],
    unsure: Option<&'a str>,
    why: &'a str,
}

/// Let fall each of `merged`, the riders of a landing the train took
/// `back`, each keeping what became of its merge beside what its run
/// knew of it (`fell`).
fn fall_taken_back(root: &Path, merged: &[String], fell: Fell, back: &TakenBack) {
    let why = back.why;
    let stands = format!(
        "its merge may stand on main though no gate ran that tree, as {why}; its pull \
         request says whether it merged"
    );
    let unsure = format!("{stands}, and a revert named here whether GitHub took it back");
    for head in merged {
        let (said, fell) =
            if let Some((_, revert)) = back.reverted.iter().find(|(at, _)| at == head) {
                let said = format!(
                    "the train reverted its merge, as {why}; its pull request reads merged, \
                 so it lands again only through a revert of #{revert}, GitHub's revert"
                );
                (said, fell.merged(Merged::Reverted))
            } else if back.unsure == Some(head.as_str()) {
                (unsure.clone(), fell.merged(Merged::Unknown))
            } else if back.kept.contains(head) {
                (stands.clone(), fell.merged(Merged::Stands))
            } else {
                let said = format!("the train stopped before merging it, as {why}");
                (said, fell)
            };
        let _ = fall(root, head, &said, fell);
    }
}

/// After `landing` the merged riders of `run`: those that landed alight
/// and are kept, the rest fall saying why, and the right of way and
/// `splitting` go on from there.
fn after_landing(root: &Path, landing: Landing, run: &Run, splitting: &mut Splitting) {
    let (merged, began) = (run.merged, run.began);
    let fell = run.fell();
    let falls = |why: &str| {
        for head in merged {
            let _ = fall(root, head, why, fell);
        }
    };
    match landing {
        Landing::Landed(landed) => {
            splitting.landed(merged);
            // Read before alighting, which takes each rider's file.
            let (rode, aboard) = (rode(root, run.mergings, merged), riders(root));
            for head in merged {
                alight(root, head);
            }
            keep_landed(root, &landed, merged, &rode, crate::state::now() - began);
            tell_landed(root, &aboard, merged, &landed);
            say!("merge-net: the train landed {} on main", short(&landed));
            let left = !riders(root).is_empty();
            way(root, &Ended::Landed { left });
            return;
        }
        Landing::Partly {
            landed,
            kept,
            refused,
            why,
        } => {
            // The riders landed alight, the refused one falls to run again
            // alone, and those after it stay aboard for the next run.
            // The refused rider leaves the front with those landed, so a
            // search for a red candidate looks past it too.
            let left: Vec<String> = kept.iter().chain([&refused]).cloned().collect();
            splitting.landed(&left);
            let (rode, aboard) = (rode(root, run.mergings, &kept), riders(root));
            for head in &kept {
                alight(root, head);
            }
            keep_landed(root, &landed, &kept, &rode, crate::state::now() - began);
            tell_landed(root, &aboard, &kept, &landed);
            let (before, stay) = match kept.len() {
                1 => ("the rider before it".to_owned(), "stays"),
                riders => (format!("the {riders} riders before it"), "stay"),
            };
            let said = format!(
                "{why}; {before} landed as {} and {stay}, and it leaves the train",
                short(&landed)
            );
            say!("merge-net: {said}");
            let _ = fall(root, &refused, &said, fell);
            let left = !riders(root).is_empty();
            way(root, &Ended::Landed { left });
            return;
        }
        Landing::Turned { refused, why } => {
            if splitting.turned(&refused) {
                falls(&format!(
                    "{why}, as it refused the train's first rider before, so every rider \
                     leaves the train"
                ));
                way(root, &Ended::Otherwise);
                *splitting = Splitting::default();
                return;
            }
            // Nothing merged, so only the refused rider falls, and those
            // after it stay aboard for the next run with the train's way
            // and search kept, as after a landing that leaves riders.
            let said = format!("{why}; the train merged nothing, and it leaves the train");
            say!("merge-net: {said}");
            let _ = fall(root, &refused, &said, fell);
            let left = !riders(root).is_empty();
            way(root, &Ended::Landed { left });
            return;
        }
        Landing::Moved => {
            way(root, &Ended::Moved);
            return;
        }
        Landing::Reverted {
            reverted,
            kept,
            unsure,
            why,
        } => {
            let back = TakenBack {
                reverted: &reverted,
                kept: &kept,
                unsure: unsure.as_deref(),
                why: &why,
            };
            fall_taken_back(root, merged, fell, &back);
        }
        Landing::Refused(why) => falls(&format!("the train couldn't reach main: {why}")),
        // Said in the train's log too, where whoever mends the state
        // folder looks: the riders are told on the mesh alone.
        Landing::Unclosed(why) => {
            say!("merge-net: the train {why}");
            falls(&format!("the train {why}"));
        }
    }
    way(root, &Ended::Otherwise);
    *splitting = Splitting::default();
}

/// After no builder took the candidate `candidate` of `run`'s merged
/// riders, its words in `log`, `now`: whether the train tries again, its
/// riders aboard, or the riders of that candidate fall back to running
/// again alone, as `splitting` says. Riders that boarded since rode none
/// of the untaken candidates, so they stay aboard and start afresh.
fn unsent(
    root: &Path,
    candidate: &str,
    log: &Path,
    run: &Run,
    splitting: &mut Splitting,
    now: u64,
) -> bool {
    if splitting.untaken(now) {
        say!(
            "merge-net: no builder took the candidate {}, its words in {}, so the train tries \
             again with its riders aboard",
            short(candidate),
            log.display()
        );
        return true;
    }
    let why = format!(
        "no builder or evaluator took the train's candidates for {} minutes, the last {}; \
         its words are in {}",
        UNTAKEN_FOR / 60,
        short(candidate),
        log.display()
    );
    say!("merge-net: {why}, so the riders of that candidate fall");
    for head in run.merged {
        let _ = fall(root, head, &why, run.fell());
    }
    false
}

/// What follows a candidate's red that's neither main's nor a flake's: the
/// run ends, and on its first red each of the riders that rode it (those
/// `run` merged) is built apart, and only when that names none is the train
/// halved or a lone rider dropped (`red`).
fn after_red(
    root: &Path,
    gated: &flaky::Red<'_>,
    run: &Run,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    splitting: &mut Splitting,
) {
    right_of_way::run_ends(root);
    splitting.taken();
    way(root, &Ended::Otherwise);
    let riding: Vec<Merging> = run
        .mergings
        .iter()
        .filter(|rider| run.merged.contains(&rider.head))
        .cloned()
        .collect();
    let listed = flaky::listed_at(gated.checkout, gated.base);
    let riders = apart::Riders {
        red: gated,
        riding: &riding,
        listed: &listed,
        until: std::time::Instant::now() + apart::MOST_TIME,
    };
    if !splitting.searching() && told_apart(root, &riders, run.fell(), git) {
        return;
    }
    red(root, gated.candidate, gated.log, run, splitting);
}

/// After the candidate of `riders` failed, under the net's state `root`:
/// whether building them apart, through `git` in the train's checkout,
/// told the riders that broke it, who fall keeping what their run knew
/// of them (`fell`), the rest boarding the next candidate whole.
fn told_apart(
    root: &Path,
    riders: &apart::Riders<'_>,
    fell: Fell,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> bool {
    let red = riders.red;
    let breaking = match apart::find(root, riders, git, &mut flaky::Lenders) {
        apart::Found::Breaking(breaking) => breaking,
        apart::Found::Unfound(why) => {
            say!(
                "merge-net: the candidate {}'s riders weren't told apart, as {why}, so the \
                 train halves them",
                short(red.candidate)
            );
            return false;
        }
    };
    say!(
        "merge-net: the candidate {} failed changed-checks, and {} of its {} riders failed \
         it built alone on {}, so they fall and the rest ride the next candidate",
        short(red.candidate),
        breaking.len(),
        riders.riding.len(),
        short(red.base)
    );
    fall_breaking(root, red, fell, &breaking);
    // Nothing landed, so a rider that fell alone before, or a refusal of
    // the front, still leaves the train one red from emptying; and no
    // search was under way, as building apart waits on none.
    true
}

/// Let fall each of `breaking`, riders of the `red` candidate that
/// failed it built alone, each with the log of its build and keeping
/// what its run knew of it (`fell`).
fn fall_breaking(root: &Path, red: &flaky::Red<'_>, fell: Fell, breaking: &[(String, PathBuf)]) {
    for (head, built) in breaking {
        let said = format!(
            "the train's candidate {} failed changed-checks, and this rider, built alone on \
             {}, failed it too; its words are in {}, and the candidate's in {}",
            short(red.candidate),
            short(red.base),
            built.display(),
            red.log.display()
        );
        let _ = fall(root, head, &said, fell);
    }
}

/// After the candidate `candidate` of `run`'s merged riders failed, its
/// words in `log`: the next takes fewer riders, or the rider that rode it
/// alone falls, or every rider does, as `splitting` says.
fn red(root: &Path, candidate: &str, log: &Path, run: &Run, splitting: &mut Splitting) {
    let merged = run.merged;
    let (falling, why) = match splitting.red(merged) {
        After::Falls => (merged.to_vec(), "the candidate it rode alone"),
        After::AllFall => (
            riders(root).into_iter().map(|rider| rider.head).collect(),
            "the train gave up, as the second rider in a row to ride a candidate alone \
             failed too, so its red is not one rider's; the last",
        ),
        After::Narrows => {
            say!(
                "merge-net: the candidate {} failed changed-checks, so the train takes its \
                 first {} of {} riders next",
                short(candidate),
                splitting.take(),
                merged.len()
            );
            return;
        }
    };
    say!(
        "merge-net: the candidate {} failed changed-checks, so {} of the train's riders fall \
         back to running again alone",
        short(candidate),
        falling.len()
    );
    for head in &falling {
        let said = format!(
            "{why}, {}, failed changed-checks; its words are in {}",
            short(candidate),
            log.display()
        );
        let _ = fall(root, head, &said, run.fell());
    }
}

/// Run the gate in `checkout`, its words going to `log`: how it ended.
fn gate(checkout: &Path, log: &Path) -> (Gated, Option<i32>) {
    let Ok(words) = fs::File::create(log) else {
        return (Gated::Red, None);
    };
    let Ok(errors) = words.try_clone() else {
        return (Gated::Red, None);
    };
    let ran = gate_in(checkout).stdout(words).stderr(errors).status();
    ran.map_or((Gated::Red, None), |status| {
        (gated(status.code(), &words_of(log)), status.code())
    })
}

/// The gate as the train runs it in `checkout`: the one a change runs by
/// hand, waiting for its turn where it runs (`rerun.rs`), and without the
/// agent a session's keys sit in, which a candidate's build never needs.
fn gate_in(checkout: &Path) -> Command {
    let mut gate = crate::rerun::gate();
    gate.current_dir(checkout).env_remove("SSH_AUTH_SOCK");
    gate
}

/// `owner/name` of the repository at `url`.
fn slug_of(url: &str) -> String {
    // An ssh origin names its host before a colon, git@github.com:owner/repo.
    let path = url.rsplit_once(':').map_or(url, |(_, path)| path);
    path.trim_end_matches('/')
        .trim_end_matches(".git")
        .rsplit('/')
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("/")
}

/// The bound a fetch is run under, as a call to GitHub is: git gives
/// one none, and a link that stalls would hold the train, between its
/// own merges where it fetches to judge what moved main. A push and a
/// listing of the remote's refs reach the same link, so each is run
/// under it too.
const FETCH_WITHIN: [&str; 4] = ["timeout", "-k", "5", "120"];

/// The bound git is run under for `arguments`: a fetch's, for each
/// word that reaches the remote, and none for one that reaches none,
/// or for a clone, which may take as long as the repository is large.
fn within(arguments: &[&str]) -> &'static [&'static str] {
    match arguments.first() {
        Some(&("fetch" | "push" | "ls-remote")) => &FETCH_WITHIN,
        _ => &[],
    }
}

/// What is said of a word of git's stopped at its bound, which a
/// reader holds a failure to: one stopped may have reached the
/// remote, where one git itself failed did not.
const STOPPED: &str = "gave no answer in time and was stopped";

/// What git says in `folder`, or why it failed.
fn run_git(folder: &Path, arguments: &[&str]) -> Result<String, String> {
    run_git_within(within(arguments), folder, arguments)
}

/// As `run_git`, git run under the bound `within`, the words of a
/// `timeout` or none: one stopped at its bound is said to have given
/// no answer, as it leaves no word of its own.
fn run_git_within(within: &[&str], folder: &Path, arguments: &[&str]) -> Result<String, String> {
    let bound_then_git = within.iter().chain(&["git"]);
    let mut words = bound_then_git.copied();
    let program = words.next().unwrap_or("git");
    let ran = Command::new(program)
        .args(words)
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .map_err(|error| format!("running {program}: {error}"))?;
    // `timeout` as the manager's asks read it, and 137, which one
    // that doesn't die of its own kill ends with.
    let cut_off = manager::cut_off(ran.status) || ran.status.code() == Some(137);
    let stopped = !within.is_empty() && cut_off;
    if ran.status.success() {
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    } else if stopped {
        Err(format!("git {}: {STOPPED}", arguments.join(" ")))
    } else {
        Err(format!(
            "git {}: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&ran.stderr).trim()
        ))
    }
}

mod right_of_way;

#[cfg(test)]
mod tests;
