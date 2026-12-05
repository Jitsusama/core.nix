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
//! over [`STAMPED_WITHIN`] ago came with a catch-up and is not told.
//! At most [`WATCHED_MOST`] are watched at once, and a sender is told
//! once a minute: the lines of its that went the same way meanwhile
//! are counted, and the next telling says how many.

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

/// How long before the node kept it, in milliseconds, a line's id may
/// say it was sent and its sender still be told: half what a link
/// notes of ([`store::NOTED_WITHIN`]).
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

/// How long a sender's last telling is kept, and with it the count of
/// its lines that went untold.
const PACED_FOR: Duration = Duration::from_secs(10 * 60);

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

/// When a sender was last told, and how many of its lines went untold
/// since.
#[derive(Debug)]
struct Paced {
    told: Instant,
    untold: usize,
}

/// The lines watched, the oldest first, and each sender's last telling.
#[derive(Debug, Default)]
pub(super) struct Watched {
    lines: VecDeque<Line>,
    paced: HashMap<String, Paced>,
}

/// Whether `name` is one a session sends as or is reached by: letters,
/// digits, `-` and `_`, and no longer than a telling quotes.
fn named(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(plain)
}

/// The sender and the addresses of the message `id`, saying `body`,
/// where it is one whose sender is told if it reaches nobody: sent
/// within [`STAMPED_WITHIN`] of `now`, by a session's name, to
/// addresses alone.
fn addressed(id: &str, body: &Value, now: i64) -> Option<(String, Vec<String>)> {
    // An id carries its sender's name, so it holds what a name may.
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    if id.len() > ID_MOST || !id.bytes().all(plain) {
        return None;
    }
    if !store::folders::sent_since(id, now - STAMPED_WITHIN) {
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

/// What `speaker`, the node of `here`, tells the sender of `line`,
/// which reached nobody for each reason of `whys`, with `untold` more
/// of its sender's lines gone the same way since it was last told;
/// none where its sender's name makes no group. Where a session that
/// has ended since may have read it, it says only that none is left
/// to answer.
fn telling(
    speaker: String,
    here: &str,
    line: &Line,
    whys: &[String],
    untold: usize,
) -> Option<Draft> {
    let group = Group::new(format!("peer.{}", line.from.to_ascii_lowercase())).ok()?;
    let each: Vec<String> = (line.to.iter().zip(whys))
        .map(|(to, why)| format!("@{to}: {why}"))
        .collect();
    let more = match untold {
        0 => String::new(),
        untold => format!(
            " {untold} more of your lines reached nobody since you were last told, and \
             are told no further."
        ),
    };
    let reached = if maybe_read(whys) {
        format!("has no session left to answer it a minute after {here} kept it")
    } else {
        format!("reached nobody in the minute since {here} kept it")
    };
    Some(Draft {
        from: speaker,
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: format!(
            "Your line {} {reached}. {}. {here} keeps it, and a link sends it on if a \
             session where it leads comes to answer to that address within the hour.{more}",
            line.id,
            each.join("; "),
        ),
        re: Some(line.id.clone()),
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
    /// where there is nothing to look at, no line due and none still
    /// to be looked at a first time.
    fn due_lines(&self) -> Option<Vec<Line>> {
        let now = Instant::now();
        let mut watched = self
            .nowhere
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let due = watched.lines.partition_point(|line| line.due <= now);
        let due: Vec<Line> = watched.lines.drain(..due).collect();
        let unseen = watched
            .lines
            .back()
            .is_some_and(|line| line.stood.is_none());
        (unseen || !due.is_empty()).then_some(due)
    }

    /// Looks at the watched lines, away from the node's thread: notes
    /// of each not looked at before whom it names that stands here
    /// ([`Self::note_standing`]), and judges each of `due`
    /// ([`Self::tell_of`]). Neither is done by presences that read
    /// short, which say nothing of the sessions they leave out.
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
    /// ([`why`]). One whose far ends the store can't say is passed
    /// over, and so said.
    fn tell_of(&self, due: &[Line], presences: &[Presence]) {
        let own = self.store.claimed_here();
        let apart_until = self.store.apart_until();
        let mut unsaid = 0;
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
            if let Some(whys) = whys {
                self.tell_sender(line, &whys);
            }
        }
        if unsaid > 0 {
            said!(
                "mycelium: {unsaid} lines kept a minute are told of to nobody, as the links \
                 noted more far ends than are kept"
            );
        }
    }

    /// Tells the sender of `line` that it reached nobody, for each
    /// reason of `whys`, unless it was told within [`ONCE_EVERY`],
    /// when the line is counted for its next telling instead.
    fn tell_sender(&self, line: &Line, whys: &[String]) {
        let now = Instant::now();
        let untold = {
            let mut watched = self
                .nowhere
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let since = |paced: &Paced| now.saturating_duration_since(paced.told);
            watched.paced.retain(|_, paced| since(paced) < PACED_FOR);
            let senders = watched.paced.len();
            match watched.paced.get_mut(&line.from) {
                Some(paced) if since(paced) < ONCE_EVERY => {
                    paced.untold += 1;
                    return;
                }
                Some(paced) => {
                    paced.told = now;
                    std::mem::take(&mut paced.untold)
                }
                None if senders >= SENDERS_MOST => return,
                None => {
                    let paced = Paced {
                        told: now,
                        untold: 0,
                    };
                    watched.paced.insert(line.from.clone(), paced);
                    0
                }
            }
        };
        let Some(draft) = telling(self.speaker(), &self.machine, line, whys, untold) else {
            return;
        };
        let (id, body) = mesh::written(&draft, std::process::id());
        let reached = if maybe_read(whys) {
            "has no session left to answer it"
        } else {
            "reached nobody"
        };
        match self.store.put_message(&id, &body) {
            Ok(_) => said!(
                "mycelium: told {} that its line {} {reached}: {}",
                line.from,
                line.id,
                whys.join("; ")
            ),
            Err(error) => said!(
                "mycelium: {} couldn't be told that its line {} reached nobody: {error}",
                line.from,
                line.id
            ),
        }
    }
}
