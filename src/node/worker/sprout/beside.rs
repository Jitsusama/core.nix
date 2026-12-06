//! Where a sprout begins, and the fence it declares there: here, in a
//! folder within its asker's tree, or on a room beside this one, in a
//! tree that room cuts for a zone. Which machines are such rooms
//! ([`siblings`]) and whether the asking hold may sprout a lane looser
//! than strict ([`said_looser`]) are judged from what this node holds
//! itself, never from what the ask says.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::super::super::{Shared, cut};
use super::super::reads;
use super::Sprouting;
use crate::declared::Kind;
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

/// The rooms beside this one that a sprout here may name, in the order
/// of their names: each machine a link here reaches now whose record
/// declares it a worker and a way to cut a tree, and whose node says
/// no person works there ([`crate::facts::Attended::ByNone`]), but
/// for this machine and the
/// one kept as having made it ([`Places::maker`]), which is its home
/// whatever it declares. A machine where a person works takes its
/// link's relay as theirs and keeps the fence a start declares, so
/// one that says a person works there, or says neither, is no room
/// here; and one that cuts no tree would begin the lane in its
/// sessions' home, where its guard ends it, its asker told it
/// sprouted. The room named judges the start for itself, by what its
/// link proved ([`crate::link`]).
///
/// # Errors
///
/// Where which machine made this one can't be read, so no room is told
/// from it.
fn siblings<S: Store>(shared: &Shared<S>) -> Result<Vec<String>, String> {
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
    let rooms: BTreeSet<String> = shared
        .store
        .machines()
        .into_iter()
        .filter(|one| {
            let declares = one.declared.as_ref();
            one.attended == crate::facts::Attended::ByNone
                && declares.is_some_and(|said| said.is_worker() && said.trees.is_some())
        })
        .map(|one| one.name)
        .collect();
    let mut beside = shared.asks.reached();
    beside
        .retain(|one| *one != shared.machine && maker.as_ref() != Some(one) && rooms.contains(one));
    Ok(beside)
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
/// a room beside this one ([`siblings`]), in a tree that room cuts for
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
    let beside = siblings(shared)?;
    if !beside.iter().any(|one| one == room) {
        let could_be = if beside.is_empty() {
            "no such room is in reach".to_owned()
        } else {
            format!("it could be {}", beside.join(", "))
        };
        return Err(format!(
            "{room:?} is no room beside {} that a link here reaches now, whose node says \
             no person works there and declares a way to cut a tree, so {hold} sprouts \
             nothing there: {could_be}",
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
