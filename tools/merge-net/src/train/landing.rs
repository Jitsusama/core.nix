//! Landing a passed candidate: its riders merged through the hub once
//! main is still its base, the train's last merge held to the candidate's
//! tree, and the merges reverted when it isn't, unless all that differs
//! is a change between them that stands apart from every rider.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use super::beside::Closed;
use super::hub::{Hub, Unreverted};
use super::{Merging, RECUTS, cut};
use crate::state::short;

/// How a passed candidate's landing went.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Landing {
    /// It landed as this commit, the train's last merge.
    Landed(String),
    /// What GitHub merged wasn't what the train tested, for `why`, so it
    /// reverted its merges, the newest first: each rider's head beside
    /// the pull request that reverted it, and, when a revert failed, the
    /// heads of the merges it couldn't revert, left on main. Where GitHub
    /// couldn't say whether it merged a rider the train reverts nothing:
    /// the merges made stay, and that rider's head is `unsure`, as its
    /// merge may never have been made. So is the head of a rider whose
    /// revert GitHub opened and left open, as that revert may merge yet.
    Reverted {
        reverted: Vec<(String, u64)>,
        kept: Vec<String>,
        unsure: Option<String>,
        why: String,
    },
    /// GitHub refused the rider at `refused`, for `why`, after merging the
    /// riders at `kept`, which stay landed as `landed`, the tree the
    /// candidate had after them, or that and a change apart from every
    /// rider between them; the riders after the refused one ride again.
    Partly {
        landed: String,
        kept: Vec<String>,
        refused: String,
        why: String,
    },
    /// GitHub refused the first rider, at `refused`, for `why`, so nothing
    /// merged; the riders after it ride again.
    Turned { refused: String, why: String },
    /// Main moved beside it, so its riders ride the next run.
    Moved,
    /// Main refused it for this reason, though main stood still.
    Refused(String),
    /// Its run couldn't be closed to a change that would merge beside
    /// it, for this reason, so main was asked nothing.
    Unclosed(String),
}

/// Land the passed `candidate`, cut on `base`, through `hub`'s merges of
/// its riders once main is still its base, cutting it again on a main
/// that moved while its pass still speaks for it, as many as `RECUTS`
/// times. Its run was closed first to a change that would merge
/// beside it, which `_closed` is the word of (`beside::landing`).
pub(super) fn land(
    _closed: &Closed,
    checkout: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    hub: &dyn Hub,
    (base, candidate): (&str, &str),
    mergings: &[Merging],
    merged: &[String],
) -> Landing {
    let riding: Vec<Merging> = mergings
        .iter()
        .filter(|merging| merged.contains(&merging.head))
        .cloned()
        .collect();
    let (mut going, mut base) = (candidate.to_owned(), base.to_owned());
    // Whose run speaks for a candidate cut again, said only once main
    // stands still under it, as main may move again before it lands.
    let mut spoke: Option<Speaker> = None;
    for _ in 0..RECUTS {
        let Some(main) = main_of(git) else {
            return Landing::Refused("origin's main couldn't be read".to_owned());
        };
        if main == base {
            if let Some(spoke) = &spoke {
                say!("merge-net: {}", cut_again_said(&base, &going, spoke));
            }
            return through(checkout, git, hub, (&base, &going), &riding);
        }
        let whole = cut(git, &main, &riding).is_ok_and(|again| again.merged.len() == merged.len());
        let Ok(head) = git(&["rev-parse", "HEAD"]) else {
            return Landing::Moved;
        };
        (going, base) = (head, main.clone());
        spoke = whole.then(|| spoken_for(checkout, &going, &main)).flatten();
        if spoke.is_none() {
            say!(
                "merge-net: main moved beside the train at {}, so it runs again",
                short(&main)
            );
            return Landing::Moved;
        }
    }
    say!("merge-net: {}", kept_moving_said());
    Landing::Moved
}

/// The earlier candidate whose run speaks for one cut again, and whether
/// that run was a red the train excused rather than a pass.
#[derive(Debug, PartialEq, Eq)]
struct Speaker {
    commit: String,
    excused: bool,
}

/// What the train says as it lands `going`, its candidate cut again on a
/// `main` that moved beside the run `spoke` names, with no run again. It
/// names the rule rather than what main moved: on 5 December #8216 landed
/// while the train ran #8211, the two changing different checks of one
/// checks.nix, which `ready` judges apart. The train cut again and
/// landed, and its log said nothing of it, so the landing read as one
/// over a main no run had seen.
fn cut_again_said(main: &str, going: &str, spoke: &Speaker) -> String {
    let run = if spoke.excused {
        "the excused red"
    } else {
        "the run"
    };
    format!(
        "main moved beside the train to {}, which ready judges apart from its riders' \
         changes, so {run} at {} speaks for {}, cut again on it, which the train lands with \
         no run again",
        short(main),
        short(&spoke.commit),
        short(going)
    )
}

