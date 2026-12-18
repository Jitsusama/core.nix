//! The words of the run that packs a session at rest, said once more
//! letter for letter: every one is the node's own, and the harness
//! reads them as flags.

use std::path::Path;

use super::{Asked, command};
use crate::declared::Kind;

/// The hypha whose session is packed.
const QUEST: &str = "QEST-20261107-HARBOR";

/// What a pack of session `01b2` of [`QUEST`] for tern is asked with.
fn asked(hypha: bool) -> Asked<'static> {
    Asked {
        quest: QUEST,
        to: "tern",
        workspaces: Path::new("/world/scratch"),
        hypha,
    }
}

// The run names where the hyphae's scratch lies and the fence its
// session ran in before the harness's word: a fence started with no
// such place leaves every hypha's scratch its to write, and a pack
// that read the fence off its own surroundings would pack a session
// as fenced otherwise than it ran. It names a temporary folder in
// the hypha's own scratch too, the one word by which a fence leaves
// that scratch writable: without it the pack can write no handover
// and every session would be woken after all. The word for the hypha's rest is said last
// and only where asked.
#[test]
fn a_pack_names_the_scratch_and_the_fence_then_the_harnesss_word_for_one_session() {
    let worker = Path::new("/run/mycelium/worker.sock");
    let said = command("01b2", Kind::Fence, &asked(false), Some(worker));
    assert_eq!(
        said,
        [
            "env",
            "PI_SANDBOX=fence",
            "PI_QUEST_WORKSPACES=/world/scratch",
            "TMPDIR=/world/scratch/QEST-20261107-HARBOR/tmp",
            "MYCELIUM_WORKER_SOCKET=/run/mycelium/worker.sock",
            "pi-carry",
            QUEST,
            "--to",
            "tern",
            "--session",
            "01b2",
            "--parked",
        ],
        "each word the node's own, the scratch and the fence named first"
    );
    let said = command("01b2", Kind::None, &asked(true), None);
    assert_eq!(
        said,
        [
            "env",
            "-u",
            "PI_SANDBOX",
            "PI_QUEST_WORKSPACES=/world/scratch",
            "TMPDIR=/world/scratch/QEST-20261107-HARBOR/tmp",
            "pi-carry",
            QUEST,
            "--to",
            "tern",
            "--session",
            "01b2",
            "--parked",
            "--hypha",
        ],
        "no socket named where the node serves none, the fenced run's own word of its \
         fence taken away for a session that ran in none, and the hypha's word last"
    );
}
