//! Asking the harness's own unit to move the harness's profile to a
//! build, or pi's: the unit moves each of its profiles alike, each named
//! as its own ([`Profiled`]), so what follows says the harness's and
//! holds for pi's under `node-pi`.
//!
//! The profile is root's, so the node moves nothing itself. It writes
//! the build's store path, a space and the hash nix's record of the
//! path holds ([`hash_said`]), one line, as the file `node-harness` in the folder of
//! asks, which is the node's account's alone: beside it under
//! a name starting with a dot, then moved into its place, since the unit
//! reads no name starting with a dot and so never a file half written.
//! The system's path unit there takes the ask away as it reads it,
//! checks the path again, as root, taking it only where its own hash of
//! it is the one named, and moves the profile `node-harness` to it or
//! refuses. Either way it says so, one line, as the file
//! `node-harness` in the folder of what it said, written beside it and
//! moved into place: `took PATH`, or `refused PATH: REASON`.
//!
//! The node waits on what the unit does, never on how long it takes.
//! An ask still there after [`READ_WITHIN`] was read by nothing: the
//! unit isn't there, the node says so and takes the ask away. An ask
//! gone was read, and the node answers what the unit says of the path
//! once it says it, in a file that wasn't there before the ask. Each
//! file is told from the one looked at last, never from the first, since
//! a file system gives a file removed's number to a later one. Its check
//! of a build may take as long as the node's own, so only
//! [`SAID_WITHIN`] ends that wait, as a unit that died would.
//!
//! A machine whose unit says nothing anywhere, having no such folder,
//! is answered by the profile: taken once it resolves to the build, and
//! refused at [`READ_WITHIN`] otherwise, saying whether the ask was
//! read.
//!
//! Nix collects what no root holds, and a pass of its collector swept
//! a harness between the node's fetch of it and the unit's look. So nix
//! holds the path by a root of the node's own from the fetch until the
//! unit's word of it is read, and a build the unit all the same says
//! the store lacks is fetched and asked once more ([`fetched_and_asked`]).

use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::mpsc;

/// The profile's name among the profiles, the ask's among the asks, and
/// the name of what the unit said among what it says.
pub const NAME: &str = "node-harness";

/// A profile the harness's unit moves: its name, which names its ask
/// and the unit's word of it too, and what a sentence calls what it
/// names.
#[derive(Debug, PartialEq, Eq)]
pub struct Profiled {
    /// Its name among the profiles, the asks and what the unit says.
    pub name: &'static str,
    /// What a sentence calls the build it names, as its subject.
    pub noun: &'static str,
    /// What a sentence calls it where there is none, after `no`.
    pub thing: &'static str,
    /// What a build of it the unit refuses is counted as, a thing a
    /// machine made for the person, which has no such unit, never
    /// meets ([`crate::unlike`]).
    pub counted: crate::unlike::Kind,
}

/// The harness's profile.
pub static HARNESS: Profiled = Profiled {
    name: NAME,
    noun: "the harness",
    thing: "harness",
    counted: crate::unlike::Kind::TakeHarness,
};

/// Pi's profile: the pi a session on the machine starts, over the one
/// its image holds.
pub static PI: Profiled = Profiled {
    name: "node-pi",
    noun: "pi",
    thing: "pi",
    counted: crate::unlike::Kind::TakePi,
};

/// How long the unit has to read an ask before it is taken as not
/// there.
pub const READ_WITHIN: Duration = Duration::from_secs(60);

/// How long the unit has, once it read an ask, to say how it ended:
/// what nix has to check a build, since the unit checks it again.
pub const SAID_WITHIN: Duration = Duration::from_secs(15 * 60);

/// Where the harness's unit is asked, the profiles it moves, and where
/// it says how an ask ended, for the one profile asked of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// The profile asked, the harness's unless [`Places::of`] says
    /// another.
    pub profile: &'static Profiled,
    /// The folder of asks, the node's account's alone.
    pub asks: PathBuf,
    /// The folder of profiles, where `node-harness` names the harness.
    pub profiles: PathBuf,
    /// The folder the unit says how an ask ended in, which a machine
    /// whose unit says nothing lacks.
    pub said: PathBuf,
}