/// What the train says when main moved at each of its `RECUTS` looks, a
/// run speaking for each cut, so nothing landed.
fn kept_moving_said() -> String {
    format!(
        "main moved beside the train at each of its {RECUTS} looks as it went to land, so it \
         runs again"
    )
}

/// Origin's main as it stands, fetched afresh, trying three times, as a
/// fetch beside another can't lock its ref.
fn main_of(git: &dyn Fn(&[&str]) -> Result<String, String>) -> Option<String> {
    (0..3).find_map(|_| {
        git(&["fetch", "--quiet", "origin", "main"]).ok()?;
        git(&["rev-parse", "refs/remotes/origin/main"]).ok()
    })
}

/// How long the train first waits on GitHub before asking again, doubled
/// at each ask; none in tests, whose stand-in answers at once.
const PAUSE: Duration = if cfg!(test) {
    Duration::ZERO
} else {
    Duration::from_secs(2)
};

/// How many times a merge GitHub refuses is asked, the pauses between
/// summing to half a minute: GitHub refuses a pull request while it works
/// out whether it can merge, which it does again after each of the
/// train's merges.
const MERGE_TRIES: usize = 5;

/// How many more times GitHub is asked whether a merge landed when one of
/// its answers stated no refusal, the pauses between summing to five
/// minutes. A server error, or a call that timed out or lost its link,
/// says nothing of the merge, which GitHub may finish after it: at 11:15
/// on 25 November it answered each of the train's merges of #6398 with an
/// HTTP 502, the train turned #6398 away after half a minute, and GitHub
/// read it merged at 11:19, so the 17 riders left aboard ran their checks
/// again.
const SETTLE_ASKS: usize = 20;

/// How long the train waits between those asks; none in tests.
const SETTLE_PAUSE: Duration = if cfg!(test) {
    Duration::ZERO
} else {
    Duration::from_secs(15)
};

/// How long the train goes on starting those asks: twenty reads that each
/// time out three times would otherwise hold the train for about two
/// hours. Six minutes leaves room for the five of pauses and the reads
/// between. A read started inside it still runs to its end, at most
/// three of `gh`'s two-minute calls and the pauses between, so the wait
/// as a whole ends within about twelve minutes.
const SETTLE_FOR: Duration = Duration::from_mins(6);

/// What `gh` adds to an answer in which GitHub refused the merge, as
/// `gh: Pull Request is still a draft (HTTP 405)`; any other failure,
/// a server error, a timeout or a lost link, states no refusal.
const STATED_REFUSAL: &str = "(HTTP 4";

/// The answers in the 400s that ask the train to slow down, a secondary
/// rate limit's 403 and a 429, and say nothing of the merge itself.
const SLOW_DOWN: [&str; 2] = ["(HTTP 403)", "(HTTP 429)"];

/// Whether `why`, a merge's failed answer, says GitHub refused it.
fn states_refusal(why: &str) -> bool {
    why.contains(STATED_REFUSAL) && !SLOW_DOWN.iter().any(|slow| why.contains(slow))
}

/// How a merge GitHub was asked for went.
enum Merge {
    /// It merged as this commit.
    Made(String),
    /// GitHub refused it, for this reason, and reads it unmerged.
    Refused(String),
    /// GitHub answered with an error and couldn't say after whether it
    /// merged, for this reason, so main may hold it.
    Unknown(String),
}

