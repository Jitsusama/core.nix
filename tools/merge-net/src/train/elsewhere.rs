//! A run of the train, said on the remote for every other checkout.
//!
//! The train's run and its right of way are marks in one state
//! folder (`right_of_way`), so they hold only a change asked of that
//! folder's merge-net. A `ready` asked in another checkout reads its
//! own folder: it finds no train, merges its change alone, and moves
//! main beside a run it never heard of, which costs that run a cut
//! again or the whole run.
//!
//! So a train says that it runs where every checkout can read it: a ref
//! on the remote, `refs/merge-net/runs/<when>-<eight hex digits>`,
//! put up before its candidate is cut and pointing at the main it is
//! cut from. The name says when, by the clock of the machine that
//! put it up as its cut was asked, tells two trains apart, and names
//! no machine. The push sends no object, as the remote holds main
//! already, and is never forced. A train that can't put its ref up
//! cuts nothing and tries again at its pace: a run nobody elsewhere
//! can hear of is the run this was written against.
//!
//! The ref follows the right of way out of a run. Where changes
//! merge alone again it is taken back. After a miss, and while
//! riders that boarded are still aboard, it stays up until the next
//! run's ref replaces it in one push, the new name and the old one's
//! removal together, so no gap opens between two runs. A ref no run
//! follows, as where the cut merged no rider or no builder took the
//! candidate, is taken back unless the train holds the right of way.
//! A way out asks one push. Where git itself failed that, the
//! remote has answered, so what is up is read and the names still
//! there are taken away with one more: a link that stalls just
//! after that answer still costs the way out each ask's bound, the
//! price of reading where the remote answers. Where it was stopped
//! at its bound the way out asks no more, as the next run waits on
//! it: the names stay kept, and the next run's push, or the next
//! ride's beginning, reads what is up and takes them away.
//! A ref left up for the next run comes down where the train waits
//! with no run: as its net is held, where a turn takes no rider, as
//! while each waits on GitHub, and while a fall can't be kept. Every
//! other train reads the ref as a run and yields to it, so a train
//! that only waits says none, whatever right of way it holds, and
//! says its run again at its next cut. That reverses what held
//! while nothing read a ref, when one stayed up through a hold.
//!
//! Each name is kept in `runs-up` in the train's folder before it is
//! pushed. A train that was killed leaves its ref up, and the next
//! ride there takes back every name kept. A push that failed may
//! still have been taken, its answer lost, so only a listing that
//! lacks a name lets it go: the one that follows the push where git
//! itself failed it, and a later one where it was stopped at its
//! bound, as that push may yet be taken. A `runs-up` that can't be
//! read is never written over: nothing is put up or taken back
//! until it reads.
//!
//! A train reads the refs too, before it cuts and again after its
//! own push. While another train's says a run it cuts nothing and
//! takes its own back; of two that went up at once the lesser name
//! runs, each reaching that answer with no word from the other. A
//! ref is held to its age, read from its name: as old as the longest
//! a run is taken to last (`LONGEST_RUN`) it says no run, so one
//! never taken back lets go, and one dated ahead of this machine's
//! clock says a run only within a few minutes (`AHEAD`), so a name
//! dated far ahead holds nothing. A train whose clock runs further
//! ahead than that goes unheard by the others. A train whose
//! second reading came before another's push, and whose name is
//! the greater, runs beside that one: two machines' clocks and a
//! slow push can still cross, which costs what two trains cost
//! before. A train that yields keeps its riders aboard and reads
//! again after a pause, for as long as another's run is said:
//! nothing here gives it a turn, so a train elsewhere that runs
//! without a break keeps this one waiting.
//!
//! A `ready` reads them as well, once the train of its own state
//! folder lets its change merge alone: while another train's ref
//! says a run the change is held, whatever it touches, as nothing
//! here knows that train's riders, and told the ref, its age and
//! how it lets go. It boards the train of its own state folder
//! instead, which reads the same ref and lands the change once it
//! is gone, so nobody has to watch a ref and ask again. Where it
//! can't board, as on no branch or with a manager that gave no
//! answer, it is told each step that ends its wait and still
//! doesn't merge alone. A listing that fails holds it too, and
//! boards it on no train, as that says nothing of a run.
//!
//! A change that boarded is told to push nothing, and may wait
//! hours of the other train's run aboard. So a train that yields
//! keeps which ref it yields to, in `yields-to` beside `runs-up`,
//! and a rider asked of again is told that ref, its age and how it
//! lets go while its name still says a run. The file goes once a
//! listing answers with no run of another's, as the riders fall,
//! and as a ride ends with nobody aboard. Each rider aboard as its
//! train yields is also owed an ask before a cut takes it (`owed`):
//! what `ready` asked before it boarded, a critical finding nobody
//! decided, and one held falls, told why: asked again once the ref
//! was gone, as before a held change boarded, it had gone through
//! all of `ready`, and off the train it does. A ref up
//! proves nothing of who put it there, nor that a train goes: a
//! train that was killed, or whose state folder was lost, leaves
//! one nothing takes back. So a reader holds a ref only to the age
//! its name gives, and a `ready` takes back a ref its own train
//! left up where no mark of a run stands and that train's unit is
//! heard not to go. A change told it merges beside the run of its
//! own train is still held by another's.