impl Places {
    /// Where the system keeps each.
    #[must_use]
    pub fn here() -> Self {
        Self {
            profile: &HARNESS,
            asks: "/var/lib/node-harness/ask".into(),
            profiles: "/nix/var/nix/profiles".into(),
            said: "/var/lib/node-harness/said".into(),
        }
    }

    /// The same places, asked for `profile`.
    #[must_use]
    pub fn of(&self, profile: &'static Profiled) -> Self {
        Self {
            profile,
            ..self.clone()
        }
    }
}

/// The root, among a node's links, by which nix holds the harness laid
/// before the one its sessions start under now.
pub const BEFORE: &str = "node-harness.before";

/// Has nix hold `path`, the harness laid before the one a machine's
/// sessions start under, against its collection, by the root
/// [`BEFORE`] in `links`, which names no other from then: once the
/// link moved nothing else holds it, and a session the laid harness
/// didn't start is begun again on it.
///
/// # Errors
///
/// When the folder of links can't be made, or nix, run as `realise`,
/// can't hold the path.
pub async fn holds_before(realise: &Path, links: &Path, path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(links)
        .map_err(|error| format!("{} can't be made: {error}", links.display()))?;
    let root = links.join(BEFORE);
    let held = super::rooted::held_by(&root);
    super::said(realise, &held, path, "hold").await.map(drop)
}

/// Which file a file is, and when it was written: another once the unit
/// has said something new, since it moves each into place.
pub type Written = (u64, i64, i64);

/// What the unit's word of an ask is now, as [`Written`] tells one from
/// the next, or none where it has said nothing.
#[must_use]
pub fn said_before(places: &Places) -> Option<Written> {
    let said = std::fs::metadata(places.said.join(places.profile.name)).ok()?;
    Some((said.ino(), said.mtime(), said.mtime_nsec()))
}

/// Why a build the unit was asked to take stays untaken.
#[derive(Debug, PartialEq, Eq)]
pub struct Untaken {
    /// Why, as whoever asked the take is told.
    pub why: String,
    /// Whether the unit itself said it refused the build. An ask
    /// nothing read, and one the unit has said nothing of, is a unit
    /// that isn't there or is still at work, which refuses nothing.
    pub refused: bool,
    /// Whether it refused the build as one the store lacks
    /// ([`LACKS`]), which a fetch mends.
    pub lacked: bool,
}

impl From<String> for Untaken {
    /// A build left untaken for `why`, which no unit said.
    fn from(why: String) -> Self {
        Self {
            why,
            refused: false,
            lacked: false,
        }
    }
}

/// What the unit's reason opens with where the store lacks the build
/// it was asked to take, the path following each: the unit's own
/// words, of a path gone as it looked, one nix couldn't hold as it took
/// it, and one gone once its link was made.
const LACKS: [&str; 3] = [
    "not valid in the store: ",
    "not held in the store as it was taken: ",
    "not read valid in the store once its link was made, and the link is as it was: ",
];

