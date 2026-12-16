//! The GitHub receptor: how many open changes ask Joel's review, said to
//! the realm's mycelium node, which draws it as a cell on GitHub's outside
//! network (mycelium's PROTOCOL.md, Receptors).
//!
//! It's counted from what a refresh already read, never asked of GitHub,
//! so it adds no query and no token: the review requests ride the one
//! query every refresh sends (github.rs), on the token that reads that
//! repository already. Only counts, fixed words and the changes asking
//! Joel's review leave, each change as `owner/name#N`, with the realm's
//! owners so mycelium can refuse any other: the node feeds each to the
//! cell whose quest claims it (mycelium's PROTOCOL.md, Feeding). Who
//! wrote a change follows it, as `owner/name#N@login`, so the node can
//! feed one no cell claims to the desk Joel's own table names for its
//! author; only where GitHub says a person's account wrote it and its
//! word for the author has the shape of a person's login
//! ([`is_login`]), and otherwise the change is named alone. The node
//! takes that form from mycelium #1257 on, and a node from before it
//! can't read a file of changes holding an author, so its feeding
//! stands still until it is started again on a newer build. Where the
//! machine turns it on (`REPOS_RECEPTOR_SAYS_ASKED`), each change named
//! is also said asked `directly` of the login or `through:` the declared
//! team it asks, which mycelium takes from its `--asked` on and an older
//! node refuses, so it is off by default. No title,
//! branch or anything else a change says of itself is ever an
//! argument. mycelium is run by its store path, by the speaker every
//! daemon's receptors share (../receptor-say).
//!
//! Whose review counts, and which owners are the realm's, are declared by
//! the machine's config alone, in `REPOS_RECEPTOR_LOGIN`,
//! `REPOS_RECEPTOR_TEAMS` and `REPOS_RECEPTOR_OWNERS` (home.nix), never
//! read from a record, a checkout or any file a refresh writes. A change
//! asking a declared team's review counts as one asking the login's
//! (whose.rs). Each fails closed: with no login nothing is said, a team
//! not declared whole counts for nobody, a repository of an owner the
//! realm doesn't list counts nowhere, and an owner listed for two realms
//! counts in neither.
//!
//! A refresh that couldn't read one of the owners' repositories names no
//! change, so mycelium keeps those it had, and is said failing once that
//! repository has gone unread past [`UNREAD_ROUNDS`] refreshes in a row;
//! until then its state is the rest's, so one answer GitHub gave up on
//! isn't read as the receptor failing. A
//! repository GitHub answers isn't there for its asker, one the App isn't
//! installed on or that is gone, is not such a refresh: it is left out,
//! the refresh's own log naming it, and the rest are counted and named.
//! With none of the rest read it is one, since nothing is then known of
//! what waits.

use std::ffi::OsString;

use receptor_say::{Declared, Owners, Source, Speaker, State, Told, named};

use whose::{Asks, Teams, Whose};

use crate::github::{Seen, is_unseen};
use crate::model::Change;

/// How often the receptor is said, the refresh's own timer (home.nix),
/// which is also how late the node lets it be before reading it failing.
pub const EVERY: std::time::Duration = std::time::Duration::from_secs(300);

/// How many refreshes in a row a repository may go unread before the
/// receptor is said failing: as many rounds as the node lets a receptor
/// be late before it reads it failing.
const UNREAD_ROUNDS: u64 = 3;

/// An hour, in the record's seconds.
const HOUR: u64 = 3_600;

/// The most changes asking review that are named to mycelium, which keeps
/// no more than this for a receptor.
const MOST_ITEMS: usize = 200;

/// The longest login GitHub gives a person's account.
const LONGEST_LOGIN: usize = 39;