use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::BuildHasher;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::Offered;
use super::landing::one_line;
use super::manager::Manager;
use super::right_of_way::{self, Ended, LONGEST_RUN, Way};
use crate::state::short;

/// Git in the train's checkout: what it says, or why it failed.
type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

/// Where on the remote a train's run is said, a ref each.
pub(super) const RUNS: &str = "refs/merge-net/runs/";

/// The names the train of this state folder put up and hasn't taken
/// back, a line each.
fn kept_file(root: &Path) -> PathBuf {
    super::folder(root).join("runs-up")
}

/// When the run began that the ref `name` says, where it is a name a
/// train gives: any other is no run's. A name is read from a file
/// and from the remote's listing, and is given to git as a ref to
/// take away.
pub(super) fn began(name: &str) -> Option<u64> {
    let (began, salt) = name.strip_prefix(RUNS)?.split_once('-')?;
    let hex = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    let named = began.bytes().all(|byte| byte.is_ascii_digit()) && salt.len() == 8;
    (named && salt.bytes().all(hex))
        .then(|| began.parse().ok())
        .flatten()
}

/// The names kept for the train under `root`: none where there is
/// no file, as in a state folder whose train put no ref up.
///
/// # Errors
///
/// When the file is there and can't be read. Its names are the only
/// word of which refs are this train's to take back, so it is left
/// as it is for someone to mend, never taken as empty and written
/// over.
fn kept(root: &Path) -> Result<Vec<String>, String> {
    let file = kept_file(root);
    let said = match fs::read_to_string(&file) {
        Ok(said) => said,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(format!(
                "{}, which names the refs this train put up, couldn't be read ({error}), so \
                 the train puts none up and takes none back until it reads or is taken away",
                file.display()
            ));
        }
    };
    let names = said.lines().filter(|name| began(name).is_some());
    Ok(names.map(str::to_owned).collect())
}

/// Whether a push that failed as `why` says was stopped at its
/// bound. One so stopped may have reached the remote, and may be
/// taken after a listing that lacks it; one git itself failed is
/// taken or not by the time the listing after it answers.
pub(super) fn stopped(why: &str) -> bool {
    why.ends_with(super::STOPPED)
}

/// What git said as it failed, `why`, as it is said on to the log
/// and each asker: the command by its verb alone, as the train's
/// own line names the refs, then git's words as one line of at most
/// 300 characters, none of them one that steers a terminal. A
/// remote words its refusal as it likes. The bound is on git's
/// words alone: laid over the command too, a few kept names spent
/// it, and what git said fell off the end.
fn heard(why: &str) -> String {
    let (command, words) = why.split_once(": ").unwrap_or(("git", why));
    let verb: Vec<&str> = command.split(' ').take(2).collect();
    let words = one_line(words).replace(char::is_control, "");
    format!("{}: {words}", verb.join(" "))
}

/// What is said of a push that failed as `why` says while the remote
/// listed its refs: what git said (`heard`), then the train's words.
/// Where git itself failed it the link didn't stall, which one line
/// of the log then tells. That is said as what was seen, with what
/// it means where it repeats, a git that may not write there, the
/// one failure no pause mends, and where to look: a remote whose
/// writes fail for a while reads the same on one try.
fn refused(why: &str) -> String {
    let said = heard(why);
    if stopped(why) {
        return said;
    }
    format!(
        "{said}; the remote lists its refs, so this is no stalled link, and git failed the \
         push of a ref under {RUNS}: where that repeats, the train's git may not write there \
         and can never cut, so look at the git config its unit runs under and its leave to \
         write there"
    )
}

