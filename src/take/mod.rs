//! A machine taking a signed build of mycelium, of the harness or of pi,
//! when asked, without being remade from an image.
//!
//! A take names a kind and a store path, nothing else: no key, no cache
//! and no command. The node fetches the path from the cache its nix
//! already substitutes from (`nix-store --realise`), then has nix check
//! that it and all it needs are signed by a key nix's own configuration
//! trusts (`nix store verify --sigs-needed 1`), but for what the
//! machine's running system already holds (`needed.rs`). A path that
//! is no entry of the store, spelled as nix spells one, is refused
//! before either runs ([`spelled`], [`checked`]), and what nix refuses
//! is refused in nix's words.
//!
//! A build of mycelium runs as the node, so nix's whole trust is too
//! wide for it: that holds a public cache's key, for what a build
//! needs, and may hold a cache many hands fill. The build itself must
//! be signed by a key the node was given ([`Given::keys`]), asked of
//! nix with those keys alone trusted, and a node given none takes no
//! mycelium. A harness is held to the keys nix trusts, and its unit
//! takes it only by the hash nix's record of the path holds, which
//! the signature checked here is over ([`harness::hash_said`]). So is pi,
//! the pi a session on the machine starts, by the same unit under a
//! profile of its own ([`harness::PI`]).
//!
//! Nix asks no signature of a content-addressed path, which its own
//! content names, so anyone who can add to the store can make one. The
//! build itself is so refused where it is one (`nix path-info --json`):
//! what it needs may be, since the signature over the build names each
//! path it needs, and a content-addressed one among them can be no other
//! than the signer's.
//!
//! By kind, the node then asks the harness's own unit to move the
//! harness's profile or pi's ([`harness`]), or points its own link at the build
//! and restarts on it ([`pointed`]), where the build proves itself or is
//! pointed back ([`started`]).
//!
//! Only a build that would do that is taken as mycelium: its own
//! `bin/mycelium ssh --acts` must name the take's frame, which a build
//! from before takes, or another program of that name, doesn't. One
//! that knew no take would neither prove itself nor point back, and
//! could be asked to take nothing after.
//!
//! Nor is a build taken back to an older one: a signed build that lacks
//! a later fix is no less signed. A cache's times are signed by
//! nothing, so the age comes from inside the build, its commit's time
//! as it says it ([`floored`]), and a build older than the one the node
//! runs, or saying none, is refused, before its own program is run to
//! ask what it knows. A harness is held to the same floor against the
//! harness its profile names, and pi against the pi its own profile
//! names, before their unit is asked anything.
//!
//! How a take ended is kept in a file the machine says as its `taken`
//! fact, as its `updated` fact is kept: that, not what an asker heard, is
//! the record, since a node that takes mycelium restarts before it knows.
//! A take of the build a node runs by its link already changes nothing,
//! so it is answered and the fact left as it was.
//! The node that asked waits on that fact ([`asked`]).
//!
//! Each node asked a take says so in its log, with who asked, and what
//! nix said of a build it refused crosses to the asker without a
//! cache's secrets ([`told`]).

use std::ffi::OsStr;
use std::fmt;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod asked;
mod floored;
pub mod harness;
mod kept;
mod keys;
mod needed;
pub mod passed;
pub mod pointed;
mod rooted;
pub mod started;
pub mod stood;
#[cfg(test)]
mod tests;
pub mod told;
mod vouched;
pub mod word;

pub use floored::{AHEAD, revision_run_by};
use floored::{build_of, revision_of};
pub use kept::{keep, last};
pub use keys::{KEY_GIVEN, KEYS_ALSO, key, signers};
pub use vouched::Passed;
pub use word::Onward;

/// How a take that restarts its node is answered: the node goes on to
/// start on the build, and its `taken` fact says how that ended.
pub const RESTARTING: &str = "restarting";

/// How a take that stands ended.
pub const TOOK: &str = "took";

/// How a take of mycelium that didn't stand ended: its link names what it
/// named before.
pub const POINTED_BACK: &str = "pointed back";

/// How a take of mycelium ended that should have been pointed back and
/// couldn't be: its link still names the build, which stands though
/// nothing proved it.
pub const UNPROVED: &str = "unproved";

