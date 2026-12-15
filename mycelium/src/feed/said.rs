//! What a receptor may say of the items it names: the changes and
//! events it may name, and who it may say wrote a change.

use std::collections::BTreeMap;
use std::io;

use super::{LONGEST_ADDRESS, LONGEST_EVENT, LONGEST_LOGIN, LONGEST_NAME, Named, Reason, refused};
use crate::receptor::Source;

/// What a receptor may not say of who wrote its changes, which
/// [`write_by`](super::write_by) refuses: a wrong ask, where its
/// other refusals are failures.
#[derive(Debug)]
struct Missaid(String);

impl std::fmt::Display for Missaid {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Missaid {}

pub(super) fn missaid(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, Missaid(why.into()))
}

/// Whether `error` is [`write_by`](super::write_by)'s refusal of
/// what its items said of who wrote them, so whoever said them asked
/// wrongly.
#[must_use]
pub fn is_missaid(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|inner| inner.downcast_ref::<Missaid>().is_some())
}

/// Whether `name` is one GitHub could give an owner or a repository:
/// letters, digits, `-`, `_` and `.`, and not only dots.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_NAME
        && name.chars().any(|each| each != '.')
        && name
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || matches!(each, '-' | '_' | '.'))
}

/// Whether `repo` is a repository as GitHub names one, `owner/name`,
/// each a name it could give.
pub(crate) fn is_repo(repo: &str) -> bool {
    repo.split_once('/')
        .is_some_and(|(owner, name)| is_name(owner) && is_name(name))
}

/// Whether `login` is one GitHub gives a person's account: letters
/// and digits, with single `-` between them and none first or last,
/// at most [`LONGEST_LOGIN`] characters. A login of any other shape,
/// as a bot's `name[bot]` or a managed account's `name_org`, isn't
/// one, so its receptor leaves it unsaid.
pub(crate) fn is_login(login: &str) -> bool {
    login.len() <= LONGEST_LOGIN
        && login
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|each| each.is_ascii_alphanumeric()))
}

/// Whether `address` is one a host of changes other than GitHub
/// gives a person: one `@`, and either side of it ASCII letters,
/// digits, `.`, `-`, `_` and `+`, a letter or digit first and last,
/// at most [`LONGEST_ADDRESS`] characters in all. A login holds no
/// `@` and an address always one, so neither is ever read as the
/// other, and a desk's authors need say no host.
pub(crate) fn is_address(address: &str) -> bool {
    let plain = |side: &str| {
        let side = side.as_bytes();
        let ends = |end: Option<&u8>| end.is_some_and(u8::is_ascii_alphanumeric);
        ends(side.first())
            && ends(side.last())
            && side
                .iter()
                .all(|each| each.is_ascii_alphanumeric() || b".-_+".contains(each))
    };
    address.len() <= LONGEST_ADDRESS
        && address
            .split_once('@')
            .is_some_and(|(name, host)| plain(name) && plain(host))
}

/// Whether an item of `source`'s file may hold `by` as who wrote its
/// change, as the file is read: GitHub's, which reads a change's
/// author from GitHub's own answer, only a login GitHub could give,
/// and the reviews receptor's, which reads another host's, only an
/// address. Holding none is any receptor's to do, and all that
/// another's may. What a say may hold is [`said_rightly`]'s to judge,
/// in words.
pub(crate) fn may_say_by(source: Source, by: Option<&str>) -> bool {
    by.is_none_or(|by| match source {
        Source::Github => is_login(by),
        Source::Reviews => is_address(by),
        _ => false,
    })
}

/// The fewest characters Google gives an event's own id.
const SHORTEST_EVENT: usize = 5;

/// Whether `event` is an id Google's calendar could give an event, at
/// most [`LONGEST_EVENT`] long: its own id in base32hex, lowercase `a`
/// to `v` and digits, after a `_` when Google made it for an outside
/// invitation, then any `_` parts a recurring event's instances and
/// splits add, each digits and `R`, `T` or `Z`, as `_R20261101T150000`
/// or `_20261118T150000Z`. So no spaced, capitalised or punctuated
/// title is an event, though a lowercase run-together one of those
/// letters could be; nothing is said of it but that it's an id.
fn is_event(event: &str) -> bool {
    let mut parts = event.strip_prefix('_').unwrap_or(event).split('_');
    let own = parts.next().unwrap_or_default();
    event.len() <= LONGEST_EVENT
        && own.len() >= SHORTEST_EVENT
        && own
            .bytes()
            .all(|each| matches!(each, b'a'..=b'v' | b'0'..=b'9'))
        && parts.all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|each| matches!(each, b'0'..=b'9' | b'R' | b'T' | b'Z'))
        })
}