/// Keep `names` as those the train under `root` has up.
fn keep(root: &Path, names: &[String]) -> Result<(), String> {
    let lines: String = names.iter().flat_map(|name| [name, "\n"]).collect();
    crate::whole::write(&kept_file(root), &lines)
}

/// The runs' refs up on the remote, as `git` lists them.
fn up(git: Git) -> Result<Vec<String>, String> {
    let said = git(&["ls-remote", "origin", &format!("{RUNS}*")])?;
    let names = said.lines().filter_map(|line| line.split_once('\t'));
    Ok(names.map(|(_, name)| name.to_owned()).collect())
}

/// Push through `git`, in one push the remote takes whole or not at
/// all, the ref `puts` says and the removal of each of `takes`. With
/// neither git isn't asked: a push that names no ref pushes the
/// branch checked out.
fn push(git: Git, puts: Option<&str>, takes: &[String]) -> Result<(), String> {
    let takes = takes.iter().map(|name| format!(":{name}"));
    let refs: Vec<String> = puts.map(str::to_owned).into_iter().chain(takes).collect();
    if refs.is_empty() {
        return Ok(());
    }
    let words = ["push", "--quiet", "--atomic", "origin"];
    let words = words.into_iter().chain(refs.iter().map(String::as_str));
    git(&words.collect::<Vec<_>>()).map(drop)
}

/// How far ahead of this machine's clock a name may be dated and
/// still say a run. Two machines' clocks stand apart by seconds; a
/// name dated further ahead would say a run for longer than one
/// lasts, and one dated far ahead for good.
const AHEAD: u64 = 5 * 60;

/// The runs other trains say at `now`, among the refs `up` on
/// the remote: each with when it began, that isn't one of `own`, is
/// a name a train gives, and is dated neither as far back as a run
/// lasts nor further ahead than two clocks stand apart (`AHEAD`).
fn others<'a>(up: &'a [String], own: &[String], now: u64) -> Vec<(u64, &'a str)> {
    let named = up.iter().filter(|name| !own.contains(name));
    let runs = named.filter_map(|name| Some((began(name)?, name.as_str())));
    let young = |began: u64| began.saturating_sub(now) <= AHEAD && now < began + LONGEST_RUN;
    runs.filter(|(began, _)| young(*began)).collect()
}

/// What `other`, a run another train says, says at `now`: its ref,
/// and how long ago its name says it went up, or how far ahead of
/// this machine's clock it is dated.
fn says((began, other): (u64, &str), now: u64) -> String {
    let minutes = began.abs_diff(now) / 60;
    let when = if began > now {
        format!("dated {minutes} minutes ahead of this machine's clock")
    } else {
        format!("put up {minutes} minutes ago")
    };
    format!("{other} on the remote, {when}, says a merge train in another checkout runs")
}

/// What is said where the runs said couldn't be listed, as `why`
/// says: nothing then tells whether another train runs.
fn unread(why: &str) -> String {
    let why = heard(why);
    format!("whether another checkout's train runs couldn't be read from the remote: {why}")
}

/// How `other`, a run another train says, lets go, as said at `now`
/// to whoever waits on it. A ref up proves no run and no train, so
/// the wait is given its end, and what ends it sooner: the name
/// says a run only to its age, and a train that still runs replaces
/// it. The push that takes it away is said last and behind what
/// tells that its train is gone, as whoever is held acts on these
/// words, a session among them, and against a running train's ref
/// that push opens main beside its run. Every ref that holds was
/// put there by a train, so who put it there tells nothing. A
/// `ready` takes back only the names its state folder keeps, so a
/// train that lost that folder is sent to the push, checkout or no.
fn lets_go((began, other): (u64, &str), now: u64) -> String {
    let until = began.saturating_add(LONGEST_RUN);
    let left = until.saturating_sub(now).div_ceil(60);
    format!(
        "that name says so for at most {left} more minutes, and a train still running puts \
         up a younger one in its place. Only whoever knows that train was killed, or lost \
         its state folder, removes the ref sooner: a merge-net ready asked in that train's \
         checkout, its state folder still there, takes it back where its unit no longer \
         goes, and where its unit reads stopped and that checkout or its state folder is \
         gone, `git push origin :{other}` takes it away"
    )
}

