//! A build of mycelium a room proved, passed on to the rooms beside it.
//!
//! A room took a build only from the machine that made it, so with
//! that machine out of reach a build one room had proved reached no
//! other. A node that starts on a build it took and proves it by its
//! own health ([`super::started::settle`]) is told so ([`Proved`]), and
//! where its machine is a room it asks each room beside it that it
//! reaches to take the same build ([`whom`], [`on`]), as any take is
//! asked ([`super::asked`]).
//!
//! Who passed a build on decides nothing where it is heard. The room
//! asked fetches it, checks it signed by its own node's key and above
//! its own floor, proves it by its own health and points back by
//! itself, as it does a build its maker asks it to take: a sibling adds
//! only the asking. So a room passes on what its own proof ended as
//! took, never a build it was only asked, one it pointed back from or
//! one still on trial, and only a build of mycelium, since a harness is
//! proved by nothing a node can tell.
//!
//! A build goes round once. A room asked a build its link already names
//! answers that it took and proves nothing, so it passes nothing; one
//! on trial answers that it is, and takes nothing; and a room whose
//! last take was of this build, however it ended, is not asked it
//! again ([`whom`]). Each room that comes into reach within [`WITHIN`]
//! of the proof is asked once, since the links a restart dropped come
//! back one by one; one whose ask never left this node, as its link
//! dropped again first, is asked again as it comes back, [`ASKS_MOST`]
//! times at most. A room of another system or architecture is passed
//! nothing: the build proved here is this machine's kind alone.
//!
//! A hold is the passer's alone: while the mark [`ALONE`] stands beside
//! a node's link as its proof ends, the build is passed to no room
//! ([`alone`]), and a mark that can't be read for what it is holds too.
//! A room nobody marked passes on a build another holds, so whoever
//! holds a build marks each room that takes it first.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use super::{Given, Kind, Take, told};
use crate::declared::Declared;
use crate::facts::Machine;
use crate::wire::Reply;

/// The mark beside a node's link that holds the build it proves to its
/// room: laid by whoever holds a build back from the rest, before the
/// room takes it or while it is on trial, and read as the proof ends.
pub const ALONE: &str = "mycelium.alone";

/// How long after its proof a room asks each room that comes into
/// reach to take the build. The links a restart dropped come back
/// within a redial at its longest and say their machines within a
/// minute more, and the node looks again each minute, so three minutes
/// covers each and five leaves room for a slow one; a room that links
/// later was out of reach for longer than a restart, and is its
/// maker's to bring up to date.
pub const WITHIN: Duration = Duration::from_secs(5 * 60);

/// How often a room is asked for one proof where its ask never left
/// this node: its link can drop between the look that found it and
/// the ask, and a link that reads as there and takes no ask must not
/// be asked at every move of the machines.
pub const ASKS_MOST: usize = 3;

/// Why an ask to take a build never left this node, so the room it
/// was for heard nothing of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unasked(pub String);

/// What a node hears of the build its own health proved: told once, by
/// the proof as it ends, and heard by whoever asks after, however late.
#[derive(Clone)]
pub struct Proved(Arc<watch::Sender<Option<Take>>>);

impl Default for Proved {
    fn default() -> Self {
        Self(Arc::new(watch::Sender::new(None)))
    }
}

impl Proved {
    /// Tells that this node's own health proved `take`.
    pub fn tell(&self, take: Take) {
        self.0.send_replace(Some(take));
    }

    /// The take this node's own health proved, once it has proved one:
    /// a node that started on no build on trial never has.
    pub async fn told(&self) -> Take {
        let mut told = self.0.subscribe();
        loop {
            if let Some(take) = told.borrow_and_update().clone() {
                return take;
            }
            // Told by this very handle, which stands while this waits.
            let _ = told.changed().await;
        }
    }
}

/// Tells the node that takes builds with `given` that its own health
/// proved `take`, so it passes the build on, unless the mark beside its
/// link holds the build to this room ([`alone`]), which is said in its
/// log. Read now, as the proof ends: a mark laid while the build was on
/// trial holds, and one taken away later passes nothing.
pub fn proved(given: &Given, take: &Take) {
    match alone(&given.links) {
        Some(held) => said!("{}", no_further(take, &held)),
        None => given.proved.tell(take.clone()),
    }
}

