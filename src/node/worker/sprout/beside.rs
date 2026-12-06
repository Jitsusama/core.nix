//! Where a sprout begins, and the fence it declares there: here, in a
//! folder within its asker's tree, or on a room beside this one, in a
//! tree that room cuts for a zone. Which machines are such rooms
//! ([`Known::lacks`]) and whether the asking hold may sprout a lane looser
//! than strict ([`said_looser`]) are judged from what this node holds
//! itself, never from what the ask says.

use std::path::PathBuf;

use super::super::super::{Shared, cut};
use super::super::reads;
use super::Sprouting;
use crate::declared::Kind;
use crate::facts::{Attended, Machine};
use crate::placement::FenceKind;
use crate::share::exchange::Places;
use crate::store::Store;

/// Where a sprout begins.
pub(super) enum Begins {
    /// On this machine, in a folder within its asker's tree.
    Here(PathBuf),
    /// On a room beside this one, in a tree that room cuts for a zone.
    Beside { room: String, zone: PathBuf },
}

/// What this node holds of the machines a sprout here may name: the
/// one kept as having made this machine ([`Places::maker`]), each
/// machine's record, and the machines a link here reaches now.
struct Known {
    maker: Option<String>,
    machines: Vec<Machine>,
    reached: Vec<String>,
}

impl Known {
    /// What `shared` holds now.
    ///
    /// # Errors
    ///
    /// Where which machine made this one can't be read, so no room is
    /// told from it.
    fn of<S: Store>(shared: &Shared<S>) -> Result<Self, String> {
        let maker = match shared.shares.as_deref().map(Places::maker) {
            Some(Ok(maker)) => maker,
            Some(Err(error)) => {
                return Err(format!(
                    "which machine made {} can't be read, so no room beside it is told from \
                     that one: {error}",
                    shared.machine
                ));
            }
            None => None,
        };
        Ok(Self {
            maker,
            machines: shared.store.machines(),
            reached: shared.asks.reached(),
        })
    }

    /// The rooms beside this one that a sprout here may name
    /// ([`Self::lacks`]), in the order of their names.
    fn rooms<S: Store>(&self, shared: &Shared<S>) -> Vec<String> {
        let room = |one: &&String| self.lacks(shared, one).is_none();
        self.reached.iter().filter(room).cloned().collect()
    }

    /// What `room` lacks to be a room beside this one that a sprout
    /// here may name, the first of them, or nothing where it is one:
    /// a machine other than this and the one kept as having made it,
    /// which is its home whatever it declares; whose record declares
    /// it a worker and a way to cut a tree, since one that cuts none
    /// would begin the lane in its sessions' home, where its guard
    /// ends it, its asker told it sprouted; that is told from a
    /// machine a person works at ([`Self::unproved`]); and that a
    /// link here reaches now.
    fn lacks<S: Store>(&self, shared: &Shared<S>, room: &str) -> Option<String> {
        if room == shared.machine {
            return Some("it is this machine".to_owned());
        }
        if self.maker.as_deref() == Some(room) {
            return Some(format!(
                "it made {}, whose home it is and no room beside it",
                shared.machine
            ));
        }
        let Some(record) = self.machines.iter().find(|one| one.name == room) else {
            return Some("this node keeps no record of such a machine".to_owned());
        };
        let declares = record.declared.as_ref();
        if !declares.is_some_and(crate::declared::Declared::is_worker) {
            return Some("its record declares no worker, a machine lent or paid for".to_owned());
        }
        if !declares.is_some_and(|said| said.trees.is_some()) {
            return Some("its record declares no way to cut a tree".to_owned());
        }
        if let Some(unproved) = Self::unproved(shared, record) {
            return Some(unproved);
        }
        if !self.reached.iter().any(|one| one == room) {
            return Some("no link here reaches it now".to_owned());
        }
        None
    }

    /// Why the worker `record` tells of isn't told from a machine a
    /// person works at, or nothing where it is, by either of two
    /// words. Its own node's, that no person works there
    /// ([`Attended::ByNone`]): such a room judges a start for itself,
    /// by what its link proved ([`crate::link`]). Or the word of the
    /// machine that made this one, which names it among the machines
    /// it gave a quest or that reach one
    /// ([`Places::sibling_named`]): a machine that maker made as it
    /// made this one, whatever its node says of who works there. A
    /// room named so that says a person works there takes its link's
    /// relay as theirs: it keeps the fence the start declares, counts
    /// the lane toward no cell and books it as the person's, so every
    /// bound is this node's, which sends a strict start declaring the
    /// agent fence from a hold no stricter and counts it here. That
    /// widens nothing on the room asked, which takes any linked
    /// node's relay so whether or not a sprout names it. A worker
    /// neither word tells of may be one lent where a person does
    /// work, and is named by no sprout.
    fn unproved<S>(shared: &Shared<S>, record: &Machine) -> Option<String> {
        let says = match record.attended {
            Attended::ByNone => return None,
            Attended::ByAPerson => "its node says a person works there",
            Attended::Untold => "its node doesn't say whether a person works there",
        };
        let Some(places) = shared.shares.as_deref() else {
            return Some(format!(
                "{says}, and this node shares nothing, so keeps no word of the machine \
                 that made it"
            ));
        };
        match places.sibling_named(&record.name) {
            Ok(true) => None,
            Ok(false) => Some(format!(
                "{says}, and what the machine that made this one said of those beside it \
                 names it under no quest"
            )),
            Err(error) => Some(format!(
                "{says}, and what the machine that made this one said of those beside it \
                 can't be taken: {error}"
            )),
        }
    }
}

