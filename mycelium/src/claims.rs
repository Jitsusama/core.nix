//! Which trees cut for sessions are still claimed: each claim a
//! harness keeps of a tree, read from a folder, with how each
//! session it names stands as the node asked says by its id
//! ([`crate::wire::Stands`]). It says of each that its tree is kept,
//! may go or is neither and why, and counts them. It removes nothing: what
//! removes a tree is the harness's own sweep, which holds the
//! tree's record, its locks and its quest, and reads this as one
//! more witness.
//!
//! A claim is a file of JSON whose name ends `.json`, saying the
//! tree's `path` and `sessions`, the ids of the sessions it was cut
//! for. What else it says, as the processes that own the tree, is
//! the harness's to judge and isn't read here. Nor is a claim's
//! word proof of anything: whoever writes the folder names any path
//! there, so what removes a tree holds its path from the harness
//! that cut it and reads its claim again as it does.
//!
//! A tree removed wrongly is work lost, and one kept wrongly is disk
//! held a while longer, so everything errs toward keeping. A tree
//! may go only where every session its claim names ended on this
//! machine for good, as its node says with the rules it judged that
//! end by, and longer ago than a grace: a session a person brings
//! back on its own conversation later was ended in between. A
//! session that runs, is parked, was carried to another machine or
//! isn't known to have ended keeps it. So does an end that says no
//! rule, as a node older than the rules says it, or no time that
//! reads; an end judged by a seat's rules, as a machine whose
//! sessions run as another account than its node judges one, since
//! no word yet says the node watched that seat's leaving through
//! the whole hold; and an end judged by any rules but the ones
//! taken here, as a later node may say. An end by fewer of the
//! rules taken here, in their order, is said apart, its tree
//! neither kept nor free: an end by `own` alone was noted by a node
//! that took a hold's end as its session's last word, which a
//! session carried away may have spoken past, and one by `own`
//! then `seen` by a node that didn't watch the session's leaving,
//! as one that never saw it running. The node tells an
//! end only while no other machine says anything of its session,
//! so what is left is a session started elsewhere that this node
//! never heard of again, and what removes a tree weighs that by
//! what a carry leaves in its quest's handover here, which isn't
//! read here and is no proof: a handover cleared away before the
//! end was noted says nothing of a session that left alive, so one
//! that is gone keeps its tree. A claim that can't be read,
//! or names no tree or no session, keeps its tree too: the node can
//! say nothing of it. And a tree is one thing however many claims
//! name it by one path: one a claim keeps, one within it and one it
//! is within are kept whatever another claim says of them, and
//! where a claim can't be read far enough to say which tree it
//! claims, it may claim any, so none is said free beside it. A
//! claim kept only so keeps no other's tree in its turn. Paths are
//! compared by their names as they are written: no link is
//! followed and no case folded here, which what removes a tree
//! does before it compares.
//!
//! What a node can't say stays unsaid: a session that ended before
//! the node's record of ends began is not known for good, so its
//! tree is never said free here, and is the harness's to judge by
//! what else it knows.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::ops::Bound;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

use serde::Serialize;
use serde_json::Value;

use crate::client::Client;
use crate::wire::{Request, Response, Stands};

/// The grace an end is given where none is asked, in hours: a day.
pub const GRACE_HOURS: u32 = 24;

/// The most of one claim that is read, in bytes: a claim past it is
/// one that can't be read.
const READ_MOST: u64 = 1 << 20;

/// The most claims one folder is read to. A folder holding more is
/// refused whole, since which were left out would be told by none.
const CLAIMS_MOST: usize = 1 << 16;

/// The longest a session's id is, in bytes; a claim naming a longer
/// one can't be read.
const ID_MOST: usize = 128;

/// How long the node is given to take one ask, and as long again
/// to answer it whole, which it does from what it holds: a socket
/// that takes an ask and says nothing must hold no sweep. The
/// connecting itself is bounded by nothing here.
const ANSWER_WITHIN: Duration = Duration::from_secs(30);

