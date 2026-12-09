//! Feeding: a receptor saying one change, or one call, to the one cell
//! whose quest claims it, rather than a count to everyone on its network.
//!
//! A receptor keeps what it read beside its counts, in a file of
//! their own, `<state>/receptors/<source>.items.json`, written whole and
//! renamed into place, its owner's alone, and never served or carried
//! across a link: what reaches a cell of an item is the words this node
//! makes of it, and only for the cell that claims it. The reviews
//! receptor's file is kept for a reader on its own machine as well,
//! which reads the file itself. An item points at
//! one thing and says why it is there, a word from a short list:
//! GitHub's, Slack's and reviews' at a change, by its repository, as
//! `owner/name`, and its number, and calls' at the calendar event a call
//! was held for, by the event's id. Never a title, a body, a branch, a comment or a quote,
//! and no person but the one a change may keep: the login GitHub gave
//! as its author's, or the address another host did where the reviews
//! receptor said it, for the node alone, which no cell is told.
//!
//! A quest claims a change by its README's `github-pr` alias,
//! `owner/name#N`, and a call by its `calendar-event` alias, the event's
//! id, each matched whole and never by a prefix. The cells fed are
//! the sessions that quest's README lists as active, running on this
//! machine and not ended: a session's own word that it works on a quest
//! is not enough, so no session can draw another quest's changes to
//! itself. Each cell is fed an item once, for as long as the item stands.
//! An item goes from the file once its change closes or its reason no
//! longer holds, and never stays past [`KEPT_FOR_DAYS`].
//!
//! A change no live cell here claims reaches a desk, where the person's
//! table names one for its author ([`Feeder::feed_desks`]): a live cell
//! of the desk's quest, or one parked here that its node can wake,
//! listed by its README, once while the change stands, told in fixed
//! words which quest claims it where one does and lists no live cell
//! here. Of one source's feedings its turn is started at most once in
//! ten minutes, and what is read between is held for the next start.
//! What a node fed its desks it keeps beside the items, in
//! `<state>/receptors/<source>.desked` ([`keep_desks`]), for the node
//! started after it, which so feeds a desk only what is new.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use rustix::fd::AsFd;
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::receptor::Source;
use crate::stimuli::{Desk, QUIET_FOR};

/// The kind of a feeding's records in the daemon interface.
pub const KIND: &str = "fed";

/// How long a feeding is served after it was said, in seconds, so the
/// map draws the line while it is fresh and lets it fade.
pub const SHOWN_FOR: i64 = 600;

/// The longest an item is kept, in days, whatever its receptor says.
pub const KEPT_FOR_DAYS: i64 = 30;

/// The most items a file may hold: more than any person is asked at once.
const MOST_ITEMS: usize = 200;

/// The most an items file may hold, in bytes: [`MOST_ITEMS`] changes
/// of some 150 bytes each, its author's login counted, or as many
/// events of ids up to about 250 characters. As many changes of the
/// longest names GitHub gives, some 350 bytes each, would pass it, as
/// would as many each by an address near its longest, and a writer
/// refuses a file past it.
const LARGEST_FILE: u64 = 64 * 1024;

/// The longest name GitHub gives an owner or a repository.
const LONGEST_NAME: usize = 100;

/// The longest login GitHub gives an account.
const LONGEST_LOGIN: usize = 39;

/// The most characters an address holds, as a mailbox's may.
const LONGEST_ADDRESS: usize = 254;

/// The longest id an event may have: Google's run to about a hundred
/// characters with a recurring event's instance suffix, so this is room
/// to spare and still a bound.
const LONGEST_EVENT: usize = 1024;

/// Why a change is among a receptor's items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// Its person's review is asked.
    ReviewAsked,
    /// A summary is written of its person's call.
    SummaryWritten,
}

impl Reason {
    /// The kind of signal it makes, in a word, as a feeding's record says.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            Self::ReviewAsked => "review",
            Self::SummaryWritten => "summary",
        }
    }
}

/// What an item points at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Named {
    /// A change, by its repository, as `owner/name`, and its number.
    Change(String, u64),
    /// A calendar event, by its id.
    Event(String),
}

impl Named {
    /// It as a quest's alias names it: a change as `owner/name#N`, an
    /// event as its id.
    #[must_use]
    pub fn claim(&self) -> String {
        match self {
            Self::Change(repo, number) => format!("{repo}#{number}"),
            Self::Event(event) => event.clone(),
        }
    }
}

/// One thing a receptor read, in the fields that point at it, why it is
/// there, and when it was first read: a change or an event, each
/// refusing any field but its own, and sharing none that points, so a
/// file's item reads as one of them or neither.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Item {
    /// A change, named as GitHub names one.
    Change(Change),
    /// A calendar event a call was held for.
    Event(Event),
}

/// A change an item points at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    /// Its repository, as `owner/name`.
    pub repo: String,
    /// Its number in that repository.
    pub number: u64,
    /// Why it is here.
    pub reason: Reason,
    /// When it was first read, so it is let go after
    /// [`KEPT_FOR_DAYS`].
    pub since: Timestamp,
    /// Its author, where its receptor said the one its host's own
    /// answer gave: a login from GitHub's, an address from the reviews
    /// receptor's. Kept for the node alone, never served and never
    /// said to a cell, and no proof of who wrote the change, since
    /// whoever writes the file writes it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "said_login"
    )]
    pub by: Option<String>,
}

/// The author a change's `by` holds: a string alone, so a `by` that
/// says nothing, as `null`, is no item any receptor wrote, where an
/// item that leaves `by` out names no author.
fn said_login<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    String::deserialize(from).map(Some)
}

/// A calendar event an item points at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// Its id, as its calendar gives it.
    pub event: String,
    /// Why it is here.
    pub reason: Reason,
    /// When it was first read, so it is let go after
    /// [`KEPT_FOR_DAYS`].
    pub since: Timestamp,
}

impl Item {
    /// The item pointing at `named` for `reason`, first read at `since`.
    #[must_use]
    pub fn new(named: Named, reason: Reason, since: Timestamp) -> Self {
        match named {
            Named::Change(repo, number) => Self::Change(Change {
                repo,
                number,
                reason,
                since,
                by: None,
            }),
            Named::Event(event) => Self::Event(Event {
                event,
                reason,
                since,
            }),
        }
    }

    /// What it points at.
    #[must_use]
    pub fn named(&self) -> Named {
        match self {
            Self::Change(change) => Named::Change(change.repo.clone(), change.number),
            Self::Event(event) => Named::Event(event.event.clone()),
        }
    }

    /// Why it is here.
    #[must_use]
    pub fn reason(&self) -> Reason {
        match self {
            Self::Change(change) => change.reason,
            Self::Event(event) => event.reason,
        }
    }

    /// When it was first read.
    #[must_use]
    pub fn since(&self) -> Timestamp {
        match self {
            Self::Change(change) => change.since,
            Self::Event(event) => event.since,
        }
    }

    /// The author its receptor said wrote it, where it said one: a
    /// change's alone, since an event has no author.
    #[must_use]
    pub fn by(&self) -> Option<&str> {
        match self {
            Self::Change(change) => change.by.as_deref(),
            Self::Event(_) => None,
        }
    }

    /// It, kept with `author` as what its receptor said wrote it; an
    /// event keeps none.
    fn said_by(self, author: Option<String>) -> Self {
        match self {
            Self::Change(change) => Self::Change(Change {
                by: author,
                ..change
            }),
            Self::Event(_) => self,
        }
    }

    /// What it points at, as a quest's alias names it.
    #[must_use]
    pub fn claim(&self) -> String {
        self.named().claim()
    }

    /// What its cell is told, made of its fields alone.
    #[must_use]
    pub fn words(&self, source: Source) -> String {
        let claim = self.claim();
        match self.reason() {
            Reason::ReviewAsked => {
                format!(
                    "{}: your person's review is asked on {claim}",
                    source.name()
                )
            }
            Reason::SummaryWritten => format!(
                "{}: a summary is written of your person's call for calendar event {claim}",
                source.name()
            ),
        }
    }
}

/// An items file as written: whose they are, and the items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    source: Source,
    realm: String,
    items: Vec<Item>,
}

/// How an items file's name ends, after its source's name.
pub const ITEMS: &str = ".items.json";

/// The items file of `source`'s receptor in the receptors' `folder`.
#[must_use]
pub fn file(folder: &Path, source: Source) -> PathBuf {
    folder.join(format!("{}{ITEMS}", source.name()))
}

fn refused(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why.into())
}

/// What a receptor may not say of who wrote its changes, which
/// [`write_by`] refuses: a wrong ask, where its other refusals are
/// failures.
#[derive(Debug)]
struct Missaid(String);

impl std::fmt::Display for Missaid {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Missaid {}

fn missaid(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, Missaid(why.into()))
}

