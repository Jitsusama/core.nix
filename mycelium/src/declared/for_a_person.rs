//! What a machine says of itself for a person to read, which nothing
//! weighs: what an hour of work there costs and what it is called.
//! Each is read by itself, so one said in a shape this build doesn't
//! read is left out and spoils nothing else the machine declares, and
//! the log is told why, once for each way of it while the process
//! runs. The ways are this build's own words and six in all, so no
//! machine's word fills the log.

use serde::Deserialize;

use crate::offer::Costs;

/// The most characters a machine is called by.
pub const CALLED_LONGEST: usize = 64;

/// What `said` calls a machine, where it is a name a person can say:
/// text of one line, at most [`CALLED_LONGEST`] characters, some of it
/// no space, and none a character that isn't drawn
/// ([`super::escaped`]).
///
/// # Errors
///
/// When it is no such name, saying why in words that follow `since`.
pub fn called_read(said: &serde_json::Value) -> Result<String, &'static str> {
    let name = said.as_str().ok_or("it is no text")?;
    if name.trim().is_empty() || name.chars().count() > CALLED_LONGEST {
        return Err("it is empty or longer than 64 characters");
    }
    if name.chars().any(super::escaped) {
        return Err("it holds more than a line or a character that isn't drawn");
    }
    Ok(name.to_owned())
}

/// What `said` says an hour costs, where it is an offer's costs that
/// can be weighed ([`Costs::unsound`]).
///
/// # Errors
///
/// When it is none, saying why in words that follow `since`.
pub fn costs_read(said: &serde_json::Value) -> Result<Costs, &'static str> {
    let costs = Costs::deserialize(said)
        .map_err(|_| "it isn't `hourly` and `currency` alone, each as text")?;
    match costs.unsound() {
        Some(why) => Err(why),
        None => Ok(costs),
    }
}

/// What a machine is called as declared, or none where it says no
/// name ([`called_read`]), which spoils only the name and is told to
/// the log ([`told`]).
pub(super) fn called_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<String>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|said| called_read(&said).map_err(|why| told("called", why)).ok()))
}

/// What an hour costs as declared, or none where it says no costs
/// that can be weighed ([`costs_read`]), which spoils only the costs
/// and is told to the log ([`told`]).
pub(super) fn costs_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Costs>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|said| costs_read(&said).map_err(|why| told("costs", why)).ok()))
}

/// The ways told so far, as a process keeps them.
#[cfg(not(test))]
static TOLD: std::sync::Mutex<Vec<(&str, &str)>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
thread_local! {
    /// As a process's, kept by a test's thread for itself, as it keeps
    /// its lines, so no test spends what another counts on.
    static TOLD: std::cell::RefCell<Vec<(&'static str, &'static str)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether `field` left out for `why` was told before by this
/// process, kept as told from now.
fn told_before(field: &'static str, why: &'static str) -> bool {
    let kept = |told: &mut Vec<(&'static str, &'static str)>| {
        let before = told.contains(&(field, why));
        if !before {
            told.push((field, why));
        }
        before
    };
    #[cfg(not(test))]
    return kept(
        &mut TOLD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    #[cfg(test)]
    TOLD.with_borrow_mut(kept)
}

/// Tells the log that a machine's `field` is left out of what it
/// declares for `why`, the first time this process leaves it out so.
/// The line names no machine, since what reads one field can't see
/// whose it is.
fn told(field: &'static str, why: &'static str) {
    if !told_before(field, why) {
        said!(
            "a machine's `{field}` is left out of what it declares, and the rest still \
             read, since {why}"
        );
    }
}
