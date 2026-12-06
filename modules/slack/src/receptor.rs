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
//! only from a link's own address, `https://HOST/OWNER/NAME/pull/N` or one
//! of its tabs, never from its label, which a sender writes as they
//! please; no text, sender, conversation or id is ever an argument, so
//! nothing a message says reaches the node but the name of a change it
//! links to. mycelium is run
//! by its store path, by the speaker every daemon's receptors share
//! (../receptor-say).
//!
//! Which hosts carry changes, and which owners are the realm's, are
//! declared by the machine's config alone, in `SLACK_RECEPTOR_HOSTS` and
//! `SLACK_RECEPTOR_OWNERS` (home.nix), never read from Slack. Each fails
//! closed: with no host or no owner no change is named, a change of an
//! owner the realm doesn't list is named nowhere, and an owner listed for
//! two realms is named in neither. A machine that declares neither says
//! no receptor at all, unless it has the daemon read Slack for cells
//! (sense.rs): what reads a source for cells shows on the node's
//! networks, so there the counts are said and no change is ever named.
//! There it also says how reading for cells went: failing where nothing
//! a cell wants was read or taken, and reading while something is,
//! whatever waits on Joel, as every reader of a source says itself.

use std::cell::Cell;
use std::collections::HashSet;
use std::ffi::OsString;
use std::time::Duration;

use receptor_say::{Owners, Source, Speaker, State, Told, named};

use crate::messages::Raised;
use crate::sense::Went;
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

/// The most rounds Slack answered in part, from the receptor's start,
/// whose changes are held back: about two minutes at slack-unreads'
/// half-minute rounds, the [`EVERY`] the node already lets it be late.
const HELD_ROUNDS: u32 = 4;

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

/// Whether the receptor's rounds were crowded, so it's said as crowding
/// starts rather than every round it lasts. A round naming nothing, as
/// one Slack couldn't answer, ends it, since the next names afresh.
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

/// Why mycelium refused the receptor's last say, if it did, so a node
/// down for an hour is said as it goes and as it comes back, not every
/// round, and a second fault behind the first is said rather than read
/// as it. receptor-say words each fault alike every round it lasts. A
/// start says its first round either way, since what a run before it
/// said last is in the journal, unknown here, and may be a refusal.
#[derive(Debug, Default)]
pub struct Refusals(Last);

/// What `Refusals` said last.
#[derive(Debug, Default)]
enum Last {
    #[default]
    Unsaid,
    Taken,
    Refused(String),
}

/// What a say changed, as `Refusals` tells it.
#[derive(Debug, PartialEq, Eq)]
pub enum Turn<'a> {
    /// Refused, for the first time or for a reason not the last.
    Refused(&'a str),
    /// Taken, first or after a refusal.
    Taken,
}

impl Refusals {
    /// What a say refused for `why`, or taken, changes: nothing while the
    /// same refusal or taking lasts.
    #[must_use]
    pub fn after<'a>(&mut self, why: Option<&'a str>) -> Option<Turn<'a>> {
        let same = match (&self.0, why) {
            (Last::Taken, None) => true,
            (Last::Refused(last), Some(why)) => last == why,
            _ => false,
        };
        if same {
            return None;
        }
        self.0 = why.map_or(Last::Taken, |why| Last::Refused(why.to_owned()));
        Some(why.map_or(Turn::Taken, Turn::Refused))
    }
}

/// The changes named, as `asked`, and whether another was left out past
/// the most, the oldest. Anyone who can write to Joel can link that many,
/// pushing a real review request out, so the daemon says it rather than
/// drop one with no word.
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
/// link to one of its comments carries, and so is one of its own tabs, as
/// `tab` reads them.
fn spelled(link: &str, hosts: &Hosts) -> Option<String> {
    let rest = link.strip_prefix("https://")?;
    let rest = rest.split(['?', '#']).next()?;
    // A slash closing the path leads where the path does.
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let (host, path) = rest.split_once('/')?;
    if !hosts.hold(host) {
        return None;
    }
    let mut path = path.split('/');
    let (owner, name) = (path.next()?, path.next()?);
    let (pull, number) = (path.next()?, path.next()?);
    let sound = tab(&path.collect::<Vec<_>>())
        && pull == "pull"
        && !number.is_empty()
        && number.bytes().all(|digit| digit.is_ascii_digit())
        && number.parse::<u64>().is_ok_and(|number| number > 0)
        && !number.starts_with('0')
        && named(owner)
        && named(name);
    sound.then(|| format!("{owner}/{name}#{number}"))
}