/// Whether `error` is [`write_by`]'s refusal of what its items said of
/// who wrote them, so whoever said them asked wrongly.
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
fn may_name(source: Source, named: &Named, reason: Reason) -> bool {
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
/// `@` is handed on as said, and [`write_by`] judges it.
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
fn said_rightly(source: Source, items: &[(Named, Reason, Option<String>)]) -> io::Result<()> {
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

/// Whether `item` is still to be kept at `now`: first read less than
/// [`KEPT_FOR_DAYS`] of whole days before it, and not after it, since a
/// time ahead of the clock would otherwise keep it for good.
fn fresh(item: &Item, now: Timestamp) -> bool {
    let age = now.as_second() - item.since().as_second();
    (0..KEPT_FOR_DAYS * SECONDS_A_DAY).contains(&age)
}

/// The seconds in a whole day, as a timestamp counts them.
const SECONDS_A_DAY: i64 = 86_400;

/// The receptors' `folder` opened as itself, never through a link,
/// where it holds `name`: none where the folder or the name is
/// missing, so nothing was ever kept there.
///
/// # Errors
///
/// When the folder is there and can't be opened.
fn opened_with(
    folder: &Path,
    name: &str,
) -> Result<Option<rustix::fd::OwnedFd>, rustix::io::Errno> {
    let opened = match rustix::fs::open(
        folder,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(opened) => opened,
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(error),
    };
    let missing = matches!(
        rustix::fs::statat(&opened, name, AtFlags::SYMLINK_NOFOLLOW),
        Err(rustix::io::Errno::NOENT)
    );
    Ok((!missing).then_some(opened))
}

/// What `folder` holds for `source` of `realm`, opened never through a
/// link and without waiting on a writer, or none where it's another
/// realm's, malformed, too large, or holds an item no receptor could
/// have written.
fn read_at(opened: impl AsFd, source: Source, realm: &str) -> Option<Vec<Item>> {
    let name = format!("{}{ITEMS}", source.name());
    let text = whole(&opened, &name, LARGEST_FILE)?;
    let written: Written = serde_json::from_slice(&text).ok()?;
    let sound = written.source == source
        && written.realm == realm
        && written.items.len() <= MOST_ITEMS
        && written.items.iter().all(|item| {
            may_name(source, &item.named(), item.reason()) && may_say_by(source, item.by())
        });
    sound.then_some(written.items)
}

/// The bytes of the file `name` in the folder `opened`, read never
/// through a link and without waiting on a writer, or none where it
/// is no regular file or holds more than `largest`.
fn whole(opened: impl AsFd, name: &str, largest: u64) -> Option<Vec<u8>> {
    let stat = rustix::fs::statat(&opened, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return None;
    }
    let file = fs::File::from(
        rustix::fs::openat(
            &opened,
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok()?,
    );
    if !file.metadata().ok()?.file_type().is_file() {
        return None;
    }
    let mut text = Vec::new();
    file.take(largest + 1).read_to_end(&mut text).ok()?;
    (u64::try_from(text.len()).ok()? <= largest).then_some(text)
}

/// The items of `source`'s receptor of `realm` in the receptors'
/// `folder` still kept at `now`: none where the file or its folder is
/// missing, since a receptor that never named an item has none, and
/// `None` where either is there but unsound, since what it holds can't
/// be known, and its feeding should stand as it was rather than start
/// over.
#[must_use]
pub fn read(folder: &Path, source: Source, realm: &str, now: Timestamp) -> Option<Vec<Item>> {
    let name = format!("{}{ITEMS}", source.name());
    let Some(opened) = opened_with(folder, &name).ok()? else {
        return Some(Vec::new());
    };
    let items = read_at(&opened, source, realm)?;
    Some(items.into_iter().filter(|item| fresh(item, now)).collect())
}

/// `items` written whole for `source`'s receptor of `realm` in the
/// receptors' `folder` as it reads them at `now`, over what it said
/// before: an item kept keeps when it was first read, one no longer said
/// is gone, and one first read more than [`KEPT_FOR_DAYS`] ago isn't
/// kept.
///
/// # Errors
///
/// When there are more than [`MOST_ITEMS`], one is an item `source`
/// may not name, or the file can't be written.
pub fn write(
    folder: &Path,
    source: Source,
    realm: &str,
    items: &[(Named, Reason)],
    now: Timestamp,
) -> io::Result<PathBuf> {
    let items: Vec<_> = items
        .iter()
        .map(|(named, reason)| (named.clone(), *reason, None))
        .collect();
    write_by(folder, source, realm, &items, now)
}

/// As [`write`], each change kept with the author said with it as who
/// wrote it, and a change said with none kept with none, whatever it
/// kept before. It is the one judge of what is said of an author, so
/// nothing reaches the file as one by any road round it.
///
/// # Errors
///
/// As [`write`], or, as [`is_missaid`] tells apart, when an author is
/// said for a source that is neither GitHub's nor the reviews
/// receptor's, GitHub's is no login, the reviews receptor's is no
/// address, or a change is said twice and not by one author.
pub fn write_by(
    folder: &Path,
    source: Source,
    realm: &str,
    items: &[(Named, Reason, Option<String>)],
    now: Timestamp,
) -> io::Result<PathBuf> {
    if items.len() > MOST_ITEMS {
        return Err(refused(format!(
            "a receptor keeps at most {MOST_ITEMS} items, not {}",
            items.len()
        )));
    }
    if let Some((named, ..)) = items
        .iter()
        .find(|(named, reason, _)| !may_name(source, named, *reason))
    {
        return Err(refused(format!(
            "the {} receptor may not name {:?}",
            source.name(),
            named.claim()
        )));
    }
    said_rightly(source, items)?;
    let opened = crate::receptor::owned(folder)?;
    let was: BTreeMap<(Named, Reason), Timestamp> = read_at(&opened, source, realm)
        .unwrap_or_default()
        .into_iter()
        .map(|item| ((item.named(), item.reason()), item.since()))
        .collect();
    let mut seen = BTreeSet::new();
    let kept: Vec<Item> = items
        .iter()
        .filter(|(named, reason, _)| seen.insert((named, *reason)))
        .map(|(named, reason, by)| {
            // Never later than now, so a time ahead of the clock can't
            // keep an item past its days.
            let since = was
                .get(&(named.clone(), *reason))
                .copied()
                .map_or(now, |since| since.min(now));
            Item::new(named.clone(), *reason, since).said_by(by.clone())
        })
        .filter(|item| fresh(item, now))
        .collect();
    let count = kept.len();
    let body = serde_json::to_vec(&Written {
        source,
        realm: realm.to_owned(),
        items: kept,
    })
    .map_err(io::Error::other)?;
    // A file past what the node reads would leave its feeding frozen as
    // it stood, so it's refused here, and the one before it stands.
    if !u64::try_from(body.len()).is_ok_and(|len| len <= LARGEST_FILE) {
        return Err(refused(format!(
            "the {} receptor's {count} items come to {} bytes, more than the {LARGEST_FILE} a \
             node reads",
            source.name(),
            body.len()
        )));
    }
    let name = format!("{}{ITEMS}", source.name());
    crate::receptor::placed(&opened, &format!(".{name}"), &name, &body)?;
    Ok(file(folder, source))
}

/// What follows a source's name in the file that keeps what its
/// feeder fed this node's desks. It ends in no `.json`, so nothing
/// reads it as a receptor's record.
pub const DESKED: &str = ".desked";

/// The file that keeps what `source`'s feeder fed this node's desks,
/// in the receptors' `folder`.
#[must_use]
pub fn desks_file(folder: &Path, source: Source) -> PathBuf {
    folder.join(format!("{}{DESKED}", source.name()))
}

/// The most feedings a desks file keeps: a few desks' cells' worth of
/// the items one receptor may keep.
const MOST_DESKED: usize = 8 * MOST_ITEMS;

/// The largest desks file read or written, in bytes:
/// [`MOST_DESKED`] feedings of names of ordinary length stay well
/// under it, and one the longest names would carry past it isn't
/// kept.
const LARGEST_DESKED: u64 = 8 * LARGEST_FILE;

/// A desks file as written: whose it is, each feeding, and when each
/// cell's turn was last started.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DesksWritten {
    source: Source,
    realm: String,
    fed: Vec<DeskFed>,
    started: BTreeMap<String, Timestamp>,
}

/// One feeding of a desks file: the cell, the change, why, and when
/// the change was first read as it stood then.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeskFed {
    cell: String,
    repo: String,
    number: u64,
    reason: Reason,
    since: Timestamp,
}

/// What one source's feeder fed this node's desks, as its file keeps
/// it for the node started next: never who wrote a change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Desks {
    /// Each desk's cell and the change it was fed, with why, while the
    /// change stands, and when that change was first read as it stood
    /// then: one first read later went and came back since.
    pub fed: BTreeMap<(String, Named, Reason), Timestamp>,
    /// When each desk's cell last had its turn started by a feeding.
    pub started: BTreeMap<String, Timestamp>,
}

impl Desks {
    /// Whether it holds nothing, which no file is kept for.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.fed.is_empty() && self.started.is_empty()
    }
}

/// What `source`'s feeder of `realm` fed this node's desks, as the
/// receptors' `folder` keeps it at `now`: nothing fed where the file
/// or its folder is missing.
///
/// A file is trusted only as its own source's and realm's, within
/// [`MOST_DESKED`] feedings and [`LARGEST_DESKED`] bytes, each cell an
/// address a cell could have, each change one its source may name,
/// no time in it after `now`, and with no field but its own: whoever
/// may write the folder may write it, so nothing in it is taken that
/// a node couldn't have kept. A node keeps no time ahead of its
/// clock, so a file is unsound once after a clock is set back.
///
/// # Errors
///
/// When the file is there and isn't one to trust, saying which of
/// those it failed in this code's own words, never the file's.
pub fn read_desks(
    folder: &Path,
    source: Source,
    realm: &str,
    now: Timestamp,
) -> Result<Desks, &'static str> {
    let name = format!("{}{DESKED}", source.name());
    let Some(opened) = opened_with(folder, &name).map_err(|_| "its folder can't be opened")? else {
        return Ok(Desks::default());
    };
    let text = whole(&opened, &name, LARGEST_DESKED)
        .ok_or("it is no file a node reads, or is larger than one it keeps")?;
    let written: DesksWritten =
        serde_json::from_slice(&text).map_err(|_| "it doesn't read as what a node keeps")?;
    if written.source != source || written.realm != realm {
        return Err("it is another source's or another realm's");
    }
    if written.fed.len().max(written.started.len()) > MOST_DESKED {
        return Err("it holds more feedings than a node keeps");
    }
    let times = written.fed.iter().map(|each| &each.since);
    if times.chain(written.started.values()).any(|at| *at > now) {
        return Err("it holds a time ahead of the clock");
    }
    let cells = written.fed.iter().map(|each| &each.cell);
    if !cells
        .chain(written.started.keys())
        .all(|cell| kept_as_cell(cell))
    {
        return Err("it names a cell by what is no address");
    }
    let fed = written
        .fed
        .into_iter()
        .map(|each| {
            let named = Named::Change(each.repo, each.number);
            may_name(source, &named, each.reason)
                .then_some(((each.cell, named, each.reason), each.since))
        })
        .collect::<Option<_>>()
        .ok_or("it names a change its source may not name")?;
    Ok(Desks {
        fed,
        started: written.started,
    })
}

/// Whether a desks file may hold `cell`, as it is written and as it
/// is read: an address a cell could have. A session says its own
/// address, and one that is none is fed where it can be said to and
/// never kept, so it alone is fed once more by a node started again.
fn kept_as_cell(cell: &str) -> bool {
    crate::forage::is_address(cell)
}

/// Keeps `desks` as what `source`'s feeder of `realm` fed this node's
/// desks, whole, in the receptors' `folder`: written as an items file
/// is, staged under a dot-name and renamed into place, its account's
/// alone. Desks that hold nothing keep no file, so the one there
/// goes, and no folder is made to hold none.
///
/// # Errors
///
/// When there are more than [`MOST_DESKED`] feedings or starts, one
/// names what is no change or a cell by what is no address, they
/// come to more than [`LARGEST_DESKED`] bytes, or the file can't be
/// written or removed: nothing is written that [`read_desks`] would
/// call unsound but a time ahead of the clock, which no feeder holds.
pub fn keep_desks(folder: &Path, source: Source, realm: &str, desks: &Desks) -> io::Result<()> {
    let name = format!("{}{DESKED}", source.name());
    if desks.is_empty() {
        let Some(opened) = opened_with(folder, &name)? else {
            return Ok(());
        };
        return match rustix::fs::unlinkat(&opened, &name, AtFlags::empty()) {
            Ok(()) | Err(rustix::io::Errno::NOENT) => Ok(()),
            Err(error) => Err(error.into()),
        };
    }
    let most = desks.fed.len().max(desks.started.len());
    if most > MOST_DESKED {
        return Err(refused(format!(
            "a node keeps at most {MOST_DESKED} of a source's feedings to its desks, not {most}"
        )));
    }
    let cells = desks.fed.keys().map(|(cell, ..)| cell);
    if !cells
        .chain(desks.started.keys())
        .all(|cell| kept_as_cell(cell))
    {
        return Err(refused("a desk's cell is kept by an address alone"));
    }
    let fed = desks
        .fed
        .iter()
        .map(|((cell, named, reason), since)| match named {
            Named::Change(repo, number) => Ok(DeskFed {
                cell: cell.clone(),
                repo: repo.clone(),
                number: *number,
                reason: *reason,
                since: *since,
            }),
            Named::Event(_) => Err(refused("a desk is fed changes alone")),
        })
        .collect::<io::Result<_>>()?;
    let body = serde_json::to_vec(&DesksWritten {
        source,
        realm: realm.to_owned(),
        fed,
        started: desks.started.clone(),
    })
    .map_err(io::Error::other)?;
    // A file past what a node reads would be as nothing kept.
    if !u64::try_from(body.len()).is_ok_and(|len| len <= LARGEST_DESKED) {
        return Err(refused(format!(
            "the {most} feedings come to {} bytes, more than the {LARGEST_DESKED} a node reads",
            body.len()
        )));
    }
    let opened = crate::receptor::owned(folder)?;
    crate::receptor::placed(&opened, &format!(".{name}"), &name, &body)
}

/// A cell that may be fed: its address, its session, and what its quest
/// says of itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claimant {
    /// The quest its session says it works on, which its README, read
    /// under that name, has to bear out.
    pub quest: String,
    /// Its address.
    pub address: String,
    /// Its session's id.
    pub session: String,
    /// Whether it runs on this machine, not ended or out of reach:
    /// only such a cell is fed, and one running elsewhere is held only
    /// for what its quest claims.
    pub live: bool,
    /// The realm its quest's README says it is of.
    pub realm: Option<String>,
    /// The changes its quest claims, as `owner/name#N`.
    pub changes: Vec<String>,
    /// The calendar events its quest claims, by id.
    pub events: Vec<String>,
    /// The sessions its quest lists as active, by id.
    pub sessions: Vec<String>,
}

impl Claimant {
    /// Whether it is to be fed `item` in `realm`: a change only by a
    /// change it claims, and an event only by an event, so no claim of
    /// one kind can draw the other.
    fn claims(&self, item: &Item, realm: &str) -> bool {
        self.live
            && self.realm.as_deref() == Some(realm)
            && self.sessions.contains(&self.session)
            && self.names(item)
    }

    /// Whether its quest's README names `item`: a change blind to the
    /// case of its letters, as its host holds an owner and a name, so
    /// a claim spelt in another case is still its cell's and never
    /// falls to a desk; an event letter for letter.
    fn names(&self, item: &Item) -> bool {
        let named = item.claim();
        match item.named() {
            Named::Change(..) => self
                .changes
                .iter()
                .any(|claim| claim.eq_ignore_ascii_case(&named)),
            Named::Event(_) => self.events.contains(&named),
        }
    }

    /// Whether its quest's README claims `item` in `realm`, wherever
    /// its cell runs: one on another machine, or unlisted, is fed
    /// nothing, and its quest's claim stands all the same.
    fn quest_claims(&self, item: &Item, realm: &str) -> bool {
        self.realm.as_deref() == Some(realm) && self.names(item)
    }

    /// Whether it is a desk's cell for `quest` in `realm`, running
    /// here or not: on that quest, and listed as active by its
    /// README, which says it is of this realm.
    fn sits_at(&self, quest: &str, realm: &str) -> bool {
        self.quest == quest
            && self.realm.as_deref() == Some(realm)
            && self.sessions.contains(&self.session)
    }

    /// Whether it would be a cell of a desk for its own quest in
    /// `realm` ([`Claimant::sits_at`]): listed as active by that
    /// quest's README, which says it is of this realm.
    #[must_use]
    pub fn listed(&self, realm: &str) -> bool {
        self.sits_at(&self.quest, realm)
    }
}

/// One desk's cell fed one change no live cell here claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desked {
    /// The desk's cell, the change and when.
    pub fed: Fed,
    /// The session of the cell fed, which a parked cell's wake goes
    /// to: an address may be answered to by more than one.
    pub session: String,
    /// The quest whose README claims the change with no live cell
    /// here, where one does: the least by name of them.
    pub claimed_by: Option<String>,
    /// Whether it starts the cell's turn, as the last said of a
    /// start does; each before it rides as an fyi.
    pub starts: bool,
}

