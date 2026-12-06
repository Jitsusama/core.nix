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

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use super::Shared;
use crate::group::Group;
use crate::link;
use crate::link::usable::UNREACHED_STILL_COUNTS;
use crate::mesh;
use crate::record::Intent;
use crate::store::{self, FarEnds, Presence, Store};
use crate::wire::Draft;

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

/// A line the node kept, to be looked at once it is due.
#[derive(Debug)]
pub(super) struct Line {
    due: Instant,
    /// When it was sent, in milliseconds since the epoch, as its id
    /// says, and no later than the node kept it.
    sent: i64,
    id: String,
    /// Its sender, as the line says it.
    from: String,
    /// Each address it is sent to, upper case.
    to: Vec<String>,
    /// Whether a session standing here answered to each of them at
    /// any look since the node kept the line.
    stood: Vec<bool>,
    /// Whether the first look at the line read the presences whole,
    /// and began within two looks' time of the node keeping it, so
    /// that whoever stood for it then was seen; nothing until a look
    /// has seen it.
    seen: Option<bool>,
}

impl Line {
    /// Notes what a look that began at `began` saw of the line: the
    /// names of `standing`, or nothing where the presences read
    /// short. A line kept no earlier than the look began is left
    /// for the next, since the reading may be older than it is.
    fn note(&mut self, began: Instant, standing: Option<&HashSet<String>>) {
        if self.due >= began + TOLD_AFTER {
            return;
        }
        let timely = self.due + LOOKS_EVERY * 2 > began + TOLD_AFTER;
        self.seen.get_or_insert(timely && standing.is_some());
        for (stood, address) in self.stood.iter_mut().zip(&self.to) {
            *stood |= standing.is_some_and(|names| names.contains(address));
        }
    }

    /// Whether a session here stood for the address at `at` since
    /// the node kept the line: nothing where none was seen to and
    /// the first look can't say none did.
    fn stood_for(&self, at: usize) -> Option<bool> {
        match self.stood.get(at) {
            Some(true) => Some(true),
            _ => self.seen.filter(|whole| *whole).map(|_| false),
        }
    }
}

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

/// The lines watched, the oldest first, each sender's last telling,
/// and what was passed over at a bound since the log last said so.
#[derive(Debug, Default)]
pub(super) struct Watched {
    lines: VecDeque<Line>,
    paced: HashMap<String, Paced>,
    /// Lines kept while [`WATCHED_MOST`] were watched.
    unwatched: usize,
    /// Lines that reached nobody whose sender had no seat among
    /// [`SENDERS_MOST`].
    unseated: usize,
    /// Lines passed over as gone past the worker they were said on
    /// ([`past_its_worker`]).
    past: usize,
}

/// Whether `name` is one a session sends as or is reached by: letters,
/// digits, `-` and `_`, and no longer than a telling quotes.
fn named(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(plain)
}

/// The sender and the addresses of the message `id`, saying `body`,
/// where it is one whose sender is told if it reaches nobody: sent
/// within [`STAMPED_WITHIN`] of `now`, either side, by a session's
/// name, to addresses alone.
fn addressed(id: &str, body: &Value, now: i64) -> Option<(String, Vec<String>)> {
    // An id carries its sender's name, so it holds what a name may.
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    if id.len() > ID_MOST || !id.bytes().all(plain) {
        return None;
    }
    let sent = store::folders::sent_at(id)?;
    if sent.abs_diff(now) > STAMPED_WITHIN.unsigned_abs() {
        return None;
    }
    let from = body.get("from")?.as_str().filter(|from| named(from))?;
    let to = body.get("to")?.as_array()?;
    if to.is_empty() || to.len() > NAMED_MOST {
        return None;
    }
    let address = |to: &Value| {
        let to = to.as_str()?;
        let address = to.strip_prefix('@').or_else(|| peers_own(to))?;
        named(address).then(|| address.to_ascii_uppercase())
    };
    let to = to.iter().map(address).collect::<Option<Vec<_>>>()?;
    Some((from.to_owned(), to))
}

/// The address `to` names where it is a peer's own group, which is
/// that peer's address spelled as a group: `#peer`, in either case,
/// then a `/` or a `.`, then the address.
fn peers_own(to: &str) -> Option<&str> {
    let (group, address) = to.split_at_checked(6)?;
    let lead = group.strip_suffix(['/', '.'])?;
    lead.eq_ignore_ascii_case("#peer").then_some(address)
}

/// The machines in reach that the sessions of `presences` are on.
fn in_reach<'a>(presences: impl IntoIterator<Item = &'a Presence>) -> BTreeSet<&'a str> {
    (presences.into_iter())
        .filter(|one| one.unreachable_since.is_none())
        .filter_map(|one| one.elsewhere.as_deref())
        .collect()
}

/// Whether `presence` answers to `address`, as a link reads it: one
/// of the addresses it lists, or its session's own id.
fn answers(presence: &Presence, address: &str) -> bool {
    let listed = presence.body.get("addresses").and_then(Value::as_array);
    (listed.into_iter().flatten())
        .filter_map(Value::as_str)
        .chain([presence.session.as_str()])
        .any(|one| one.eq_ignore_ascii_case(address))
}

/// How a telling names `machine`, the one a session is on: by its
/// name where that is a plain one, a `.` allowed, and no longer than
/// a telling quotes, and otherwise as its session's machine alone,
/// since the name is as a presence file wrote it.
fn on_machine(machine: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
    if !machine.is_empty() && machine.len() <= NAME_MOST && machine.bytes().all(plain) {
        format!("its session's machine, {machine},")
    } else {
        "its session's machine".to_owned()
    }
}