/// Why the train under `root` cuts nothing beside `other`, the run
/// another train says at `now`, its own refs taken back
/// through `git`: a ref of its own left up would say a run that
/// isn't cut, and hold that train in turn.
fn yields(root: &Path, git: Git, other: (u64, &str), now: u64) -> String {
    let said = keeps_yield(root, other.1, waited_on(other, now));
    and_what_stays(root, git, said)
}

/// What is said at `now` of `other`, a run another train says, to
/// whoever waits on it: what its ref says, and how it lets go.
fn waited_on(other: (u64, &str), now: u64) -> String {
    format!("{}: {}", says(other, now), lets_go(other, now))
}

/// Where the train under `root` keeps which run it yields to, beside
/// the names it put up: that ref's name.
fn yields_file(root: &Path) -> PathBuf {
    super::folder(root).join("yields-to")
}

/// Keep for the riders of the train under `root` that it yields to
/// the run the ref `other` says, and give `said` with what couldn't
/// be kept. A rider is told to push nothing and asks `ready` again
/// while its train waits: from this file it is told what the train
/// waits on, which the train's log alone said.
fn keeps_yield(root: &Path, other: &str, said: String) -> String {
    match crate::whole::write(&yields_file(root), other) {
        Ok(()) => said,
        Err(why) => format!("{said}; and its riders aren't told so, which couldn't be kept: {why}"),
    }
}

/// Forget which run the train under `root` yielded to, as a listing
/// answers with no run of another's, as its riders fall, or as its
/// ride ends with nobody aboard: it waits on that run no more.
pub(super) fn yields_no_more(root: &Path) {
    let _ = fs::remove_file(yields_file(root));
}

/// What a rider of the train under `root` is told at `now` of the
/// run its train yields to: the ref, its age and how it lets go.
/// Nothing where it yields to none, and nothing once the name kept
/// says no run, as a file a killed train left does after a while.
pub(super) fn waits_on(root: &Path, now: u64) -> Option<String> {
    // No file is no yield kept. One that can't be read tells a rider
    // nothing here, where the words are its `ready`'s answer and not
    // an error's: the train's log says each yield.
    let kept = fs::read_to_string(yields_file(root)).ok()?;
    let up = [kept.trim().to_owned()];
    let other = others(&up, &[], now).into_iter().next()?;
    Some(waited_on(other, now))
}

/// `said`, and beside it what taking back the refs of the train
/// under `root` through `git` left up: a ref of its own left there
/// says a run that isn't cut, to every other train.
fn and_what_stays(root: &Path, git: Git, said: String) -> String {
    match take_back(root, git) {
        Some(left) => format!("{said}; and {left}"),
        None => said,
    }
}

/// What `ready` says of the change at `head`, which would merge
/// alone at `now`, while a train in another checkout says through
/// `git` that it runs: that the change doesn't, with the ref that
/// holds it, its age and how it lets go, and how boarding the train
/// of its own state folder ended (`board`, asked only then).
/// Nothing where none says so. A listing that fails holds the
/// change, as an unheard manager does, and boards it on no train.
/// A ref of the train under `root` holds nothing here; one it
/// left up is taken back where no mark of its run stands and its
/// unit is heard not to go (`goes`), which `tell` is told.
fn held_alone(
    root: &Path,
    head: &str,
    now: u64,
    git: Git,
    goes: impl FnOnce() -> Option<bool>,
    tell: &mut dyn FnMut(String),
    board: impl FnOnce() -> Option<Offered>,
) -> Option<String> {
    let head = short(head);
    let said = match up(git) {
        Ok(said) => said,
        Err(why) => {
            return Some(format!(
                "{}, so {head} doesn't merge alone, which would move main beside a run \
                 nothing here can hear of: ask merge-net ready again",
                unread(&why)
            ));
        }
    };
    // Unread, the file names no ref as this train's, so each ref up
    // holds as another's would, and none is taken back: the train
    // says why the file can't be read wherever it reads it itself.
    let own = kept(root).unwrap_or_default();
    left_up(root, now, git, (&said, &own), goes, tell);
    let other = others(&said, &own, now).into_iter().max()?;
    let lets_go = lets_go(other, now);
    Some(boarded(head, &says(other, now), &lets_go, board()))
}