/// Whether `login` is one GitHub gives a person's account, as mycelium
/// holds one: letters and digits, with single `-` between them and none
/// first or last, at most [`LONGEST_LOGIN`] characters. Any other, as a
/// managed account's `name_org`, would make mycelium refuse the counts
/// it's said beside, so it goes unsaid. The shape doesn't say whose the
/// account is: an App's slug has it too, so [`asked`] also wants
/// GitHub's word that a person's account wrote the change.
fn is_login(login: &str) -> bool {
    login.len() <= LONGEST_LOGIN
        && login
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|each| each.is_ascii_alphanumeric()))
}

/// Whether the repository keyed `key` is one of `owners`', its owner
/// matched as GitHub matches one, ASCII case aside.
fn holds(owners: &Owners, key: &str) -> bool {
    key.strip_prefix("github:")
        .and_then(|path| path.split_once('/'))
        .is_some_and(|(owner, _)| owners.hold(owner))
}

/// What the receptor says of what a refresh saw at `now`, in seconds: as
/// `today`, the open changes it read in the owners' repositories, every one
/// read today; as `hour`, those updated within the hour; and as
/// `addressed`, those asking a review `whose` counts, however long ago
/// it was asked, since a review waits on Joel until he gives it.
/// Mycelium refuses an `addressed` past `today`, so the two count from
/// the same changes.
/// It's failing while any of the owners' repositories has gone unread
/// [`UNREAD_ROUNDS`] refreshes in a row, or for as long as no refresh
/// dated, its counts then of those read; one unread for less is the
/// rest's state, as [`Receptor::items`] then names no change. One its
/// asker can't see, or that is gone, is left out and fails nothing
/// while another of theirs was read, since no later refresh would read
/// it; with none read it fails the refresh, since a realm that reads
/// nothing knows nothing of what waits.
pub fn told(seen: &Seen, owners: &Owners, whose: &impl Asks, now: u64) -> Told {
    let read: Vec<&Change> = seen
        .changes
        .iter()
        .filter(|(key, _)| holds(owners, key))
        .flat_map(|(_, changes)| changes)
        .collect();
    let within_the_hour = (now.saturating_sub(HOUR) + 1)..=now;
    let (unseen, failed) = unread_of(seen, owners);
    let long = UNREAD_ROUNDS * EVERY.as_secs();
    let failed_long = failed.iter().any(|key| {
        (seen.unread_since.get(*key)).is_none_or(|since| now.saturating_sub(*since) >= long)
    });
    let any_read = seen.changes.keys().any(|key| holds(owners, key));
    let unread = failed_long || (!unseen.is_empty() && !any_read);
    let addressed = count(read.iter().filter(|change| whose.asks(change)));
    let state = if unread {
        State::Failing
    } else if addressed > 0 {
        State::Reading
    } else {
        State::Quiet
    };
    Told {
        source: Source::GitHub,
        state,
        hour: count(
            read.iter()
                .filter(|change| within_the_hour.contains(&change.updated_at)),
        ),
        today: count(read.iter()),
        addressed,
    }
}

/// The owners' repositories `seen` couldn't read, by key: those its
/// asker can't see, then the rest. One it can't see stays so until a
/// person changes what the asker sees, so it is told apart from a
/// refresh that failed, which would name no change of any other.
fn unread_of<'a>(seen: &'a Seen, owners: &Owners) -> (Vec<&'a str>, Vec<&'a str>) {
    let (unseen, failed): (Vec<_>, Vec<_>) = seen
        .unread
        .iter()
        .filter_map(|why| why.split_once(": "))
        .filter(|(key, _)| holds(owners, key))
        .partition(|(_, why)| is_unseen(why));
    let keys = |pairs: Vec<(&'a str, &'a str)>| pairs.into_iter().map(|(key, _)| key).collect();
    (keys(unseen), keys(failed))
}

