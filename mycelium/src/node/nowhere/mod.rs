//! Telling the sender of a line that reached nobody.
//!
//! A line sent to a peer's address goes over a link only where a
//! session by that address is, and is otherwise held back until one
//! is. Its sender heard nothing of that, and waited on an answer that
//! could not come. So the node looks at each such line
//! [`TOLD_AFTER`] it kept it: where no link sent it on, no far end
//! holds it and no session standing here answers to whom it names, it
//! tells the sender, as a finding answering the line, and says which
//! it is by what this node knows.
//!
//! Long because what the end of a link apart says of its lines is
//! taken and kept here, beside the telling it is judged for, under
//! the one lock over both.
//!
//! Every node judges for itself, by its own links and the presences
//! it holds, so the node a line ends at is the one that tells: a node
//! that sent it on says nothing, and two nodes it ended at each tell
//! once. A line is judged whole, so one that reached any of those it
//! names is not told.
//!
//! A line is judged by who stands a minute on, not by who heard it,
//! and on one machine nothing marks a line as read. So each look of
//! the node notes, of every line it watches or holds, which of the
//! addresses it names a session standing here answers to. One that
//! stood at any look and no longer does may have read the line
//! before it ended: its sender is told so ([`ENDED_SINCE`]), and
//! never that the line reached nobody. What is noted of a line is
//! kept with it and goes when it does, and only what a look saw is
//! noted: a session that stood and ended between the keeping of a
//! line and the first look at it, [`LOOKS_EVERY`] apart, is told of
//! as ended before it came.
//!
//! Where the node can say neither, it tells nobody. A line whose
//! first look read short, or came late, was never seen with its
//! session standing or not, so a session known here that no longer
//! stands is no reason to tell of it. And where a session that
//! stood here, or may have, is now known on a machine in reach, it
//! may have read the line and a link may yet send it there.
//!
//! Its own links are those it runs itself, whose notes of what each
//! far end has it can read. On a machine another dialled, its end of
//! that link runs in a process of its own, and what it sent is kept
//! there: on 5 December our round on this found that such a
//! machine's node would tell the sender of every line that link had
//! delivered that no link had sent it. So where a line is bound past
//! this store over a link the node doesn't run, it can't know and
//! tells nobody ([`why`]). Every dialled machine tells nothing of
//! such a line, each room among them, and the node that dialled it,
//! whose end of the link is its own, tells of one that ends there.
//!
//! A worker's own links are none this node runs either. A room
//! sends what its sessions say to each machine a person works at, so
//! that machine keeps a line one room's session said to a session
//! on another room, which the rooms' own link carries: on 6 December
//! our round found its node told the sender that such a line reached
//! nobody where it could not itself reach the other room. So where a
//! line kept as said on a worker names a session on a machine that
//! worker last said it links itself, the node tells nobody while
//! its presence of that session counts ([`past_its_worker`]). Two
//! rounds since (20261206T083717390-000040 and
//! 20261206T090742801-000041) bound it so: a worker that links no
//! other, and a session last seen long ago that may have ended
//! since, each left a line truly lost with no node to tell of it.
//! Only the worker's own links know which lines they sent, and say
//! nothing of it yet.
//!
//! A link that drops marks its far machine's sessions out of reach,
//! so the presences alone don't say a link apart ever stood: the
//! round's second reading found the node then told of a line that
//! link had delivered. Such a link marks that it stands as it
//! begins, at each keep and as it leaves ([`Store::mark_apart`]),
//! and a line sent no longer than [`APART_WITHIN`] before the last
//! mark may have left over it. Nor is a line judged by presences
//! that read short, which say nothing of the sessions they leave
//! out.
//!
//! So a room, which every machine dials, told its sessions nothing
//! of a line its link held back. The end of a link apart knows how
//! each line fared, and says so to its node as it goes
//! ([`Shared::fared`]): sent, there already, or held back. The node
//! notes a line sent or there already as a link of its own notes
//! it, and takes that link as its own for a line its end said it
//! held back, within [`SAID_WITHIN`] and by a process that still
//! holds the machine's claim ([`Shared::ends_link_with`]): such a
//! line is told of where nothing else has it. An end that then
//! sends the line marks first that it stands apart, and a word
//! from before a mark counts for nothing ([`links_for`]), so one
//! that comes late never has a line told of that left. Nothing is read from
//! what an end didn't say: a line it said nothing of may have
//! left over it, as one sent as the end died has, so while that end
//! said anything within [`APART_WITHIN`] of the line it is judged as
//! under a link apart's mark, which such an end stops making while
//! its node takes its word. A word that comes once its line was
//! judged changes nothing told.
//!
//! A node that starts brings up a few of a provider's programs at a
//! time ([`link::refused::Bringing`]), so a machine late in that
//! queue is dialled a minute or more on, and reads as out of reach
//! until its link says hello. On 7 December 2026 a line said three
//! seconds after a node's start was told of at the minute, twelve
//! seconds before its session's room linked and took it. So a line
//! for a session on a machine whose way still waits for its first
//! turn since the node started, or holds it, or gave it back under
//! [`TOLD_AFTER`] ago, is watched for another [`TOLD_AFTER`] and
//! judged then ([`Shared::in_a_first_turn`]): the queue's own end
//! bounds it, since each turn is given back in time, and only a
//! way's first turn counts, so a machine that never answers is
//! told of a minute after its first turn is over. A turn is given
//! back at the hello or half a minute on, so a machine that says
//! hello later than that into its dial is told of as before. A way
//! a file gave names no machine until its link says hello, so its
//! machines are those the store keeps as reached over it before
//! the node last started.
//!
//! What is told is bounded, since any session can send to an address
//! nobody holds. Only a line whose every target is an address, or a
//! peer's own group, which counts as its address, is watched, from a
//! sender that is a session's name, so never another group's line, a
//! machine-wide one, a receptor's or one of the node's own, this
//! telling among them. One whose id says it was sent
//! over [`STAMPED_WITHIN`] ago came with a catch-up and is not told,
//! nor is one stamped as far ahead, whose far ends no link notes.
//! At most [`WATCHED_MOST`] are watched at once, and a sender is told
//! once a minute, in one finding: its lines judged at one look are
//! told together, and those judged within the minute after are held
//! and told together once it is up, whether or not it says more. A
//! held line is judged again as it is told, so one a session came to
//! answer meanwhile is not told of. A
//! finding names [`TOLD_MOST`] lines and counts the rest. A line
//! passed over at either bound is counted, and the node's log says
//! how many at its next look.