/// Fetches the build `take` names, holds it to its floor against
/// `linked`, the build its profile names, and asks the machine's unit
/// to take it as `profile`'s. Nix holds the path against its
/// collection meanwhile, by a root of the node's own beside its link,
/// from the fetch until the unit's word is read: from then the profile
/// holds it, or nothing need. A build the unit says the store lacks
/// ([`Untaken::lacked`]), swept by a pass that read its roots before
/// this one was made, is fetched and asked once more, and is then as
/// the unit says.
///
/// # Errors
///
/// When the root's folder can't be made, nix can't fetch the build or
/// doesn't find it signed, its floor refuses it, or as [`ask`] refuses.
pub(super) async fn fetched_and_asked(
    given: &super::Given,
    take: &super::Take,
    profile: &'static Profiled,
    linked: Option<&Path>,
) -> Result<(), Untaken> {
    std::fs::create_dir_all(&given.links)
        .map_err(|error| format!("{} can't be made: {error}", given.links.display()))?;
    let root = given.links.join(format!("{}.fetched", profile.name));
    let places = given.harness.of(profile);
    let ended = match once(given, take, (&places, &root), linked).await {
        Err(untaken) if untaken.lacked => {
            said!(
                "mycelium: the harness's unit says the store lacks {}, so it is fetched again \
                 and asked once more",
                take.path.display()
            );
            once(given, take, (&places, &root), linked).await
        }
        ended => ended,
    };
    let _ = std::fs::remove_file(&root);
    ended
}

/// Fetches `take`'s build, held by `root`, holds it to its floor
/// against `linked` and asks the unit of `places` to take it.
async fn once(
    given: &super::Given,
    take: &super::Take,
    (places, root): (&Places, &Path),
    linked: Option<&Path>,
) -> Result<(), Untaken> {
    // What its unit takes it by, so root takes the build signed.
    let described = super::fetched(given, &take.path, Some(root), None).await?;
    // Read only now: until nix found it signed, what the path holds is
    // anyone's, the file its revision is said in too.
    super::floored::of(take.kind).passes(&take.path, linked, super::floored::now())?;
    let hash = hash_said(&take.path, &described)?;
    ask(places, &take.path, &hash).await
}

/// Asks the harness's unit to move the profile to `path`, whose hash
/// nix says is `hash`, and waits until it says it has.
///
/// # Errors
///
/// When the ask can't be written, nothing reads it within
/// [`READ_WITHIN`], or the unit refuses it, in the unit's words, and
/// only then as refused ([`Untaken::refused`]).
pub async fn ask(places: &Places, path: &Path, hash: &str) -> Result<(), Untaken> {
    // Watched before the ask is written, so what follows at once is heard.
    let (heard, mut moved) = mpsc::unbounded_channel();
    let _watching =
        [&places.asks, &places.said, &places.profiles].map(|folder| watch(folder, heard.clone()));
    drop(heard);
    let before = said_before(places);
    write(places, path, hash)?;
    let within = (READ_WITHIN, SAID_WITHIN);
    ended(places, (path, before), &mut moved, within).await
}

/// A watch of `folder` telling `heard` each time something there is
/// made, moved or removed, for as long as what it answers is kept; none
/// where the folder can't be watched, and then only a wait's end looks
/// again.
fn watch(folder: &Path, heard: mpsc::UnboundedSender<()>) -> Option<notify::RecommendedWatcher> {
    use notify::Watcher as _;
    let mut watcher = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
        // Nothing hears this once the wait has ended.
        let _ = heard.send(());
    })
    .ok()?;
    watcher
        .watch(folder, notify::RecursiveMode::NonRecursive)
        .ok()?;
    Some(watcher)
}

/// The hash of the build at `path` as nix `described` it (`nix path-info
/// --json`), its `narHash`: the hash of its contents that nix's record
/// holds and the signature nix checked is over, so a unit that takes
/// the path only where its own hash of what is there is this one (`nix
/// hash path --sri`) takes what was signed. It is spelled as the unit
/// spells its own: one word, `sha256-` and then letters of base 64.
///
/// # Errors
///
/// When nix described its hash any other way, as an older one writes
/// `sha256:` and letters of another base, so the unit is asked nothing.
pub fn hash_said(path: &Path, described: &[u8]) -> Result<String, String> {
    let described = serde_json::from_slice::<Value>(described).unwrap_or(Value::Null);
    let mut parts = Vec::new();
    super::described_parts(&described, &mut parts);
    let said = match parts.as_slice() {
        [part] => part.get("narHash"),
        _ => None,
    };
    let spelled = |hash: &str| {
        hash.strip_prefix("sha256-").is_some_and(|hash| {
            !hash.is_empty()
                && hash
                    .bytes()
                    .all(|letter| letter.is_ascii_alphanumeric() || b"+/=".contains(&letter))
        })
    };
    match said.and_then(Value::as_str) {
        Some(hash) if spelled(hash) => Ok(hash.to_owned()),
        _ => {
            let found = said.map_or_else(|| "nothing".to_owned(), Value::to_string);
            let found: String = found.chars().take(80).collect();
            Err(format!(
                "nix describes the hash of {} as {found}, not as one word opening sha256-, \
                 so the harness's unit, which takes a build by that hash, isn't asked",
                path.display()
            ))
        }
    }
}

