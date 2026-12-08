//! The fence a lane sprouted below its own hold declares on a room
//! whose node was started as a machine's a person may work at, as
//! every room's is while none runs unattended: the room's agent
//! fence where the node reads for itself the machine that made it,
//! or where the machine declares that its strict fence holds no
//! session of the agent's; and strict, or refused in words, wherever
//! neither holds, the agent fence opens something of the person's,
//! or the hold wasn't started looser than strict by the node's word.

use super::super::super::super::Shared;
use super::beside::{a_room, fenced_by, sprouts};
use super::*;
use crate::declared::{Declared, Kind};
use crate::share::exchange::Places;

/// Skiff as [`a_room`] stands it in `dir`, a worker by what it
/// declares, but with its node started as any machine's is, not as
/// one no person works on. Its node, and the file its stand-in
/// holder keeps what it was given in.
fn skiff(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let (mut room, given, _) = a_room(dir, "skiff");
    room.processes = Arc::new(room.processes.kernel().clone());
    declares(&room, |said| said.costs_money = true);
    (room, given)
}

/// Has `room` declare what `saying` makes of what it declares now.
fn declares(room: &Shared<Memory>, saying: impl FnOnce(&mut Declared)) {
    let mut said = crate::declared::read(&room.declared).expect("it declares");
    saying(&mut said);
    fs::write(&room.declared, serde_json::to_vec(&said).expect("JSON")).expect("it is declared");
}

/// Has `room` keep, in the folder answered, a record laid as it was
/// made that kestrel made it.
fn kestrel_made(room: &mut Shared<Memory>, dir: &Path) -> PathBuf {
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("the shares' state");
    fs::write(state.join("made-by"), "kestrel").expect("who made the room");
    room.shares = Some(Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: state.clone(),
    }));
    state
}

/// Has `room` declare that its strict fence holds no session of the
/// agent's, as a room's image does, its agent fence saying no such
/// thing.
fn strict_holds_no_agent(room: &Shared<Memory>) {
    declares(room, |said| {
        let fences = said.fence.as_mut().expect("its fences");
        fences
            .get_mut(&Kind::Strict)
            .expect("a strict fence")
            .holds_no_agent = true;
    });
}

/// The fence `room` begins a lane in that this process sprouts below
/// its own hold, by what its stand-in holder kept in `given`, or why
/// it began none.
async fn sprouts_below(room: &Shared<Memory>, given: &Path) -> Result<&'static str, String> {
    // What an earlier lane was given says nothing of this one.
    let _ = fs::remove_file(given);
    sprouts(room, json!({"words": ["hello"]})).await?;
    Ok(fenced_by(given).expect("its holder says its fence"))
}

// Joel's seats, 8 December 2026: a seat on a room sprouted a lane
// below itself, was answered "Sprouted", and the lane never stood.
// No node runs unattended yet, so the room's node declared the lane
// strict, and a room's image starts no session strict: its launcher
// ended 64 with words only the room's own log kept. A room is told
// from a machine a person works at by more than how its node was
// started: its node reads for itself the machine that made it.
#[tokio::test]
async fn a_sprout_below_its_hold_on_a_room_its_maker_made_begins_at_its_fence_level() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut room, given) = skiff(dir.path());
    kestrel_made(&mut room, dir.path());
    assert_eq!(
        sprouts_below(&room, &given).await,
        Ok("FENCED=fence"),
        "on a room its node reads kestrel made, started as any machine's is"
    );
}

// The same seats: few rooms keep a record of their maker, laid by a
// hand. Every room's image comes to declare that its strict fence
// holds no session of the agent's, so a strict lane there is refused
// every time, in words now. Its asker's hold is already looser than
// strict by the node's own word, and the agent fence opens nothing,
// so the lane begins at its asker's level rather than nowhere.
#[tokio::test]
async fn a_sprout_below_its_hold_begins_at_its_fence_level_where_strict_holds_no_agent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given) = skiff(dir.path());
    strict_holds_no_agent(&room);
    assert_eq!(
        sprouts_below(&room, &given).await,
        Ok("FENCED=fence"),
        "on a machine that keeps no record of its maker and says strict holds no agent"
    );
}