/// The changes asking a review `whose` counts in the owners'
/// repositories, as `owner/name#N` spelled as GitHub spells the pull
/// request, newest first and at most [`MOST_ITEMS`]. GitHub's spelling,
/// not a clone's, so two clones of one repository, or a remote typed in
/// another case, name a change once and by the name a quest's alias
/// copies. One whose link isn't GitHub's pull request of its number,
/// whose owner isn't the realm's, or whose owner or name holds more
/// than mycelium takes in one (letters, digits, `-`, `_` and `.`), is
/// left out, so it can't make mycelium refuse the counts it's said
/// beside. Each is followed by who wrote it, as `owner/name#N@login`,
/// where GitHub says a person's account wrote it and that is a person's
/// login ([`is_login`]), the newest copy's where two clones read one
/// change.
pub fn asked(seen: &Seen, owners: &Owners, whose: &impl Asks) -> Vec<String> {
    named_asking(seen, owners, whose)
        .iter()
        .map(Asking::named)
        .collect()
}

/// A change [`asked`] names: as `owner/name#N`, who wrote it where that
/// is said, and how it asks a review counted ([`Asks::way`]).
struct Asking<'a> {
    updated_at: u64,
    item: String,
    by: Option<&'a str>,
    way: String,
}

impl Asking<'_> {
    /// The change as an item names it, followed by who wrote it, as
    /// `owner/name#N@login`, where that is said.
    fn named(&self) -> String {
        match self.by {
            Some(by) => format!("{}@{by}", self.item),
            None => self.item.clone(),
        }
    }
}

/// The changes [`asked`] names, in its order, each with how it asks.
fn named_asking<'a>(seen: &'a Seen, owners: &Owners, whose: &impl Asks) -> Vec<Asking<'a>> {
    let mut asked: Vec<Asking> = seen
        .changes
        .iter()
        .filter(|(key, _)| holds(owners, key))
        .flat_map(|(_, changes)| changes)
        .filter_map(|change| {
            let way = whose.way(change)?;
            let github = change.github.as_ref()?;
            let item = spelled(&github.url, github.number)?;
            let by = change
                .author
                .as_deref()
                .filter(|by| change.author_is_person && is_login(by));
            holds(owners, &format!("github:{item}")).then_some(Asking {
                updated_at: change.updated_at,
                item,
                by,
                way,
            })
        })
        .collect();
    // Each change's newest first, so the one kept of two is the newest.
    asked.sort_by(|a, b| a.item.cmp(&b.item).then(b.updated_at.cmp(&a.updated_at)));
    asked.dedup_by(|a, b| a.item == b.item);
    asked.sort_by(|a, b| (b.updated_at, &b.item).cmp(&(a.updated_at, &a.item)));
    asked.truncate(MOST_ITEMS);
    asked
}

/// The pull request at `url`, numbered `number`, as `owner/name#N`: none
/// unless `url` is GitHub's link to that very pull request, of an owner
/// and a name mycelium takes.
fn spelled(url: &str, number: u64) -> Option<String> {
    let mut path = url.strip_prefix("https://github.com/")?.split('/');
    let (owner, name) = (path.next()?, path.next()?);
    let (pull, said) = (path.next()?, path.next()?);
    let sound = path.next().is_none()
        && pull == "pull"
        && number > 0
        && said.parse::<u64>().ok() == Some(number)
        && named(owner)
        && named(name);
    sound.then(|| format!("{owner}/{name}#{number}"))
}

/// How many there are, as mycelium counts.
fn count<T>(items: impl Iterator<Item = T>) -> u64 {
    u64::try_from(items.count()).unwrap_or(u64::MAX)
}

/// Where the GitHub receptor is said, for whom, and for which owners.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receptor {
    speaker: Speaker,
    whose: Whose,
    owners: Owners,
    says_asked: bool,
}

impl Receptor {
    /// The receptor the machine declares, if it declares one whole: an
    /// absolute mycelium, a realm of its letters, a GitHub login, and the
    /// owners listed for that realm, at least one of them, since a realm
    /// with none would read quiet for good rather than as undeclared.
    pub fn named(
        program: Option<OsString>,
        realm: Option<OsString>,
        login: Option<OsString>,
        owners: Option<OsString>,
    ) -> Option<Self> {
        let realm = realm?.into_string().ok()?;
        let owners = Owners::of(&owners?.into_string().ok()?, &realm);
        if owners.is_empty() {
            return None;
        }
        Some(Self {
            speaker: Speaker::named(program, Some(realm.into()))?,
            whose: Whose {
                login: Declared::login(login)?,
                teams: Teams::default(),
            },
            owners,
            says_asked: false,
        })
    }