/// The most one answer is read to, in bytes: 256 sessions, each an
/// id and how it stands, in far less.
const ANSWER_MOST: u64 = 1 << 20;

/// The rules an end is taken by, exactly these, in this order, and
/// no others: `own`, a hold's end is the end of the session last
/// seen running in it, as a node whose sessions run as its own
/// account judges; `seen`, that end is no word of the session
/// later than the node last saw it running there; and `leaving`,
/// the node saw the session running and each look since took what
/// it saw of its leaving. `own` alone is an older node's, and `own`
/// then `seen` an older node's or an end of a session its node
/// didn't watch: neither is taken.
const TAKEN: [&str; 3] = ["own", "seen", "leaving"];

/// How many claims a lesser line names at most ([`Judged::from`]).
const FROM_MOST: usize = 16;

/// The rule a node whose sessions run as another account judges an
/// end by, which frees no tree yet: by the word a node is to say
/// for it, and by the one every node has said, which an end kept
/// from before says for good, since no kept end is rewritten.
/// Either is the one rule.
const SESSION: [&str; 2] = ["session", "seat"];

/// A claim as its file says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// Its file's name.
    pub claim: String,
    /// The tree it claims, where it reads that far and names one.
    pub tree: Option<String>,
    /// The sessions it names, where each reads as an id.
    pub sessions: Option<Vec<String>>,
}

/// Why a tree is kept, may go or is neither, the first of these
/// that holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// Its claim can't be read, or names no tree.
    Unread,
    /// Its claim names no session.
    Unnamed,
    /// A session that claims it runs here.
    Runs,
    /// A session that claims it is parked here, to be woken.
    Parked,
    /// A session that claims it was carried to another machine.
    Carried,
    /// The node doesn't know that a session that claims it ended.
    Unknown,
    /// A session that claims it ended by the rules taken here, or
    /// by fewer of them in their order, less than the grace ago.
    Grace,
    /// The end of a session that claims it says no rule, or is by
    /// the rules taken here or fewer of them in their order and
    /// says no time that reads.
    Unjudged,
    /// A session that claims it ended by a seat's rules. Said by
    /// the word it was first, until whatever reads what is said
    /// here takes the new one.
    #[serde(rename = "seat")]
    Session,
    /// The end of a session that claims it was judged by rules that
    /// aren't taken here, as a later node's.
    Rules,
    /// Every session that claims it ended longer ago than the
    /// grace, and one that claims it, a tree it is within or one
    /// within it by fewer of the rules taken here, in their order,
    /// as an older node noted it or one that didn't watch that
    /// session: neither kept nor free.
    Lesser,
    /// Every session its claim names ended so, yet another claim,
    /// kept in its own right, names this tree, one it is within
    /// or one within it, or can't be read far enough to say which
    /// tree it keeps.
    Shared,
    /// Every session that claims it ended, by rules taken here and
    /// longer ago than the grace: it may go.
    Ended,
}

/// Whether a tree is kept or may go, or neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Is {
    /// Something still claims it, or nothing can say.
    Kept,
    /// Nothing this node knows claims it, and the end of a session
    /// that claimed it, a tree it is within or one within it was
    /// noted by lesser rules than are taken here ([`Why::Lesser`]):
    /// it may go only by what else whoever removes it reads, never
    /// by this alone.
    Lesser,
    /// Nothing claims it any more.
    Free,
}

/// What is said of one claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Judged {
    /// Its file's name.
    pub claim: String,
    /// The tree it claims, where it reads that far and names one.
    pub tree: Option<String>,
    /// Whether that tree is kept, may go or is neither.
    pub is: Is,
    /// Why.
    pub why: Why,
    /// How each session it names stands, as the node said it and
    /// not known where it said nothing; none where the claim
    /// can't be read.
    pub sessions: BTreeMap<String, Stands>,
    /// The claims it is lesser by, by their files' names: those
    /// lesser in their own right of its tree, then of each tree
    /// around it from the nearest out, then of each within it in
    /// the order of their paths, a tree's in the order its claims
    /// are said, [`FROM_MOST`] at most; none of a tree that isn't
    /// lesser, and one at least of each that is. Whoever removes
    /// it weighs their sessions, which this claim's own needn't
    /// be among.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<String>,
    /// Whether it is lesser by more claims than `from` names.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
}