/// Whether `source`'s receptor may name `named` for `reason`, the one
/// judgement of what an item may be, as it's written and as it's read:
/// GitHub's, Slack's or reviews' a change of a repository GitHub could
/// name, by a positive number, as a review asked, since a review is
/// asked in a Slack message as on GitHub, and on the hosts of changes
/// the reviews receptor reads as on GitHub, each naming a change by an
/// owner, a name and a number and never by an address; calls' a
/// calendar event, by an id a calendar could give, as a summary
/// written; any other, nothing.
pub(super) fn may_name(source: Source, named: &Named, reason: Reason) -> bool {
    match (source, named, reason) {
        (
            Source::Github | Source::Slack | Source::Reviews,
            Named::Change(repo, number),
            Reason::ReviewAsked,
        ) => *number > 0 && is_repo(repo),
        (Source::Calls, Named::Event(event), Reason::SummaryWritten) => is_event(event),
        _ => false,
    }
}

/// The event `said` names, for calls' receptor: refused when it isn't
/// an id a calendar could give, so no title or words reach a cell.
///
/// # Errors
///
/// When it isn't.
pub fn event_of(said: &str) -> io::Result<Named> {
    let named = Named::Event(said.to_owned());
    if may_name(Source::Calls, &named, Reason::SummaryWritten) {
        Ok(named)
    } else {
        Err(refused(format!(
            "an event of {} characters is no calendar event's id: base32hex, then _ parts of \
             digits, R, T and Z",
            said.chars().count()
        )))
    }
}

/// The change `said` names, as `owner/name#N`, as a repository and a
/// number, held to `owners`: refused when the repository isn't one of
/// theirs, isn't a name GitHub could give, or the number isn't a
/// positive whole one.
///
/// # Errors
///
/// When any of those holds.
pub fn change_of(said: &str, owners: &[String]) -> io::Result<Named> {
    let (repo, number) = said
        .split_once('#')
        .ok_or_else(|| refused(format!("{said:?} names no change, as owner/name#N")))?;
    let number: u64 = number
        .parse()
        .ok()
        .filter(|number| *number > 0)
        .ok_or_else(|| refused(format!("{said:?} has no positive number")))?;
    let (owner, name) = repo
        .split_once('/')
        .filter(|(owner, name)| is_name(owner) && is_name(name))
        .ok_or_else(|| refused(format!("{said:?} names no repository, as owner/name")))?;
    if !owners.iter().any(|each| each == owner) {
        return Err(refused(format!(
            "{owner:?} isn't among the owners this receptor reads"
        )));
    }
    Ok(Named::Change(format!("{owner}/{name}"), number))
}

/// The change `said` names, as [`change_of`] takes it, and what is
/// said to have written it where an `@` follows its number, as
/// `owner/name#N@LOGIN`, or `owner/name#N@ADDRESS`, split at the
/// number's `@` and no later one. The change is judged here, so what
/// is wrong with one is said of it whatever follows; what follows the
/// `@` is handed on as said, and [`write_by`](super::write_by)
/// judges it.
///
/// # Errors
///
/// When the change is refused.
pub fn change_by(said: &str, owners: &[String]) -> io::Result<(Named, Option<String>)> {
    let authored = said.split_once('#').and_then(|(repo, rest)| {
        let (number, login) = rest.split_once('@')?;
        Some((format!("{repo}#{number}"), login))
    });
    match authored {
        Some((change, login)) => {
            change_of(&change, owners).map(|named| (named, Some(login.to_owned())))
        }
        None => change_of(said, owners).map(|named| (named, None)),
    }
}

/// Refuses what `items` say of who wrote them where `source`'s
/// receptor may not say it: an author said by any receptor but
/// GitHub's and the reviews receptor's, GitHub's that is no login,
/// the reviews receptor's that is no address, and a change said
/// twice and not by one author. None says back what was said as an
/// author: what is neither is whatever its sayer passed, so its
/// refusal names the change and how long that was, and of two
/// authors which wrote the change can't be known.
pub(super) fn said_rightly(
    source: Source,
    items: &[(Named, Reason, Option<String>)],
) -> io::Result<()> {
    let mut said = BTreeMap::new();
    for (named, reason, by) in items {
        let by = by.as_deref();
        if let Some(author) = by {
            let shape = match source {
                Source::Github if is_login(author) => None,
                Source::Github => Some(format!(
                    "GitHub login: letters and digits, single dashes between them, at most \
                     {LONGEST_LOGIN}"
                )),
                Source::Reviews if is_address(author) => None,
                Source::Reviews => Some(format!(
                    "address: letters, digits, `.`, `-`, `_` and `+` either side of one `@`, \
                     a letter or digit at each end of both, at most {LONGEST_ADDRESS}"
                )),
                _ => {
                    return Err(missaid(format!(
                        "only GitHub's receptor and the reviews receptor say who wrote a \
                         change, never the {} receptor",
                        source.name()
                    )));
                }
            };
            if let Some(shape) = shape {
                return Err(missaid(format!(
                    "{}: the author said of it, {} characters, is no {shape}",
                    named.claim(),
                    author.chars().count()
                )));
            }
        }
        if said
            .insert((named, *reason), by)
            .is_some_and(|before| before != by)
        {
            return Err(missaid(format!(
                "{} is said twice, and not by one author",
                named.claim()
            )));
        }
    }
    Ok(())
}
