//! What a run that came back says of itself, held to what was asked.
//!
//! A run on another machine is counted only where it says the commit,
//! the check and the derivation the net asked for and evaluated itself,
//! a machine by a plain name, the one it was pinned to where it was
//! pinned, the exit its end names and the hash of the log as carried.
//! A run that says less is another run's, or one cut short, and is
//! made here.

use std::collections::BTreeMap;

use super::{Asked, plain, ran_where};

/// The machine a run was made on and its exit, by `ended`, the file
/// written at a run's end, and `said`, what the run wrote of itself,
/// where it is the run `asked` names, on the machine it was `pinned` to
/// where it was, and `hash` is its carried log's: else why it isn't
/// counted, pass or failure.
pub(super) fn agreed(
    ended: &str,
    said: &str,
    hash: Option<&str>,
    asked: &Asked,
    pinned: Option<&str>,
) -> Result<(String, i32), String> {
    let exit = ended
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("rc="))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|code| code.parse::<i32>().ok())
        .ok_or("its end names no exit")?;
    let told: BTreeMap<&str, &str> = said
        .lines()
        .filter_map(|line| line.split_once(' '))
        .collect();
    let of = |key: &str| told.get(key).copied().unwrap_or("").trim();
    for (key, ours) in [
        ("commit", asked.commit),
        ("check", asked.check),
        ("drv", asked.drv),
    ] {
        if of(key).is_empty() {
            return Err(format!("it names no {key}"));
        }
        if of(key) != ours {
            return Err(format!(
                "its {key} is {}, where the net's is {ours}",
                of(key)
            ));
        }
    }
    let machine = of("machine");
    if !plain(machine) {
        return Err("it names no machine by a plain name".to_owned());
    }
    if let Some(pinned) = pinned
        && !ran_where(machine, pinned)
    {
        return Err(format!(
            "it ran on {machine}, where it was pinned to {pinned}"
        ));
    }
    if of("code").parse::<i32>().ok() != Some(exit) {
        return Err(format!(
            "it says its exit was `{}`, where its end says {exit}",
            of("code")
        ));
    }
    if of("log").is_empty() || Some(of("log")) != hash {
        return Err(format!(
            "its log's hash is `{}`, where the log carried has {}",
            of("log"),
            hash.unwrap_or("none that reads")
        ));
    }
    Ok((machine.to_owned(), exit))
}

/// Why a failure that ended with `exit` on another machine isn't the
/// test's, where the plan counts a failure where it was made: none
/// where it may be. An exit no process ends with is none, and the two
/// a build ends with where no builder took it say the machine built
/// nothing: the watch reads those of a build made here as one to send
/// again, which a run that came back is not.
pub(super) fn not_the_tests(exit: i32) -> Option<String> {
    if !(1..=255).contains(&exit) {
        return Some(format!("its exit, {exit}, is none a test ends with"));
    }
    crate::watch::untaken(Some(exit)).then(|| {
        format!("its exit, {exit}, is what a build no builder took ends with, there as here")
    })
}

/// Why a run that ended with `exit` on another machine isn't counted,
/// where a failure counts only as made here.
pub(super) fn failed_there(exit: i32) -> String {
    format!("it failed there, with exit {exit}, and a failure counts only as made here")
}

/// The machine a pass was made on, where the run agrees with what was
/// asked as `agreed` has it: else why it isn't counted.
pub fn counted(
    ended: &str,
    said: &str,
    hash: Option<&str>,
    asked: &Asked,
    pinned: Option<&str>,
) -> Result<String, String> {
    match agreed(ended, said, hash, asked, pinned)? {
        (machine, 0) => Ok(machine),
        (_, exit) => Err(failed_there(exit)),
    }
}