/// What the change at `head` is told while `said` holds it, a run
/// another train says in a ref that lets go as `lets_go` says, by
/// how boarding the train of its own state folder `ended`, none
/// where it was asked on no branch. It rides that train, which reads the same ref and cuts
/// nothing while it is up, or it is told what kept it off and each
/// step that ends its wait: it never merges alone beside the run.
/// Each way it is told how the ref lets go, which is what it or
/// its train waits on.
fn boarded(head: &str, said: &str, lets_go: &str, ended: Option<Offered>) -> String {
    let lets_go = format!("The ref lets go by itself: {lets_go}");
    // The step that ends each wait, whatever kept the change off its
    // train: the one a fenced shell, a tree on no branch or a full
    // folder can take.
    let once_gone = "ask merge-net ready again once that ref is gone";
    match ended {
        Some(Offered::Rides(rides)) => format!(
            "{said}, so {head} rides this checkout's train rather than merge alone and \
             move main beside it, and that train cuts nothing while the ref is up: \
             {rides}. {lets_go}"
        ),
        Some(Offered::Unheard(unheard)) => format!(
            "{said}, and {}, so no train here could be asked of or started ({unheard}): \
             {head} neither merges alone, which would move main beside that run, nor \
             boards. Either ends its wait: {}, which boards it, or {once_gone}. {lets_go}",
            unheard.of_the_manager(),
            unheard.step()
        ),
        Some(Offered::Unwritten(unwritten)) => format!(
            "{said}, and a place on this checkout's train couldn't be written \
             ({unwritten}): {head} neither merges alone, which would move main beside \
             that run, nor boards. Either ends its wait: ask merge-net ready again once \
             that folder can be written, which boards it, or {once_gone}. {lets_go}"
        ),
        Some(Offered::Off) => format!(
            "{said}, so {head} doesn't merge alone and move main beside it, and this \
             checkout's train can't take it: {once_gone}. {lets_go}"
        ),
        None => format!(
            "{said}, so {head} doesn't merge alone and move main beside it. It would \
             board this checkout's train, but this was asked on no branch. Either ends \
             its wait: ask merge-net ready from a checkout on its pull request's branch, \
             which boards it, or {once_gone}. {lets_go}"
        ),
    }
}

/// Take back through `git` each ref of the train under `root`, the
/// names it keeps as `own`, that is still `up` with no train behind
/// it: no mark of a run or of the right of way stands at `now`, and
/// the train's unit is heard not to go (`goes`). Such a ref says a
/// run to every other checkout until its age lets go. What came of
/// it goes to `tell`. The file of names is left as it is, the
/// train's alone to write: its next ride takes the names from it.
fn left_up(
    root: &Path,
    now: u64,
    git: Git,
    (up, own): (&[String], &[String]),
    goes: impl FnOnce() -> Option<bool>,
    tell: &mut dyn FnMut(String),
) {
    let left: Vec<String> = own
        .iter()
        .filter(|name| up.contains(name))
        .cloned()
        .collect();
    let marked = right_of_way::holds(root, now).or(right_of_way::runs(root, now));
    if left.is_empty() || marked.is_some() || goes() != Some(false) {
        return;
    }
    let names = left.join(", ");
    tell(match push(git, None, &left) {
        Ok(()) => format!(
            "{names} is taken back from the remote: a train here that no longer goes left \
             it up, where it said a run to every other checkout"
        ),
        Err(why) => format!(
            "{names}, which a train here that no longer goes left on the remote, couldn't \
             be taken back ({}), so it says a run to every other checkout until its name \
             is {} hours old",
            heard(&why),
            LONGEST_RUN / 3600
        ),
    });
}

/// How the change at `head`, held by a run said elsewhere, boards
/// the train under `root` that `manager` reaches, from the branch
/// `branch` gives: none where it was asked on no branch. A change
/// that waits on a run of its own for the kit (`kit_held`) boards no
/// train, as `ready` boards none for it beside its own train
/// either, and is asked no more.
fn boarding(
    root: &Path,
    manager: &Manager,
    head: &str,
    kit_held: impl FnOnce() -> bool,
    branch: impl FnOnce() -> String,
) -> Option<Offered> {
    if kit_held() {
        return Some(Offered::Off);
    }
    let branch = branch();
    (!branch.is_empty()).then(|| super::offered(root, manager, head, &branch, false))
}