/// Each name, upper case, that a session standing here answers to,
/// as a link reads one ([`link::stands`]): the addresses its
/// presence lists, and its own id.
fn standing_here(presences: &[Presence]) -> HashSet<String> {
    let here = (presences.iter()).filter(|one| one.elsewhere.is_none() && link::stands(one));
    here.flat_map(|one| {
        let listed = one.body.get("addresses").and_then(Value::as_array);
        (listed.into_iter().flatten())
            .filter_map(Value::as_str)
            .chain([one.session.as_str()])
            .map(str::to_ascii_uppercase)
    })
    .collect()
}

/// Why a line for `address`, upper case, reached nobody, as
/// `presences`, the names of those `standing` here among them and
/// the `far` ends that have it say; none where it reached somebody,
/// or where this node, which runs the links with the machines of
/// `own` and no other, can't know. Where a session here `stood` for
/// the address at a look since the line came, and none does now, it
/// may have read the line ([`ENDED_SINCE`]); where no look can say
/// whether one stood, a session known here may have.
///
/// It reached somebody where a session standing here answers to the
/// address, as a link reads one ([`link::stands`]), so one parked for
/// its holder to start again does, or where the far end of a link to
/// a machine its session is on holds the line already, as one that
/// came from there does, in reach or not.
///
/// Nor can the node say which it is where a session here stood for
/// the address, or may have, and one known by it is on a machine in
/// reach: the one here may have read the line, and a link may yet
/// send it to the other.
///
/// The node can't know where the line is bound past its store over a
/// link it doesn't run: to its session's machine, in reach by such a
/// link; or, where no session here ever went by the address, to any
/// machine such a link reaches, since a link not a worker's sends on
/// a line for an address it finds named nowhere. Such a link reaches
/// one where a machine is in reach that is none of `own`, or where
/// one stood `apart` from the node since the line was sent.
fn why(
    address: &str,
    presences: &[Presence],
    standing: &HashSet<String>,
    far: &FarEnds,
    own: &BTreeSet<String>,
    apart: bool,
    stood: Option<bool>,
) -> Option<String> {
    if standing.contains(address) {
        return None;
    }
    let known: Vec<&Presence> = (presences.iter())
        .filter(|one| answers(one, address))
        .collect();
    let mut on = known.iter().filter_map(|one| one.elsewhere.as_deref());
    if on.any(|one| far.iter().any(|(has, _)| has == one)) {
        return None;
    }
    let ours = |machines: &BTreeSet<&str>| machines.iter().all(|one| own.contains(*one));
    let there = in_reach(known.iter().copied());
    let was_here = known.iter().any(|one| one.elsewhere.is_none());
    if let Some(machine) = there.first() {
        return (ours(&there) && !stood.unwrap_or(was_here)).then(|| {
            let machine = on_machine(machine);
            format!("{machine} is in reach and no link has sent it there")
        });
    }
    if !was_here && (apart || !ours(&in_reach(presences))) {
        return None;
    }
    match stood {
        Some(true) => return Some(ENDED_SINCE.to_owned()),
        None if was_here => return None,
        _ => {}
    }
    let away = (known.iter())
        .filter_map(|one| one.elsewhere.as_deref())
        .min();
    Some(match away {
        Some(machine) => format!("{} is out of reach", on_machine(machine)),
        None if known.is_empty() => "no session is known by that address".to_owned(),
        None => "the session known by that address here has ended".to_owned(),
    })
}

/// Whether a line for `address`, sent at `sent`, went past this
/// store over a link its node doesn't run: it is kept as said on a
/// worker machine ([`link::said_on`]) that last said it links
/// `linked` itself, and a session known by the address is on one of
/// them, in reach of this node or out of it for less than
/// [`UNREACHED_STILL_COUNTS`] as the line was sent. That worker's
/// link sends it what its sessions can use, and nothing here notes
/// what it sent. A worker that says it links none, as one too old
/// to say, is judged as any machine's line is; so is a line due
/// after the worker said it links that machine no longer.
fn past_its_worker(linked: &[String], address: &str, presences: &[Presence], sent: i64) -> bool {
    (presences.iter()).any(|one| {
        let since = one.unreachable_since.unwrap_or(sent);
        (one.elsewhere.as_ref()).is_some_and(|on| linked.contains(on))
            && sent.saturating_sub(since) < UNREACHED_STILL_COUNTS
            && answers(one, address)
    })
}

/// Whether a line told of for each reason of `whys` may have been
/// read by a session that has ended since.
fn maybe_read(whys: &[String]) -> bool {
    whys.iter().any(|why| why == ENDED_SINCE)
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
    /// a link this node doesn't run ([`why`], [`past_its_worker`]).
    /// A sender's lines are told together, in the order given. One
    /// whose far ends the store can't say is passed over, and so
    /// said; one passed over as past its worker is counted for the
    /// log, which says at the next look how many were told of to
    /// nobody by another machine's word.
    fn tell_of(&self, lines: Vec<Line>, presences: &[Presence], standing: &HashSet<String>) {
        let own = self.store.claimed_here();
        let apart_until = self.store.apart_until();
        let machines = std::cell::OnceCell::new();
        let (mut unsaid, mut past) = (0, 0);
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
            let apart = apart_until.is_some_and(|until| until >= line.sent - APART_WITHIN);
            let linked = link::said_on(&body).map_or(&[][..], |worker| {
                let machines = machines.get_or_init(|| self.store.machines());
                let said = machines.iter().find(|one| one.name == worker);
                said.map_or(&[][..], |one| &one.links)
            });
            if (line.to.iter()).any(|to| past_its_worker(linked, to, presences, line.sent)) {
                past += 1;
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
        if let Err(error) = self.store.put_message(&id, &body) {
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
