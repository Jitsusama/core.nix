//! The Slack receptor: how many Slack messages wait on Joel, said to the
//! realm's mycelium node, which draws it as a cell on Slack's outside
//! network (mycelium's PROTOCOL.md, Receptors), and each change one of
//! them asks him to review, which the node feeds to the cell whose quest
//! claims it (PROTOCOL.md, Feeding). On 24 November a review request
//! reached Joel in a direct message and no cell heard it; this is so the
//! next one is heard.
//!
//! It's counted from what a round of slack-unreads already read, never
//! asked of Slack, so it adds no query and no token. Only counts, fixed
//! words and changes leave, each change as `owner/name#N` alone, with the
//! realm's owners so mycelium can refuse any other. A change is named
//! only from a link's own address, `https://HOST/OWNER/NAME/pull/N`, never
//! from its label, which a sender writes as they please; no text, sender,
//! conversation or id is ever an argument, so nothing a message says
//! reaches the node but the name of a change it links to. mycelium is run
//! by its store path, by the speaker every daemon's receptors share
//! (../receptor-say).
//!
//! Which hosts carry changes, and which owners are the realm's, are
//! declared by the machine's config alone, in `SLACK_RECEPTOR_HOSTS` and
//! `SLACK_RECEPTOR_OWNERS` (home.nix), never read from Slack. Each fails
//! closed: with no host or no owner nothing is said, a change of an owner
//! the realm doesn't list is named nowhere, and an owner listed for two
//! realms is named in neither.

use std::collections::HashSet;
use std::ffi::OsString;
use std::time::Duration;

use receptor_say::{Owners, Source, Speaker, State, Told, named};

use crate::messages::Raised;
use crate::unreads::{self, Said};

/// How late the node lets the receptor be before reading it failing.
/// slack-unreads asks Slack every half minute, but a round reading many
/// conversations runs longer, and Slack out of reach is said only after
/// two misses, so it's given four rounds.
pub const EVERY: Duration = Duration::from_secs(120);

/// An hour, in the messages' milliseconds.
const HOUR: u64 = 3_600_000;

/// The most changes that are named to mycelium, which keeps no more than
/// this for a receptor.
pub const MOST_ITEMS: usize = 200;

/// The longest host name DNS allows.
const LONGEST_HOST: usize = 253;

/// The hosts whose pull requests a link may name, as the machine declares
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hosts(Vec<String>);

impl Hosts {
    /// The hosts `declared` lists, separated by `,`: each of a host
    /// name's own letters, so none can hide a path, a port or a user. A
    /// value holding whitespace holds none, as `Owners` does.
    pub fn of(declared: &str) -> Self {
        if declared.contains(char::is_whitespace) {
            return Self(Vec::new());
        }
        Self(
            declared
                .split(',')
                .filter(|host| hosted(host))
                .map(str::to_ascii_lowercase)
                .collect(),
        )
    }

    fn hold(&self, host: &str) -> bool {
        self.0.iter().any(|one| one.eq_ignore_ascii_case(host))
    }
}

/// Whether `host` is a host name: letters, digits, `-` and `.`, with a
/// dot, opening with neither `-` nor `.`.
fn hosted(host: &str) -> bool {
    (1..=LONGEST_HOST).contains(&host.len())
        && host.contains('.')
        && !host.starts_with(['-', '.'])
        && host
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || b"-.".contains(&letter))
}

/// The messages still waiting on Joel: those held and not yet done.
fn waiting(said: &Said) -> impl Iterator<Item = &Raised> {
    said.messages
        .iter()
        .filter(|message| message.done.is_none())
}

/// What the receptor says of a round that read `said` at `now`, in
/// milliseconds: as `today`, the messages waiting on Joel; as `hour`,
/// those of them sent within the hour; and as `addressed`, all of them
/// again, since each is a direct message or a mention of him. It's failing
/// while Slack refused the sign-in or was out of reach, its counts then of
/// the messages still held.
pub fn told(said: &Said, now: u64) -> Told {
    let today = count(waiting(said));
    let within_the_hour = (now.saturating_sub(HOUR) + 1)..=now;
    let state = match said.state {
        unreads::State::Ok if today > 0 => State::Reading,
        unreads::State::Ok => State::Quiet,
        unreads::State::SignedOut | unreads::State::Unreachable => State::Failing,
    };
    Told {
        source: Source::Slack,
        state,
        hour: count(waiting(said).filter(|message| within_the_hour.contains(&message.at))),
        today,
        addressed: today,
    }
}

/// The changes the waiting messages link to, as `owner/name#N` spelled as
/// the link spells them, the newest message's first and at most
/// [`MOST_ITEMS`], each named once. A link on a host not declared, of an
/// owner not the realm's, or of anything but a pull request by its
/// number, is left out, so it can't make mycelium refuse the counts it's
/// said beside. Each is looked up in a set and the reading stops at the
/// most, so what a sender writes costs a round no more than its links.
pub fn asked(said: &Said, hosts: &Hosts, owners: &Owners) -> Vec<String> {
    reading(said, hosts, owners).0
}

/// Whether the messages waiting link more changes than the [`MOST_ITEMS`]
/// named, so some, the oldest, are left out. Anyone who can write to Joel
/// can link that many, pushing a real review request out, so the daemon
/// says it rather than drop one with no word.
pub fn crowded(said: &Said, hosts: &Hosts, owners: &Owners) -> bool {
    reading(said, hosts, owners).1
}