/// As `held_alone`, of the change at `head` asked of this state
/// folder now, through git in the checkout `ready` was asked in.
pub(super) fn holds_alone(head: &str) -> Option<String> {
    let root = crate::state::State::from_env().root;
    let manager = Manager::of_the_user();
    let git = |arguments: &[&str]| super::run_git(Path::new("."), arguments);
    let goes = || super::going::going_with(&root, &manager).ok();
    let mut tell = |line: String| {
        let _ = writeln!(io::stderr(), "merge-net: {line}");
    };
    let board = || {
        let kit_held = || crate::turn::kit_hold(head).is_some();
        // Asked on no branch, git names none.
        let branch =
            || crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
        boarding(&root, &manager, head, kit_held, branch)
    };
    held_alone(
        &root,
        head,
        crate::state::now(),
        &git,
        goes,
        &mut tell,
        board,
    )
}

/// What saying a run came to, where the remote answered.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Said {
    /// The run's ref is up, by this name.
    Up(String),
    /// Another train says a run, so this one cuts nothing: why.
    Yields(String),
}

/// Say on the remote, through `git`, that the train under `root`
/// runs from `now` on the main at `base`, where no other train says
/// it does (`put_up`). The runs said are read before the push and
/// again after it, where another's of a lesser name runs in this
/// one's place. Of several it yields to, the youngest is the one
/// named, as it lets go last.
///
/// # Errors
///
/// Why the train couldn't say so, for its log: nothing tells
/// whether another train runs, and its ref isn't up, or the reason
/// names the ref that couldn't be taken back.
pub(super) fn say(root: &Path, git: Git, base: &str, now: u64) -> Result<Said, String> {
    let read = || up(git).map_err(|why| unread(&why));
    let said = read()?;
    if let Some(other) = others(&said, &kept(root)?, now).into_iter().max() {
        return Ok(Said::Yields(yields(root, git, other, now)));
    }
    // No other train says a run, so the riders are told of none,
    // whatever becomes of this train's own ref: one the remote then
    // refuses left them told of a run whose ref was gone.
    yields_no_more(root);
    let name = put_up(root, git, base, now)?;
    // A listing that fails after the push leaves a ref that says a
    // run nothing cuts, so it comes back down: over a link that just
    // dropped the listing that push likely fails too, and is said.
    let said = read().map_err(|why| and_what_stays(root, git, why))?;
    let ours = (now, name.as_str());
    let lesser = others(&said, &kept(root)?, now)
        .into_iter()
        .filter(|other| *other < ours);
    Ok(match lesser.max() {
        Some(other) => Said::Yields(yields(root, git, other, now)),
        None => Said::Up(name),
    })
}

/// Put up through `git` the ref of the run the train under `root`
/// begins at `now` on the main at `base`: its name, every name kept
/// from before taken away in the same push.
///
/// # Errors
///
/// When the ref isn't up, said for the train's log.
pub(super) fn put_up(root: &Path, git: Git, base: &str, now: u64) -> Result<String, String> {
    let salt = RandomState::new().hash_one(now) & 0xffff_ffff;
    let name = format!("{RUNS}{now}-{salt:08x}");
    let before = kept(root)?;
    let with = |names: &[String]| -> Vec<String> { names.iter().chain([&name]).cloned().collect() };
    // Kept before it is pushed, so a train killed between the two
    // leaves a name the next ride here takes back.
    keep(root, &with(&before)).map_err(|why| format!("{name} couldn't be kept: {why}"))?;
    let puts = format!("{base}:{name}");
    let Err(why) = push(git, Some(&puts), &before) else {
        // A name that stays kept where this write fails is taken
        // away by the next push, which reads what is up once that
        // is refused.
        let _ = keep(root, &with(&[]));
        return Ok(name);
    };
    // A name already gone refuses the whole push, and a push stopped
    // at its bound may have been taken. So what is up is read: a ref
    // of this run's there is up, the names before it still there are
    // taken away with one more push, and those gone are forgotten.
    // Unread, nothing says a ref is absent, whatever failed the
    // push: the name stays kept with those before it, a name a try
    // until a listing answers and sheds them.
    let unread = |why: &str, unread: &str| {
        let (why, unread) = (heard(why), heard(unread));
        format!("{why}; nor could what is up be read: {unread}")
    };
    let seen = match up(git) {
        Ok(seen) => seen,
        Err(why_not) => return Err(unread(&why, &why_not)),
    };
    let mut held: Vec<String> = before
        .iter()
        .filter(|old| seen.contains(old))
        .cloned()
        .collect();
    // Whether the new name is, or may yet be, up.
    let (pushed, named) = if seen.contains(&name) {
        (Ok(()), true)
    } else if held.len() == before.len() {
        let may = stopped(&why);
        (Err(why), may)
    } else if let Err(again) = push(git, Some(&puts), &held) {
        // This push too may have been taken, its answer lost, so
        // what is up is read once more before its name is let go.
        let after = match up(git) {
            Ok(after) => after,
            Err(why_not) => {
                held.push(name);
                let _ = keep(root, &held);
                return Err(unread(&again, &why_not));
            }
        };
        held.retain(|old| after.contains(old));
        if after.contains(&name) {
            (Ok(()), true)
        } else {
            let may = stopped(&why) || stopped(&again);
            (Err(again), may)
        }
    } else {
        held.clear();
        (Ok(()), true)
    };
    if named {
        held.push(name.clone());
    }
    let _ = keep(root, &held);
    pushed.map(|()| name).map_err(|why| refused(&why))
}