mod judged;
mod line;

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use self::judged::{machines_of, maybe_read, past_its_worker, standing_here, why};
use self::line::{Line, addressed};
use super::Shared;
use super::asker::{self, Processes};
use super::link_end;
use crate::group::Group;
use crate::link;
use crate::mesh;
use crate::record::Intent;
use crate::store::{self, Presence, Store};
use crate::wire::{self, By, Draft, Fare, Reply, Response};

/// How long after the node kept a line its sender is told it reached
/// nobody.
const TOLD_AFTER: Duration = Duration::from_secs(60);

/// How often the node looks for lines kept that long.
const LOOKS_EVERY: Duration = Duration::from_secs(5);

/// How long before or after the node kept it, in milliseconds, a
/// line's id may say it was sent and its sender still be told: half
/// what a link notes of ([`store::NOTED_WITHIN`]), so the far ends
/// of every line the node asks after are noted.
const STAMPED_WITHIN: i64 = store::NOTED_WITHIN / 2;

/// How long before a link apart from the node last marked that it
/// stood, in milliseconds, a line may have been sent and still have
/// left over it: such a link marks at each keep, so one standing
/// marked within a keep of the line's sending, and a second keep is
/// allowed for a mark that came late.
const APART_WITHIN: i64 = 2 * 1000 * link::KEEP_EVERY.as_secs().cast_signed();

/// How long the word of an end apart from the node counts for a
/// line: such an end says again of one it holds back within a keep,
/// and a second keep is allowed for a word that came late.
const SAID_WITHIN: Duration = Duration::from_secs(2 * link::KEEP_EVERY.as_secs());

/// The most ends apart whose words are kept at once; the word of one
/// past them is refused, so it marks that it stands apart instead.
const ENDS_MOST: usize = 64;

/// How long after its last word an end apart is kept: past when any
/// line sent within [`APART_WITHIN`] of that word is judged.
const END_KEPT_FOR: Duration = Duration::from_secs(10 * 60);

/// The most lines one end's words are kept of; of one past them
/// nothing is kept, so it is judged as one that end said nothing of.
const SAID_MOST: usize = 4096;

/// The most lines one word names that are taken; the rest are not.
const WORD_MOST: usize = 1024;

/// How long between two lines in the log saying a word of how lines
/// fared was refused, since any process can say one.
const REFUSAL_SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// The most lines watched at once; one kept past them is not told.
const WATCHED_MOST: usize = 1024;

/// The most addresses a watched line names.
const NAMED_MOST: usize = 16;

/// The longest name, a sender's or a target's, a watched line holds.
const NAME_MOST: usize = 64;

/// The longest id a telling quotes: the mesh's own is under 64.
const ID_MOST: usize = 96;

/// How long between two tellings to one sender.
const ONCE_EVERY: Duration = Duration::from_secs(60);

/// The most senders whose last telling is kept; past them a sender not
/// among them is told nothing until one's time has passed.
const SENDERS_MOST: usize = 256;

/// How long a sender's last telling is kept.
const PACED_FOR: Duration = Duration::from_secs(10 * 60);

/// The most lines one telling names; the rest are counted.
const TOLD_MOST: usize = 8;

/// What is said of an address a session here answered to at a look
/// since the node kept the line, and none does a minute on.
const ENDED_SINCE: &str =
    "the session known by that address here has ended since, and may have read it";

/// A line that reached nobody, and why it reached none at each
/// address it names.
#[derive(Debug)]
struct Reached {
    line: Line,
    whys: Vec<String>,
}

/// When a sender was last told, and its lines that reached nobody
/// since: those held to be judged again and named in its next
/// telling, and how many more than a telling names.
#[derive(Debug)]
struct Paced {
    told: Instant,
    held: Vec<Line>,
    more: usize,
}