    /// The receptor the service's environment declares, with the teams
    /// `REPOS_RECEPTOR_TEAMS` names, saying how each review was asked
    /// only where `REPOS_RECEPTOR_SAYS_ASKED` is `1`.
    pub fn from_env() -> Option<Self> {
        let says_asked = std::env::var_os("REPOS_RECEPTOR_SAYS_ASKED").is_some_and(|on| on == "1");
        Self::named(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
            std::env::var_os("REPOS_RECEPTOR_LOGIN"),
            std::env::var_os("REPOS_RECEPTOR_OWNERS"),
        )
        .map(|receptor| {
            receptor
                .with_teams(std::env::var_os("REPOS_RECEPTOR_TEAMS"))
                .saying_asked(says_asked)
        })
    }

    /// This receptor, telling mycelium how each change it names asks the
    /// review, as `--asked owner/name#N=WAY` after every item, where
    /// `says`. A node from before mycelium took `--asked` reads a file
    /// holding one as unsound, and an older mycelium refuses the flag
    /// whole, so it is said only where the machine turns it on.
    #[must_use]
    pub fn saying_asked(self, says: bool) -> Self {
        Self {
            says_asked: says,
            ..self
        }
    }

    /// This receptor, also counting a change that asks the review of a
    /// team `teams` declares, each as `org/slug` and separated by commas,
    /// as one asking the login. A word naming no organisation and slug
    /// whole declares no team.
    #[must_use]
    pub fn with_teams(self, teams: Option<OsString>) -> Self {
        Self {
            whose: Whose {
                teams: Teams::of(teams),
                ..self.whose
            },
            ..self
        }
    }

    /// What mycelium is given for what a refresh saw at `now`, said for
    /// the process `pid`, which owns the refresh's timer.
    pub fn arguments(&self, seen: &Seen, now: u64, pid: u32) -> Vec<OsString> {
        let told = told(seen, &self.owners, &self.whose, now);
        self.speaker
            .arguments_with(told, EVERY, pid, self.items(seen, told.state))
    }

    /// The words naming the changes asking review, after the counts, as
    /// `Owners::naming` words them; each item's owner is one of the
    /// declared, ASCII case aside. None is said while the refresh failed,
    /// since an unread repository's changes are then missing rather than
    /// closed, and clearing them would feed every cell again once the
    /// read came back. A repository its asker can't see fails nothing
    /// beside one that was read, so its changes do go unnamed, and are
    /// named again if a person lets the asker see it: that one feeding
    /// again costs less than every other repository's asks going unsaid
    /// for as long as it stays unseen. A repository unread for too few
    /// refreshes to fail the receptor names none either, for the same
    /// reason.
    fn items(&self, seen: &Seen, state: State) -> Vec<OsString> {
        if state == State::Failing || !unread_of(seen, &self.owners).1.is_empty() {
            return Vec::new();
        }
        let named = named_asking(seen, &self.owners, &self.whose);
        let items: Vec<String> = named.iter().map(Asking::named).collect();
        let mut words = self.owners.naming(&items);
        if self.says_asked {
            words.extend(named.iter().flat_map(|asking| {
                [
                    "--asked".into(),
                    format!("{}={}", asking.item, asking.way).into(),
                ]
            }));
        }
        words
    }

    /// Says what a refresh saw at `now`.
    ///
    /// # Errors
    ///
    /// When mycelium can't be run, or refuses what it's told.
    pub fn say(&self, seen: &Seen, now: u64, pid: u32) -> Result<(), String> {
        let told = told(seen, &self.owners, &self.whose, now);
        self.speaker
            .say_with(told, EVERY, pid, self.items(seen, told.state))
    }
}

mod whose;

#[cfg(test)]
mod tests;