/// Writes the ask for `path`, whose hash is `hash`, into the folder of
/// asks, the two a space apart on one line, which the unit reads as
/// two words: beside its name under one the unit doesn't read, then
/// moved into its place.
///
/// # Errors
///
/// When it can't be written there.
pub fn write(places: &Places, path: &Path, hash: &str) -> Result<(), String> {
    let (beside, ask) = (
        places.asks.join(format!(".{}.new", places.profile.name)),
        places.asks.join(places.profile.name),
    );
    std::fs::write(&beside, format!("{} {hash}\n", path.display()))
        .and_then(|()| std::fs::rename(&beside, &ask))
        .map_err(|error| {
            format!(
                "the harness's unit can't be asked at {}: {error}",
                ask.display()
            )
        })
}

/// What the node finds of an ask.
#[derive(Debug, PartialEq, Eq)]
enum Found {
    /// Nothing yet: the ask is there, or the unit says nothing anywhere
    /// and the profile is where it was.
    Nothing,
    /// The unit read the ask, and hasn't said how it ended.
    Read,
    /// The unit took the build.
    Took,
    /// The unit refused the build, for this.
    Refused(String),
}

/// What is found now of the ask for `path`, the unit's word having been
/// `last` when it was looked at last, which is then what it is now.
fn found(places: &Places, path: &Path, last: &mut Option<Written>) -> Found {
    if !places.said.is_dir() {
        return if resolves(places, path) {
            Found::Took
        } else {
            Found::Nothing
        };
    }
    // Against the one before it, which was there as this one was made,
    // so the two are never one file; against the first it could be.
    let now = said_before(places);
    let word = now
        .filter(|_| now != *last)
        .and_then(|_| std::fs::read_to_string(places.said.join(places.profile.name)).ok());
    *last = now;
    match word.as_deref().map(|word| said_of(word, path)) {
        Some(Some(found)) => found,
        _ if places.asks.join(places.profile.name).exists() => Found::Nothing,
        _ => Found::Read,
    }
}

/// What the unit's `word` says of `path`, or none where it is of
/// another path or says neither ending.
fn said_of(word: &str, path: &Path) -> Option<Found> {
    let word = word.lines().next()?;
    let path = path.to_str()?;
    if word.strip_prefix("took ") == Some(path) {
        return Some(Found::Took);
    }
    let why = word
        .strip_prefix("refused ")?
        .strip_prefix(path)?
        .strip_prefix(": ")?;
    Some(Found::Refused(why.to_owned()))
}

/// Waits until the unit says how the ask for `path` ended, looking
/// again each time `moved` says a folder did, its word having been
/// `before` when the ask was written: for `unread` while the ask is
/// there, and once it was read for `unsaid`.
///
/// # Errors
///
/// When the unit refuses the build, in its words; when nothing read the
/// ask, which is then taken away; when the unit read it and said
/// nothing of it; and, where the unit says nothing anywhere, when the
/// profile is where it was.
pub async fn taken(
    places: &Places,
    asked: (&Path, Option<Written>),
    moved: &mut mpsc::UnboundedReceiver<()>,
    within: (Duration, Duration),
) -> Result<(), String> {
    let ended = ended(places, asked, moved, within).await;
    ended.map_err(|untaken| untaken.why)
}