impl Paced {
    /// Holds `lines` for the next telling, the first [`TOLD_MOST`] to
    /// be named and the rest as a count.
    fn hold(&mut self, lines: impl IntoIterator<Item = Line>) {
        for line in lines {
            if self.held.len() < TOLD_MOST {
                self.held.push(line);
            } else {
                self.more += 1;
            }
        }
    }

    /// Whether what it holds is due to be told at `now`.
    fn owes(&self, now: Instant) -> bool {
        !self.held.is_empty() && now.saturating_duration_since(self.told) >= ONCE_EVERY
    }
}

/// The process that ends a link apart from this node, as it is told
/// from the next to take its id ([`Shared::says_as_end_of`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Ender {
    /// Where the kernel's own folder tells of processes: its id and
    /// when it started, in clock ticks. It holds its machine's claim.
    Claiming(i32, u64),
    /// Where a listing tells of them, as on a Mac: its id and its
    /// start as the listing says it ([`asker::started_as`]). No
    /// claim can be read of it.
    Listed(i32, String),
}

/// When each process started, as a listing tells it
/// ([`asker::started_now`]), read at most once a look.
pub(super) type Starts = std::cell::OnceCell<Option<HashMap<i32, String>>>;

/// The refusal of a word of how lines fare with `machine` from a
/// process that `why` says isn't proved its link's end, which the
/// log says once in [`REFUSAL_SAID_EVERY`], as `watched` keeps.
fn refused_word(machine: &str, why: &str, now: Instant, watched: &mut Watched) -> String {
    let named = match store::folders::safe(machine) {
        Ok(named) if named.len() <= NAME_MOST => named,
        _ => "a machine by no mesh name",
    };
    let refusal = format!(
        "the process that said how lines fare with {named} {why}, so its word is not taken"
    );
    let lately = |said: Instant| now.saturating_duration_since(said) < REFUSAL_SAID_EVERY;
    if !watched.refused.is_some_and(lately) {
        watched.refused = Some(now);
        said!("mycelium: {refusal}; said once an hour, however many are refused");
    }
    refusal
}

/// The end of a link that runs apart from this node, as it last
/// said how its lines fare ([`Shared::fared`]).
#[derive(Debug)]
struct End {
    /// The process that said so.
    process: Ender,
    /// When it last said anything, by the wall clock in milliseconds,
    /// which is read as a link apart's mark is.
    stood: i64,
    /// When it last said anything.
    last: Instant,
    /// When it last said of each line that it held it back, where
    /// it has said nothing else of it since, and when it made that
    /// word, by the wall clock in milliseconds, which a link apart's
    /// mark is read against: as the word says, and never later than
    /// this node took it, which is when one that says none counts.
    said: HashMap<String, (Instant, i64)>,
}

/// What an end apart said lately of the lines being judged.
#[derive(Debug)]
struct Apart {
    machine: String,
    /// When it last said anything ([`End::stood`]).
    stood: i64,
    /// The lines among them it said of within [`SAID_WITHIN`], each
    /// with when, by the wall clock in milliseconds; none where the
    /// process that said so holds the claim no longer.
    said: HashMap<String, i64>,
}

/// The machines whose links count as this node's own for `line`,
/// and whether it may have left over a link apart: its `claimed`
/// ones and each of `ends` that said of this line, and whether a
/// link apart `marked` that it stood, or an end that said nothing of
/// this line said anything, within [`APART_WITHIN`] of its sending.
fn links_for(
    line: &Line,
    claimed: &BTreeSet<String>,
    marked: Option<i64>,
    ends: &[Apart],
) -> (BTreeSet<String>, bool) {
    let since = line.sent - APART_WITHIN;
    let mut own = claimed.clone();
    let mut apart = marked.is_some_and(|until| until >= since);
    // An end that sends a line it said it held back marks first
    // that it stands apart, so its word from before the mark is no
    // word of how the line fares now.
    let stands = |heard: &i64| marked.is_none_or(|until| *heard > until);
    for end in ends {
        if end.said.get(&line.id).is_some_and(stands) {
            own.insert(end.machine.clone());
        } else if end.stood >= since {
            apart = true;
        }
    }
    (own, apart)
}

/// The most descriptors of a process that are read for its claim.
const FDS_MOST: usize = 4096;

/// Whether process `pid` in `procs` holds `claim`, a machine's claim,
/// as a link's end does while it runs: open, and locked whole through
/// that opening, as the kernel says of the one that took the lock. That
/// word is read first, so no file is looked at but one it says is so.
fn holds(procs: &Path, pid: i32, claim: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(wanted) = fs::metadata(claim) else {
        return false;
    };
    let process = procs.join(pid.to_string());
    let Ok(open) = fs::read_dir(process.join("fd")) else {
        return false;
    };
    open.flatten().take(FDS_MOST).any(|entry| {
        let same = |held: fs::Metadata| held.dev() == wanted.dev() && held.ino() == wanted.ino();
        let locked = |info: String| info.lines().any(|line| locks(line, wanted.ino()));
        fs::read_to_string(process.join("fdinfo").join(entry.file_name())).is_ok_and(locked)
            && fs::metadata(entry.path()).is_ok_and(same)
    })
}