/// How many claims were read, and how many of each kind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    claims: usize,
    free: usize,
    lesser: usize,
    kept: usize,
    runs: usize,
    parked: usize,
    carried: usize,
    unknown: usize,
    grace: usize,
    unjudged: usize,
    /// Said by the word it was first, as [`Why::Session`] is.
    #[serde(rename = "seat")]
    session: usize,
    rules: usize,
    shared: usize,
    unnamed: usize,
    unread: usize,
}

/// The claims `folder` holds, in the order of their names: each
/// entry whose name ends `.json`, one that can't be read among
/// them.
///
/// # Errors
///
/// Where the folder can't be listed, or holds more claims than are
/// read.
pub fn read(folder: &Path) -> io::Result<Vec<Claim>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let name = entry?.file_name();
        // By its bytes: a name that is `.json` alone ends so too.
        if name.as_encoded_bytes().ends_with(b".json") {
            names.push(name);
        }
        if names.len() > CLAIMS_MOST {
            return Err(io::Error::other(format!(
                "{} holds more than {CLAIMS_MOST} claims, which is more than are read",
                folder.display()
            )));
        }
    }
    names.sort();
    Ok((names.into_iter())
        .map(|name| {
            let (tree, sessions) = said(&folder.join(&name));
            Claim {
                claim: name.to_string_lossy().into_owned(),
                tree,
                sessions,
            }
        })
        .collect())
}

/// Whether `tree` names one place whole: below the root, by names
/// alone, so two written the same way, or one within the other,
/// read so by their names. The root itself is no tree.
fn whole(tree: &str) -> bool {
    let mut parts = Path::new(tree).components();
    let mut names = 0;
    parts.next() == Some(Component::RootDir)
        && parts.all(|part| {
            names += 1;
            matches!(part, Component::Normal(_))
        })
        && names > 0
}

/// What the claim at `path` holds, or none where it can't be read:
/// no file of its own, as a folder or a pipe is none, one past what
/// is read, or one that is no JSON.
fn held(path: &Path) -> Option<Value> {
    // Asked before it is opened: a pipe opens only once written to.
    if !fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut text = String::new();
    (fs::File::open(path).ok()?.take(READ_MOST + 1))
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > READ_MOST {
        return None;
    }
    serde_json::from_str(&text).ok()
}

/// The tree the claim at `path` names, where it reads and names one
/// whole, and the sessions it names, where each is an id: a tree
/// with no sessions that read is still the tree that claim keeps.
fn said(path: &Path) -> (Option<String>, Option<Vec<String>>) {
    let Some(claim) = held(path) else {
        return (None, None);
    };
    let tree = (claim.get("path").and_then(Value::as_str))
        .filter(|tree| whole(tree))
        .map(str::to_owned);
    let sessions = match claim.get("sessions") {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(sessions) => sessions.as_array().and_then(|sessions| {
            (sessions.iter())
                .map(|id| {
                    (id.as_str())
                        .filter(|id| !id.is_empty() && id.len() <= ID_MOST)
                        .map(str::to_owned)
                })
                .collect()
        }),
    };
    (tree, sessions)
}

/// The sessions `claim` names, where it reads whole: its tree and
/// each of them.
fn named(claim: &Claim) -> Option<&Vec<String>> {
    claim.sessions.as_ref().filter(|_| claim.tree.is_some())
}

/// Each session `claims` that read whole name, once, in order.
#[must_use]
pub fn ids(claims: &[Claim]) -> Vec<String> {
    let once: BTreeSet<&String> = claims.iter().filter_map(named).flatten().collect();
    once.into_iter().cloned().collect()
}