/// Whether the receptor's rounds were crowded, so it's said as crowding
/// starts rather than every round it lasts.
#[derive(Debug, Default)]
pub struct Crowding(bool);

impl Crowding {
    /// Whether a round `crowded` starts crowding, the one before it not.
    pub fn starts(&mut self, crowded: bool) -> bool {
        let starts = crowded && !self.0;
        self.0 = crowded;
        starts
    }
}

/// The changes named, as `asked`, and whether another was left out past
/// the most.
fn reading(said: &Said, hosts: &Hosts, owners: &Owners) -> (Vec<String>, bool) {
    let mut named: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for item in waiting(said)
        .flat_map(|message| message.links.iter())
        .filter_map(|link| spelled(link, hosts))
        .filter(|item| {
            item.split_once('/')
                .is_some_and(|(owner, _)| owners.hold(owner))
        })
    {
        if named.len() == MOST_ITEMS {
            // A repeat of one named isn't one left out.
            if seen.contains(&item) {
                continue;
            }
            return (named, true);
        }
        if seen.insert(item.clone()) {
            named.push(item);
        }
    }
    (named, false)
}

/// The pull request `link` names, as `owner/name#N`: none unless it's a
/// declared host's link to a pull request by its number, of an owner and
/// a name mycelium takes. A query or a fragment after it is let go, as a
/// link to one of its comments carries.
fn spelled(link: &str, hosts: &Hosts) -> Option<String> {
    let rest = link.strip_prefix("https://")?;
    let rest = rest.split(['?', '#']).next()?;
    let (host, path) = rest.split_once('/')?;
    if !hosts.hold(host) {
        return None;
    }
    let mut path = path.split('/');
    let (owner, name) = (path.next()?, path.next()?);
    let (pull, number) = (path.next()?, path.next()?);
    let sound = path.next().is_none()
        && pull == "pull"
        && !number.is_empty()
        && number.bytes().all(|digit| digit.is_ascii_digit())
        && number.parse::<u64>().is_ok_and(|number| number > 0)
        && !number.starts_with('0')
        && named(owner)
        && named(name);
    sound.then(|| format!("{owner}/{name}#{number}"))
}

/// How many there are, as mycelium counts.
fn count<T>(items: impl Iterator<Item = T>) -> u64 {
    u64::try_from(items.count()).unwrap_or(u64::MAX)
}

/// Where the Slack receptor is said, and which hosts and owners it names
/// changes of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receptor {
    speaker: Speaker,
    hosts: Hosts,
    owners: Owners,
}

impl Receptor {
    /// The receptor the machine declares, if it declares one whole: an
    /// absolute mycelium, a realm of its letters, at least one host, and
    /// at least one owner listed for that realm, since one with none
    /// could name nothing and would read as declared all the same.
    pub fn named(
        program: Option<OsString>,
        realm: Option<OsString>,
        hosts: Option<OsString>,
        owners: Option<OsString>,
    ) -> Option<Self> {
        let realm = realm?.into_string().ok()?;
        let hosts = Hosts::of(&hosts?.into_string().ok()?);
        let owners = Owners::of(&owners?.into_string().ok()?, &realm);
        if hosts.0.is_empty() || owners.is_empty() {
            return None;
        }
        Some(Self {
            speaker: Speaker::named(program, Some(realm.into()))?,
            hosts,
            owners,
        })
    }

    /// The receptor the service's environment declares.
    pub fn from_env() -> Option<Self> {
        Self::named(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
            std::env::var_os("SLACK_RECEPTOR_HOSTS"),
            std::env::var_os("SLACK_RECEPTOR_OWNERS"),
        )
    }

    /// What mycelium is given for a round that read `said` at `now`, in
    /// milliseconds, said for the process `pid`.
    pub fn arguments(&self, said: &Said, now: u64, pid: u32) -> Vec<OsString> {
        let told = told(said, now);
        self.speaker
            .arguments_with(told, EVERY, pid, self.items(said, told.state))
    }

    /// The words naming the changes, after the counts, as `Owners::naming`
    /// words them. None is said while Slack couldn't be read, since a
    /// change then is missing rather than answered, and clearing it would
    /// feed its cell again once Slack came back. A round Slack answered
    /// only in part still names them, since every message held is kept
    /// across rounds until it's read, so once a round has read Slack whole
    /// what it names is never less than the last round's. Until then, as
    /// just after a restart, a part round can name fewer, and the next
    /// whole one feeds a change again; that's one notice twice, never one
    /// lost.
    fn items(&self, said: &Said, state: State) -> Vec<OsString> {
        if state == State::Failing {
            return Vec::new();
        }
        self.owners.naming(&asked(said, &self.hosts, &self.owners))
    }

    /// Whether `said` links more changes than are named, as `crowded`:
    /// never while Slack couldn't be read, since no change is named then.
    pub fn crowded(&self, said: &Said) -> bool {
        said.state == unreads::State::Ok && crowded(said, &self.hosts, &self.owners)
    }

    /// Says what a round read at `now`.
    ///
    /// # Errors
    ///
    /// When mycelium can't be run, or refuses what it's told.
    pub fn say(&self, said: &Said, now: u64, pid: u32) -> Result<(), String> {
        let told = told(said, now);
        self.speaker
            .say_with(told, EVERY, pid, self.items(said, told.state))
    }
}

#[cfg(test)]
mod tests;