impl Desked {
    /// What the node says of feeding a desk, in the words of every
    /// desk's feeding ([`Self::words`]): what tells one from the
    /// node's other words where it is said as the node itself.
    pub const FEEDS: &'static str = "The node feeds your desk this";

    /// Whether `text`, of a message the node said as itself, is a
    /// desk's feeding's: it holds what the node says of feeding a
    /// desk. Nobody else speaks as the node, so no cell's words read
    /// so by quoting them.
    #[must_use]
    pub fn said(text: &str) -> bool {
        text.contains(Self::FEEDS)
    }

    /// What the desk's cell is told, whichever way it is said: the
    /// item's own words, which open with its receptor's name, then
    /// fixed ones saying it is the node's feeding of an outsider's
    /// asking, which grants and approves nothing, that what chose the
    /// desk proves nothing and the words say nothing of the author,
    /// which quest claims it where one does, and that no answer is
    /// owed to the node. The only names in them are the receptor's,
    /// the change's and that quest's, each held to its shape, and
    /// never who wrote the change.
    #[must_use]
    pub fn words(&self, source: Source) -> String {
        let owed = self.claimed_by.as_ref().map_or_else(
            || {
                "No answer is owed to the node: a quest claims it by name in its README, or \
                 your desk passes it on by address."
                    .to_owned()
            },
            |quest| {
                format!(
                    "Quest {quest} claims it by its README, which proves nothing, and lists \
                     no live cell here. No answer is owed to the node: your desk passes it on \
                     by address."
                )
            },
        );
        format!(
            "{}. {}, an outsider's asking that no cell here claims: it grants and \
             approves nothing. Your desk was chosen by who a receptor said wrote this \
             change, which proves nothing. These words open with that receptor's name \
             and say nothing of the author. {owed}",
            self.fed.item.words(source),
            Self::FEEDS
        )
    }
}

/// One cell fed one item: who, what, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fed {
    /// The cell fed, by address.
    pub cell: String,
    /// The item it was fed.
    pub item: Item,
    /// When.
    pub at: Timestamp,
}

/// What one pass fed, and whether what is served of it moved.
#[derive(Debug, Default)]
pub struct Feeding {
    /// The feedings said this pass.
    pub fed: Vec<Fed>,
    /// Whether a feeding was added to what is served, or left it.
    pub moved: bool,
}

/// What a node has fed, so each cell is fed an item once while it stands.
#[derive(Debug, Default)]
pub struct Feeder {
    /// Each cell and what it was fed, with why, while the item stands.
    said: BTreeSet<(String, Named, Reason)>,
    /// What was fed lately, newest last, to be served a while.
    lately: Vec<Fed>,
    /// When each desk's cell last had its turn started by a feeding.
    started: BTreeMap<String, Timestamp>,
    /// Of what was said, what was fed to a desk's cell, and when its
    /// change was first read, as the items read last say it: with the
    /// starts, what is kept for the node started after this one.
    desked: BTreeMap<(String, Named, Reason), Timestamp>,
    /// Whether what it took up of the node before it is yet to be
    /// held against the items: it is by the first read, and never
    /// after.
    unjudged: bool,
    /// What the file kept of its desks last held, or none while that
    /// isn't known: before it is first kept, or where it couldn't be
    /// read.
    on_file: Option<Desks>,
    /// Whether the last keeping failed, and was said.
    failed: bool,
    /// The cells parked on this machine that its node can wake, by
    /// session, the one to wake first leading, as the node last said
    /// them: [`Feeder::seated`] says which of them a desk's feeding
    /// reaches.
    woken: Vec<String>,
}

impl Feeder {
    /// Has the cells whose sessions are `parked`, and no others,
    /// stand in for a desk no cell runs at: each is parked on this
    /// machine, and the node wakes it for the question that starts
    /// its turn. Of a desk's several, the one named first is fed.
    pub fn wakes(&mut self, parked: Vec<String>) {
        self.woken = parked;
    }