/// Why the mark beside the link in `links` holds a proved build to its
/// room, if one stands there ([`ALONE`]). A hold fails closed: a mark
/// that is no file, or that can't be looked at, holds as one that is.
#[must_use]
pub fn alone(links: &Path) -> Option<String> {
    let mark = links.join(ALONE);
    let stands = mark.display();
    match std::fs::symlink_metadata(&mark) {
        Ok(found) if found.is_file() => {
            Some(format!("{stands} stands, and holds the build to this room"))
        }
        Ok(_) => Some(format!(
            "{stands} stands, as no file: a hold that can't be read for what it is holds"
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => Some(format!(
            "{stands} can't be looked at, and a hold that can't be read holds: {error}"
        )),
    }
}

/// A declaration that stands where a machine keeps it and can't be
/// read, which is no word that the machine declares nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unread;

/// The machine a proof ended on, as its node reads it then.
pub struct Here<'a> {
    /// Its name.
    pub name: &'a str,
    /// What it declares of itself, if it declares anything, or that
    /// what it declares can't be read.
    pub declared: Result<Option<&'a Declared>, Unread>,
    /// The machine that made it, if one is kept as having, or why the
    /// record of it can't be read.
    pub maker: Result<Option<String>, String>,
    /// The kind of system and the architecture the build it proved
    /// runs on, which are its own, as a machine's facts name them.
    pub built_for: (&'a str, &'a str),
}

/// The rooms `here` passes `take` on to, of the `others` it knows and
/// the machines its links have `reached`, in the order of their names;
/// or why it passes it to none.
///
/// A room beside this one declares itself a worker, as this machine
/// must, is in reach, didn't make this machine and isn't a worker of
/// its own by its way in. It is of this machine's kind of system and
/// architecture too, by its own word: a build is one kind's, and a
/// room of another would fetch it whole to refuse it; one too old to
/// say its system is left out as another. One whose last take was of
/// this build is left out, however that ended: it was asked it
/// already, and a build that failed its health there isn't tried
/// again by each room that proves it.
///
/// # Errors
///
/// When `take` is no build of mycelium, `here` is no room, or which
/// machine made it can't be read, so that any machine in reach might be
/// the one.
pub fn whom(
    take: &Take,
    here: &Here<'_>,
    others: &[Machine],
    reached: &[String],
) -> Result<Vec<String>, String> {
    let name = here.name;
    if take.kind != Kind::Mycelium {
        return Err(format!(
            "a room passes on only a build of mycelium, and this is a {}",
            take.kind
        ));
    }
    // Said for what it is: a room whose declaration fails to read
    // passes to none, and isn't told that it is no room.
    let declared = here.declared.map_err(|Unread| {
        format!(
            "what {name} declares can't be read, so whether it is a room, which alone passes a \
             build on, can't be said"
        )
    })?;
    if !declared.is_some_and(Declared::is_worker) {
        return Err(format!(
            "{name} doesn't declare itself a worker, and only a room passes a build on to the \
             rooms beside it"
        ));
    }
    let maker = here.maker.as_ref().map_err(|error| {
        format!(
            "which machine made {name} can't be read, so any machine in reach may be it: {error}"
        )
    })?;
    let asked_already = |room: &Machine| {
        let path = room.taken.as_ref().and_then(|taken| taken.get("path"));
        path.and_then(serde_json::Value::as_str)
            .is_some_and(|path| Path::new(path) == take.path)
    };
    let mut rooms: Vec<String> = others
        .iter()
        .filter(|room| {
            maker.as_deref() != Some(room.name.as_str())
                && !room.worker
                && room.declared.as_ref().is_some_and(Declared::is_worker)
                && reached.contains(&room.name)
                && (room.system.as_deref(), room.arch.as_str())
                    == (Some(here.built_for.0), here.built_for.1)
                && !asked_already(room)
        })
        .map(|room| room.name.clone())
        .collect();
    rooms.sort_unstable();
    Ok(rooms)
}

/// Passes `take`, which this node proved, on to each room `whom`
/// names, asking it by `ask` and saying in the log each ask and how it
/// ended. The rooms are looked at again each time the machines `moved`,
/// for [`WITHIN`] of now, and each is asked once, or again where its
/// ask never left this node, [`ASKS_MOST`] times at most; where `whom`
/// says why there is none to ask, that is said and nothing more is
/// passed, and as the window ends the log says how many rooms it
/// asked: each but one whose every ask never left this node.
pub async fn on<A>(
    take: &Take,
    mut moved: watch::Receiver<u64>,
    mut whom: impl FnMut() -> Result<Vec<String>, String>,
    ask: impl Fn(String) -> A,
) where
    A: Future<Output = Result<Reply, Unasked>> + Send + 'static,
{
    let until = tokio::time::Instant::now() + WITHIN;
    // How often each room was asked, and those not to be asked now:
    // each whose ask is out or was answered.
    let mut asks: BTreeMap<String, usize> = BTreeMap::new();
    let mut settled = BTreeSet::new();
    let (unasked, mut never_left) = mpsc::unbounded_channel();
    loop {
        let rooms = match whom() {
            Ok(rooms) => rooms,
            Err(why) => {
                said!("{}", no_further(take, &why));
                return;
            }
        };
        for room in rooms {
            let tried = asks.entry(room.clone()).or_default();
            if *tried >= ASKS_MOST || !settled.insert(room.clone()) {
                continue;
            }
            *tried += 1;
            said!("{}", passing(&room, take));
            let (asking, take, unasked) = (ask(room.clone()), take.clone(), unasked.clone());
            // Apart, since a room that restarts on the build answers
            // only once its own proof ends, minutes on.
            tokio::spawn(async move {
                match asking.await {
                    Ok(reply) => said!("{}", ended(&room, &take, &reply)),
                    Err(Unasked(why)) => {
                        said!("{}", never_left_for(&room, &take, &why));
                        // The passing may be over by now.
                        let _ = unasked.send(room);
                    }
                }
            });
        }
        // The window's end, or a node that is going: nothing more
        // moves. A move heard as the window ends is past it too. A
        // room whose ask never left is asked at the next move, not
        // now: its link has only just dropped.
        loop {
            tokio::select! {
                biased;
                Some(room) = never_left.recv() => {
                    settled.remove(&room);
                }
                within = tokio::time::timeout_at(until, moved.changed()) => {
                    if matches!(within, Ok(Ok(()))) && tokio::time::Instant::now() < until {
                        break;
                    }
                    if !matches!(within, Ok(Err(_))) {
                        // One whose ask never left is out of
                        // `settled` again, and in `asks` still.
                        let over = window_over(settled.len(), asks.len());
                        said!("{}", no_further(take, &over));
                    }
                    return;
                }
            }
        }
    }
}

/// Why a build is passed no further once [`WITHIN`] of its proof is
/// over, having `found` so many rooms to ask and `asked` those of
/// them whose ask didn't come back as one that never left: a room
/// that answered, one this node answered for where its link carries
/// no take, and one yet to answer. Where some were asked and some
/// heard nothing it says both, so the closing line alone tells a room
/// that was found and never asked from one that was never found.
fn window_over(asked: usize, found: usize) -> String {
    let minutes = WITHIN.as_secs() / 60;
    let rooms = |count: usize| match count {
        1 => "1 room".to_owned(),
        count => format!("{count} rooms"),
    };
    let asked = match (asked, found) {
        (_, 0) => "it found no room to ask in them".to_owned(),
        (0, found) => format!(
            "no ask of the {} it found in them left this node",
            rooms(found)
        ),
        (asked, found) if asked < found => format!(
            "it asked {asked} of the {} it found in them, and no ask of the {} left this node",
            rooms(found),
            if found - asked == 1 {
                "other"
            } else {
                "others"
            }
        ),
        (asked, _) => format!("it asked {} in them", rooms(asked)),
    };
    format!("the {minutes} minutes after its proof are over, and {asked}")
}

/// The line a node says as it asks `room` to take `take`, which it
/// proved.
#[must_use]
pub fn passing(room: &str, take: &Take) -> String {
    format!("take passed on to {}: {}", told::plain(room), build(take))
}

/// The line a node says as `room` answers `take`, passed on to it,
/// with `reply`, as any take's ending is said ([`told::outcome`]).
#[must_use]
pub fn ended(room: &str, take: &Take, reply: &Reply) -> String {
    format!(
        "take passed on to {} ended: {} at {}: {}",
        told::plain(room),
        take.kind,
        take.path.display(),
        told::outcome(reply)
    )
}

/// The line a node says where its ask of `room` to take `take`, passed
/// on to it, never left this node, and `why`.
pub(super) fn never_left_for(room: &str, take: &Take, why: &str) -> String {
    format!(
        "take passed on to {} never left: {} at {}: {}",
        told::plain(room),
        take.kind,
        take.path.display(),
        told::plain(why)
    )
}

/// The line a node says of `take`, which it proved, where it passes it
/// to no room, or to none after those it asked, and `why`.
fn no_further(take: &Take, why: &str) -> String {
    format!("take passed on no further: {}: {why}", build(take))
}

/// `take` as a line names the build this node proved.
fn build(take: &Take) -> String {
    format!(
        "{} at {}, which this node proved",
        take.kind,
        take.path.display()
    )
}