/// How a take of mycelium ended whose link the node let go, once its
/// unit's own build was the newer ([`started`]).
pub const LET_GO: &str = "let go";

/// How long nix has to fetch a path, and again to check it, before the
/// take is refused: a build and all it needs come from a cache in a few
/// minutes, and a nix that hangs must not hold every later take.
const NIX_WITHIN: Duration = Duration::from_secs(15 * 60);

/// How long a build has to say which acts it knows before it is refused
/// as one that doesn't say.
const SAYS_WITHIN: Duration = Duration::from_secs(10);

/// The line of `mycelium ssh --acts` that a build knowing a take says.
const TAKES: &str = "frame Take";

/// The variable a build reads its realm from where no flag names it.
const REALM_NAMED: &str = "MYCELIUM_REALM";

/// The variable a unit's own script sets as it starts a node whose
/// start on a build on trial it counted, having pointed back itself
/// where that was the second, as `mycelium node --start-counted` says
/// it too.
pub const START_COUNTED: &str = "MYCELIUM_START_COUNTED";

/// The most of nix's words a refusal carries, its last lines.
const MOST_WORDS: usize = 8;

/// Which build a take names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Mycelium itself: the node restarts on it.
    Mycelium,
    /// The harness its sessions start with: a session started after
    /// takes it, and those running keep theirs.
    Harness,
    /// The pi its sessions start, taken as the harness is: a session
    /// started after takes it, and those running keep theirs. An end of
    /// a link older than this would end the link at one, so it is asked
    /// only of an end that says it takes one.
    Pi,
}

impl Kind {
    /// The word a kind goes by.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Mycelium => "mycelium",
            Self::Harness => "harness",
            Self::Pi => "pi",
        }
    }

    /// The profile the harness's unit moves for a build of this kind,
    /// none for mycelium, which the node points its own link at.
    #[must_use]
    pub fn profiled(self) -> Option<&'static harness::Profiled> {
        match self {
            Self::Mycelium => None,
            Self::Harness => Some(&harness::HARNESS),
            Self::Pi => Some(&harness::PI),
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl FromStr for Kind {
    type Err = String;

    fn from_str(said: &str) -> Result<Self, Self::Err> {
        match said {
            "mycelium" => Ok(Self::Mycelium),
            "harness" => Ok(Self::Harness),
            "pi" => Ok(Self::Pi),
            other => Err(format!(
                "a build's kind is mycelium, harness or pi, not {other}"
            )),
        }
    }
}

/// A build a machine is asked to take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Take {
    /// Which build it is.
    pub kind: Kind,
    /// Its store path.
    pub path: PathBuf,
    /// Whether whoever asked it asked for the build to go onward, and
    /// to which rooms: once the machine that takes it proves it, its
    /// node asks those of them beside it to take it too ([`passed`]).
    #[serde(flatten)]
    pub onward: Onward,
    /// Whether this machine's node, a worker's, let the take by only
    /// because it names the machine asked among the rooms it goes
    /// onward to, so the end of its link holds it to a room beside
    /// this one ([`crate::link`]). The node says it of a take as it
    /// hands it to that end and nowhere else: a request at a socket
    /// and a frame on a link have no such field, so no client and no
    /// other machine says it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
}

/// How a take ended, as a machine's `taken` fact says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taken {
    /// Which build it was.
    pub kind: Kind,
    /// Its store path.
    pub path: PathBuf,
    /// How it ended: [`TOOK`], [`POINTED_BACK`], [`UNPROVED`] or
    /// [`LET_GO`]; or, in an answer, which is never kept,
    /// [`RESTARTING`], [`passed::KEPT_ITS_OWN`] or [`passed::ON_TRIAL`].
    pub ended: String,
    /// Why, where it didn't take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// When it ended, to the second.
    pub at: String,
}

impl Taken {
    /// `take` as having `ended` now, for `why`.
    #[must_use]
    pub fn now(take: &Take, ended: &str, why: Option<String>) -> Self {
        let now = jiff::Timestamp::now();
        // To the second, as every other time a machine says.
        let at = jiff::Timestamp::from_second(now.as_second()).unwrap_or(now);
        Self {
            kind: take.kind,
            path: take.path.clone(),
            ended: ended.to_owned(),
            why,
            at: at.to_string(),
        }
    }