/// Do to the ref of the train under `root`, through `git`, what a run
/// that `ended` so does to the right of way: taken back where changes
/// merge alone again, and left up for the next run's to replace
/// where the train holds it. What is said, for the train's log, of a
/// ref that couldn't be taken back.
pub(super) fn follow(root: &Path, ended: &Ended, git: Git) -> Option<String> {
    match right_of_way::after(ended) {
        Way::TakeBack => take_back(root, git),
        Way::Give | Way::Keep => None,
    }
}

/// Take back, through `git`, every ref the train under `root` has
/// up, on a way out of a run. A push stopped at its bound is all
/// that is asked: the next run waits on a way out of the last, and
/// so does a change that boards as a ride ends. What is said of
/// names it didn't take away, which stay kept: the next run's push
/// takes them away, or the next ride's beginning (`sweep`).
pub(super) fn take_back(root: &Path, git: Git) -> Option<String> {
    taken_back(root, git, false)
}

/// As `take_back` at a ride's beginning, the one place a kept name
/// is read with no run before it: what is up is read after a push
/// stopped at its bound too, and the names still there are taken
/// away with one more push. The rider whose boarding began the ride
/// waits on that, as it would on the fetch that follows, which a
/// link that stalls here would stall the same.
pub(super) fn sweep(root: &Path, git: Git) -> Option<String> {
    taken_back(root, git, true)
}

/// Take back, through `git`, every ref the train under `root` has
/// up. Where the push fails what is up is read, unless the push was
/// stopped at its bound and this isn't `thorough`: a push git itself
/// failed has had its answer, so the reading costs no bound, and a
/// remote that refuses the removal of a name it lacks would refuse
/// the same push each time it is asked. What is said of names it
/// couldn't take back, which stay kept. A name kept may never have
/// gone up, so it isn't said to stand there, and one that does says
/// a run only to the age its name gives.
fn taken_back(root: &Path, git: Git, thorough: bool) -> Option<String> {
    let names = match kept(root) {
        Ok(names) => names,
        Err(why) => return Some(why),
    };
    if names.is_empty() {
        return None;
    }
    let Err(why) = push(git, None, &names) else {
        let _ = keep(root, &[]);
        return None;
    };
    // One already gone refuses the whole push: those still up are
    // taken away with one more, and where what is up can't be read
    // every name stays kept.
    let still: Vec<String> = match (thorough || !stopped(&why)).then(|| up(git)) {
        Some(Ok(up)) => names
            .iter()
            .filter(|name| up.contains(name))
            .cloned()
            .collect(),
        Some(Err(_)) | None => names.clone(),
    };
    let left = if still.len() < names.len() && push(git, None, &still).is_ok() {
        Vec::new()
    } else {
        still
    };
    let _ = keep(root, &left);
    let first = left.first()?;
    let more = match left.len() - 1 {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    Some(format!(
        "the train couldn't take {first}{more} back from the remote ({}), so each name stays \
         kept for the next run or ride here to take back, and one left up says a run only \
         until its name is {} hours old: `git push origin :{first}` takes it away",
        heard(&why),
        right_of_way::LONGEST_RUN / 3600
    ))
}

#[cfg(test)]
mod tests;