/// Merge `merging` through `hub`. A merge whose answer was lost may have
/// landed all the same, so each refusal is checked against whether GitHub
/// reads it merged, and asked again while it reads unmerged.
fn merge(hub: &dyn Hub, merging: &Merging) -> Merge {
    let mut pause = PAUSE;
    // The first answer that stated no refusal, which put the merge in
    // doubt and is what a wait on it quotes.
    let mut doubt: Option<String> = None;
    for tried in 1..=MERGE_TRIES {
        let why = match hub.merge(merging) {
            Ok(made) => return Merge::Made(made),
            Err(why) => why,
        };
        // GitHub may refuse a merge it is still finishing, so one answer
        // stating no refusal leaves the merge in doubt however the later
        // ones read.
        if doubt.is_none() && !states_refusal(&why) {
            doubt = Some(why.clone());
        }
        match (merged(hub, merging.number), &doubt) {
            (Ok(Some(made)), _) => return Merge::Made(made),
            (Ok(None) | Err(_), Some(doubt)) if tried == MERGE_TRIES => {
                return settled(hub, merging.number, doubt, why);
            }
            (Ok(None), None) if tried == MERGE_TRIES => return Merge::Refused(why),
            // A merge already in doubt is asked for again past a failed
            // read too, rather than stopping the whole train at once.
            (Ok(None), _) | (Err(_), Some(_)) => {}
            (Err(error), None) => {
                return Merge::Unknown(format!("{why}, and GitHub couldn't say after: {error}"));
            }
        }
        std::thread::sleep(pause);
        pause *= 2;
    }
    Merge::Refused("it was never asked".to_owned())
}

/// How a merge in doubt went, `why` the answer that put it there and
/// `last` GitHub's last: made once GitHub reads pull request `number`
/// merged, refused, saying both answers, when its last read of
/// `SETTLE_ASKS`, or the last within `SETTLE_FOR`, still says unmerged,
/// and unknown when that last read failed. A read failing between is
/// asked past, as one failed read says nothing, and an unknown merge
/// stops the whole train.
fn settled(hub: &dyn Hub, number: u64, why: &str, last: String) -> Merge {
    say!(
        "merge-net: an answer to #{number}'s merge stated no refusal, so the train asks \
         for about five minutes whether it landed; the answer: {}",
        one_line(why)
    );
    let until = Instant::now() + SETTLE_FOR;
    let mut read = Ok(None);
    for _ in 0..SETTLE_ASKS {
        std::thread::sleep(SETTLE_PAUSE);
        read = merged(hub, number);
        if let Ok(Some(made)) = read {
            say!(
                "merge-net: GitHub reads #{number} merged, as {}",
                short(&made)
            );
            return Merge::Made(made);
        }
        if Instant::now() >= until {
            break;
        }
    }
    if let Err(error) = read {
        say!(
            "merge-net: GitHub still couldn't say whether #{number} merged: {}",
            one_line(&error)
        );
        Merge::Unknown(format!("{why}, and GitHub couldn't say after: {error}"))
    } else {
        say!("merge-net: GitHub still reads #{number} unmerged, so it leaves the train");
        if last == why {
            Merge::Refused(last)
        } else {
            Merge::Refused(format!("{last}, after {why}"))
        }
    }
}

/// `text` as one line of at most 300 characters, for train.log: gh's
/// errors can run long and over several lines.
pub(super) fn one_line(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match joined.char_indices().nth(300) {
        Some((at, _)) => format!("{} ...", &joined[..at]),
        None => joined,
    }
}

/// Whether GitHub reads pull request `number` merged, asked three times
/// before its silence counts as not knowing.
fn merged(hub: &dyn Hub, number: u64) -> Result<Option<String>, String> {
    thrice(|| hub.merged(number))
}

/// What `ask` answers, asked up to three times while it fails, as one
/// failed call to GitHub says nothing of what it holds.
fn thrice<T>(ask: impl Fn() -> Result<T, String>) -> Result<T, String> {
    let mut asked = ask();
    for _ in 1..3 {
        if asked.is_ok() {
            break;
        }
        std::thread::sleep(PAUSE);
        asked = ask();
    }
    asked
}