    /// It as a fact or an answer carries it.
    #[must_use]
    pub fn value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

/// Asks the node to stop as its service manager's stop does, so the
/// service manager starts it again.
pub type Restart = Arc<dyn Fn() + Send + Sync>;

/// Whether a link of the node's with another machine has stood since
/// a time, in milliseconds since the epoch
/// ([`started::linked_since`]).
pub type Linked = Arc<dyn Fn(i64) -> bool + Send + Sync>;

/// What a node takes builds with.
#[derive(Clone)]
pub struct Given {
    /// The store a build's path must be an entry of.
    pub store: PathBuf,
    /// The program that fetches a path, `nix-store`.
    pub realise: PathBuf,
    /// The program that checks a path's signatures, `nix`.
    pub verify: PathBuf,
    /// The folder of the node's own links, where `mycelium` names the
    /// build its unit starts.
    pub links: PathBuf,
    /// The file the last take's ending is kept in.
    pub kept: PathBuf,
    /// The program this node is, which is the build a take pointed its
    /// link at only where what starts the node starts what the link
    /// names.
    pub runs: PathBuf,
    /// The keys a build of mycelium must be signed by one of, each as
    /// nix writes a key it trusts ([`key`]), or none where the node
    /// was given none and so takes no mycelium.
    pub keys: Vec<String>,
    /// The node's realm, named to a build as it is asked what it knows,
    /// or none where the node said none.
    pub realm: Option<String>,
    /// Whether the node stands linked with another machine, which a
    /// build of mycelium it then takes must do again to prove itself.
    pub linked: Linked,
    /// The build of mycelium the node's unit starts where its link
    /// names none, if the unit said it ([`started::OWN_BUILD`]).
    pub own: Option<PathBuf>,
    /// Whether what started this node counted its start on a build on
    /// trial, so the node counts none itself.
    pub counted: bool,
    /// Where the harness's unit is asked, and the profiles it moves.
    pub harness: harness::Places,
    /// How the node is restarted on a build it took.
    pub restart: Restart,
    /// Held by the take under way, so a second waits its turn.
    pub busy: Arc<tokio::sync::Mutex<()>>,
    /// Told once the node takes clients, having read its store, which a
    /// build on trial's health is timed from ([`started::prove`]).
    pub taking: Arc<tokio::sync::Notify>,
    /// Told the build this node's own health proved, which the node
    /// then passes on to the rooms beside it ([`passed`]). A trial's
    /// end tells it only of a build whose take asked for it to go
    /// onward ([`passed::proved`]), so no other is passed.
    pub proved: passed::Proved,
    /// The folder the node's sessions are held in, which a take
    /// counts them by ([`stood`]), or none where it wasn't told.
    pub sessions: Option<PathBuf>,
}

impl Given {
    /// What this machine's node takes builds with, keeping its links and
    /// the last take's ending under `state`, given no key yet, and
    /// counting its own starts.
    #[must_use]
    pub fn here(state: &Path, restart: Restart) -> Self {
        Self {
            store: "/nix/store".into(),
            realise: "nix-store".into(),
            verify: "nix".into(),
            links: links_in(state),
            kept: kept_in(state),
            // Unknown, it is no build's, and a take then points back.
            runs: std::env::current_exe().unwrap_or_default(),
            keys: Vec::new(),
            realm: None,
            // Until the node says what its store marks of its links.
            linked: Arc::new(|_| false),
            own: None,
            counted: false,
            harness: harness::Places::here(),
            restart,
            busy: Arc::default(),
            taking: Arc::default(),
            proved: passed::Proved::default(),
            sessions: None,
        }
    }
}

/// The folder of a node's own links, in its `state` folder.
#[must_use]
pub fn links_in(state: &Path) -> PathBuf {
    state.join("links")
}

/// The file a node keeps its last take's ending in, in its `state` folder.
#[must_use]
pub fn kept_in(state: &Path) -> PathBuf {
    state.join("taken.json")
}

/// The letters nix writes a store path's hash in.
const HASH_LETTERS: &str = "0123456789abcdfghijklmnpqrsvwxyz";

/// How many of them a store path's hash is.
const HASH_LENGTH: usize = 32;

/// The letters a store path's name may hold besides letters and digits.
const NAME_MARKS: &str = "+-._?=";

/// The name a store's entry called `part` goes by after its hash, if
/// `part` is spelled as one is: a hash in nix's own letters, a dash,
/// and a name.
fn name_of(part: &str) -> Option<&str> {
    let (hash, name) = part.split_once('-')?;
    let hashed = hash.len() == HASH_LENGTH && hash.chars().all(|one| HASH_LETTERS.contains(one));
    (hashed && !name.is_empty()).then_some(name)
}

/// Why `path` is spelled as no store path is, if it isn't: one is a
/// folder and, below it, a single name, which is a hash in nix's own
/// letters, a dash, and a name of letters, digits and [`NAME_MARKS`],
/// with no entry of a store among the folder's own names. So it holds
/// no space, bracket or line's end, and can be said in a log's line as
/// it is; it names no file below a build nor a path that climbs out;
/// and nix reads nothing more into it, as it reads an output to build
/// into `x.drv!out`. A derivation is spelled so too, and is refused,
/// since nix would build it where it is asked to fetch.
///
/// Which store it is an entry of is for the machine taking it to say
/// ([`checked`]): the node asked and the end of a link ask only this.
///
/// # Errors
///
/// When it is spelled any other way, or names a derivation.
pub fn spelled(path: &Path) -> Result<(), String> {
    let plain = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || NAME_MARKS.contains(letter))
    };
    let name = path
        .to_str()
        .and_then(|said| said.strip_prefix('/'))
        .filter(|below| below.split('/').all(plain))
        .and_then(|below| below.rsplit_once('/'))
        .filter(|(folder, _)| !folder.split('/').any(|part| name_of(part).is_some()))
        .and_then(|(_, entry)| name_of(entry));
    match name {
        Some(name) if name.rsplit_once('.').is_some_and(|(_, kind)| kind == "drv") => Err(format!(
            "{} is a derivation, which nix would build, and a take builds nothing, so it \
             isn't taken",
            path.display()
        )),
        Some(_) => Ok(()),
        None => Err(format!(
            "{} is spelled as no store path is, so it isn't taken: one is a folder and, below \
             it, a name of {HASH_LENGTH} letters of nix's hash, a dash, and letters, digits \
             and + - . _ ? =",
            path.display()
        )),
    }
}