/// Whether this node's own word says it started `hold` looser than
/// strict, or why that can't be taken: its sessions run as an account
/// of their own, so none of them writes what says a hold's fence, and
/// what says it is the node's word alone ([`reads::nodes_word`]).
/// No fence said, as of a hold from before nodes said one or one
/// whose word couldn't be written, and one this build can't read are
/// no such word, as every other judge on this socket takes them.
fn said_looser<S>(shared: &Shared<S>, hold: &str) -> Result<(), String> {
    if !shared.starts_apart {
        return Err(format!(
            "this node's sessions run as its own account, which may write what says \
             {hold}'s fence"
        ));
    }
    match reads::nodes_word(shared, hold) {
        Ok(Some(Kind::None | Kind::Fence)) => Ok(()),
        Ok(Some(Kind::Strict)) => Err(format!("this node says {hold} runs strictly fenced")),
        Ok(None) => Err(format!("this node said no fence it started {hold} in")),
        Err(why) => Err(format!(
            "what says the fence {hold} started in isn't this node's word alone: {why}"
        )),
    }
}

/// The fence a lane sprouted from `hold` declares, begun `beside` on
/// another room or here. Strict wherever a person's things may be, as
/// a child of an agent's session always is. A room's image starts no
/// session strict, its fence level being a lane's there, so a lane
/// that begins on a room declares the agent fence: beside, where the
/// room asked keeps it only as a room opening nothing of the person's
/// over a link its key proved; and here, where no person works on
/// this machine and its agent fence opens nothing of theirs
/// ([`Shared::opens_nothing`]). Only a hold this node itself says it
/// started looser than strict sprouts so ([`said_looser`]), so no
/// lane is looser than its asker's: any other sprouts strict here.
///
/// # Errors
///
/// Where such a hold names a room beside this one, since its lane
/// would be strict and a strict start naming no folder begins
/// nowhere: refused here, so no machine is asked and no start spent.
pub(super) fn fenced_as<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    beside: bool,
) -> Result<FenceKind, String> {
    let looser = said_looser(shared, hold);
    if beside {
        return looser.map(|()| FenceKind::Fence).map_err(|why| {
            format!(
                "{why}, so its lane would be strict, which no room begins in a tree it \
                 cuts: {hold} sprouts nothing beside {}, only below itself",
                shared.machine
            )
        });
    }
    let a_room = shared.processes.is_unattended() && shared.opens_nothing();
    Ok(if looser.is_ok() && a_room {
        FenceKind::Fence
    } else {
        FenceKind::Strict
    })
}

/// Where the sprout `asked` from `hold` begins: in the folder it names
/// within that hold's tree here ([`super::folder_within`]); or, where it names
/// a room beside this one ([`Known::lacks`]), in a tree that room cuts for
/// the zone it names, since the hold's tree isn't there and a folder
/// named there could be another session's. Refused in a line where it
/// names a machine that is no such room, saying which it could be; a
/// folder with one; a zone, or a name for its start, with none; or no
/// zone a cut may be given ([`cut::is_a_zone`]).
pub(super) fn begins<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
) -> Result<Begins, String> {
    let Some(room) = asked.on.as_deref() else {
        if asked.zone.is_some() {
            return Err(format!(
                "a sprout names a zone only on a room beside {}, which cuts a tree for it, \
                 so {hold} sprouts nothing: here it begins within its own tree",
                shared.machine
            ));
        }
        if asked.once.is_some() {
            return Err(format!(
                "a sprout names its start only on a room beside {}, where an ask again may \
                 find it landing, so {hold} sprouts nothing: here it begins at once",
                shared.machine
            ));
        }
        let tree = crate::hold::held(&shared.held)
            .into_iter()
            .find(|one| one.id == hold)
            .map(|one| one.folder)
            .ok_or_else(|| format!("{hold} is no longer held here, so it sprouts nothing"))?;
        return super::folder_within(&tree, asked.folder.as_deref())
            .map(Begins::Here)
            .map_err(|why| format!("{why}, so {hold} sprouts nothing there"));
    };
    let known = Known::of(shared)?;
    if let Some(lacks) = known.lacks(shared, room) {
        let beside = known.rooms(shared);
        let could_be = if beside.is_empty() {
            "no such room is in reach".to_owned()
        } else {
            format!("it could be {}", beside.join(", "))
        };
        return Err(format!(
            "{room:?} is no room beside {} that a sprout here may name, since {lacks}, so \
             {hold} sprouts nothing there: {could_be}",
            shared.machine
        ));
    }
    if asked.folder.is_some() {
        return Err(format!(
            "a sprout on {room} names no folder, since {hold}'s tree isn't there: it names \
             a zone, which {room} cuts a tree of its own for"
        ));
    }
    match asked.zone.as_deref().filter(|zone| cut::is_a_zone(zone)) {
        Some(zone) => Ok(Begins::Beside {
            room: room.to_owned(),
            zone: zone.to_owned(),
        }),
        None => Err(format!(
            "a sprout on {room} names a zone, a path of plain parts within its checkout, \
             which {room} cuts a tree of its own for, so {hold} sprouts nothing there"
        )),
    }
}