/// Merge each of `riding` through `hub`, in the order `candidate` merged
/// them, then hold the tree GitHub gives the train's own last merge to the
/// candidate's. GitHub merges each on main as it is when asked, so one
/// that landed meanwhile, or a merge GitHub works out otherwise than git,
/// gives main a tree no gate ran; then each merge made is reverted, the
/// newest first, unless what landed meanwhile stands apart from every
/// rider (`apart`). A merge GitHub refuses stops it short, and the merges
/// before it stay, held to the tree the candidate had after them: each
/// passed its own checks, and on 19 November reverting two of them for a
/// draft behind them cost both their owners a revert of the revert. When
/// GitHub refuses the first, it alone leaves the train, which merged
/// nothing. A
/// change merged after the train's last merge leaves it landed, as that
/// merge's tree is still the one tested. A merge GitHub can't say it made
/// stops it at once, keeping every merge and saying so, as reverting
/// under one that stands would leave main a tree nobody wrote.
fn through(
    checkout: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    hub: &dyn Hub,
    (base, candidate): (&str, &str),
    riding: &[Merging],
) -> Landing {
    let mut made: Vec<(&Merging, String)> = Vec::new();
    let mut refused = None;
    for merging in riding {
        match merge(hub, merging) {
            Merge::Made(commit) => made.push((merging, commit)),
            Merge::Refused(why) => {
                refused = Some((
                    format!("GitHub refused #{}: {why}", merging.number),
                    merging,
                ));
                break;
            }
            Merge::Unknown(why) => {
                let why = format!("GitHub can't say whether #{} merged: {why}", merging.number);
                say!("merge-net: {why}, so the train reverted none of its merges");
                return Landing::Reverted {
                    reverted: Vec::new(),
                    kept: made.iter().map(|(at, _)| at.head.clone()).collect(),
                    unsure: Some(merging.head.clone()),
                    why,
                };
            }
        }
    }
    let Some((_, last)) = made.last() else {
        return match refused {
            Some((why, refusing)) => Landing::Turned {
                refused: refusing.head.clone(),
                why,
            },
            None => Landing::Refused("the train had no riders to merge".to_owned()),
        };
    };
    // The candidate as it stood after the riders made: just before its
    // merge of the first rider not made, or all of it when it holds none.
    let unmade: Vec<&str> = riding[made.len()..]
        .iter()
        .map(|merging| merging.head.as_str())
        .collect();
    let tested = before_any(git, base, candidate, &unmade)
        .and_then(|at| git(&["rev-parse", &format!("{at}^{{tree}}")]).map(|tree| (at, tree)));
    let landed_as_tested = |why: String| match (thrice(|| hub.tree(last)), &tested) {
        (Ok(merged), Ok((_, tree))) if merged == *tree => Ok(()),
        (Ok(_), Ok((at, _))) => {
            let unheld = format!(
                "{why}GitHub's merge {} doesn't hold the tree the train tested at {}",
                short(last),
                short(at)
            );
            match apart(checkout, git, (base, at), &made, riding) {
                Ok(moved) => {
                    say!(
                        "merge-net: {unheld}, as {moved}: the train's merges stand, and its \
                         run speaks for them as for a candidate cut again"
                    );
                    Ok(())
                }
                Err(not) => Err(format!("{unheld}, and {not}")),
            }
        }
        (Ok(_), Err(error)) => Err(format!(
            "{why}the train couldn't say which tree it tested: {error}"
        )),
        (Err(error), _) => Err(format!(
            "{why}GitHub couldn't say what its merge {} holds: {error}",
            short(last)
        )),
    };
    if let Some((why, refusing)) = refused {
        return match landed_as_tested(format!("{why}, and ")) {
            Ok(()) => Landing::Partly {
                landed: last.clone(),
                kept: made.iter().map(|(at, _)| at.head.clone()).collect(),
                refused: refusing.head.clone(),
                why,
            },
            Err(why) => reverted(hub, &made, why),
        };
    }
    match landed_as_tested(String::new()) {
        Ok(()) => Landing::Landed(last.clone()),
        Err(why) => reverted(hub, &made, why),
    }
}

/// Whether what moved main between the merges `made`, whose last
/// doesn't hold the tree tested at `tested`, stands apart from each of
/// `riding`, the riders of the run cut on `base`: what moved it, or
/// why the merges don't stand. A change `ready` judged apart from
/// every rider merges beside a run (`beside`), and one told so before
/// the landing began may merge between the train's own merges. The
/// train lands a candidate cut again on such a move with no run
/// again, so reverting its merges for one bought nothing and cost
/// each rider a revert of the revert. Main is fetched afresh to judge
/// it, in `checkout`, said first as main stands on a tree neither
/// kept nor reverted until it answers, and what can't be fetched
/// isn't judged apart. A fetch may answer short of the merge GitHub
/// just made, so it is asked again until the checkout holds that
/// merge, the judging hanging off it and not off main as fetched.
fn apart(
    checkout: &Path,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    (base, tested): (&str, &str),
    made: &[(&Merging, String)],
    riding: &[Merging],
) -> Result<String, String> {
    let merges: Vec<&str> = made.iter().map(|(_, merge)| merge.as_str()).collect();
    let riders: Vec<&str> = riding.iter().map(|rider| rider.head.as_str()).collect();
    let last = merges.last().ok_or("the train made no merge")?;
    say!(
        "merge-net: main moved between the train's merges, which stand unjudged while it \
         fetches main to judge what moved it"
    );
    for again in 0..3 {
        if again > 0 {
            std::thread::sleep(PAUSE);
        }
        main_of(git).ok_or("what moved main between its merges couldn't be fetched to judge")?;
        if git(&["cat-file", "-e", &format!("{last}^{{commit}}")]).is_ok() {
            return super::beside::moved_apart(checkout, (base, tested), &merges, &riders);
        }
    }
    Err(format!(
        "its last merge {} hadn't reached a fetch of main, so what moved main between its \
         merges couldn't be judged",
        short(last)
    ))
}