/// Waits as [`taken`] does, and answers a build left untaken with
/// whether the unit itself refused it beside why.
///
/// # Errors
///
/// As [`taken`] refuses.
pub(super) async fn ended(
    places: &Places,
    (path, before): (&Path, Option<Written>),
    moved: &mut mpsc::UnboundedReceiver<()>,
    (unread, unsaid): (Duration, Duration),
) -> Result<(), Untaken> {
    let mut last = before;
    let first = looked(places, (path, &mut last), moved, unread, &[Found::Nothing]).await;
    let found = match first {
        Found::Read => {
            let waits = [Found::Nothing, Found::Read];
            looked(places, (path, &mut last), moved, unsaid, &waits).await
        }
        found => found,
    };
    let ask = places.asks.join(places.profile.name);
    let noun = places.profile.noun;
    let names = named(&places.profiles.join(places.profile.name)).map_or_else(
        || format!("no {}", places.profile.thing),
        |target| target.display().to_string(),
    );
    let why = match found {
        Found::Took => return Ok(()),
        Found::Refused(why) => {
            let lacked = LACKS.iter().any(|opens| why.starts_with(opens));
            let why = format!(
                "the harness's unit refused {}: {}",
                path.display(),
                super::told::without_secrets(&why)
            );
            return Err(Untaken {
                why,
                refused: true,
                lacked,
            });
        }
        Found::Nothing if ask.exists() => {
            // Taken away, so a unit that wakes later moves nothing unasked.
            let _ = std::fs::remove_file(&ask);
            format!(
                "nothing read the ask at {} within {unread:?}, so {noun} still names \
                 {names} and the ask is taken away: is the unit that takes asks, \
                 node-harness-take, there?",
                ask.display()
            )
        }
        Found::Nothing => format!(
            "the harness's unit read the ask and {noun} still names {names} after \
             {unread:?}, so it refused {} or is still checking it: its journal says which, as \
             `node-harness-take`",
            path.display()
        ),
        Found::Read => format!(
            "the harness's unit read the ask and has said nothing of {} after {unsaid:?}, and \
             {noun} names {names}: its journal says more, as `node-harness-take`",
            path.display()
        ),
    };
    Err(why.into())
}

/// What is found of the ask for `path` once it is none of `waits`,
/// looking again each time `moved` says a folder did, or whatever is
/// found when `within` has passed; `last` is the unit's word as it was
/// looked at last.
async fn looked(
    places: &Places,
    (path, last): (&Path, &mut Option<Written>),
    moved: &mut mpsc::UnboundedReceiver<()>,
    within: Duration,
    waits: &[Found],
) -> Found {
    let settled = async {
        loop {
            let now = found(places, path, last);
            if !waits.contains(&now) {
                return now;
            }
            if moved.recv().await.is_none() {
                // With no watch, only the wait's end looks again.
                std::future::pending::<()>().await;
            }
        }
    };
    let ended = tokio::time::timeout(within, settled).await;
    match ended {
        Ok(now) => now,
        Err(_) => found(places, path, last),
    }
}

/// What the `profile` names, through the links nix keeps between, or
/// none where it is no link.
fn named(profile: &Path) -> Option<PathBuf> {
    let mut names = None;
    let mut link = profile.to_owned();
    // Nix keeps one link between; a few more are followed, and no ring.
    for _ in 0..8 {
        let Ok(target) = std::fs::read_link(&link) else {
            break;
        };
        link = link
            .parent()
            .map_or_else(|| target.clone(), |folder| folder.join(&target));
        names = Some(link.clone());
    }
    names
}

/// Whether the profile names `path`, itself or through the links
/// between.
fn resolves(places: &Places, path: &Path) -> bool {
    let profile = places.profiles.join(places.profile.name);
    std::fs::read_link(&profile).is_ok_and(|target| target == path)
        || std::fs::canonicalize(&profile)
            .is_ok_and(|target| std::fs::canonicalize(path).is_ok_and(|path| path == target))
}