/// Why `path` is no build in `store`, if it isn't: a take names a store
/// path itself, spelled as one is ([`spelled`]), in this machine's own
/// store.
///
/// # Errors
///
/// When it is anything else.
pub fn checked(store: &Path, path: &Path) -> Result<(), String> {
    spelled(path)?;
    if path.parent() == Some(store) {
        return Ok(());
    }
    Err(format!(
        "{} is no path of {}, so it isn't taken",
        path.display(),
        store.display()
    ))
}

/// Takes `take` on this machine: fetched, checked as signed, and then by
/// its kind. Answers how it ended, as [`Taken::value`] says it: a harness
/// as taken, mycelium as restarting, or as taken where the node runs it
/// by its link already. Neither is while a build of mycelium taken
/// before is on trial.
///
/// # Errors
///
/// When the path is no store path, nix can't fetch it or doesn't find it
/// signed, in nix's words, or its kind's own step refuses it.
pub async fn here(given: &Given, take: &Take) -> Result<Value, String> {
    taking(given, take, None).await
}

/// Takes `take` as [`here`] does, it being one the end of a link
/// says is passed on, by a room that vouched for it or not as `by`
/// says, which changes only what is kept of it ([`stood`]), but for
/// two builds of mycelium. One that is another of the revision this
/// node runs is fetched, checked and left, answered as
/// [`passed::KEPT_ITS_OWN`], no fact kept: of two rooms that each run
/// a build of one revision, each would else take the other's, prove it
/// and pass it back, without end. And the very build on trial here is
/// answered as [`passed::ON_TRIAL`], so the room that passed it on
/// waits for how the trial ends before it asks another. What the
/// machine that made this one asks stays a take of that build,
/// whatever its revision, and is refused while any is on trial. And
/// while this room's mark says it stays on the build it runs
/// ([`passed::held_here`]), any build passed on is refused but the
/// one on trial and the one the node runs already: before it is
/// fetched and, for a build of mycelium, after each wait on nix.
///
/// # Errors
///
/// As [`here`] refuses.
pub async fn here_as_passed(given: &Given, take: &Take, by: Passed) -> Result<Value, String> {
    taking(given, take, Some(by)).await
}