/// The candidate, cut on `base`, as it stood before it merged any of
/// `heads`: the first parent of its oldest merge of one, or `candidate`
/// itself when it merged none, found by each merge's second parent
/// rather than counted, since a rider whose head main already held left
/// no merge of its own. Only the commits the candidate added to `base`
/// are read, so a merge in main's own history is never taken for one.
fn before_any(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    base: &str,
    candidate: &str,
    heads: &[&str],
) -> Result<String, String> {
    let listed = git(&[
        "rev-list",
        "--first-parent",
        "--parents",
        &format!("{base}..{candidate}"),
    ])?;
    let first = listed.lines().rev().find_map(|line| {
        let mut commits = line.split(' ');
        let (_, before, merged) = (commits.next()?, commits.next()?, commits.next()?);
        heads.contains(&merged).then(|| before.to_owned())
    });
    Ok(first.unwrap_or_else(|| candidate.to_owned()))
}

/// Revert each of `made` through `hub`, the newest first, for `why`,
/// stopping at the first revert that fails, whose merge and those under it
/// stay on main, since reverting one under a merge left there would
/// leave main a tree nobody wrote. Those under it stand, untried; the
/// one whose revert failed stands too where no revert was opened, and
/// is `unsure` where one was and stays open, which GitHub may merge
/// after the train stops asking.
fn reverted(hub: &dyn Hub, made: &[(&Merging, String)], mut why: String) -> Landing {
    let mut reverted = Vec::new();
    let mut kept = Vec::new();
    let mut unsure = None;
    for (at, (merging, _)) in made.iter().enumerate().rev() {
        match hub.revert(merging) {
            Ok(number) => reverted.push((merging.head.clone(), number)),
            Err(error) => {
                let failed = error.why();
                why = format!("{why}, and reverting #{} failed: {failed}", merging.number);
                let open = matches!(error, Unreverted::Open(_));
                let standing = if open { at } else { at + 1 };
                kept = made[..standing]
                    .iter()
                    .map(|(merging, _)| merging.head.clone())
                    .collect();
                unsure = open.then(|| merging.head.clone());
                break;
            }
        }
    }
    say!(
        "merge-net: {why}, so the train reverted {} of its {} merges",
        reverted.len(),
        made.len()
    );
    Landing::Reverted {
        reverted,
        kept,
        unsure,
        why,
    }
}

/// The earlier candidate of the same changes whose pass speaks for
/// `candidate` on `main`, as `ready` takes one for a rebased change; none
/// where no pass does. A red the train excused as main's or a flake's
/// speaks as a pass would, from the record it kept beside `checkout`
/// (`excused`), and is told as one.
fn spoken_for(checkout: &Path, candidate: &str, main: &str) -> Option<Speaker> {
    // The excused records are found beside the checkout, so its path is made
    // whole before the process moves into it: a relative one, as a relative
    // `MERGE_NET_STATE` gives, would then name a folder inside it.
    let checkout = std::path::absolute(checkout).ok()?;
    let checkout = checkout.as_path();
    let here = std::env::current_dir().ok()?;
    std::env::set_current_dir(checkout).ok()?;
    let on_main = |base: &str| {
        Command::new("git")
            .args(["merge-base", "--is-ancestor", base, main])
            .status()
            .is_ok_and(|status| status.success())
    };
    let mut recent = super::excused::recent(checkout);
    recent.extend(crate::ready::recent_records());
    let from_an_excuse = RefCell::new(BTreeSet::new());
    let record = |commit: &str| {
        let excused = super::excused::record(checkout, commit);
        if excused.is_empty() {
            crate::ready::record(commit)
        } else {
            from_an_excuse.borrow_mut().insert(commit.to_owned());
            excused
        }
    };
    let judged = crate::earlier::judged_among(candidate, main, &on_main, &recent, &record);
    let _ = std::env::set_current_dir(here);
    let commit = judged.ok()?.before.speaker()?.to_owned();
    let excused = from_an_excuse.borrow().contains(&commit);
    Some(Speaker { commit, excused })
}

#[cfg(test)]
mod spoken_for_tests;
#[cfg(test)]
mod tests;