/// Why `stands` keeps a tree its session claims, or that it is an
/// end taken, as `now` reads and with `grace` given it.
fn why(stands: &Stands, now: jiff::Timestamp, grace: jiff::SignedDuration) -> Why {
    let (since, by) = match stands {
        Stands::Runs => return Why::Runs,
        Stands::Parked => return Why::Parked,
        Stands::Carried { .. } => return Why::Carried,
        Stands::Unknown => return Why::Unknown,
        Stands::Ended { since, by, .. } => (since, by),
    };
    if by.is_empty() {
        return Why::Unjudged;
    }
    if by.iter().any(|rule| SESSION.contains(&rule.as_str())) {
        return Why::Session;
    }
    // Fewer of the rules taken, in their order: `own` alone, or
    // `own` then `seen`.
    let lesser = by.len() < TAKEN.len() && by.iter().zip(TAKEN).all(|(rule, taken)| rule == taken);
    if !lesser && by.iter().map(String::as_str).ne(TAKEN) {
        return Why::Rules;
    }
    let Ok(since) = since.parse::<jiff::Timestamp>() else {
        return Why::Unjudged;
    };
    match since.checked_add(grace) {
        Ok(past) if past <= now && lesser => Why::Lesser,
        Ok(past) if past <= now => Why::Ended,
        _ => Why::Grace,
    }
}

/// What is said of `claim` by itself, each session it names
/// standing as `stands` says, and one it says nothing of as not
/// known.
fn judged(
    claim: &Claim,
    stands: &BTreeMap<String, impl AsRef<Stands>>,
    now: jiff::Timestamp,
    grace: jiff::SignedDuration,
) -> Judged {
    let named = named(claim);
    let sessions: BTreeMap<String, Stands> = (named.into_iter().flatten())
        .map(|id| {
            let stands = stands.get(id).map(|one| one.as_ref().clone());
            let stands = stands.unwrap_or(Stands::Unknown);
            (id.clone(), stands)
        })
        .collect();
    let why = match named {
        None => Why::Unread,
        Some(_) => (sessions.values())
            .map(|stands| why(stands, now, grace))
            .min()
            .unwrap_or(Why::Unnamed),
    };
    Judged {
        claim: claim.claim.clone(),
        tree: claim.tree.clone(),
        is: match why {
            Why::Ended => Is::Free,
            Why::Lesser => Is::Lesser,
            _ => Is::Kept,
        },
        why,
        sessions,
        from: Vec::new(),
        more: false,
    }
}

/// What is said of each of `claims`, in their order, a tree kept
/// by one claim kept for all: a tree its own claim doesn't keep is
/// kept where another claim, kept in its own right, names that
/// tree, one it is within or one within it, as their paths are
/// written, and where any claim names no tree that reads, since
/// that one may claim any. An end by lesser rules is one claim's
/// for all too: a tree its own claim says free is said lesser
/// where another claim, lesser in its own right, names that tree,
/// one it is within or one within it, whatever a keeper beside
/// makes of that other claim, and each lesser tree names the claims
/// it is so by ([`Judged::from`]). A tree lesser only by another's
/// claim makes no third so.
#[must_use]
pub fn all(
    claims: &[Claim],
    stands: &BTreeMap<String, impl AsRef<Stands>>,
    now: jiff::Timestamp,
    grace: jiff::SignedDuration,
) -> Vec<Judged> {
    let mut all: Vec<Judged> = (claims.iter())
        .map(|claim| judged(claim, stands, now, grace))
        .collect();
    // By its parts, so one within another sorts right after it.
    let parts = |tree: &String| -> PathBuf { Path::new(tree).components().collect() };
    let kept: BTreeSet<PathBuf> = (all.iter())
        .filter(|one| one.is == Is::Kept)
        .filter_map(|one| one.tree.as_ref())
        .map(parts)
        .collect();
    // Taken before any is said kept by another's claim, so one a
    // keeper beside it keeps still tells of its end.
    let mut lesser: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for one in all.iter().filter(|one| one.is == Is::Lesser) {
        if let Some(tree) = &one.tree {
            lesser
                .entry(parts(tree))
                .or_default()
                .push(one.claim.clone());
        }
    }
    let any = all.iter().any(|one| one.tree.is_none());
    for one in &mut all {
        let Some(tree) = (one.tree.as_ref()).filter(|_| one.is != Is::Kept) else {
            continue;
        };
        let tree = parts(tree);
        if any || beside(&kept, &tree) {
            one.is = Is::Kept;
            one.why = Why::Shared;
            continue;
        }
        let mut by = lesser_by(&lesser, &tree);
        let from: Vec<String> = by.by_ref().take(FROM_MOST).cloned().collect();
        if !from.is_empty() {
            one.is = Is::Lesser;
            one.why = Why::Lesser;
            one.more = by.next().is_some();
            one.from = from;
        }
    }
    all
}