/// Whether `line` of what the kernel says of an open file says it
/// holds a lock on the file numbered `ino`, whole and its own, as
/// `flock` takes one: `lock:\t1: FLOCK  ADVISORY  WRITE 31 00:1d:7
/// 0 EOF`, where the last of `00:1d:7` is the file's number. The
/// kernel says a lock only of the open file that took it, and names
/// the file there, so the one reading says both: no other file set
/// in the descriptor's place between two readings passes as it.
fn locks(line: &str, ino: u64) -> bool {
    let Some(lock) = line.strip_prefix("lock:") else {
        return false;
    };
    let words: Vec<&str> = lock.split_whitespace().collect();
    let numbered = |word: &&str| {
        (word.rsplit_once(':'))
            .is_some_and(|(device, number)| device.contains(':') && number.parse() == Ok(ino))
    };
    words.contains(&"FLOCK") && words.contains(&"WRITE") && words.iter().any(numbered)
}

/// The lines watched, the oldest first, each sender's last telling,
/// what each end apart last said, and what was passed over at a
/// bound since the log last said so.
#[derive(Debug, Default)]
pub(super) struct Watched {
    lines: VecDeque<Line>,
    paced: HashMap<String, Paced>,
    /// What the end of each link apart last said, by its far machine.
    ends: HashMap<String, End>,
    /// When the log last said a word of how lines fared was refused.
    refused: Option<Instant>,
    /// Lines kept while [`WATCHED_MOST`] were watched.
    unwatched: usize,
    /// Lines that reached nobody whose sender had no seat among
    /// [`SENDERS_MOST`].
    unseated: usize,
    /// Lines passed over as gone past the worker they were said on
    /// ([`past_its_worker`]).
    past: usize,
}

/// Each address the line of `reached` names and why it reached none
/// there.
fn each_why(reached: &Reached) -> String {
    let each: Vec<String> = (reached.line.to.iter().zip(&reached.whys))
        .map(|(to, why)| format!("@{to}: {why}"))
        .collect();
    each.join("; ")
}