/// Takes `take` as [`here`] says, or as [`here_as_passed`] does where
/// the end of a link said it is passed on, vouched for or not as `by`
/// says.
async fn taking(given: &Given, take: &Take, by: Option<Passed>) -> Result<Value, String> {
    let passed = by.is_some();
    checked(&given.store, &take.path)?;
    let _turn = given.busy.lock().await;
    // Of either kind: both end in the one `taken` fact, which a
    // harness taken meanwhile would write over the trial's.
    if let Some(proving) = pointed::read(&given.links) {
        if passed && take.kind == Kind::Mycelium && proving.path == take.path {
            return Ok(passed::on_trial(take));
        }
        return Err(proving.holds_off(&take.path));
    }
    match take.kind.profiled() {
        None => mycelium(given, take, by).await,
        Some(profiled) => {
            if let Some(stays) = passed::held_here(&given.links, take, passed) {
                return Err(stays);
            }
            let profile = given.harness.profiles.join(profiled.name);
            let linked = floored::named_by(&profile, &take.path, profiled.thing)?;
            // What its unit takes it by, so root takes the build signed.
            let described = fetched(given, &take.path, None, None).await?;
            // Read only now: until nix found it signed, what the path
            // holds is anyone's, the file its revision is said in too.
            floored::of(take.kind).passes(&take.path, linked.as_deref(), floored::now())?;
            let hash = harness::hash_said(&take.path, &described)?;
            harness::ask(&given.harness.of(profiled), &take.path, &hash).await?;
            let taken = Taken::now(take, TOOK, None);
            keep(&given.kept, &taken);
            Ok(taken.value())
        }
    }
}

/// Fetches `take`'s build and checks it, has nix hold it and the build
/// the link names now against its collection ([`rooted`]), points the
/// node's link at it and asks the node to restart on it, answering
/// that it does; or that it took, where the node runs it by its link
/// already ([`pointed::stands`]), or kept its own, where a room beside
/// it passed on another build of the revision it runs, vouched for
/// or not as `by` says.
async fn mycelium(given: &Given, take: &Take, by: Option<Passed>) -> Result<Value, String> {
    let passed = by.is_some();
    let path = take.path.display();
    if given.keys.is_empty() {
        return Err(format!(
            "this node was given no key a build of mycelium must be signed by, as `mycelium \
             node --take-key` gives it one, so {path} isn't taken"
        ));
    }
    let ran = build_of(&given.store, &given.runs);
    if pointed::stands(&given.links, &given.kept, &take.path, ran.as_deref()) {
        // Answered and not kept: nothing here changed, and the fact
        // may be another take's ending its asker has yet to read.
        return Ok(Taken::now(take, TOOK, None).value());
    }
    // Before anything is fetched: a room that stays looks at no build
    // passed to it, and the room that passed it goes on to the next.
    if let Some(stays) = passed::held_here(&given.links, take, passed) {
        return Err(stays);
    }
    std::fs::create_dir_all(&given.links)
        .map_err(|error| format!("{} can't be made: {error}", given.links.display()))?;
    // Held apart while it is checked, so a build refused moves no root
    // of the node's, and is held by nothing once it is.
    let apart = given.links.join(pointed::FETCHED);
    let checked = passes(given, &take.path, &apart, ran.as_deref()).await;
    // Read again now, before any root moves: the fetch took minutes,
    // and whoever heard a build was going round laid the mark in them.
    let held_since = |before| passed::held_since(&given.links, take, passed, before);
    let checked = checked.and_then(|()| held_since("it was fetched"));
    // Read only now, as the floor is: nix found the build signed.
    let same = (passed && checked.is_ok())
        .then(|| floored::MYCELIUM.same(&take.path, ran.as_deref()))
        .flatten();
    let held = match (checked, same) {
        (Ok(()), None) => rooted::held(given, &take.path).await,
        (Ok(()), Some(same)) => {
            let _ = std::fs::remove_file(&apart);
            return Ok(passed::kept_its_own(take, &same));
        }
        (Err(refused), _) => Err(refused),
    };
    let _ = std::fs::remove_file(&apart);
    let were = held?;
    // And a last time: nix may be minutes over holding a build too.
    held_since("nix was asked to keep it").inspect_err(|_| were.put_back(&given.links))?;
    // A link that said nothing for as long as one may is taken as gone.
    let silent = i64::try_from(crate::link::SILENT_AFTER.as_millis()).unwrap_or(i64::MAX);
    let since = jiff::Timestamp::now()
        .as_millisecond()
        .saturating_sub(silent);
    let linked = (given.linked)(since);
    let marks = (linked, &take.onward);
    pointed::point(&given.links, &take.path, ran.as_deref(), marks).map_err(|error| {
        // Nothing was taken, so nix holds what it held before.
        were.put_back(&given.links);
        format!(
            "{} couldn't be pointed at {path}: {error}",
            given.links.join(pointed::LINK).display()
        )
    })?;
    stood::pointed(given, take, by);
    let stays = passed.then(|| passed::stays(&given.links)).flatten();
    said!("{}", told::restarts(take, stays));
    take.onward.said_as_taken(&take.path);
    // Timed before the restart is asked, so whatever the build says once
    // it is back is timed no earlier, and whoever asked reads it as new.
    let restarting = Taken::now(take, RESTARTING, None).value();
    (given.restart)();
    Ok(restarting)
}

