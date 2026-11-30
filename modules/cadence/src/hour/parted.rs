//! What a core change and main have each changed since they parted, asked
//! of cadence's own clone of core, so the hour can tell a date waiting on
//! the change's merge that main has moved files beneath.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::measures::Measure;
use super::measures::at_risk::{REFUSALS, Shared, at_risk, drifted};
use super::moved::{MAIN, git};
use crate::tracking::Tracking;

/// Joel's dates at risk and the list's own, from the asks list `asks` at
/// `now`: every core change they wait on asked of cadence's clone `core`
/// at once, and a branch of the zone's gate's record under `state_home`,
/// its lines' age judged by the clock as it was read, since the hour may
/// have run for minutes before it. The changes are found first by a pass that reads none, of core or of
/// the zone, since which pieces wait doesn't hang on what a change
/// shares, and so no reason a branch is unread is said twice. The heads
/// of changes no longer asked of are let go after.
pub(super) fn dates_at_risk(state_home: &Path, core: &Path, asks: &str, now: i64) -> [Measure; 2] {
    let refusals = fs::read_to_string(state_home.join(REFUSALS)).ok();
    let read_at = crate::now_ms() / 1000;
    let of_world = |branch: &str| drifted(refusals.as_deref(), branch, read_at);
    let wanted = RefCell::new(BTreeSet::new());
    let wants = |number: u32| -> Shared {
        wanted.borrow_mut().insert(number);
        Ok(Vec::new())
    };
    let unasked = |_: &str| -> Shared { Ok(Vec::new()) };
    for which in [Tracking::His, Tracking::Derived] {
        // Only the changes it asks of are wanted from this pass.
        let _ = at_risk(asks, now, which, &wants, &unasked);
    }
    let asked = read_all(core, crate::CORE, &wanted.into_inner());
    let of_core = |number: u32| {
        asked
            .get(&number)
            .cloned()
            .unwrap_or_else(|| Err(format!("core change {number} wasn't asked with the rest")))
    };
    let measures = [Tracking::His, Tracking::Derived]
        .map(|which| at_risk(asks, now, which, &of_core, &of_world));
    let_go(core, &asked);
    measures
}

/// What each core change in `numbers` shares with main, asked of `clone`
/// from `origin` in one fetch of main and every head the host holds, as
/// one listing of their heads first finds them, since a fetch each, one
/// after another, started git anew every ten seconds or so and grew the
/// kernel's memory for the hour by 200 MB on 28 November. A head the host
/// lacks, as a change numbered wrong, is said unread, never failing the
/// fetch of the rest. With no clone, or where git can't list or fetch,
/// each is unread, saying why.
fn read_all(clone: &Path, origin: &str, numbers: &BTreeSet<u32>) -> BTreeMap<u32, Shared> {
    let all = |why: &str| {
        numbers
            .iter()
            .map(|&number| (number, Err(why.to_owned())))
            .collect()
    };
    if numbers.is_empty() {
        return BTreeMap::new();
    }
    if !clone.exists() {
        return all("cadence keeps no clone of core yet");
    }
    let heads: Vec<String> = numbers
        .iter()
        .map(|number| format!("refs/pull/{number}/head"))
        .collect();
    let mut listing = vec!["ls-remote", origin];
    listing.extend(heads.iter().map(String::as_str));
    let listed = match git(clone, "listing the changes' heads", &listing) {
        Ok(listed) => listed,
        Err(err) => return all(&err.to_string()),
    };
    let held: BTreeSet<u32> = listed
        .lines()
        .filter_map(|line| {
            let name = line.split('\t').nth(1)?;
            name.strip_prefix("refs/pull/")?
                .strip_suffix("/head")?
                .parse()
                .ok()
        })
        .filter(|number| numbers.contains(number))
        .collect();
    let fetched = if held.is_empty() {
        Ok(())
    } else {
        fetch(clone, origin, &held, true)
    };
    numbers
        .iter()
        .map(|&number| {
            let read = if held.contains(&number) {
                fetched.clone().and_then(|()| parted(clone, number))
            } else {
                Err(format!("the host holds no head for core change {number}"))
            };
            (number, read)
        })
        .collect()
}

/// Where cadence keeps the heads of the changes it reads.
const HEADS: &str = "refs/cadence/pull/";

/// Lets go of each change head in `clone` that this hour didn't ask of,
/// as `asked` holds those it did, so the clone keeps no head of a change
/// long merged or closed.
fn let_go(clone: &Path, asked: &BTreeMap<u32, Shared>) {
    if !clone.exists() {
        return;
    }
    let listing = ["for-each-ref", "--format=%(refname)", HEADS];
    let heads = match git(clone, "listing the heads kept", &listing) {
        Ok(heads) => heads,
        Err(err) => {
            let err = err.to_string().replace(char::is_control, "?");
            eprintln!("cadence: at risk: {err}");
            return;
        }
    };
    for head in heads.lines() {
        let number = head.strip_prefix(HEADS).and_then(|n| n.parse::<u32>().ok());
        if number.is_some_and(|number| asked.contains_key(&number)) {
            continue;
        }
        if let Err(err) = git(clone, "letting a head go", &["update-ref", "-d", head]) {
            let err = err.to_string().replace(char::is_control, "?");
            eprintln!("cadence: at risk: {err}");
        }
    }
}

/// Where main is once [`MAIN`] fetches it.
const MAIN_HERE: &str = "refs/remotes/cadence/main";

/// Fetches the heads of the core changes `numbers` into `clone` from
/// `origin`, and main with them when `with_main`, in one fetch. Each
/// change's head goes to a ref of cadence's own, apart from the tick's.
fn fetch(
    clone: &Path,
    origin: &str,
    numbers: &BTreeSet<u32>,
    with_main: bool,
) -> Result<(), String> {
    let wanted: Vec<String> = numbers
        .iter()
        .map(|number| format!("+refs/pull/{number}/head:{HEADS}{number}"))
        .collect();
    let mut fetch = vec!["fetch", "--quiet", "--no-write-fetch-head", origin];
    if with_main {
        fetch.push(MAIN);
    }
    fetch.extend(wanted.iter().map(String::as_str));
    git(clone, "fetching the change", &fetch)
        .map(drop)
        .map_err(|err| err.to_string())
}

/// The files core change `number`, its head as last fetched into `clone`,
/// touches that main as last fetched has also changed since the two
/// parted, sorted. A file renamed on either side counts under both its
/// names, so a rename beside an edit is still shared. Why git couldn't
/// say, where it couldn't.
fn parted(clone: &Path, number: u32) -> Shared {
    let head = format!("{HEADS}{number}");
    let parting = ["merge-base", MAIN_HERE, head.as_str()];
    let base = git(clone, "finding where it parted", &parting).map_err(|err| err.to_string())?;
    let changed = |to: &str| {
        let args = ["diff", "--name-only", "--no-renames", base.trim(), to];
        git(clone, "reading what changed", &args)
            .map(|out| out.lines().map(str::to_owned).collect::<BTreeSet<_>>())
            .map_err(|err| err.to_string())
    };
    let ours = changed(&head)?;
    let main = changed(MAIN_HERE)?;
    Ok(ours.intersection(&main).cloned().collect())
}

#[cfg(test)]
mod tests;
