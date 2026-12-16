//! The start a carried session arrives by, on the machine it was
//! carried to, and the name that start is asked under.

use super::{Done, Ordered, PI_CARRY, arrival_script, carry_on};
use crate::placement::{Need, Work};
use crate::wire::Start;

/// The start of `one` again on `to`: in its home there, where `pi-carry
/// arrive` waits for its handover, fetches its trees and puts its file
/// in place, and only then pi takes it up in the folder `pi-carry where`
/// says it arrived in. The quest's own done file names no session, so
/// its arrival ends with its trees in place. Its words go to the shell
/// apart from the script, so none is read as the shell's. Pi is told
/// first to carry on, as a reopened session is, since one taken up again
/// with no first prompt sits idle until a message wakes it. One an
/// orchestrator ordered arrives as carried by it, for its reason, so it
/// never reads as the person's own.
pub(crate) fn arriving(
    quest: &str,
    from: &str,
    to: &str,
    one: &Done,
    ordered: Option<&Ordered>,
) -> Start {
    let script = arrival_script(one.session == quest, ordered.is_some());
    let told = carry_on(from);
    let mut command = [
        "sh",
        "-c",
        &script,
        PI_CARRY,
        quest,
        from,
        &one.session,
        &told,
    ]
    .map(str::to_owned)
    .to_vec();
    if let Some(ordered) = ordered {
        command.extend([ordered.by.clone(), ordered.why.clone()]);
    }
    Start {
        title: None,
        owner: None,
        work: Work {
            needs: vec![Need::Machine(to.to_owned())],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        },
        folder: None,
        strict: false,
        command,
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        behind: false.into(),
        once: Some(arrival_name(quest, to, one)),
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
        arrival_kept: false.into(),
        // Said by the node that asks the arrival, off the line it
        // kept of the carry: nothing here knows who attends it.
        unattended: crate::wire::Unattended::Unsaid,
    }
}

/// The name `one`'s start on `to` is asked under: the same for a carry
/// taken again before it started, so the node answers that start where
/// it landed unanswered, and another once it has started, so a later
/// carry starts it again. Its hash is blake3's, the same from every
/// build, so a carry taken again after an update names the same start.
fn arrival_name(quest: &str, to: &str, one: &Done) -> String {
    let mut hasher = blake3::Hasher::new();
    for part in [quest, to, &one.session] {
        hasher.update(&part.len().to_le_bytes());
        hasher.update(part.as_bytes());
    }
    if let Some(before) = &one.started_before {
        hasher.update(b"started");
        hasher.update(before.as_bytes());
    }
    format!("carry-{}", &hasher.finalize().to_hex()[..16])
}