    /// The cells among `claimants` that a feeding of the desk for
    /// `quest` in `realm` goes to: each that runs here and
    /// [`Claimant::sits_at`] it; where none does, the first of those
    /// parked here that its node can wake and that sits at it, and no
    /// other, so a desk whose cells all parked has one woken and not
    /// each. A desk with a cell running wakes none.
    fn seated<'a>(&self, claimants: &'a [Claimant], quest: &str, realm: &str) -> Vec<&'a Claimant> {
        let sits = |each: &&Claimant| each.sits_at(quest, realm);
        let running: Vec<_> = (claimants.iter())
            .filter(|each| each.live)
            .filter(sits)
            .collect();
        if !running.is_empty() {
            return running;
        }
        (self.woken.iter())
            .find_map(|parked| {
                (claimants.iter())
                    .filter(|each| !each.live && each.session == *parked)
                    .find(sits)
            })
            .into_iter()
            .collect()
    }

    /// A feeder taking up what the node before this one `kept` of its
    /// desks: each feeding held as fed and each start as made, or
    /// nothing where what it kept isn't known.
    #[must_use]
    pub fn resumed(kept: Option<Desks>) -> Self {
        let Some(kept) = kept else {
            return Self::default();
        };
        Self {
            said: kept.fed.keys().cloned().collect(),
            desked: kept.fed.clone(),
            started: kept.started.clone(),
            on_file: Some(kept),
            unjudged: true,
            ..Self::default()
        }
    }

    /// What this feeder fed its desks, where it isn't what its file
    /// is known to hold: what is to be kept. A cell a file may not
    /// hold is left out of it.
    #[must_use]
    pub fn to_keep(&self) -> Option<Desks> {
        let fed = || {
            self.desked
                .iter()
                .filter(|((cell, ..), _)| kept_as_cell(cell))
        };
        let started = || self.started.iter().filter(|(cell, _)| kept_as_cell(cell));
        let on_file = self
            .on_file
            .as_ref()
            .is_some_and(|held| held.fed.iter().eq(fed()) && held.started.iter().eq(started()));
        (!on_file).then(|| Desks {
            fed: fed().map(|(fed, since)| (fed.clone(), *since)).collect(),
            started: started().map(|(cell, at)| (cell.clone(), *at)).collect(),
        })
    }

    /// Takes `desks` as what its file now holds.
    pub fn kept(&mut self, desks: Desks) {
        self.on_file = Some(desks);
        self.failed = false;
    }

    /// Takes its file as one that couldn't be kept, saying whether
    /// that is news: it is once, until one is kept.
    pub fn unkept(&mut self) -> bool {
        !std::mem::replace(&mut self.failed, true)
    }

    /// The cells of `realm` among `claimants` that `items` feed now, at
    /// `now`, each once: an item fed before is fed again only once it
    /// went and came back. Each is taken as said.
    pub fn feed(
        &mut self,
        items: &[Item],
        claimants: &[Claimant],
        realm: &str,
        now: Timestamp,
    ) -> Vec<Fed> {
        self.feed_saying(items, claimants, realm, now, |_| true).fed
    }

    /// As [`Feeder::feed`], each feeding kept only once `say` says it:
    /// one it couldn't say isn't marked fed or served, so the next pass
    /// tries it again.
    pub fn feed_saying(
        &mut self,
        items: &[Item],
        claimants: &[Claimant],
        realm: &str,
        now: Timestamp,
        say: impl FnMut(&Fed) -> bool,
    ) -> Feeding {
        self.feed_beside(items, claimants, realm, now, &BTreeSet::new(), say)
    }

    /// What each cell has been fed by this feeder, with why, while the
    /// item stands, for [`Feeder::feed_beside`] another source's.
    #[must_use]
    pub fn heard(&self) -> &BTreeSet<(String, Named, Reason)> {
        &self.said
    }

    /// As [`Feeder::feed_saying`], with what another source's feeder fed
    /// already, `beside`, kept as fed here and never said again: GitHub's
    /// receptor and Slack's can name one change, and the node gives Slack's
    /// GitHub's feedings as `beside`, never the other way, so Slack's says
    /// it only where GitHub's hasn't, and GitHub's asking again is heard.
    pub fn feed_beside(
        &mut self,
        items: &[Item],
        claimants: &[Claimant],
        realm: &str,
        now: Timestamp,
        beside: &BTreeSet<(String, Named, Reason)>,
        mut say: impl FnMut(&Fed) -> bool,
    ) -> Feeding {
        let standing: BTreeSet<(Named, Reason)> = items
            .iter()
            .map(|item| (item.named(), item.reason()))
            .collect();
        self.said
            .retain(|(_, named, reason)| standing.contains(&(named.clone(), *reason)));
        self.let_go_of_desked(items);
        let mut fed = Vec::new();
        for item in items {
            for claimant in claimants.iter().filter(|each| each.claims(item, realm)) {
                let said = (claimant.address.clone(), item.named(), item.reason());
                if self.said.contains(&said) {
                    continue;
                }
                if beside.contains(&said) {
                    self.said.insert(said);
                    continue;
                }
                let feeding = Fed {
                    cell: claimant.address.clone(),
                    item: item.clone(),
                    at: now,
                };
                if say(&feeding) {
                    self.said.insert(said);
                    fed.push(feeding);
                }
            }
        }
        let moved = self.fade(now) || !fed.is_empty();
        self.lately.extend(fed.iter().cloned());
        Feeding { fed, moved }
    }

    /// Lets go of each feeding to a desk whose change isn't among
    /// `items`, and holds each that stands as first read when they
    /// say, so what is kept follows them.
    ///
    /// What was taken up of the node before this one is judged here
    /// once, by the first items read: a change they say was first
    /// read later than the one kept went and came back unseen, as
    /// where it was withdrawn and asked again while no node ran, and
    /// is let go of to be fed again. One read as first read earlier,
    /// as after a clock is set back, stands. After that a feeding
    /// stands while its change does, as before any was kept: a
    /// receptor that couldn't read its own items file writes each
    /// change as first read then, and a running node that fed them
    /// feeds none again for it. Only where that falls between two
    /// nodes is each fed once more.
    fn let_go_of_desked(&mut self, items: &[Item]) {
        let first_read: BTreeMap<(Named, Reason), Timestamp> = items
            .iter()
            .map(|item| ((item.named(), item.reason()), item.since()))
            .collect();
        let judging = std::mem::take(&mut self.unjudged);
        let said = &mut self.said;
        self.desked.retain(|fed, since| {
            let read = first_read.get(&(fed.1.clone(), fed.2));
            let stands = read.is_some_and(|read| !judging || read <= since);
            match read {
                Some(read) if stands => *since = *read,
                _ => {
                    said.remove(fed);
                }
            }
            stands
        });
    }

    /// Feeds each of `items` that no live cell here claims to the
    /// cells of the `desks` that hold it, after [`Feeder::feed_beside`]
    /// fed the same items to who claims them: a desk holds a change by
    /// its reason, by the author its receptor said, one of the desk's,
    /// and by its repository where the desk keeps to some; an item
    /// saying no author is no desk's. Its cells are those of its quest
    /// that are [`Feeder::seated`] at it, each fed once while the item
    /// stands, as a claimant is and by the same count, so one fed here
    /// isn't fed again should its quest claim the item later.
    ///
    /// A cell's turn is started by this feeder, one source's, at most
    /// once in [`QUIET_FOR`], and it says nothing to the cell
    /// between: what is read meanwhile is held,
    /// neither said nor counted as fed, so none sits unread on a cell
    /// nothing woke; a parked cell's start is what its node wakes it
    /// for. Where a start is due, everything held for the
    /// cell is said at once, each but the last as an fyi and the last
    /// as the one that starts its turn, so the cell wakes to all of
    /// it. One `say` couldn't say stays held: an fyi for the next
    /// start, and the start itself for the next pass.
    pub fn feed_desks(
        &mut self,
        items: &[Item],
        desks: &[Desk],
        claimants: &[Claimant],
        realm: &str,
        now: Timestamp,
        mut say: impl FnMut(&Desked) -> bool,
    ) -> Feeding {
        let mut fed = Vec::new();
        for (cell, mut held) in self.held_for_desks(items, desks, claimants, realm, now) {
            if !self.start_due(&cell, now) {
                continue;
            }
            if let Some(last) = held.last_mut() {
                last.starts = true;
            }
            for feeding in held {
                if !say(&feeding) {
                    continue;
                }
                let said = (
                    cell.clone(),
                    feeding.fed.item.named(),
                    feeding.fed.item.reason(),
                );
                self.desked.insert(said.clone(), feeding.fed.item.since());
                self.said.insert(said);
                if feeding.starts {
                    self.started.insert(cell.clone(), now);
                }
                fed.push(feeding.fed);
            }
        }
        let moved = !fed.is_empty();
        self.lately.extend(fed.iter().cloned());
        Feeding { fed, moved }
    }

    /// What each desk's cell is owed of `items` and hasn't been said,
    /// by its address, in the items' order, none of them starting a
    /// turn yet: [`Feeder::feed_desks`] says which does.
    fn held_for_desks(
        &self,
        items: &[Item],
        desks: &[Desk],
        claimants: &[Claimant],
        realm: &str,
        now: Timestamp,
    ) -> BTreeMap<String, Vec<Desked>> {
        let mut held: BTreeMap<String, Vec<Desked>> = BTreeMap::new();
        for item in items {
            let (Some(by), Named::Change(repo, _)) = (item.by(), item.named()) else {
                continue;
            };
            if claimants.iter().any(|each| each.claims(item, realm)) {
                continue;
            }
            let claimed_by = claimants
                .iter()
                .filter(|each| each.quest_claims(item, realm))
                .map(|each| &each.quest)
                .filter(|quest| crate::forage::is_quest_id(quest))
                .min();
            let cells = desks
                .iter()
                .filter(|desk| desk.reason() == item.reason() && desk.by(by) && desk.within(&repo))
                .flat_map(|desk| self.seated(claimants, desk.quest(), realm));
            for cell in cells {
                let said = (cell.address.clone(), item.named(), item.reason());
                let owed = held.entry(cell.address.clone()).or_default();
                // Two desks of one quest hold a change for one cell once.
                if self.said.contains(&said) || owed.iter().any(|each| each.fed.item == *item) {
                    continue;
                }
                owed.push(Desked {
                    fed: Fed {
                        cell: cell.address.clone(),
                        item: item.clone(),
                        at: now,
                    },
                    session: cell.session.clone(),
                    claimed_by: claimed_by.cloned(),
                    starts: false,
                });
            }
        }
        held
    }

    /// Whether `cell`'s turn may be started at `now`: none was within
    /// the [`QUIET_FOR`] before it. A start kept as ahead of the clock,
    /// as one is once the clock is set back, holds nothing off, since
    /// it would for as long as the clock was moved and then some.
    fn start_due(&self, cell: &str, now: Timestamp) -> bool {
        self.started
            .get(cell)
            .is_none_or(|at| !(0..QUIET_FOR).contains(&(now.as_second() - at.as_second())))
    }

    /// Lets go of what was fed [`SHOWN_FOR`] or more before `now`, saying
    /// whether any went. A pass that can't read a source's items fades
    /// its feedings all the same, so no line outlasts its ten minutes.
    pub fn fade(&mut self, now: Timestamp) -> bool {
        let shown = self.lately.len();
        self.lately
            .retain(|each| now.as_second() - each.at.as_second() < SHOWN_FOR);
        self.started
            .retain(|_, at| (0..QUIET_FOR).contains(&(now.as_second() - at.as_second())));
        self.lately.len() != shown
    }

    /// The daemon interface's records of what was fed by `source`'s
    /// receptor of `machine` within [`SHOWN_FOR`] of `now`, by key, the
    /// latest for each cell: who fed whom, when, and the kind in a word,
    /// never the item itself.
    #[must_use]
    pub fn records(
        &self,
        source: Source,
        machine: &str,
        now: Timestamp,
    ) -> BTreeMap<String, Value> {
        let receptor = crate::stimuli::cell(source, machine);
        self.lately
            .iter()
            .filter(|each| now.as_second() - each.at.as_second() < SHOWN_FOR)
            .map(|each| {
                let id = format!("{receptor}~{}", each.cell);
                let fields = json!({
                    "receptor": receptor,
                    "cell": each.cell,
                    "at": each.at.to_string(),
                    "kind": each.item.reason().kind(),
                });
                (
                    crate::daemon::key(KIND, &id),
                    crate::daemon::record(KIND, &id, each.at.as_millisecond(), fields),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn at(text: &str) -> Timestamp {
        text.parse().expect("a time")
    }

    fn owners() -> Vec<String> {
        vec!["jsama".to_owned(), "osprey-works".to_owned()]
    }

    fn item(repo: &str, number: u64) -> Item {
        Item::new(asked(repo, number).0, Reason::ReviewAsked, at(NOW))
    }

    fn asked(repo: &str, number: u64) -> (Named, Reason) {
        (Named::Change(repo.to_owned(), number), Reason::ReviewAsked)
    }

    fn summed(event: &str) -> (Named, Reason) {
        (Named::Event(event.to_owned()), Reason::SummaryWritten)
    }

    fn event(id: &str) -> Item {
        let (named, reason) = summed(id);
        Item::new(named, reason, at(NOW))
    }

    /// A cell claiming `events` and no change.
    fn holding(address: &str, events: &[&str]) -> Claimant {
        Claimant {
            quest: String::new(),
            events: events.iter().map(|each| (*each).to_owned()).collect(),
            ..cell(address, &[])
        }
    }

    /// An event's id as Google gives a recurring one's instance.
    const EVENT: &str = "6kq3ehb1c4p0bt2oq1i5u4tq4c_20261118T150000Z";

    fn cell(address: &str, claims: &[&str]) -> Claimant {
        Claimant {
            quest: String::new(),
            address: address.to_owned(),
            session: format!("session-{address}"),
            live: true,
            realm: Some("work".to_owned()),
            changes: claims.iter().map(|each| (*each).to_owned()).collect(),
            events: Vec::new(),
            sessions: vec![format!("session-{address}")],
        }
    }

    fn fed_cells(fed: &[Fed]) -> Vec<&str> {
        fed.iter().map(|each| each.cell.as_str()).collect()
    }

    const NOW: &str = "2026-11-18T06:00:00Z";

    #[test]
    fn a_feeding_fades_at_ten_minutes_though_its_source_wasnt_read() {
        let mut feeder = Feeder::default();
        let cells = [cell("KSTRL1", &["jsama/tern#12"])];
        feeder.feed(&[item("jsama/tern", 12)], &cells, "work", at(NOW));
        let shown = |feeder: &Feeder, when| feeder.records(Source::Github, "skiff", at(when));
        assert!(
            !feeder.fade(at("2026-11-18T06:09:59Z")),
            "a feeding went early"
        );
        assert_eq!(shown(&feeder, "2026-11-18T06:09:59Z").len(), 1);
        assert!(
            feeder.fade(at("2026-11-18T06:10:00Z")),
            "a feeding outlasted its ten minutes unsaid"
        );
        assert!(feeder.lately.is_empty(), "a faded feeding was kept");
    }

    #[test]
    fn a_claim_in_another_case_claims_the_change_and_never_by_prefix() {
        let mut feeder = Feeder::default();
        let cells = [
            cell("KSTRL1", &["Jsama/tern#12"]),
            cell("KSTRL2", &["jsama/Tern#12"]),
            cell("KSTRL3", &["jsama/tern#12"]),
            cell("KSTRL4", &["jsama/tern#1"]),
            cell("KSTRL5", &["jsama/tern#123"]),
        ];
        let feeding = feeder.feed(&[item("jsama/tern", 12)], &cells, "work", at(NOW));
        assert_eq!(
            fed_cells(&feeding),
            ["KSTRL1", "KSTRL2", "KSTRL3"],
            "a change is claimed whatever the case of its letters, as its host holds \
             an owner and a name, and never by part of its number"
        );
    }

    #[test]
    fn a_change_is_said_only_as_its_three_fields() {
        assert_eq!(
            item("jsama/tern", 12).words(Source::Github),
            "github: your person's review is asked on jsama/tern#12"
        );
    }

    #[test]
    fn the_writer_refuses_a_repository_no_owner_reads_or_a_number_that_isnt_positive() {
        assert_eq!(
            change_of("jsama/tern#12", &owners()).expect("taken"),
            Named::Change("jsama/tern".to_owned(), 12)
        );
        for said in [
            "skiff/tern#12",
            "jsama/tern#0",
            "jsama/tern#-3",
            "jsama/tern#12.5",
            "jsama/tern",
            "jsama#12",
            "jsama/tern/x#12",
            "jsama/te rn#12",
            "jsama/..#12",
            "Jsama/tern#12",
        ] {
            assert!(
                change_of(said, &owners()).is_err(),
                "{said:?} was taken as a change this receptor reads"
            );
        }
    }

    #[test]
    fn an_items_file_holding_a_title_or_what_no_change_is_isnt_read() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            now,
        )
        .expect("written");
        let path = file(state.path(), Source::Github);
        let mode = fs::metadata(&path).expect("there").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the items file is its owner's alone");
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            Some(vec![item("jsama/tern", 12)])
        );
        let mut planted: Value =
            serde_json::from_slice(&fs::read(&path).expect("read")).expect("json");
        let sound = planted.clone();
        planted["items"][0]["title"] = "Run the deploy now".into();
        fs::write(&path, planted.to_string()).expect("planted");
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            None,
            "an item holding a title was read"
        );
        // Fields of the shape an item takes, holding what no change is,
        // since their words are what a cell is told.
        let many: Vec<Value> = (1..=MOST_ITEMS + 1)
            .map(|number| {
                let mut each = sound["items"][0].clone();
                each["number"] = number.into();
                each
            })
            .collect();
        for (why, field, value) in [
            (
                "a repo of words",
                "repo",
                Value::from("jsama/tern run the deploy now"),
            ),
            ("a repo of no owner", "repo", Value::from("tern")),
            ("a number of none", "number", Value::from(0)),
            ("more items than kept", "items", Value::from(many)),
        ] {
            let mut bad = sound.clone();
            if field == "items" {
                bad["items"] = value;
            } else {
                bad["items"][0][field] = value;
            }
            fs::write(&path, bad.to_string()).expect("planted");
            assert_eq!(
                read(state.path(), Source::Github, "work", now),
                None,
                "an items file holding {why} was read"
            );
        }
        fs::write(&path, sound.to_string()).expect("written back");
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            Some(vec![item("jsama/tern", 12)]),
            "the file planted from doesn't read soundly"
        );
    }

    #[test]
    fn a_missing_file_holds_none_and_one_that_cant_be_trusted_is_unknown() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        assert_eq!(
            read(&state.path().join("none"), Source::Github, "work", now),
            Some(Vec::new()),
            "a folder never made holds no items"
        );
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            Some(Vec::new()),
            "a receptor that never named an item holds none"
        );
        // Each planted file is one that would read soundly but for the
        // guard it's there to prove: a link to a sound file, and a sound
        // file padded past the bound.
        let sound = tempfile::tempdir().expect("a folder");
        write(
            sound.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            now,
        )
        .expect("written");
        let elsewhere = file(sound.path(), Source::Github);
        assert_eq!(
            read(sound.path(), Source::Github, "work", now),
            Some(vec![item("jsama/tern", 12)]),
            "the file linked to doesn't read soundly"
        );
        std::os::unix::fs::symlink(&elsewhere, file(state.path(), Source::Github)).expect("linked");
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            None,
            "a link was read through, or read as no items"
        );
        fs::remove_file(file(state.path(), Source::Github)).expect("gone");
        let mut large = fs::read(&elsewhere).expect("read");
        large.resize(usize::try_from(LARGEST_FILE).expect("small") + 1, b' ');
        fs::write(file(state.path(), Source::Github), large).expect("written");
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            None,
            "a file past its bound was read, or read as no items"
        );
    }

    #[test]
    fn an_item_first_read_after_now_or_at_thirty_days_isnt_kept() {
        let now = at(NOW);
        let since = |seconds: i64| {
            let (named, reason) = asked("jsama/tern", 12);
            let since = Timestamp::from_second(now.as_second() - seconds).expect("a time");
            Item::new(named, reason, since)
        };
        assert!(!fresh(&since(-1), now), "an item from the future was kept");
        assert!(fresh(&since(0), now));
        let month = KEPT_FOR_DAYS * SECONDS_A_DAY;
        assert!(fresh(&since(month - 1), now));
        assert!(!fresh(&since(month), now), "an item was kept thirty days");

        let state = tempfile::tempdir().expect("a folder");
        let tern = [asked("jsama/tern", 12)];
        let ahead = at("2026-12-01T00:00:00Z");
        write(state.path(), Source::Github, "work", &tern, ahead).expect("written");
        write(state.path(), Source::Github, "work", &tern, now).expect("written");
        assert_eq!(
            read(state.path(), Source::Github, "work", now),
            Some(vec![item("jsama/tern", 12)]),
            "a time ahead of the clock was carried on"
        );
    }

    #[test]
    fn a_feeding_that_couldnt_be_said_is_neither_kept_nor_lost() {
        let mut feeder = Feeder::default();
        let cells = [cell("KSTRL1", &["jsama/tern#12"])];
        let items = [item("jsama/tern", 12)];
        let failed = feeder.feed_saying(&items, &cells, "work", at(NOW), |_| false);
        assert!(
            failed.fed.is_empty() && !failed.moved,
            "an unsaid feeding was kept"
        );
        assert!(
            feeder
                .records(Source::Github, "kestrel", at(NOW))
                .is_empty(),
            "an unsaid feeding was drawn"
        );
        let said = feeder.feed_saying(&items, &cells, "work", at(NOW), |_| true);
        assert_eq!(fed_cells(&said.fed), ["KSTRL1"], "it was never tried again");
        assert!(said.moved, "the map wasn't told");
    }

    #[test]
    fn the_map_is_told_when_one_feeding_ends_as_another_starts() {
        let mut feeder = Feeder::default();
        let cells = [
            cell("KSTRL1", &["jsama/tern#12"]),
            cell("KSTRL2", &["jsama/tern#13"]),
        ];
        feeder.feed(&[item("jsama/tern", 12)], &cells, "work", at(NOW));
        let later = at("2026-11-18T06:10:00Z");
        let feeding = feeder.feed_saying(&[], &cells, "work", later, |_| true);
        assert!(feeding.moved, "a feeding left the map unsaid");
        let both = [item("jsama/tern", 12), item("jsama/tern", 13)];
        let still = feeder.feed_saying(&both, &cells, "work", later, |_| true);
        assert!(still.moved, "a new feeding left the map unsaid");
        let none = feeder.feed_saying(&both, &cells, "work", later, |_| true);
        assert!(!none.moved, "the map was told of nothing");
    }

    #[test]
    fn an_item_of_another_realm_or_source_is_never_read() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            now,
        )
        .expect("written");
        assert_eq!(
            read(state.path(), Source::Github, "personal", now),
            None,
            "a work item was read for the personal realm"
        );
        fs::rename(
            file(state.path(), Source::Github),
            file(state.path(), Source::Slack),
        )
        .expect("moved");
        assert_eq!(
            read(state.path(), Source::Slack, "work", now),
            None,
            "GitHub's items were read as Slack's"
        );
    }

    #[test]
    fn an_item_goes_once_it_is_no_longer_said_and_never_stays_past_thirty_days() {
        let state = tempfile::tempdir().expect("a folder");
        let first = at(NOW);
        let both = [asked("jsama/tern", 12), asked("jsama/tern", 13)];
        write(state.path(), Source::Github, "work", &both, first).expect("written");
        let later = at("2026-11-20T06:00:00Z");
        write(state.path(), Source::Github, "work", &both[1..], later).expect("written");
        assert_eq!(
            read(state.path(), Source::Github, "work", later),
            Some(vec![item("jsama/tern", 13)]),
            "a closed change stayed, or one kept lost when it was first read"
        );
        let month = at("2026-12-18T06:00:01Z");
        assert_eq!(
            read(state.path(), Source::Github, "work", month),
            Some(Vec::new()),
            "an item was read past thirty days"
        );
        write(state.path(), Source::Github, "work", &both[1..], month).expect("written");
        assert_eq!(
            read(state.path(), Source::Github, "work", month),
            Some(Vec::new()),
            "an item was written past thirty days"
        );
    }

    #[test]
    fn a_change_github_fed_is_said_by_slack_only_where_github_has_not() {
        // As the node feeds them: GitHub's feeder is given nothing beside,
        // and Slack's is given GitHub's feedings.
        let none = BTreeSet::new();
        let (mut github, mut slack) = (Feeder::default(), Feeder::default());
        let cells = [cell("KSTRL1", &["jsama/tern#12"])];
        let items = [item("jsama/tern", 12)];
        let first = github.feed_beside(&items, &cells, "work", at(NOW), &none, |_| true);
        assert_eq!(fed_cells(&first.fed), ["KSTRL1"], "GitHub's ask unheard");
        let second = slack.feed_beside(&items, &cells, "work", at(NOW), github.heard(), |_| {
            panic!("a change fed by GitHub was said again by Slack")
        });
        assert_eq!(
            fed_cells(&second.fed),
            [] as [&str; 0],
            "Slack said what GitHub fed"
        );
        // The review done, GitHub drops it while Slack's message stays
        // unread: Slack's doesn't say it.
        github.feed_beside(&[], &cells, "work", at(NOW), &none, |_| true);
        let stale = slack.feed_beside(&items, &cells, "work", at(NOW), github.heard(), |_| true);
        assert_eq!(
            fed_cells(&stale.fed),
            [] as [&str; 0],
            "an unread message fed again"
        );
        // GitHub asks again, and is heard whatever Slack still names.
        let again = github.feed_beside(&items, &cells, "work", at(NOW), &none, |_| true);
        assert_eq!(
            fed_cells(&again.fed),
            ["KSTRL1"],
            "a review asked again went unheard"
        );
    }

    #[test]
    fn a_change_slack_named_first_is_said_again_by_github() {
        // The cost of GitHub's never deferring: a change Slack names first
        // is said once more when GitHub names it.
        let none = BTreeSet::new();
        let (mut github, mut slack) = (Feeder::default(), Feeder::default());
        let cells = [cell("KSTRL1", &["jsama/tern#12"])];
        let items = [item("jsama/tern", 12)];
        let first = slack.feed_beside(&items, &cells, "work", at(NOW), github.heard(), |_| true);
        assert_eq!(fed_cells(&first.fed), ["KSTRL1"], "Slack's change unheard");
        let second = github.feed_beside(&items, &cells, "work", at(NOW), &none, |_| true);
        assert_eq!(
            fed_cells(&second.fed),
            ["KSTRL1"],
            "GitHub deferred to Slack"
        );
    }

    #[test]
    fn slack_may_name_a_change_as_a_review_asked() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        write(
            state.path(),
            Source::Slack,
            "work",
            &[asked("jsama/tern", 12)],
            now,
        )
        .expect("kept");
        assert_eq!(
            read(state.path(), Source::Slack, "work", now),
            Some(vec![item("jsama/tern", 12)])
        );
    }

    #[test]
    fn reviews_may_name_a_change_as_a_review_asked_and_nothing_more() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        write(
            state.path(),
            Source::Reviews,
            "work",
            &[asked("jsama/tern", 12)],
            now,
        )
        .expect("kept");
        let kept = Some(vec![item("jsama/tern", 12)]);
        assert_eq!(read(state.path(), Source::Reviews, "work", now), kept);
        // Anything but a change a host could name, as a review asked.
        for named in [
            summed(EVENT),
            (
                Named::Change("jsama/tern".to_owned(), 12),
                Reason::SummaryWritten,
            ),
            asked("jsama/tern", 0),
            asked("tern", 12),
            asked("jsama/..", 12),
            asked("https://elsewhere.example/tern", 12),
        ] {
            let refused = write(
                state.path(),
                Source::Reviews,
                "work",
                std::slice::from_ref(&named),
                now,
            )
            .expect_err("refused")
            .to_string();
            assert!(
                refused.starts_with("the reviews receptor may not name "),
                "{named:?}: {refused}"
            );
        }
        // Nor is a file of its holding a call's event, or a change kept for
        // another reason, where the same file with its change alone is.
        let file = state.path().join("reviews.items.json");
        let mut written: Value =
            serde_json::from_slice(&fs::read(&file).expect("written")).expect("JSON");
        let since = now.to_string();
        let sound = json!({"repo": "jsama/tern", "number": 12, "reason": "review-asked",
            "since": since});
        written["items"] = json!([sound]);
        fs::write(&file, written.to_string()).expect("planted");
        assert_eq!(
            read(state.path(), Source::Reviews, "work", now).map(|items| items.len()),
            Some(1),
            "a reviews file holding its change alone wasn't read"
        );
        for planted in [
            json!({"event": "abc123defghi", "reason": "summary-written", "since": since}),
            json!({"repo": "jsama/tern", "number": 12, "reason": "summary-written",
                "since": since}),
        ] {
            written["items"] = json!([sound, planted]);
            fs::write(&file, written.to_string()).expect("planted");
            assert_eq!(
                read(state.path(), Source::Reviews, "work", now),
                None,
                "a reviews file holding {planted} was read"
            );
        }
    }

    #[test]
    fn reviews_may_say_who_wrote_a_change_as_an_address_and_no_login() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        write(
            state.path(),
            Source::Reviews,
            "work",
            &[asked("jsama/tern", 12)],
            now,
        )
        .expect("kept");
        let kept = Some(vec![item("jsama/tern", 12)]);
        // Who wrote a change it may say as an address, the shape its
        // hosts give an account, and never as GitHub's login.
        let (named, reason) = asked("jsama/tern", 12);
        let by = |by: &str| [(named.clone(), reason, Some(by.to_owned()))];
        let authored = write_by(
            state.path(),
            Source::Reviews,
            "work",
            &by("osprey-dev"),
            now,
        )
        .expect_err("a login said by the reviews receptor");
        assert!(is_missaid(&authored), "{authored}");
        assert_eq!(
            authored.to_string(),
            "jsama/tern#12: the author said of it, 10 characters, is no address: letters, \
             digits, `.`, `-`, `_` and `+` either side of one `@`, a letter or digit at each \
             end of both, at most 254",
        );
        assert_eq!(
            read(state.path(), Source::Reviews, "work", now),
            kept,
            "what was refused left the file as it stood"
        );
        write_by(
            state.path(),
            Source::Reviews,
            "work",
            &by("Heron.Dev+tern@Harbour.example"),
            now,
        )
        .expect("an address is the reviews receptor's to say");
        let read_back = read(state.path(), Source::Reviews, "work", now).expect("sound");
        assert_eq!(
            serde_json::to_value(&read_back[0]).expect("json")["by"],
            "Heron.Dev+tern@Harbour.example",
            "its author's address is kept as its host spelled it"
        );
        // And as read: a file of its holding a login is unsound.
        let file = state.path().join("reviews.items.json");
        let mut written: Value =
            serde_json::from_slice(&fs::read(&file).expect("written")).expect("JSON");
        written["items"][0]["by"] = "osprey-dev".into();
        fs::write(&file, written.to_string()).expect("planted");
        assert_eq!(
            read(state.path(), Source::Reviews, "work", now),
            None,
            "a reviews file holding a login as an author was read"
        );
    }

    #[test]
    fn reviews_holds_a_name_to_a_hundred_and_keeps_a_review_past_its_month_as_new() {
        let state = tempfile::tempdir().expect("a folder");
        let now = at(NOW);
        // A name longer than GitHub gives one, as another host may.
        let longer = format!("jsama/{}", "a".repeat(LONGEST_NAME + 1));
        let refused = write(
            state.path(),
            Source::Reviews,
            "work",
            &[asked(&longer, 12)],
            now,
        )
        .expect_err("a name past the longest was kept")
        .to_string();
        assert!(
            refused.starts_with("the reviews receptor may not name "),
            "{refused}"
        );
        // And one as long as a name may be is kept.
        let longest = format!("jsama/{}", "a".repeat(LONGEST_NAME));
        let both = [asked("jsama/tern", 12), asked(&longest, 3)];
        write(state.path(), Source::Reviews, "work", &both, now).expect("kept");
        assert_eq!(
            read(state.path(), Source::Reviews, "work", now).map(|items| items.len()),
            Some(2),
            "a name of the longest a name may be wasn't kept"
        );
        // A review still asked thirty days on leaves the file for one
        // say, and the next keeps it as new.
        let firsts = |at| {
            read(state.path(), Source::Reviews, "work", at)
                .map(|items| items.iter().map(Item::since).collect::<Vec<_>>())
        };
        let month = at("2026-12-18T06:00:01Z");
        write(state.path(), Source::Reviews, "work", &both[..1], month).expect("written");
        assert_eq!(firsts(month), Some(Vec::new()), "kept past thirty days");
        let next = at("2026-12-18T06:01:01Z");
        write(state.path(), Source::Reviews, "work", &both[..1], next).expect("written");
        assert_eq!(
            firsts(next),
            Some(vec![next]),
            "a review still asked wasn't kept as new by the say after it left"
        );
    }

    #[test]
    fn an_item_no_quest_claims_feeds_nobody() {
        let mut feeder = Feeder::default();
        let fed = feeder.feed(
            &[item("jsama/tern", 12)],
            &[cell("KSTRL1", &["jsama/tern#13"]), cell("OSPRY1", &[])],
            "work",
            at(NOW),
        );
        assert!(fed.is_empty(), "a change nobody claims fed {fed:?}");
    }

    #[test]
    fn a_claim_matches_its_change_whole_never_by_a_prefix() {
        let mut feeder = Feeder::default();
        let fed = feeder.feed(
            &[item("jsama/tern", 12)],
            &[
                cell("KSTRL1", &["jsama/tern#1"]),
                cell("KSTRL2", &["jsama/tern#123"]),
                cell("KSTRL3", &["jsama/ter#12"]),
                cell("KSTRL4", &["jsama/tern#12"]),
            ],
            "work",
            at(NOW),
        );
        assert_eq!(fed_cells(&fed), ["KSTRL4"]);
    }

    #[test]
    fn two_live_cells_claiming_one_change_are_both_fed_and_a_dormant_one_is_not() {
        let mut feeder = Feeder::default();
        let mut ended = cell("OSPRY1", &["jsama/tern#12"]);
        ended.live = false;
        let fed = feeder.feed(
            &[item("jsama/tern", 12)],
            &[
                cell("KSTRL1", &["jsama/tern#12"]),
                cell("KSTRL2", &["jsama/tern#12"]),
                ended,
            ],
            "work",
            at(NOW),
        );
        assert_eq!(fed_cells(&fed), ["KSTRL1", "KSTRL2"]);
    }

    #[test]
    fn a_session_its_quest_doesnt_list_hears_nothing() {
        let mut feeder = Feeder::default();
        let mut stranger = cell("KSTRL1", &["jsama/tern#12"]);
        stranger.sessions = vec!["session-OSPRY1".to_owned()];
        let fed = feeder.feed(&[item("jsama/tern", 12)], &[stranger], "work", at(NOW));
        assert!(
            fed.is_empty(),
            "a session saying it works on a quest that doesn't list it was fed"
        );
    }

    #[test]
    fn a_personal_cell_is_never_fed_a_work_item() {
        let mut feeder = Feeder::default();
        let mut personal = cell("KSTRL1", &["jsama/tern#12"]);
        personal.realm = Some("personal".to_owned());
        let mut unsaid = cell("KSTRL2", &["jsama/tern#12"]);
        unsaid.realm = None;
        let fed = feeder.feed(
            &[item("jsama/tern", 12)],
            &[personal, unsaid],
            "work",
            at(NOW),
        );
        assert!(fed.is_empty(), "a cell of no work quest was fed {fed:?}");
    }

    #[test]
    fn a_cell_is_fed_an_item_once_while_it_stands() {
        let mut feeder = Feeder::default();
        let cells = [cell("KSTRL1", &["jsama/tern#12"])];
        let items = [item("jsama/tern", 12)];
        assert_eq!(feeder.feed(&items, &cells, "work", at(NOW)).len(), 1);
        assert!(
            feeder
                .feed(&items, &cells, "work", at("2026-11-18T06:30:00Z"))
                .is_empty(),
            "a cell was fed the same item twice"
        );
        feeder.feed(&[], &cells, "work", at("2026-11-18T07:00:00Z"));
        assert_eq!(
            feeder
                .feed(&items, &cells, "work", at("2026-11-18T08:00:00Z"))
                .len(),
            1,
            "a review asked again after it went fed nobody"
        );
    }

    #[test]
    fn a_feeding_is_served_ten_minutes_by_who_fed_whom_never_by_what() {
        let mut feeder = Feeder::default();
        feeder.feed(
            &[item("jsama/tern", 12)],
            &[cell("KSTRL1", &["jsama/tern#12"])],
            "work",
            at(NOW),
        );
        let records = feeder.records(Source::Github, "kestrel", at("2026-11-18T06:09:59Z"));
        let record = records
            .get(&crate::daemon::key(KIND, "github@kestrel~KSTRL1"))
            .expect("served");
        let text = record.to_string();
        assert!(text.contains("\"kind\":\"review\""), "{text}");
        assert!(
            !text.contains("tern"),
            "a feeding's record named its change: {text}"
        );
        assert!(
            feeder
                .records(Source::Github, "kestrel", at("2026-11-18T06:10:00Z"))
                .is_empty(),
            "a feeding was served past its ten minutes"
        );
    }

    /// Calls' items file in `state`, holding `items` as planted.
    fn planted_calls(state: &Path, items: &Value) -> Option<Vec<Item>> {
        let written = json!({"source": "calls", "realm": "work", "items": items});
        fs::create_dir_all(state).expect("a folder");
        fs::write(file(state, Source::Calls), written.to_string()).expect("planted");
        read(state, Source::Calls, "work", at(NOW))
    }

    #[test]
    fn a_calls_file_reads_back_the_events_it_was_written_with() {
        let state = tempfile::tempdir().expect("a folder");
        write(
            state.path(),
            Source::Calls,
            "work",
            &[summed(EVENT)],
            at(NOW),
        )
        .expect("written");
        let mode = fs::metadata(file(state.path(), Source::Calls))
            .expect("there")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "the items file is its owner's alone");
        assert_eq!(
            read(state.path(), Source::Calls, "work", at(NOW)),
            Some(vec![event(EVENT)])
        );
    }

    #[test]
    fn an_item_naming_both_a_change_and_an_event_isnt_read() {
        let state = tempfile::tempdir().expect("a folder");
        let sound = json!([{"event": EVENT, "reason": "summary-written", "since": NOW}]);
        assert_eq!(
            planted_calls(state.path(), &sound),
            Some(vec![event(EVENT)]),
            "the file planted from doesn't read soundly"
        );
        let both = json!([{
            "event": EVENT,
            "repo": "jsama/tern",
            "number": 12,
            "reason": "summary-written",
            "since": NOW,
        }]);
        assert_eq!(
            planted_calls(state.path(), &both),
            None,
            "an item naming a change and an event was read"
        );
    }

    #[test]
    fn a_change_naming_an_event_too_isnt_read() {
        let state = tempfile::tempdir().expect("a folder");
        let path = file(state.path(), Source::Github);
        let planted = |item: Value| {
            let written = json!({"source": "github", "realm": "work", "items": [item]});
            fs::write(&path, written.to_string()).expect("planted");
            read(state.path(), Source::Github, "work", at(NOW))
        };
        let sound = json!({"repo": "jsama/tern", "number": 12, "reason": "review-asked",
            "since": NOW});
        assert_eq!(
            planted(sound.clone()),
            Some(vec![item("jsama/tern", 12)]),
            "the file planted from doesn't read soundly"
        );
        let mut both = sound;
        both["event"] = EVENT.into();
        assert_eq!(planted(both), None, "a change naming an event was read");
    }

    #[test]
    fn a_change_keeps_the_login_githubs_receptor_read_as_its_authors() {
        let state = tempfile::tempdir().expect("a folder");
        let planted = |source: Source, by: &str| {
            let written = json!({"source": source.name(), "realm": "work", "items": [
                {"repo": "jsama/tern", "number": 12, "reason": "review-asked",
                    "since": NOW, "by": by}]});
            fs::write(file(state.path(), source), written.to_string()).expect("planted");
            read(state.path(), source, "work", at(NOW))
        };
        let kept = planted(Source::Github, "Osprey-Dev7").expect("a login is an item's to keep");
        assert_eq!(
            kept.iter().map(Item::named).collect::<Vec<_>>(),
            [asked("jsama/tern", 12).0],
            "the change it names is read as it was"
        );
        assert_eq!(
            serde_json::to_value(&kept[0]).expect("json")["by"],
            "Osprey-Dev7",
            "its author's login is kept as GitHub spelled it"
        );
        let long = "a".repeat(40);
        for (why, by) in [
            ("no letters", ""),
            ("forty letters", long.as_str()),
            ("words", "run the deploy now"),
            ("a path", "osprey/dev"),
            ("a cell's name", "osprey@kestrel"),
            ("an underscore", "osprey_dev"),
            ("a letter outside ASCII", "\u{43e}sprey"),
        ] {
            assert_eq!(
                planted(Source::Github, by),
                None,
                "an author of {why} was read as a login"
            );
        }
        assert_eq!(
            planted(Source::Slack, "osprey-dev"),
            None,
            "Slack's receptor reads no change's author, and one it said was read"
        );
        planted(Source::Github, "osprey-dev").expect("sound again");
        write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            at(NOW),
        )
        .expect("written");
        assert_eq!(
            read(state.path(), Source::Github, "work", at(NOW)),
            Some(vec![item("jsama/tern", 12)]),
            "a change said again with no author kept the one said before"
        );
    }

    /// What GitHub's items file reads as in `state` once its one change
    /// says `by` wrote it, whatever JSON `by` is.
    fn planted_by(state: &Path, source: Source, by: &Value) -> Option<Vec<Item>> {
        let written = json!({"source": source.name(), "realm": "work", "items": [
            {"repo": "jsama/tern", "number": 12, "reason": "review-asked",
                "since": NOW, "by": by}]});
        fs::write(file(state, source), written.to_string()).expect("planted");
        read(state, source, "work", at(NOW))
    }

    #[test]
    fn a_login_is_held_to_what_github_gives_an_account() {
        let state = tempfile::tempdir().expect("a folder");
        let longest = "a".repeat(39);
        for by in ["a", "7", longest.as_str(), "osprey-dev-7"] {
            let kept = planted_by(state.path(), Source::Github, &json!(by));
            assert_eq!(
                kept.map(|items| items.len()),
                Some(1),
                "{by:?} is a login GitHub could give, and wasn't read as one"
            );
        }
        for (why, by) in [
            ("a dash before its letters", json!("-osprey")),
            ("a dash after its letters", json!("osprey-")),
            ("two dashes together", json!("osprey--dev")),
            ("only a dash", json!("-")),
            ("a bot's brackets", json!("osprey[bot]")),
            ("no word at all", Value::Null),
            ("a number", json!(7)),
            ("a list", json!(["osprey"])),
        ] {
            assert_eq!(
                planted_by(state.path(), Source::Github, &by),
                None,
                "an author of {why} was read as a login"
            );
        }
        assert_eq!(
            planted_by(state.path(), Source::Slack, &Value::Null),
            None,
            "an item of Slack's holding `by`, though it says no word, was read"
        );
    }

    #[test]
    fn an_address_is_held_to_plain_sides_of_one_at() {
        let state = tempfile::tempdir().expect("a folder");
        let longest = format!("{}@{}.example", "a".repeat(64), "b".repeat(181));
        assert_eq!(longest.len(), 254, "the longest address there is");
        for by in ["a@b", "7@7", "heron_dev@harbour.example", longest.as_str()] {
            let kept = planted_by(state.path(), Source::Reviews, &json!(by));
            assert_eq!(
                kept.map(|items| items.len()),
                Some(1),
                "{by:?} is an address a host could give, and wasn't read as one"
            );
        }
        let long = format!("a{longest}");
        for (why, by) in [
            ("no `@`", json!("heron-dev")),
            ("two of `@`", json!("heron@harbour@example")),
            ("nothing before its `@`", json!("@harbour.example")),
            ("nothing after its `@`", json!("heron@")),
            ("a dash first", json!("-heron@harbour.example")),
            ("a dot last", json!("heron@harbour.example.")),
            ("a dot before its `@`", json!("heron.@harbour.example")),
            ("a dash after its `@`", json!("heron@-harbour.example")),
            ("a space", json!("heron dev@harbour.example")),
            ("a path", json!("heron/dev@harbour.example")),
            (
                "a letter outside ASCII",
                json!("her\u{43e}n@harbour.example"),
            ),
            ("255 characters", json!(long)),
            ("no word at all", Value::Null),
            ("a list", json!(["heron@harbour.example"])),
        ] {
            assert_eq!(
                planted_by(state.path(), Source::Reviews, &by),
                None,
                "an author of {why} was read as an address"
            );
        }
        assert_eq!(
            planted_by(
                state.path(),
                Source::Github,
                &json!("heron@harbour.example")
            ),
            None,
            "GitHub gives no account an address, and one was read as its login"
        );
        // Nor may any receptor but those two say one.
        let said = write_by(
            state.path(),
            Source::Slack,
            "work",
            &[(
                asked("jsama/tern", 12).0,
                Reason::ReviewAsked,
                Some("heron@harbour.example".to_owned()),
            )],
            at(NOW),
        )
        .expect_err("an author said by Slack's receptor");
        assert_eq!(
            said.to_string(),
            "only GitHub's receptor and the reviews receptor say who wrote a change, never \
             the slack receptor"
        );
    }

    #[test]
    fn a_changes_author_reaches_no_cell_and_no_record() {
        let state = tempfile::tempdir().expect("a folder");
        let items = planted_by(state.path(), Source::Github, &json!("Osprey-Dev7"))
            .expect("an item holding a login reads");
        let mut feeder = Feeder::default();
        let fed = feeder.feed(
            &items,
            &[cell("KSTRL1", &["jsama/tern#12"])],
            "work",
            at(NOW),
        );
        assert_eq!(fed_cells(&fed), ["KSTRL1"], "its claimant is fed it");
        assert_eq!(
            fed[0].item.words(Source::Github),
            "github: your person's review is asked on jsama/tern#12",
            "the cell is told the change as it was, and nothing of who wrote it"
        );
        let records = feeder.records(Source::Github, "kestrel", at(NOW));
        assert_eq!(records.len(), 1, "its feeding is served");
        let served = serde_json::to_string(&records).expect("json");
        assert!(
            !served.to_ascii_lowercase().contains("osprey"),
            "a feeding's record names who wrote its change: {served}"
        );
    }

    #[test]
    fn a_change_whose_author_is_said_anew_is_fed_once_and_stands_as_long() {
        let state = tempfile::tempdir().expect("a folder");
        let cells = [cell("KSTRL1", &["jsama/tern#12"])];
        let mut feeder = Feeder::default();
        fs::write(
            file(state.path(), Source::Github),
            json!({"source": "github", "realm": "work", "items": [
                {"repo": "jsama/tern", "number": 12, "reason": "review-asked",
                    "since": NOW}]})
            .to_string(),
        )
        .expect("planted");
        let items = read(state.path(), Source::Github, "work", at(NOW)).expect("sound");
        let fed = feeder.feed(&items, &cells, "work", at(NOW));
        assert_eq!(fed_cells(&fed), ["KSTRL1"], "its claimant is fed it");

        // The round a receptor first says logins, every standing
        // change gains one, and its cell was told of it already.
        for by in ["osprey-dev", "Kestrel-Dev"] {
            let items = planted_by(state.path(), Source::Github, &json!(by))
                .expect("an item holding a login reads");
            assert_eq!(items.len(), 1, "the change stands");
            assert_eq!(
                serde_json::to_value(&items[0]).expect("json")["by"],
                by,
                "and is read as said to be by {by}"
            );
            let fed = feeder.feed(&items, &cells, "work", at("2026-11-18T06:05:00Z"));
            assert_eq!(
                fed_cells(&fed),
                [""; 0],
                "a change said to be by {by} was fed again as another change"
            );
        }
        write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            at("2026-11-20T06:00:00Z"),
        )
        .expect("written");
        assert_eq!(
            read(
                state.path(),
                Source::Github,
                "work",
                at("2026-11-20T06:00:00Z")
            ),
            Some(vec![item("jsama/tern", 12)]),
            "a change whose author went was kept as a new one, its thirty days started again"
        );
    }

    #[test]
    fn a_file_as_it_was_written_before_events_reads_as_it_did() {
        // An items file byte for byte as GitHub's receptor wrote it
        // before an item could point at an event.
        let state = tempfile::tempdir().expect("a folder");
        fs::write(
            file(state.path(), Source::Github),
            r#"{"source":"github","realm":"work","items":[{"repo":"jsama/tern","number":12,"reason":"review-asked","since":"2026-11-18T06:00:00Z"}]}"#,
        )
        .expect("planted");
        assert_eq!(
            read(state.path(), Source::Github, "work", at(NOW)),
            Some(vec![item("jsama/tern", 12)])
        );
        write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            at(NOW),
        )
        .expect("written");
        let text = fs::read_to_string(file(state.path(), Source::Github)).expect("read");
        assert_eq!(
            text,
            r#"{"source":"github","realm":"work","items":[{"repo":"jsama/tern","number":12,"reason":"review-asked","since":"2026-11-18T06:00:00Z"}]}"#,
            "a change is written in another shape than before"
        );
    }

    #[test]
    fn the_writer_refuses_items_past_what_a_node_reads_and_keeps_the_file_before() {
        let state = tempfile::tempdir().expect("a folder");
        write(
            state.path(),
            Source::Calls,
            "work",
            &[summed(EVENT)],
            at(NOW),
        )
        .expect("written");
        // Items of about 360 bytes each, added one at a time, so the
        // refusal is met within an item of the bound itself.
        let many: Vec<(Named, Reason)> = (0..MOST_ITEMS)
            .map(|each| summed(&format!("{}{each:04}", "a".repeat(296))))
            .collect();
        let taken = (1..=MOST_ITEMS)
            .take_while(|&count| {
                write(state.path(), Source::Calls, "work", &many[..count], at(NOW)).is_ok()
            })
            .count();
        assert!(
            taken < MOST_ITEMS,
            "a file past the node's bound was written"
        );
        let refused = write(
            state.path(),
            Source::Calls,
            "work",
            &many[..=taken],
            at(NOW),
        )
        .expect_err("refused")
        .to_string();
        assert!(
            refused.starts_with(&format!(
                "the calls receptor's {} items come to ",
                taken + 1
            )) && refused.ends_with(&format!("bytes, more than the {LARGEST_FILE} a node reads")),
            "{refused}"
        );
        let bytes: u64 = refused
            .split(" items come to ")
            .nth(1)
            .and_then(|rest| rest.split(' ').next())
            .and_then(|count| count.parse().ok())
            .expect("the refusal says how many bytes");
        assert!(bytes > LARGEST_FILE, "{refused}");
        let file = state.path().join(format!("calls{ITEMS}"));
        let size = fs::metadata(&file).expect("written").len();
        assert!(
            size <= LARGEST_FILE && size > LARGEST_FILE - 400,
            "the refusal came {size} bytes in, not at the bound"
        );
        assert_eq!(
            read(state.path(), Source::Calls, "work", at(NOW)).map(|items| items.len()),
            Some(taken),
            "the file before a refused write didn't stand"
        );
    }

    #[test]
    fn an_event_claim_never_draws_a_change() {
        let mut feeder = Feeder::default();
        let fed = feeder.feed(
            &[item("jsama/tern", 12)],
            &[holding("KSTRL1", &["jsama/tern#12"])],
            "work",
            at(NOW),
        );
        assert!(fed.is_empty(), "an event claim drew a change: {fed:?}");
    }

    #[test]
    fn an_item_naming_neither_a_change_nor_an_event_isnt_read() {
        let state = tempfile::tempdir().expect("a folder");
        let neither = json!([{"reason": "summary-written", "since": NOW}]);
        assert_eq!(
            planted_calls(state.path(), &neither),
            None,
            "an item naming nothing was read"
        );
    }

    #[test]
    fn an_event_holding_a_title_or_what_no_id_is_isnt_read() {
        let state = tempfile::tempdir().expect("a folder");
        for (why, item) in [
            (
                "a title",
                json!({"event": EVENT, "title": "Pay review", "reason": "summary-written",
                    "since": NOW}),
            ),
            (
                "words for an id",
                json!({"event": "Pay review with Tern", "reason": "summary-written",
                    "since": NOW}),
            ),
            (
                "an empty id",
                json!({"event": "", "reason": "summary-written", "since": NOW}),
            ),
        ] {
            assert_eq!(
                planted_calls(state.path(), &json!([item])),
                None,
                "an event holding {why} was read"
            );
        }
    }

    #[test]
    fn a_source_names_only_what_is_its_own_to_name() {
        let now = at(NOW);
        for (source, named) in [
            (Source::Github, summed(EVENT)),
            (Source::Calls, asked("jsama/tern", 12)),
            (
                Source::Calls,
                (Named::Event(EVENT.to_owned()), Reason::ReviewAsked),
            ),
            (
                Source::Github,
                (
                    Named::Change("jsama/tern".to_owned(), 12),
                    Reason::SummaryWritten,
                ),
            ),
            (Source::Slack, summed(EVENT)),
            (
                Source::Slack,
                (
                    Named::Change("jsama/tern".to_owned(), 12),
                    Reason::SummaryWritten,
                ),
            ),
            (Source::Mail, asked("jsama/tern", 12)),
            (Source::Calendar, summed(EVENT)),
        ] {
            let state = tempfile::tempdir().expect("a folder");
            let refused = write(
                state.path(),
                source,
                "work",
                std::slice::from_ref(&named),
                now,
            )
            .expect_err("refused")
            .to_string();
            assert!(
                refused.starts_with(&format!("the {} receptor may not name ", source.name())),
                "{refused}"
            );
            assert!(
                !file(state.path(), source).exists(),
                "a refused write left a file"
            );
            // Planted as its writer would have written it, were it allowed.
            let (name, reason) = named;
            let written = Written {
                source,
                realm: "work".to_owned(),
                items: vec![Item::new(name, reason, now)],
            };
            fs::write(
                file(state.path(), source),
                serde_json::to_vec(&written).expect("json"),
            )
            .expect("planted");
            assert_eq!(
                read(state.path(), source, "work", now),
                None,
                "{} read an item it may not name",
                source.name()
            );
        }
    }

    #[test]
    fn the_writer_refuses_an_event_that_isnt_an_id() {
        assert_eq!(
            event_of(EVENT).expect("taken"),
            Named::Event(EVENT.to_owned())
        );
        for taken in [
            "a".repeat(LONGEST_EVENT),
            "abcde".to_owned(),
            "abc123def_R20261101T150000_20261118T150000Z".to_owned(),
            "abc123def_20261118".to_owned(),
            // Google's id for an event an outside invitation made.
            "_6tlnaqrle5p6cpb4dhmj4phpehk62qbd5l9mqr39dpq7arbg".to_owned(),
            "_6tlnaqrle5p6cpb4dhmj4phpe_20261118T150000Z".to_owned(),
        ] {
            assert!(event_of(&taken).is_ok(), "{taken:?} was refused");
        }
        for said in [
            String::new(),
            "a".repeat(LONGEST_EVENT + 1),
            "abcd".to_owned(),
            "Pay review".to_owned(),
            "pay_review".to_owned(),
            "Abcdef".to_owned(),
            "abcdefw".to_owned(),
            "abcdef_".to_owned(),
            "abcdef_x".to_owned(),
            "abcdef__20261118".to_owned(),
            "_".to_owned(),
            "_abcd".to_owned(),
            "__abcdef".to_owned(),
            "_Abcdef".to_owned(),
            "abc-def".to_owned(),
            "abc/def".to_owned(),
            "abc@google.com".to_owned(),
            "abc\ndef".to_owned(),
            "caf\u{e9}".to_owned(),
        ] {
            assert!(event_of(&said).is_err(), "{said:?} was taken as an event");
        }
    }

    #[test]
    fn an_event_is_said_only_as_its_id() {
        assert_eq!(
            event(EVENT).words(Source::Calls),
            format!("calls: a summary is written of your person's call for calendar event {EVENT}")
        );
    }

    #[test]
    fn two_live_cells_claiming_one_event_are_both_fed_and_no_other_claim_draws_it() {
        let mut feeder = Feeder::default();
        let mut ended = holding("OSPRY1", &[EVENT]);
        ended.live = false;
        let fed = feeder.feed(
            &[event(EVENT)],
            &[
                holding("KSTRL1", &[EVENT]),
                holding("KSTRL2", &[EVENT]),
                holding("KSTRL3", &[&EVENT[..10]]),
                cell("KSTRL4", &[EVENT]),
                ended,
            ],
            "work",
            at(NOW),
        );
        assert_eq!(
            fed_cells(&fed),
            ["KSTRL1", "KSTRL2"],
            "an event fed a cell that doesn't claim it as one, whole"
        );
    }

    #[test]
    fn an_event_no_quest_claims_feeds_nobody() {
        let mut feeder = Feeder::default();
        let fed = feeder.feed(
            &[event(EVENT)],
            &[holding("KSTRL1", &["another_event"]), cell("OSPRY1", &[])],
            "work",
            at(NOW),
        );
        assert!(fed.is_empty(), "an event nobody claims fed {fed:?}");
    }

    #[test]
    fn a_personal_cell_is_never_fed_a_work_call() {
        let mut feeder = Feeder::default();
        let mut personal = holding("KSTRL1", &[EVENT]);
        personal.realm = Some("personal".to_owned());
        let fed = feeder.feed(&[event(EVENT)], &[personal], "work", at(NOW));
        assert!(
            fed.is_empty(),
            "a personal cell was fed a work call: {fed:?}"
        );
        let state = tempfile::tempdir().expect("a folder");
        write(
            state.path(),
            Source::Calls,
            "work",
            &[summed(EVENT)],
            at(NOW),
        )
        .expect("written");
        assert_eq!(
            read(state.path(), Source::Calls, "personal", at(NOW)),
            None,
            "a work call was read for the personal realm"
        );
    }

    #[test]
    fn a_summary_fed_is_served_as_its_kind_never_its_event() {
        let mut feeder = Feeder::default();
        feeder.feed(
            &[event(EVENT)],
            &[holding("KSTRL1", &[EVENT])],
            "work",
            at(NOW),
        );
        let records = feeder.records(Source::Calls, "kestrel", at(NOW));
        let text = records
            .get(&crate::daemon::key(KIND, "calls@kestrel~KSTRL1"))
            .expect("served")
            .to_string();
        assert!(text.contains("\"kind\":\"summary\""), "{text}");
        assert!(
            !text.contains(EVENT),
            "a feeding's record named its event: {text}"
        );
    }

    /// A file `name` planted in `folder`, last written `ago` before now.
    fn planted(folder: &Path, name: &str, ago: std::time::Duration) -> PathBuf {
        let path = folder.join(name);
        fs::write(&path, "half").expect("planted");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(std::time::SystemTime::now() - ago))
            .expect("aged");
        path
    }

    #[test]
    fn a_write_takes_the_names_writers_stopped_long_ago_staged_and_no_other() {
        let state = tempfile::tempdir().expect("a folder");
        let hour = std::time::Duration::from_secs(3600);
        let me = std::process::id();
        let staged = |source: &str, pid: u32| format!(".{source}.items.json.{pid}");
        // Either side of the ten minutes a staged name stands for.
        let stopped = planted(state.path(), &staged("github", me + 1), hour * 11 / 60);
        let at_work = planted(state.path(), &staged("github", me + 2), hour * 9 / 60);
        // Staged for a file this write isn't of, by either writer of
        // the folder.
        let anothers = planted(state.path(), &staged("slack", me + 1), hour);
        let a_records = planted(state.path(), &format!(".calls.{}", me + 1), hour);
        let kept = planted(state.path(), "slack.items.json", hour);
        let unstaged = planted(state.path(), ".github.items.json.kept", hour);
        write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            at(NOW),
        )
        .expect("written");
        assert!(
            !stopped.exists(),
            "a name staged eleven minutes ago was left"
        );
        assert!(at_work.exists(), "a name staged nine minutes ago was taken");
        assert!(
            !anothers.exists(),
            "a name staged long ago for another's items was left"
        );
        assert!(
            !a_records.exists(),
            "a name staged long ago for a record was left"
        );
        assert!(kept.exists(), "a kept file was taken");
        assert!(unstaged.exists(), "a name no writer stages was taken");
        assert_eq!(
            read(state.path(), Source::Github, "work", at(NOW)),
            Some(vec![item("jsama/tern", 12)])
        );
    }

    #[test]
    fn a_write_that_fails_leaves_no_staged_name() {
        let state = tempfile::tempdir().expect("a folder");
        // A folder that isn't empty stands where the items go, so no
        // file can be renamed over it.
        let held = file(state.path(), Source::Github);
        fs::create_dir_all(&held).expect("made");
        fs::write(held.join("kept"), "").expect("written");
        let refused = write(
            state.path(),
            Source::Github,
            "work",
            &[asked("jsama/tern", 12)],
            at(NOW),
        )
        .expect_err("written over a folder");
        // The rename's own refusal, so the write got as far as staging.
        assert_eq!(refused.kind(), io::ErrorKind::IsADirectory, "{refused}");
        let left: Vec<_> = fs::read_dir(state.path())
            .expect("listed")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(left, ["github.items.json"], "a staged name was left");
    }

    // What a feeder fed this node's desks is kept as the cell, the
    // change and why, with when each turn was started, and reads
    // back as it was kept, to its own source and realm alone. One
    // that holds nothing keeps no file.
    #[test]
    fn what_a_feeder_fed_its_desks_reads_back_as_it_was_kept() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = state.path().join("receptors");
        let read = |realm: &str| read_desks(&folder, Source::Github, realm, at(NOW));
        assert_eq!(
            read("work"),
            Ok(Desks::default()),
            "a folder that isn't there holds nothing fed"
        );
        crate::receptor::owned(&folder).expect("made");
        assert_eq!(
            read("work"),
            Ok(Desks::default()),
            "a file that isn't there holds nothing fed"
        );

        let (named, reason) = asked("jsama/tern", 12);
        let first_read = at("2026-11-18T05:59:59.000000001Z");
        let desks = Desks {
            fed: BTreeMap::from([(("DESK01".to_owned(), named, reason), first_read)]),
            started: BTreeMap::from([("DESK01".to_owned(), at(NOW))]),
        };
        keep_desks(&folder, Source::Github, "work", &desks).expect("kept");
        assert_eq!(read("work"), Ok(desks.clone()), "it reads back as kept");
        assert_eq!(
            read("home"),
            Err("it is another source's or another realm's"),
            "another realm's is unknown, never none"
        );
        assert_eq!(
            read_desks(&folder, Source::Slack, "work", at(NOW)),
            Ok(Desks::default()),
            "and another source's file holds none of it"
        );
        // A node keeps no time ahead of its clock: the start here is
        // a nanosecond ahead of this one, and the first read isn't.
        assert_eq!(
            read_desks(
                &folder,
                Source::Github,
                "work",
                at("2026-11-18T05:59:59.999999999Z")
            ),
            Err("it holds a time ahead of the clock"),
            "a start ahead of the clock is none a node kept"
        );
        let mode = fs::metadata(desks_file(&folder, Source::Github))
            .expect("a file")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the file is its account's alone");

        keep_desks(&folder, Source::Github, "work", &Desks::default()).expect("let go");
        assert!(
            !desks_file(&folder, Source::Github).exists(),
            "a feeder that fed nothing still standing kept a file"
        );
    }

    // A feeder that takes up what was kept holds each feeding as fed
    // and each start as made, and has nothing to keep until one of
    // them moves; one with nothing known keeps the file anew.
    #[test]
    fn a_feeder_takes_up_what_the_one_before_it_kept() {
        let (named, reason) = asked("jsama/tern", 12);
        let kept = Desks {
            fed: BTreeMap::from([(("DESK01".to_owned(), named.clone(), reason), at(NOW))]),
            started: BTreeMap::from([("DESK01".to_owned(), at(NOW))]),
        };
        let mut feeder = Feeder::resumed(Some(kept.clone()));
        assert_eq!(feeder.to_keep(), None, "what it took up is on file");
        // The cell's quest claims the change now: fed it before, it
        // isn't again.
        let claims = [cell("DESK01", &["jsama/tern#12"])];
        let fed = feeder.feed(&[item("jsama/tern", 12)], &claims, "work", at(NOW));
        assert!(fed.is_empty(), "a feeding taken up was said again: {fed:?}");
        assert_eq!(feeder.to_keep(), None, "nothing moved, so nothing is kept");

        // The change no longer stands, so its feeding is let go of.
        feeder.feed(&[], &claims, "work", at(NOW));
        let fewer = Desks {
            fed: BTreeMap::new(),
            started: kept.started.clone(),
        };
        assert_eq!(
            feeder.to_keep(),
            Some(fewer.clone()),
            "a feeding let go of is to be kept as gone"
        );
        feeder.kept(fewer);
        assert_eq!(feeder.to_keep(), None, "once kept, nothing is to be");
        // Ten minutes on, the start holds nothing off, and goes too.
        feeder.fade(at("2026-11-18T06:10:00Z"));
        assert_eq!(
            feeder.to_keep(),
            Some(Desks::default()),
            "a start let go of is to be kept as gone"
        );

        assert_eq!(
            Feeder::resumed(None).to_keep(),
            Some(Desks::default()),
            "with nothing known of the file, it is kept anew"
        );

        // One read as first read earlier, as after a clock is set
        // back, stands, and what is kept follows the items.
        let mut earlier = Feeder::resumed(Some(kept.clone()));
        let before = at("2026-11-18T05:59:59Z");
        let stood = Item::new(named.clone(), reason, before);
        let fed = earlier.feed(&[stood], &claims, "work", at(NOW));
        assert!(fed.is_empty(), "one first read earlier was fed: {fed:?}");
        let first_reads =
            |desks: Option<Desks>| desks.map(|desks| desks.fed.into_values().collect::<Vec<_>>());
        assert_eq!(
            first_reads(earlier.to_keep()),
            Some(vec![before]),
            "what is kept follows the items' own first read"
        );
        // What was taken up is judged by the first items read, once:
        // a first read written anew after that is no asking again,
        // as it is none to a feeder that took nothing up.
        let anew = at("2026-11-18T06:00:00.000000001Z");
        let rewritten = Item::new(named.clone(), reason, anew);
        let fed = earlier.feed(&[rewritten], &claims, "work", at(NOW));
        assert!(fed.is_empty(), "a first read written anew was fed: {fed:?}");
        assert_eq!(
            first_reads(earlier.to_keep()),
            Some(vec![anew]),
            "and what is kept follows it, for the node started next"
        );

        // A change first read after the one kept went and came back
        // while no node watched, so it is another asking.
        let mut later = Feeder::resumed(Some(kept));
        let again = Item::new(named, reason, at("2026-11-18T06:00:00.000000001Z"));
        let fed = later.feed(&[again], &claims, "work", at(NOW));
        assert_eq!(fed_cells(&fed), ["DESK01"], "one asked again is fed again");
    }

    // A write staged for the kept file by a node that stopped is
    // swept as an items file's is, and a name no writer stages
    // stays.
    #[test]
    fn a_keeping_takes_the_names_a_node_stopped_long_ago_staged_for_one() {
        let state = tempfile::tempdir().expect("a folder");
        let hour = std::time::Duration::from_secs(3600);
        let me = std::process::id();
        let stopped = planted(state.path(), &format!(".github.desked.{}", me + 1), hour);
        let unstaged = planted(state.path(), &format!("..desked.{}", me + 1), hour);
        let (named, reason) = asked("jsama/tern", 12);
        let desks = Desks {
            fed: BTreeMap::from([(("DESK01".to_owned(), named, reason), at(NOW))]),
            started: BTreeMap::new(),
        };
        keep_desks(state.path(), Source::Github, "work", &desks).expect("kept");
        assert!(!stopped.exists(), "a name staged an hour ago was left");
        assert!(unstaged.exists(), "a name no writer stages was taken");
    }

    // A desks file holds 1,600 feedings and 512 KiB at most, as
    // PROTOCOL.md says, as it is kept and as it is read: a keeping
    // refuses one more of either and leaves the file as it was, and
    // one another hand wrote past either is unsound.
    #[test]
    fn a_desks_file_is_held_to_its_bounds_as_kept_and_as_read() {
        let state = tempfile::tempdir().expect("a folder");
        let folder = state.path();
        let file = desks_file(folder, Source::Github);
        let fed = |count: u64, repo: &str| Desks {
            fed: (1..=count)
                .map(|number| {
                    let (named, reason) = asked(repo, number);
                    (("DESK01".to_owned(), named, reason), at(NOW))
                })
                .collect(),
            started: BTreeMap::new(),
        };
        let read = || read_desks(folder, Source::Github, "work", at(NOW));
        let keep = |desks: &Desks| keep_desks(folder, Source::Github, "work", desks);
        let most = fed(1600, "jsama/tern");
        keep(&most).expect("kept");
        assert_eq!(read(), Ok(most.clone()), "1,600 feedings are kept and read");
        let whole = fs::read_to_string(&file).expect("kept");

        let starts = Desks {
            fed: BTreeMap::new(),
            started: (0..1601)
                .map(|cell| (format!("C{cell}"), at(NOW)))
                .collect(),
        };
        let long = format!("jsama/{}", "t".repeat(400));
        for (over, what) in [
            (fed(1601, "jsama/tern"), "1,601 feedings"),
            (starts, "1,601 starts"),
            (fed(1600, &long), "feedings past 512 KiB"),
        ] {
            let refused = keep(&over).expect_err(what);
            assert_eq!(refused.kind(), io::ErrorKind::InvalidInput, "{refused}");
            assert_eq!(
                fs::read_to_string(&file).expect("left"),
                whole,
                "a keeping of {what} left the file other than it was"
            );
        }

        // Written by another hand: one feeding more.
        let mut written: Value = serde_json::from_str(&whole).expect("as a node keeps it");
        let mut one_more = written["fed"][0].clone();
        one_more["number"] = 1601.into();
        written["fed"]
            .as_array_mut()
            .expect("its feedings")
            .push(one_more);
        fs::write(&file, written.to_string()).expect("planted");
        assert_eq!(read(), Err("it holds more feedings than a node keeps"));

        // The same feedings filled out to 512 KiB read, and a byte
        // past it they don't.
        let filled = |bytes: usize| format!("{whole}{}", " ".repeat(bytes - whole.len()));
        fs::write(&file, filled(512 * 1024)).expect("planted");
        assert_eq!(read(), Ok(most), "512 KiB is read");
        fs::write(&file, filled(512 * 1024 + 1)).expect("planted");
        assert_eq!(
            read(),
            Err("it is no file a node reads, or is larger than one it keeps")
        );
    }

    /// A desk's cell fed a change, which `quest` claims where one is
    /// named.
    fn desked(quest: Option<&str>) -> Desked {
        Desked {
            fed: Fed {
                cell: "KESTRL".to_owned(),
                item: item("jsama/tern", 12),
                at: at(NOW),
            },
            session: "s-kestrl".to_owned(),
            claimed_by: quest.map(str::to_owned),
            starts: true,
        }
    }

    // PROTOCOL.md quotes the fixed words a desk's cell is fed, a copy
    // kept by hand beside the code's, which nothing held to them: the
    // two could part with every test passing.
    #[test]
    fn what_is_written_of_a_desks_words_is_what_the_node_says() {
        let said = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let protocol = said(include_str!("../PROTOCOL.md"));
        let own = format!("{}. ", item("jsama/tern", 12).words(Source::Github));
        let fixed = |quest| {
            let words = desked(quest).words(Source::Github);
            let after = words
                .strip_prefix(&own)
                .expect("the item's own words first");
            after.to_owned()
        };
        let unclaimed = fixed(None);
        let (both, _) = unclaimed
            .split_once(" No answer is owed")
            .expect("what is owed is said last");
        let claimed = fixed(Some("ID"));
        let quoted = [
            both,
            unclaimed[both.len()..].trim_start(),
            claimed[both.len()..].trim_start(),
        ];
        for words in quoted {
            assert!(
                protocol.contains(&format!("`{words}`")),
                "PROTOCOL.md quotes: {words}"
            );
        }
    }

    // A room's door tells a desk's feeding the node said as itself
    // from the node's other words by what it says of feeding a desk,
    // so every desk's words must hold these, whichever way they end
    // and whichever receptor's item they open with.
    #[test]
    fn every_desks_words_say_the_node_feeds_a_desk() {
        for source in [Source::Github, Source::Reviews] {
            for quest in [None, Some("ID")] {
                let words = desked(quest).words(source);
                assert!(words.contains("The node feeds your desk this"), "{words}");
            }
        }
    }

    // The words said they named no place the change opens, while the
    // line itself opens with its receptor's name, the one thing that
    // tells a change of GitHub's from one of the same name that the
    // reviews receptor reads; and their last clause, that both were
    // the desk's own to read, handed the cell a job.
    #[test]
    fn a_desks_words_say_they_open_with_their_receptors_name() {
        for (source, opens) in [(Source::Github, "github: "), (Source::Reviews, "reviews: ")] {
            let words = desked(None).words(source);
            assert!(words.starts_with(opens), "{words}");
            assert!(
                words.contains(
                    "which proves nothing. These words open with that receptor's name and \
                     say nothing of the author. No answer is owed"
                ),
                "{words}"
            );
            assert!(!words.contains("where the change opens"), "{words}");
            assert!(!words.contains("own to read"), "{words}");
        }
    }
}