/// Fetches the build of mycelium at `path`, held by the root `apart`
/// while it is looked at, and says why it isn't one to take, if it
/// isn't: nix doesn't find it signed by a key the node was given, or
/// all it needs signed; its revision is below the floor the build
/// `ran` sets, or too far ahead; or it doesn't say it takes builds.
async fn passes(
    given: &Given,
    path: &Path,
    apart: &Path,
    ran: Option<&Path>,
) -> Result<(), String> {
    fetched(given, path, Some(apart), Some(&given.keys)).await?;
    // Before its own program is asked anything: the floor only reads.
    floored::MYCELIUM.passes(path, ran, floored::now())?;
    takes_builds(path, given.realm.as_deref()).await
}

/// Whether `program` is a file its owner may run.
fn runs(program: &Path) -> bool {
    std::fs::metadata(program)
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o100 != 0)
}

/// Why the build at `path` isn't a mycelium that takes builds, if it
/// isn't: its own program is asked which acts it knows, and names the
/// take's frame only where it would prove itself or point back once
/// started, and could be asked to take the next. It is asked in the
/// node's own `realm`: a build from before the acts were listed with no
/// realm said asks for one, and a node given its realm by flag holds
/// none in its environment for the build to read.
async fn takes_builds(path: &Path, realm: Option<&str>) -> Result<(), String> {
    let program = path.join("bin/mycelium");
    if !runs(&program) {
        return Err(format!(
            "{} holds no bin/mycelium to run, so it isn't taken as mycelium",
            path.display()
        ));
    }
    let mut asking = tokio::process::Command::new(&program);
    asking
        .args(["ssh", "--acts"])
        .stdin(Stdio::null())
        .kill_on_drop(true);
    if let Some(realm) = realm {
        asking.env(REALM_NAMED, realm);
    }
    let asked = asking.output();
    let says = match tokio::time::timeout(SAYS_WITHIN, asked).await {
        Ok(Ok(said)) => said.status.success() && names_take(&said.stdout),
        _ => false,
    };
    if says {
        return Ok(());
    }
    Err(format!(
        "{}'s bin/mycelium doesn't say it takes builds, as `mycelium ssh --acts` naming \
         `{TAKES}` does, so it could neither prove itself nor point back, and isn't taken as \
         mycelium",
        path.display()
    ))
}

/// Whether the acts a build `said` it knows name a take.
fn names_take(said: &[u8]) -> bool {
    String::from_utf8_lossy(said)
        .lines()
        .any(|act| act == TAKES)
}