/// Whether `rest`, the path after a pull request's number, is the pull
/// request itself or one of its tabs: its files, its checks, its commits
/// or one commit among them, by its hexadecimal name. Nothing else is,
/// since a browser reads `..` there as leading to another change.
fn tab(rest: &[&str]) -> bool {
    match rest {
        [] | ["files" | "checks" | "commits"] => true,
        ["commits", commit] => !commit.is_empty() && commit.bytes().all(|b| b.is_ascii_hexdigit()),
        _ => false,
    }
}

/// How many there are, as mycelium counts.
fn count<T>(items: impl Iterator<Item = T>) -> u64 {
    u64::try_from(items.count()).unwrap_or(u64::MAX)
}

/// How the receptor stands after a round whose own reading stood as
/// `read` and whose reading for cells went `cells`: failing where that
/// failed, since a daemon that reads nothing it was asked to isn't
/// reading, and reading while a cell's unit is read, though nothing
/// waits on Joel.
fn stands(read: State, cells: Went) -> State {
    match (read, cells) {
        (State::Failing, _) | (_, Went::Failed) => State::Failing,
        (_, Went::Read) => State::Reading,
        (read, Went::Idle) => read,
    }
}

/// Where the Slack receptor is said, and which hosts and owners it names
/// changes of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receptor {
    speaker: Speaker,
    hosts: Hosts,
    owners: Owners,
    /// Whether the machine declared a host or an owner and they weren't
    /// whole, so this names no change where it was meant to name some.
    amiss: bool,
    /// Whether mycelium has taken a round naming the changes since the
    /// receptor started, after which none is held back.
    named: Cell<bool>,
    /// The rounds Slack answered in part that mycelium took since the
    /// receptor started, each naming nothing, at most [`HELD_ROUNDS`].
    held: Cell<u32>,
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
            amiss: false,
            named: Cell::new(false),
            held: Cell::new(0),
        })
    }

    /// A receptor that says its counts and names no change, for a
    /// machine that declares no host and owner whole and yet has the
    /// daemon read Slack for cells: what reads for cells then says how
    /// it stands, failing while Slack can't be read.
    pub fn counting(program: Option<OsString>, realm: Option<OsString>) -> Option<Self> {
        let realm = realm?.into_string().ok()?;
        Some(Self {
            owners: Owners::of("", &realm),
            speaker: Speaker::named(program, Some(realm.into()))?,
            hosts: Hosts(Vec::new()),
            amiss: false,
            named: Cell::new(false),
            held: Cell::new(0),
        })
    }

    /// The receptor a machine declares: one naming changes where it
    /// declares `hosts` and `owners` whole, and otherwise one of counts
    /// alone where it has the daemon read Slack for cells, `senses`.
    /// That one is [`Self::amiss`] where a host or an owner was declared
    /// and wasn't whole.
    pub fn declared(
        program: Option<OsString>,
        realm: Option<OsString>,
        hosts: Option<OsString>,
        owners: Option<OsString>,
        senses: bool,
    ) -> Option<Self> {
        let amiss = hosts.is_some() || owners.is_some();
        Self::named(program.clone(), realm.clone(), hosts, owners).or_else(|| {
            senses
                .then(|| Self::counting(program, realm))
                .flatten()
                .map(|counting| Self { amiss, ..counting })
        })
    }

    /// The receptor the service's environment declares, as
    /// [`Self::declared`] takes it, with `SLACK_SENSE_WORKSPACE` saying
    /// the daemon reads for cells.
    pub fn from_env() -> Option<Self> {
        Self::declared(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
            std::env::var_os("SLACK_RECEPTOR_HOSTS"),
            std::env::var_os("SLACK_RECEPTOR_OWNERS"),
            std::env::var_os("SLACK_SENSE_WORKSPACE").is_some(),
        )
    }

    /// Whether the machine declared a host or an owner that wasn't
    /// whole, as a host with no dot or an owner listed for another
    /// realm or for two, so that no change is named though the machine
    /// meant some to be: a daemon that reads for cells says its counts
    /// all the same, and this is how it knows to say why no review
    /// request feeds a cell.
    pub fn amiss(&self) -> bool {
        self.amiss
    }

    /// What mycelium is given for a round that read `said` at `now`, in
    /// milliseconds, said for the process `pid`, nothing being read for
    /// cells.
    pub fn arguments(&self, said: &Said, now: u64, pid: u32) -> Vec<OsString> {
        self.arguments_after(said, now, pid, Went::Idle)
    }

    /// What mycelium is given as [`Self::arguments`] says, after a round
    /// of reading for cells that went `cells`.
    pub fn arguments_after(&self, said: &Said, now: u64, pid: u32, cells: Went) -> Vec<OsString> {
        let read = told(said, now);
        let told = Told {
            state: stands(read.state, cells),
            ..read
        };
        self.speaker
            .arguments_with(told, EVERY, pid, self.naming(said, read.state).0)
    }

    /// The words naming the changes, after the counts, as `Owners::naming`
    /// words them, and whether more were linked than they name. Without
    /// them mycelium keeps the changes it holds.
    ///
    /// None is said while Slack couldn't be read, `state` being how its
    /// own reading stood, since a change then is missing rather than
    /// answered, and clearing it would feed its cell again once Slack
    /// came back. Nor while `holds`. A receptor of counts alone never
    /// says any: it declares no host, so no link is on one it holds,
    /// and its owners, being none, word nothing. Past that, a round
    /// Slack answered only in part still names them, since every
    /// message held is kept across rounds until it's read.
    fn naming(&self, said: &Said, state: State) -> (Vec<OsString>, bool) {
        if state == State::Failing || self.holds(said) {
            return (Vec::new(), false);
        }
        let (named, crowded) = reading(said, &self.hosts, &self.owners);
        (self.owners.naming(&named), crowded)
    }

    /// Whether a round Slack answered in part names nothing. Just after a
    /// restart the receptor holds no message, so such a round would name
    /// fewer changes than mycelium kept, clearing the rest, and the next
    /// whole one would feed each to its cell again. It's held back until a
    /// round reads Slack whole, but for [`HELD_ROUNDS`] at most: Slack
    /// reads a long conversation in part for as long as it stays unread,
    /// and holding the names back for that long would lose a new review
    /// request rather than tell one twice.
    ///
    /// What it costs: a request that comes and is read in Slack while it
    /// holds is never named, since only messages still waiting are, where
    /// otherwise one read within a round goes unnamed. And it's kept by the
    /// process, so one that keeps failing within its first rounds holds
    /// them back each start, each failure in its journal.
    fn holds(&self, said: &Said) -> bool {
        !said.whole && !self.named.get() && self.held.get() < HELD_ROUNDS
    }

    /// Marks a round mycelium took, read in `state`: one held back counts
    /// toward the hold, and one naming the changes ends it for good.
    fn took(&self, said: &Said, state: State) {
        if state == State::Failing {
            return;
        }
        if self.holds(said) {
            self.held.set(self.held.get() + 1);
        } else {
            self.named.set(true);
        }
    }

    /// Says what a round read at `now`, nothing being read for cells,
    /// as [`Self::say_after`] does.
    ///
    /// # Errors
    ///
    /// As [`Self::say_after`].
    pub fn say(&self, said: &Said, now: u64, pid: u32) -> Result<bool, String> {
        self.say_after(said, now, pid, Went::Idle)
    }

    /// Says what a round read at `now`, after its reading for cells went
    /// `cells`, answering whether it linked more changes than it names:
    /// never for a round naming none, while Slack couldn't be read or
    /// the names are held back, so crowding said after one is said
    /// again. The counts and the changes are of what waits on Joel
    /// however reading for cells went, since a round that read his
    /// unreads answered them; only how it stands is of both.
    ///
    /// # Errors
    ///
    /// When mycelium can't be run, or refuses what it's told. The round
    /// then counts as not said, so it neither holds nor names.
    pub fn say_after(&self, said: &Said, now: u64, pid: u32, cells: Went) -> Result<bool, String> {
        let read = told(said, now);
        let (items, crowded) = self.naming(said, read.state);
        let told = Told {
            state: stands(read.state, cells),
            ..read
        };
        self.speaker.say_with(told, EVERY, pid, items)?;
        self.took(said, read.state);
        Ok(crowded)
    }
}

#[cfg(test)]
mod tests;