/// What `speaker`, the node of `here`, tells `from` of its `lines`,
/// each of which reached nobody, and of `more` it doesn't name; none
/// where there is no line, or the sender's name makes no group. It
/// answers the first, and names the rest after it. Where a session
/// that has ended since may have read the first, it says only that
/// none is left to answer. Of the rest it says only that they wait
/// as the first does, whatever their reasons: each named one says
/// its own, and those counted say none.
fn telling(
    speaker: String,
    here: &str,
    from: &str,
    lines: &[Reached],
    more: usize,
) -> Option<Draft> {
    let group = Group::new(format!("peer.{}", from.to_ascii_lowercase())).ok()?;
    let (first, rest) = lines.split_first()?;
    let reached = if maybe_read(&first.whys) {
        format!("has no session left to answer it a minute after {here} kept it")
    } else {
        format!("reached nobody in the minute since {here} kept it")
    };
    let rest = if rest.is_empty() {
        String::new()
    } else {
        let rest: Vec<String> = (rest.iter())
            .map(|reached| format!("{} ({})", reached.line.id, each_why(reached)))
            .collect();
        format!(
            " These lines of yours wait as it does, each for the reason beside it: {}.",
            rest.join("; ")
        )
    };
    let more = match more {
        0 => String::new(),
        more => format!(
            " {more} more of your lines wait as it does since you were last told, each \
             for a reason of its own, and are not named."
        ),
    };
    Some(Draft {
        from: speaker,
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: format!(
            "Your line {} {reached}. {}. {here} keeps it, and a link sends it on if a \
             session where it leads comes to answer to that address within the hour.\
             {rest}{more}",
            first.line.id,
            each_why(first),
        ),
        re: Some(first.line.id.clone()),
        realm: None,
        proposes: false,
    })
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Watches the message `id`, saying `body`, that the node just
    /// kept, where its sender is told if it reaches nobody
    /// ([`addressed`]).
    pub(super) fn watch_line(&self, id: &str, body: &Value) {
        let now = jiff::Timestamp::now().as_millisecond();
        let Some((from, to)) = addressed(id, body, now) else {
            return;
        };
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if watched.lines.len() >= WATCHED_MOST {
            watched.unwatched += 1;
            return;
        }
        watched.lines.push_back(Line {
            due: Instant::now() + TOLD_AFTER,
            sent: store::folders::sent_at(id).map_or(now, |sent| sent.min(now)),
            id: id.to_owned(),
            from,
            stood: vec![false; to.len()],
            to,
            seen: None,
        });
    }

    /// Takes the `word` of the process asking, as the end of a link
    /// with the machine it names that runs apart from this node, of
    /// how lines fared there: one sent, or there already, is noted
    /// as a link of this node's notes it ([`Store::note_far_has`]),
    /// and when it said of one that it held it back is kept, for
    /// the line's judging ([`Self::tell_of`]). A word naming no line
    /// still says the link stands.
    ///
    /// # Errors
    ///
    /// When the process asking isn't proved the end of that
    /// machine's link ([`Self::says_as_end_of`]), which the log says
    /// once in [`REFUSAL_SAID_EVERY`], or [`ENDS_MOST`] ends said so
    /// lately.
    pub(super) async fn fared(&self, word: wire::Fared) -> Reply {
        let wire::Fared {
            machine,
            lines,
            made,
        } = word;
        // Proved apart from the node's one thread and before its
        // lock is taken: it is files, as many as the asker opened.
        let process = match self.judged_noting().await {
            Ok(((by, claims, _), unlisted)) => {
                let (shared, with) = (self.clone(), machine.clone());
                let says = move || shared.says_as_end_of(&with, by, &claims, unlisted.as_ref());
                tokio::task::spawn_blocking(says)
                    .await
                    .unwrap_or_else(|error| Err(format!("couldn't be judged: {error}")))
            }
            Err(why) => Err(format!("couldn't be judged: {why}")),
        };
        let now = Instant::now();
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let process = match process {
            Ok(process) => process,
            Err(why) => return Err(refused_word(&machine, &why, now, &mut watched)),
        };
        let ends = &mut watched.ends;
        ends.retain(|_, end| now.saturating_duration_since(end.last) < END_KEPT_FOR);
        if ends.len() >= ENDS_MOST && !ends.contains_key(&machine) {
            return Err(format!(
                "the ends of {ENDS_MOST} links said how their lines fare within ten minutes, \
                 so the word of the link with {machine} is not taken"
            ));
        }
        let wall = jiff::Timestamp::now().as_millisecond();
        let end = ends.entry(machine.clone()).or_insert_with(|| End {
            process: process.clone(),
            stood: wall,
            last: now,
            said: HashMap::new(),
        });
        // Another process holds the claim now, so what the one before
        // it said of its link's lines is no word of this link's.
        if end.process != process {
            end.said.clear();
        }
        (end.process, end.stood, end.last) = (process, wall, now);
        // A word on its way as its end marked that it stands apart
        // was made before that mark, whenever it is taken; no word
        // counts from later than this, whatever its end's clock says.
        let heard = made.map_or(wall, |made| made.min(wall));
        (end.said).retain(|_, (said, _)| now.saturating_duration_since(*said) < SAID_WITHIN);
        for (id, fare) in lines.into_iter().take(WORD_MOST) {
            if id.len() > ID_MOST || store::folders::safe(&id).is_err() {
                continue;
            }
            if fare != Fare::Held {
                self.store.note_far_has(&machine, &id, fare == Fare::Sent);
                end.said.remove(&id);
            } else if end.said.len() < SAID_MOST || end.said.contains_key(&id) {
                end.said.insert(id, (now, heard));
            }
        }
        Ok(Response::Noted)
    }

    /// The process asking, where it may say how lines fare with
    /// `machine` as the end of a link apart: where the kernel's own
    /// folder tells of processes, one that holds this node's claim
    /// on `machine` ([`Self::ends_link_with`]). Where a listing
    /// tells of them, as on a Mac, no claim can be read of one, and
    /// until 9 December 2026 every word was refused there, a Mac's
    /// own link end's each ten seconds: now it is the node's own
    /// process or one judged `by` the person's, no session's claim
    /// among `claims` above it, as an end an ssh login runs is
    /// ([`asker::relays`]), told from the next to take its id by its
    /// start as the listing says it. That says less than a claim
    /// does, as it does of a `Carry` there
    /// ([`Self::carries_for`]): it isn't held to the machine it
    /// names, and a process that left the session that started it
    /// is judged the person's too. Where no person works there
    /// every asker is judged an agent's, so none says. A `machine`
    /// that is no mesh name is no link's, there as where a claim is
    /// read, so the ends kept are of machines a link could be with.
    ///
    /// # Errors
    ///
    /// Why it may not, in words that follow «the process that said
    /// how lines fare with a machine»: there with the step that
    /// judged it no person's. Where nothing marks it an agent's as
    /// it is listed again, that is `unlisted`, what the judging kept
    /// of a listing that told nothing or a hold remembered by an id
    /// alone, or else a hold or a listing, unnamed.
    fn says_as_end_of(
        &self,
        machine: &str,
        by: By,
        claims: &[String],
        unlisted: Option<&asker::Unlisted>,
    ) -> Result<Ender, String> {
        if matches!(self.processes.kernel(), Processes::Folder(_)) {
            return (self.ends_link_with(machine, claims))
                .map(|(pid, ticks)| Ender::Claiming(pid, ticks))
                .ok_or_else(|| {
                    "is a session's or a fence's, or holds no claim on it as the end of its \
                     link does"
                        .to_owned()
                });
        }
        if machine.len() > NAME_MOST || store::folders::safe(machine).is_err() {
            return Err("ends no link, since none is with a machine so named".to_owned());
        }
        let listed = "as the end of a link an ssh login runs is where the kernel's own folder \
                      tells no process";
        let Some(pid) = self.client.filter(|_| asker::relays(self.client, by)) else {
            let step = link_end::not_the_persons_because(self.client, &self.processes, claims);
            // Listed again, it is marked no agent's: what judged it
            // one is what the judging itself kept, or a hold.
            let step = match unlisted {
                _ if step != link_end::TOLD_NOTHING => step,
                Some(unlisted) => unlisted.to_string(),
                None => "nothing marks it an agent's as it is listed now, so a hold it runs \
                         in judged it one, or its listing told nothing of it as it asked"
                    .to_owned(),
            };
            return Err(format!("isn't judged the person's, {listed}: {step}"));
        };
        (asker::started_as(&self.processes, pid))
            .map(|started| Ender::Listed(pid, started))
            .ok_or_else(|| {
                format!("is judged the person's, {listed}, but its start isn't listed: ask again")
            })
    }

    /// The process at the other end of the connection served, and
    /// when it started, where it holds this node's claim on `machine`
    /// as the end of a link with it does while it runs ([`holds`])
    /// and is one that may speak as a link's end at all, which no
    /// session's process or fenced one is, nor one any of `claims`
    /// marks ([`link_end::speaks_for_a_link`]): the marks say it is
    /// a link's end and the claim says which link's, and nothing in
    /// what is said proves either. It errs towards no: it asks the
    /// kernel's own folder, so a machine whose processes are told
    /// some other way, as a Mac's are, proves none; and it reads the
    /// asker's start again after the claim, so an id another process
    /// took since it connected is never read in its place. A process
    /// nothing marks that takes a claim no link holds is taken as
    /// that link's end, as the claim itself has it.
    pub(super) fn ends_link_with(&self, machine: &str, claims: &[String]) -> Option<(i32, u64)> {
        let (client, started) = (self.client, self.client_started);
        let process = (client?, started?);
        (link_end::speaks_for_a_link(client, started, claims, &self.processes)
            && self.still_ends(machine, process))
        .then_some(process)
    }

    /// Whether `process`, by its id and its start, holds this node's
    /// claim on `machine` now ([`Self::ends_link_with`]).
    fn still_ends(&self, machine: &str, (pid, ticks): (i32, u64)) -> bool {
        let Processes::Folder(procs) = self.processes.kernel() else {
            return false;
        };
        (self.claim_on(machine)).is_some_and(|claim| holds(procs, pid, &claim))
            && asker::started(procs, pid) == Some(ticks)
    }

    /// Whether `process` is the end of the link with `machine` still
    /// ([`Self::says_as_end_of`]): one that holds the claim holds it
    /// now, and one a listing told runs yet, started when it had, as
    /// `starts` tells each process's start, listed once however many
    /// ends are asked of. A listing that tells nothing is no word
    /// that the end left: its word counts on, for as long as a word
    /// does, since a Mac under load would else leave a sender
    /// untold of a line its link holds back: a word dropped has the
    /// node say nothing of the line, as of one an end apart holds.
    pub(super) fn ends_yet(&self, machine: &str, process: &Ender, starts: &Starts) -> bool {
        match process {
            Ender::Claiming(pid, ticks) => self.still_ends(machine, (*pid, *ticks)),
            Ender::Listed(pid, started) => starts
                .get_or_init(|| asker::started_now(&self.processes))
                .as_ref()
                .is_none_or(|starts| starts.get(pid) == Some(started)),
        }
    }

    /// The file of this node's claim on `machine`, where it keeps
    /// its claims, if it said where and that is a machine's name.
    fn claim_on(&self, machine: &str) -> Option<PathBuf> {
        let keeps = (*self.keeps).as_ref().ok()?;
        let name = store::folders::safe(machine).ok()?;
        Some(keeps.state.join("claims").join(format!("{name}.lock")))
    }

    /// What each end apart said lately of `lines`, for their judging
    /// ([`links_for`]): an end whose process holds its machine's
    /// claim no longer, or started again since, said of none. Each is
    /// read once a look, after the lock is let go, since it is files.
    fn ends_apart(&self, lines: &[Line]) -> Vec<Apart> {
        let now = Instant::now();
        let lately = |said: Instant| now.saturating_duration_since(said) < SAID_WITHIN;
        let ends: Vec<(Apart, Ender)> = {
            let watched = self
                .nowhere
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let apart = |(machine, end): (&String, &End)| {
                let said = (lines.iter())
                    .filter_map(|line| Some((&line.id, end.said.get(&line.id)?)))
                    .filter(|(_, (said, _))| lately(*said))
                    .map(|(id, (_, heard))| (id.clone(), *heard))
                    .collect();
                let (machine, stood) = (machine.clone(), end.stood);
                let apart = Apart {
                    machine,
                    stood,
                    said,
                };
                (apart, end.process.clone())
            };
            watched.ends.iter().map(apart).collect()
        };
        let starts = Starts::new();
        let standing = |(mut end, process): (Apart, Ender)| {
            if !end.said.is_empty() && !self.ends_yet(&end.machine, &process, &starts) {
                end.said.clear();
            }
            end
        };
        ends.into_iter().map(standing).collect()
    }

    /// Tells the sender of each watched line that reached nobody, once
    /// it is due, until the node ends. The presences and the line are
    /// read apart from the node's one thread, since they are files.
    pub(super) async fn tell_nowhere(self) {
        let mut looks = super::ticking(LOOKS_EVERY);
        loop {
            looks.tick().await;
            let Some(due) = self.due_lines() else {
                continue;
            };
            let shared = self.clone();
            if let Err(error) = tokio::task::spawn_blocking(move || shared.look(due)).await {
                said!("mycelium: lines that reached nobody couldn't be judged: {error}");
            }
        }
    }

    /// Takes the watched lines that are due, the oldest first; none
    /// where there is nothing to look at: no line due, none watched
    /// and none held for its sender. Says in the log how many lines
    /// were passed over at a bound, or as past the worker they were
    /// said on, since it last did.
    fn due_lines(&self) -> Option<Vec<Line>> {
        let now = Instant::now();
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let unwatched = std::mem::take(&mut watched.unwatched);
        if unwatched > 0 {
            said!(
                "mycelium: {unwatched} lines kept while {WATCHED_MOST} were watched are \
                 told of to nobody"
            );
        }
        let unseated = std::mem::take(&mut watched.unseated);
        if unseated > 0 {
            said!(
                "mycelium: {unseated} lines that reached nobody are told of to nobody, as \
                 {SENDERS_MOST} senders were told within ten minutes"
            );
        }
        let past = std::mem::take(&mut watched.past);
        if past > 0 {
            said!(
                "mycelium: {past} lines kept a minute as said on a worker are told of to \
                 nobody, as that worker says it links the machine a session each names is on"
            );
        }
        let due = watched.lines.partition_point(|line| line.due <= now);
        let due: Vec<Line> = watched.lines.drain(..due).collect();
        let held = watched.paced.values().any(|paced| !paced.held.is_empty());
        (held || !watched.lines.is_empty() || !due.is_empty()).then_some(due)
    }

    /// Looks at the watched lines, away from the node's thread: notes
    /// of each whom it names that stands here
    /// ([`Self::note_standing`]), and judges each of `due`, after
    /// each line held a minute for its sender, which is judged again
    /// ([`Self::tell_of`]). Nothing is judged by presences that read
    /// short, which say nothing of the sessions they leave out: what
    /// is due then is told of to nobody, and what is held stays held
    /// for the next look.
    fn look(&self, due: Vec<Line>) {
        let began = Instant::now();
        let reading = self.store.reading_away();
        if !reading.whole {
            self.note_standing(began, None);
            if !due.is_empty() {
                said!(
                    "mycelium: {} lines kept a minute are told of to nobody, as the \
                     presences read short",
                    due.len()
                );
            }
            return;
        }
        let standing = standing_here(&reading.presences);
        self.note_standing(began, Some(&standing));
        let mut lines = self.take_held();
        lines.extend(due);
        if !lines.is_empty() {
            self.tell_of(lines, &reading.presences, &standing);
        }
    }

    /// Takes the lines held for each sender last told [`ONCE_EVERY`]
    /// ago or more, to be judged again and told of, whether or not
    /// their sender said another.
    fn take_held(&self) -> Vec<Line> {
        let now = Instant::now();
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let owing = (watched.paced.values_mut()).filter(|paced| paced.owes(now));
        owing
            .flat_map(|paced| std::mem::take(&mut paced.held))
            .collect()
    }

    /// Notes, of each line watched or held for its sender, what the
    /// look that began at `began` saw of it ([`Line::note`]): the
    /// names of `standing`, or that the presences read short. The
    /// names are worked out before the lock is taken, which the
    /// node's own thread takes as it keeps a line.
    fn note_standing(&self, began: Instant, standing: Option<&HashSet<String>>) {
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Watched { lines, paced, .. } = &mut *watched;
        let held = paced.values_mut().flat_map(|paced| paced.held.iter_mut());
        for line in lines.iter_mut().chain(held) {
            line.note(began, standing);
        }
    }

    /// Judges each of `lines` by `presences` and the names standing
    /// here among them, and tells the sender of one that reached
    /// nobody: no link sent it on, nor its worker's own as that
    /// worker said, it is none that stays on this machine, and none
    /// it names is answered to here, holds it already or lies past
    /// a link this node doesn't run ([`why`], [`past_its_worker`]),
    /// where the end of a link apart that said of the line counts as
    /// run by this node ([`links_for`]).
    /// A sender's lines are told together, in the order given. One
    /// whose far ends the store can't say is passed over, and so
    /// said; one passed over as past its worker is counted for the
    /// log, which says at the next look how many were told of to
    /// nobody by another machine's word.
    fn tell_of(&self, lines: Vec<Line>, presences: &[Presence], standing: &HashSet<String>) {
        let claimed = self.store.claimed_here();
        // Read before the mark, so a mark an end made since it said
        // of a line is seen beside that word.
        let ends = self.ends_apart(&lines);
        let marked = self.store.apart_until();
        let machines = std::cell::OnceCell::new();
        let (mut unsaid, mut past) = (0, 0);
        let mut later = Vec::new();
        let mut senders: Vec<(String, Vec<Reached>)> = Vec::new();
        for line in lines {
            let Some(far) = self.store.far_has(&line.id) else {
                unsaid += 1;
                continue;
            };
            if far.iter().any(|(_, sent)| *sent) {
                continue;
            }
            let Some(body) = self.store.message(&line.id) else {
                continue;
            };
            if mesh::stays_here(&body, |earlier| self.store.message(earlier)) {
                continue;
            }
            let (own, apart) = links_for(&line, &claimed, marked, &ends);
            let linked = link::said_on(&body).map_or(&[][..], |worker| {
                let machines = machines.get_or_init(|| self.store.machines());
                let said = machines.iter().find(|one| one.name == worker);
                said.map_or(&[][..], |one| &one.links)
            });
            if (line.to.iter()).any(|to| past_its_worker(linked, to, presences, line.sent)) {
                past += 1;
                continue;
            }
            if self.in_a_first_turn(&line, presences) {
                later.push(line);
                continue;
            }
            let whys: Option<Vec<String>> = (line.to.iter().enumerate())
                .map(|(at, to)| {
                    let stood = line.stood_for(at);
                    why(to, presences, standing, &far, &own, apart, stood)
                })
                .collect();
            let Some(whys) = whys else {
                continue;
            };
            match senders.iter_mut().find(|(from, _)| *from == line.from) {
                Some((_, lines)) => lines.push(Reached { line, whys }),
                None => senders.push((line.from.clone(), vec![Reached { line, whys }])),
            }
        }
        for (from, lines) in senders {
            self.tell_sender(&from, lines);
        }
        self.watch_on(later);
        if unsaid > 0 {
            said!(
                "mycelium: {unsaid} lines kept a minute are told of to nobody, as the links \
                 noted more far ends than are kept"
            );
        }
        if past > 0 {
            let mut watched = self
                .nowhere
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            watched.past += past;
        }
    }

    /// Whether `line` names a session, by `presences`, on a machine
    /// whose way in is in its first turn since the node started, or
    /// was under [`TOLD_AFTER`] ago ([`link::refused::Bringing`]):
    /// the node has yet to dial that machine, or to hear its hello
    /// and send it what it lacks, so it can't say the line reached
    /// nobody there.
    fn in_a_first_turn(&self, line: &Line, presences: &[Presence]) -> bool {
        let first = |machine: &str| self.bringing.in_its_first_turn(machine, TOLD_AFTER);
        (line.to.iter()).any(|to| machines_of(to, presences).any(first))
    }

    /// Watches each of `lines` for another [`TOLD_AFTER`], as one
    /// kept now is, so it is judged again then; one past
    /// [`WATCHED_MOST`] is counted as any kept past them is.
    fn watch_on(&self, lines: Vec<Line>) {
        if lines.is_empty() {
            return;
        }
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let due = Instant::now() + TOLD_AFTER;
        for line in lines {
            if watched.lines.len() >= WATCHED_MOST {
                watched.unwatched += 1;
            } else {
                watched.lines.push_back(Line { due, ..line });
            }
        }
    }

    /// Tells `from` that its `lines` reached nobody, the first
    /// [`TOLD_MOST`] by name, unless it was told within
    /// [`ONCE_EVERY`], when they are held for its next telling
    /// instead. A sender with no seat among [`SENDERS_MOST`] is told
    /// nothing, and its lines are counted for the log.
    fn tell_sender(&self, from: &str, mut lines: Vec<Reached>) {
        let now = Instant::now();
        let more = {
            let mut watched = self
                .nowhere
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let since = |paced: &Paced| now.saturating_duration_since(paced.told);
            (watched.paced).retain(|_, paced| since(paced) < PACED_FOR || !paced.held.is_empty());
            let seated = watched.paced.contains_key(from);
            if !seated && watched.paced.len() >= SENDERS_MOST {
                watched.unseated += lines.len();
                return;
            }
            let paced = watched.paced.entry(from.to_owned()).or_insert(Paced {
                told: now,
                held: Vec::new(),
                more: 0,
            });
            if seated && since(paced) < ONCE_EVERY {
                paced.hold(lines.into_iter().map(|reached| reached.line));
                return;
            }
            paced.told = now;
            std::mem::take(&mut paced.more) + lines.len().saturating_sub(TOLD_MOST)
        };
        lines.truncate(TOLD_MOST);
        self.tell(from, &lines, more);
    }

    /// Says to `from`, in one finding, that its `lines` reached
    /// nobody, and that `more` did which it doesn't name, and says in
    /// the log each line it told of.
    fn tell(&self, from: &str, lines: &[Reached], more: usize) {
        let Some(draft) = telling(self.speaker(), &self.machine, from, lines, more) else {
            return;
        };
        let (id, body) = mesh::written(&draft, std::process::id());
        // Vouched for first, as all the node says under its own name is.
        let put = (self.vouch(&body).map_err(std::io::Error::other))
            .and_then(|_| self.store.put_message(&id, &body));
        if let Err(error) = put {
            let ids: Vec<&str> = lines.iter().map(|one| one.line.id.as_str()).collect();
            said!(
                "mycelium: {from} couldn't be told of its lines {} and {more} more: {error}",
                ids.join(", ")
            );
            return;
        }
        for Reached { line, whys } in lines {
            let reached = if maybe_read(whys) {
                "has no session left to answer it"
            } else {
                "reached nobody"
            };
            said!(
                "mycelium: told {from} that its line {} {reached}: {}",
                line.id,
                whys.join("; ")
            );
        }
        if more > 0 {
            said!("mycelium: told {from} of {more} more of its lines, which it didn't name");
        }
    }
}