/// Fetches `path` from the cache nix substitutes from, held against
/// nix's collection as `root` where one is given, then has nix check it
/// and all it needs beyond the running system are signed by a key nix
/// trusts ([`needed::found_signed`]), and that it is no
/// content-addressed path itself, of which nix asks none. Where it must
/// be signed by one of `keys`, nix is first asked of the path alone
/// with those keys alone trusted. Answers what nix described it as.
async fn fetched(
    given: &Given,
    path: &Path,
    root: Option<&Path>,
    keys: Option<&[String]>,
) -> Result<Vec<u8>, String> {
    let realise: Vec<&OsStr> = match root {
        Some(root) => rooted::held_by(root).to_vec(),
        None => vec![OsStr::new("--realise")],
    };
    said(&given.realise, &realise, path, "fetch").await?;
    if let Some(keys) = keys {
        // Nix reads each word of what it is given as a key and trusts
        // them all. It also trusts what the machine's own signing
        // keys would sign, so it is told it has none: the keys the
        // node was given alone count.
        let trusted = keys.join(" ");
        let by_key = ["store", "verify", "--sigs-needed", "1", "--option"];
        let by_key = by_key.into_iter().chain(["trusted-public-keys", &trusted]);
        let by_key = by_key.chain(["--option", "secret-key-files", ""]);
        let by_key: Vec<&OsStr> = by_key.map(OsStr::new).collect();
        let could = format!("find a signature of {} on", signers(keys));
        said(&given.verify, &by_key, path, &could).await?;
    }
    needed::found_signed(given, path).await?;
    let describe = ["path-info", "--json"].map(OsStr::new);
    let described = said(&given.verify, &describe, path, "describe").await?;
    signed(path, &described)?;
    Ok(described)
}

/// Why the build at `path`, which nix found signed, isn't known to be,
/// from what nix `described` it as: nix takes a content-addressed path
/// unsigned, so one is refused, as is a description that doesn't say.
/// Nix has written it as a list, as a map by path and within a wrapper,
/// each path's part holding its `narHash`, and its `ca` where it is
/// content-addressed, so the one part holding a `narHash` is read.
fn signed(path: &Path, described: &[u8]) -> Result<(), String> {
    let described = serde_json::from_slice::<Value>(described).unwrap_or(Value::Null);
    let mut parts = Vec::new();
    described_parts(&described, &mut parts);
    match parts.as_slice() {
        [part] if part.get("ca").is_none_or(Value::is_null) => Ok(()),
        [_] => Err(format!(
            "{} is content-addressed, which nix takes unsigned from anyone who can add to \
             its store, so it isn't taken",
            path.display()
        )),
        _ => Err(format!(
            "nix described {} as nothing that says whether it is content-addressed, so it \
             isn't known to be signed and isn't taken",
            path.display()
        )),
    }
}

/// Gathers into `parts` each part of `described` that describes a path,
/// which is one holding a `narHash`.
fn described_parts<'a>(described: &'a Value, parts: &mut Vec<&'a Value>) {
    match described {
        Value::Object(part) if part.contains_key("narHash") => parts.push(described),
        Value::Object(within) => {
            for one in within.values() {
                described_parts(one, parts);
            }
        }
        Value::Array(within) => {
            for one in within {
                described_parts(one, parts);
            }
        }
        _ => {}
    }
}

/// Runs `program` with `words` and then `path`, answering what it wrote,
/// or says why nix couldn't do what it was asked, in its own last words.
async fn said(
    program: &Path,
    words: &[&OsStr],
    path: &Path,
    could: &str,
) -> Result<Vec<u8>, String> {
    let running = tokio::process::Command::new(program)
        .args(words)
        .arg(path)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = match tokio::time::timeout(NIX_WITHIN, running).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            return Err(format!(
                "{} couldn't be run to {could} {}: {error}",
                program.display(),
                path.display()
            ));
        }
        Err(_) => {
            return Err(format!(
                "nix didn't {could} {} within {NIX_WITHIN:?}",
                path.display()
            ));
        }
    };
    if output.status.success() {
        return Ok(output.stdout);
    }
    let words = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = words
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let last = lines[lines.len().saturating_sub(MOST_WORDS)..].join("\n");
    // These cross a link to whoever asked, so no cache's secret goes along.
    let last = told::without_secrets(&last);
    Err(format!("nix couldn't {could} {}: {last}", path.display()))
}