/// The claims `lesser` holds of `tree`, then of each tree it is
/// within from the nearest out, then of each within it in the order
/// of their paths, each by its parts.
fn lesser_by<'a>(
    lesser: &'a BTreeMap<PathBuf, Vec<String>>,
    tree: &'a Path,
) -> impl Iterator<Item = &'a String> {
    let around = tree.ancestors().filter_map(|above| lesser.get(above));
    let from = (Bound::Excluded(tree), Bound::Unbounded);
    let within = (lesser.range::<Path, _>(from))
        .take_while(move |(below, _)| below.starts_with(tree))
        .map(|(_, claims)| claims);
    around.chain(within).flatten()
}

/// Whether `trees` holds `tree`, one it is within or one within it,
/// each by its parts.
fn beside(trees: &BTreeSet<PathBuf>, tree: &Path) -> bool {
    let within = tree.ancestors().any(|above| trees.contains(above));
    let from = (Bound::Included(tree), Bound::Unbounded);
    let holds = (trees.range::<Path, _>(from).next()).is_some_and(|below| below.starts_with(tree));
    within || holds
}

/// The counts of `judged`.
#[must_use]
pub fn counts(judged: &[Judged]) -> Counts {
    let mut counts = Counts {
        claims: judged.len(),
        ..Counts::default()
    };
    for one in judged {
        let count = match one.why {
            Why::Unread => &mut counts.unread,
            Why::Unnamed => &mut counts.unnamed,
            Why::Runs => &mut counts.runs,
            Why::Parked => &mut counts.parked,
            Why::Carried => &mut counts.carried,
            Why::Unknown => &mut counts.unknown,
            Why::Grace => &mut counts.grace,
            Why::Unjudged => &mut counts.unjudged,
            Why::Session => &mut counts.session,
            Why::Rules => &mut counts.rules,
            Why::Lesser => &mut counts.lesser,
            Why::Shared => &mut counts.shared,
            Why::Ended => &mut counts.free,
        };
        *count += 1;
    }
    counts.kept = counts.claims - counts.free - counts.lesser;
    counts
}

impl Judged {
    /// It in words, with the grace an end was given, in hours: what
    /// its claim named is escaped, so nothing a claim holds steers
    /// a terminal.
    #[must_use]
    pub fn line(&self, grace: u32) -> String {
        let tree = self.tree.as_ref().unwrap_or(&self.claim).escape_debug();
        let why = match self.why {
            Why::Unread => "its claim can't be read, or names no tree".to_owned(),
            Why::Unnamed => "its claim names no session, so no node can say".to_owned(),
            Why::Runs => "a session that claims it runs here".to_owned(),
            Why::Parked => "a session that claims it is parked here, to be woken".to_owned(),
            Why::Carried => "a session that claims it was carried to another machine, whose \
                             node says how it stands"
                .to_owned(),
            Why::Unknown => "this node doesn't know that a session that claims it ended".to_owned(),
            Why::Grace => {
                format!("a session that claims it ended less than {grace} hours ago")
            }
            Why::Unjudged => "the end of a session that claims it says no rule it was judged \
                              by, or no time"
                .to_owned(),
            Why::Session => "a session that claims it ended by a seat's rules, which free \
                             no tree yet"
                .to_owned(),
            Why::Rules => "the end of a session that claims it was judged by rules that \
                           aren't taken here"
                .to_owned(),
            Why::Lesser => {
                // Quoted as well as escaped, so a name holding a
                // comma reads as one claim.
                let from: Vec<String> =
                    (self.from.iter().map(|claim| format!("{claim:?}"))).collect();
                let (from, more) = (from.join(", "), if self.more { " and more" } else { "" });
                format!(
                    "each session that claims it ended here more than {grace} hours ago, \
                     and one that claims it, a tree it is within or one within it by fewer \
                     rules than are taken here, as an older node noted it or one that \
                     didn't watch that session (see {from}{more}): no other machine's \
                     record of that session is held here, and what removes the tree reads \
                     its hypha's handover first"
                )
            }
            Why::Shared => "another claim keeps it, a tree it is within or one within it, \
                            or names no tree that reads and may claim any"
                .to_owned(),
            Why::Ended => format!(
                "each session that claims it ended here for good more than {grace} hours ago"
            ),
        };
        match self.is {
            Is::Kept => format!("{tree} is kept: {why}"),
            Is::Lesser => format!("{tree} is neither kept nor free: {why}"),
            Is::Free => format!("{tree} may go: {why}"),
        }
    }
}

