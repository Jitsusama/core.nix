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
//! and on one machine nothing marks a line as read. So the node's
//! look notes, the first time it sees a line, which of the addresses
//! it names a session standing here answers to. One that stood then
//! and no longer does may have read the line before it ended: its
//! sender is told so ([`ENDED_SINCE`]), and never that the line
//! reached nobody. What is noted of a line is kept with it and goes
//! when it does, and only what a look saw is noted.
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
//! finding names [`TOLD_MOST`] lines and counts the rest. A line
//! passed over at either bound is counted, and the node's log says
//! how many at its next look.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use super::Shared;
use crate::group::Group;
use crate::link;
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

/// What is said of an address a session here answered to when the
/// node first looked at the line, and none does a minute on.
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
    /// Whether a session standing here answered to each of them as
    /// the node first looked at the line; nothing until it has.
    stood: Option<Vec<bool>>,
}

/// A line that reached nobody: its id, each address it names and why
/// it reached none there.
#[derive(Debug)]
struct Reached {
    id: String,
    to: Vec<String>,
    whys: Vec<String>,
}

/// When a sender was last told, and its lines that reached nobody
/// since: those held to be named in its next telling, and how many
/// more than a telling names.
#[derive(Debug)]
struct Paced {
    told: Instant,
    held: Vec<Reached>,
    more: usize,
}

impl Paced {
    /// Holds `lines` for the next telling, the first [`TOLD_MOST`] by
    /// name and the rest as a count.
    fn hold(&mut self, lines: Vec<Reached>) {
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

/// Whether a session standing here answers to `address`, as a link
/// reads one ([`link::stands`]).
fn stands_here(presences: &[Presence], address: &str) -> bool {
    (presences.iter())
        .any(|one| one.elsewhere.is_none() && answers(one, address) && link::stands(one))
}

/// Why a line for `address` reached nobody, as `presences` and the
/// `far` ends that have it say; none where it reached somebody, or
/// where this node, which runs the links with the machines of `own`
/// and no other, can't know. Where a session here `stood` for the
/// address as the node first looked, and none does now, it may have
/// read the line ([`ENDED_SINCE`]).
///
/// It reached somebody where a session standing here answers to the
/// address, as a link reads one ([`link::stands`]), so one parked for
/// its holder to start again does, or where the far end of a link to
/// a machine its session is on holds the line already, as one that
/// came from there does, in reach or not.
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
    far: &FarEnds,
    own: &BTreeSet<String>,
    apart: bool,
    stood: bool,
) -> Option<String> {
    if stands_here(presences, address) {
        return None;
    }
    let known: Vec<&Presence> = (presences.iter())
        .filter(|one| answers(one, address))
        .collect();
    let mut on = known.iter().filter_map(|one| one.elsewhere.as_deref());
    if on.any(|one| far.iter().any(|(has, _)| has == one)) {
        return None;
    }
    if stood {
        return Some(ENDED_SINCE.to_owned());
    }
    let ours = |machines: &BTreeSet<&str>| machines.iter().all(|one| own.contains(*one));
    let there = in_reach(known.iter().copied());
    if let Some(machine) = there.first() {
        return ours(&there).then(|| {
            let machine = on_machine(machine);
            format!("{machine} is in reach and no link has sent it there")
        });
    }
    let was_here = known.iter().any(|one| one.elsewhere.is_none());
    if !was_here && (apart || !ours(&in_reach(presences))) {
        return None;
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

/// Whether a line told of for each reason of `whys` may have been
/// read by a session that has ended since.
fn maybe_read(whys: &[String]) -> bool {
    whys.iter().any(|why| why == ENDED_SINCE)
}

/// Each address `line` names and why it reached none there.
fn each_why(line: &Reached) -> String {
    let each: Vec<String> = (line.to.iter().zip(&line.whys))
        .map(|(to, why)| format!("@{to}: {why}"))
        .collect();
    each.join("; ")
}

/// What `speaker`, the node of `here`, tells `from` of its `lines`,
/// each of which reached nobody, and of `more` it doesn't name; none
/// where there is no line, or the sender's name makes no group. It
/// answers the first, and names the rest after it. Where a session
/// that has ended since may have read the first, it says only that
/// none is left to answer, as it does of the rest whatever their
/// reasons, each of which says which it is.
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
            .map(|line| format!("{} ({})", line.id, each_why(line)))
            .collect();
        format!(
            " Nor have these lines of yours a session to answer them: {}.",
            rest.join("; ")
        )
    };
    let more = match more {
        0 => String::new(),
        more => format!(
            " {more} more of your lines went the same way since you were last told, and \
             are not named."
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
            first.id,
            each_why(first),
        ),
        re: Some(first.id.clone()),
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
            to,
            stood: None,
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
            if let Err(error) = tokio::task::spawn_blocking(move || shared.look(&due)).await {
                said!("mycelium: lines that reached nobody couldn't be judged: {error}");
            }
        }
    }

    /// Takes the watched lines that are due, the oldest first; none
    /// where there is nothing to look at: no line due, none still to
    /// be looked at a first time and no sender owed what was held for
    /// it. Says in the log how many lines were passed over at a bound
    /// since it last did.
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
        let due = watched.lines.partition_point(|line| line.due <= now);
        let due: Vec<Line> = watched.lines.drain(..due).collect();
        let unseen = watched
            .lines
            .back()
            .is_some_and(|line| line.stood.is_none());
        let owed = watched.paced.values().any(|paced| paced.owes(now));
        (unseen || owed || !due.is_empty()).then_some(due)
    }

    /// Looks at the watched lines, away from the node's thread: notes
    /// of each not looked at before whom it names that stands here
    /// ([`Self::note_standing`]), and judges each of `due`
    /// ([`Self::tell_of`]). Neither is done by presences that read
    /// short, which say nothing of the sessions they leave out. Then
    /// tells each sender what was held for it a minute
    /// ([`Self::tell_held`]), which was judged as it came due.
    fn look(&self, due: &[Line]) {
        let reading = self.store.reading_away();
        if reading.whole {
            self.note_standing(&reading.presences);
            if !due.is_empty() {
                self.tell_of(due, &reading.presences);
            }
        } else if !due.is_empty() {
            said!(
                "mycelium: {} lines kept a minute are told of to nobody, as the presences \
                 read short",
                due.len()
            );
        }
        self.tell_held();
    }

    /// Notes, of each watched line not looked at before, which of the
    /// addresses it names a session standing here answers to, by
    /// `presences`: the newest lines, since each is noted once.
    fn note_standing(&self, presences: &[Presence]) {
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let unseen = (watched.lines.iter_mut().rev()).take_while(|line| line.stood.is_none());
        for line in unseen {
            let stood = (line.to.iter()).map(|address| stands_here(presences, address));
            line.stood = Some(stood.collect());
        }
    }

    /// Judges each of `due` by `presences`, and tells the sender of
    /// one that reached nobody: no link sent it on, it is none that
    /// stays on this machine, and none it names is answered to here,
    /// holds it already or lies past a link this node doesn't run
    /// ([`why`]). A sender's lines are told together, in the order
    /// they came. One whose far ends the store can't say is passed
    /// over, and so said.
    fn tell_of(&self, due: &[Line], presences: &[Presence]) {
        let own = self.store.claimed_here();
        let apart_until = self.store.apart_until();
        let mut unsaid = 0;
        let mut senders: Vec<(&str, Vec<Reached>)> = Vec::new();
        for line in due {
            let Some(far) = self.store.far_has(&line.id) else {
                unsaid += 1;
                continue;
            };
            if far.iter().any(|(_, sent)| *sent) {
                continue;
            }
            let stays = (self.store.message(&line.id))
                .is_none_or(|body| mesh::stays_here(&body, |earlier| self.store.message(earlier)));
            if stays {
                continue;
            }
            let apart = apart_until.is_some_and(|until| until >= line.sent - APART_WITHIN);
            let stood = |at: usize| {
                let stood = line.stood.as_ref().and_then(|stood| stood.get(at));
                stood.copied().unwrap_or(false)
            };
            let whys: Option<Vec<String>> = (line.to.iter().enumerate())
                .map(|(at, address)| why(address, presences, &far, &own, apart, stood(at)))
                .collect();
            let Some(whys) = whys else {
                continue;
            };
            let reached = Reached {
                id: line.id.clone(),
                to: line.to.clone(),
                whys,
            };
            match senders.iter_mut().find(|(from, _)| *from == line.from) {
                Some((_, lines)) => lines.push(reached),
                None => senders.push((&line.from, vec![reached])),
            }
        }
        for (from, lines) in senders {
            self.tell_sender(from, lines);
        }
        if unsaid > 0 {
            said!(
                "mycelium: {unsaid} lines kept a minute are told of to nobody, as the links \
                 noted more far ends than are kept"
            );
        }
    }

    /// Tells `from` that its `lines` reached nobody, unless it was
    /// told within [`ONCE_EVERY`], when they are held for its next
    /// telling instead, which takes what was held before them along.
    /// A sender with no seat among [`SENDERS_MOST`] is told nothing,
    /// and its lines are counted for the log.
    fn tell_sender(&self, from: &str, lines: Vec<Reached>) {
        let now = Instant::now();
        let (lines, more) = {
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
            paced.hold(lines);
            if seated && since(paced) < ONCE_EVERY {
                return;
            }
            paced.told = now;
            (
                std::mem::take(&mut paced.held),
                std::mem::take(&mut paced.more),
            )
        };
        self.tell(from, &lines, more);
    }

    /// Tells each sender the lines held for it since it was last told
    /// ([`ONCE_EVERY`] ago or more), whether or not it said another.
    fn tell_held(&self) {
        let now = Instant::now();
        let owed: Vec<(String, Vec<Reached>, usize)> = {
            let mut watched = self
                .nowhere
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let owing = (watched.paced.iter_mut()).filter(|(_, paced)| paced.owes(now));
            owing
                .map(|(from, paced)| {
                    paced.told = now;
                    let held = std::mem::take(&mut paced.held);
                    (from.clone(), held, std::mem::take(&mut paced.more))
                })
                .collect()
        };
        for (from, lines, more) in owed {
            self.tell(&from, &lines, more);
        }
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
            said!(
                "mycelium: {from} couldn't be told that {} of its lines reached nobody: {error}",
                lines.len() + more
            );
            return;
        }
        for line in lines {
            let reached = if maybe_read(&line.whys) {
                "has no session left to answer it"
            } else {
                "reached nobody"
            };
            said!(
                "mycelium: told {from} that its line {} {reached}: {}",
                line.id,
                line.whys.join("; ")
            );
        }
        if more > 0 {
            said!("mycelium: told {from} of {more} more of its lines, which it didn't name");
        }
    }
}