impl Counts {
    /// They in words, on one line.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "{} claims: {} may go, {} neither kept nor free, {} kept ({} run, {} parked, \
             {} carried, {} unknown, {} in grace, {} unjudged, {} by a seat's end, {} by \
             rules not taken, {} by another claim, {} unnamed, {} unread)",
            self.claims,
            self.free,
            self.lesser,
            self.kept,
            self.runs,
            self.parked,
            self.carried,
            self.unknown,
            self.grace,
            self.unjudged,
            self.session,
            self.rules,
            self.shared,
            self.unnamed,
            self.unread
        )
    }
}

/// How each of `ids` stands, as the node at `socket` answers it:
/// asked [`Stands::MOST`] an ask, each on a connection of its own,
/// since a worker socket takes it as a connection's first ask, and
/// each given up on where the node, once connected to, doesn't take
/// it or doesn't answer it whole in time. None to ask of asks
/// nothing, so no node need be there.
fn asked(socket: &Path, ids: &[String]) -> io::Result<BTreeMap<String, Stands>> {
    let mut stands = BTreeMap::new();
    for ids in ids.chunks(Stands::MOST) {
        let mut client = Client::connect_whole_within(socket, ANSWER_WITHIN, ANSWER_MOST)?;
        match client.ask(&Request::Stands(ids.to_vec()))? {
            Ok(Response::Stands(said)) => {
                stands.extend(said.into_iter().map(|(id, one)| (id, one.stands)));
            }
            Ok(_) => {
                return Err(io::Error::other(
                    "the node answered something other than how sessions stand",
                ));
            }
            Err(why) => return Err(io::Error::other(why)),
        }
    }
    Ok(stands)
}

/// What is printed of the claims in `folder`, each session they name
/// asked of the node at `socket`: a line for each claim and the
/// counts last, in words, or each as a line of JSON. An end is given
/// `grace` hours.
///
/// # Errors
///
/// Where the folder can't be listed, or the node doesn't answer
/// how each session stands where a claim that reads whole names
/// any, so nothing is said of any claim.
pub fn printed(socket: &Path, folder: &Path, grace: u32, json: bool) -> io::Result<String> {
    let claims = read(folder)?;
    let stands = asked(socket, &ids(&claims))?;
    let now = jiff::Timestamp::now();
    let given = jiff::SignedDuration::from_hours(i64::from(grace));
    let judged = all(&claims, &stands, now, given);
    let counts = counts(&judged);
    let mut printed = String::new();
    for one in &judged {
        if json {
            printed.push_str(&serde_json::to_string(one)?);
        } else {
            printed.push_str(&one.line(grace));
        }
        printed.push('\n');
    }
    if json {
        printed.push_str(&serde_json::to_string(&counts)?);
    } else {
        printed.push_str(&counts.line());
    }
    printed.push('\n');
    Ok(printed)
}
