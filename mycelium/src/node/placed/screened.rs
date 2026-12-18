//! The screen a held start is placed through, by who asks it and the
//! program it starts, and the Macs that screen keeps it off.

use super::super::{Screen, fence_of, fences_itself, held_screen};
use super::begun::judged_by;
use crate::carry::ground;
use crate::declared::Kind;
use crate::facts::Machine;
use crate::placement::Miss;
use crate::wire::By;

/// The screen a held start asked `by` is placed through: a run's, where
/// the agent asking is shown `unfenced`, else a held one's.
pub(in crate::node) fn held_or_run(unfenced: bool, by: By) -> Screen {
    if unfenced {
        Screen::Run
    } else {
        held_screen(fence_of(by))
    }
}

impl Screen {
    /// This screen as a start of `command` is placed through it, `agent`
    /// being the realm's agent program by this machine's record: a held
    /// start's of another program ([`Self::HeldWithin`]) where a node
    /// whose machine declares pi fences itself would start `command`
    /// within its launcher, by the judgement that node makes of it
    /// ([`judged_by`], [`fences_itself`]); and this screen as it is for
    /// one that node would start as pi alone, told its fence, and for
    /// every screen that is no held start's.
    pub(in crate::node) fn for_program(self, command: &[String], agent: &str) -> Self {
        match self {
            Self::Held if !fences_itself(&judged_by(command, true), agent) => Self::HeldWithin,
            screen => screen,
        }
    }

    /// Each of `machines` a start in the fence `kind` placed through
    /// this screen is refused because it is a Mac that would lift that
    /// fence: as [`ground::lifts_fence`] judges a held start of the
    /// agent's own program, as [`ground::lifts_fence_within`] judges one
    /// of another program, and none for work no holder starts.
    pub(in crate::node) fn lifted(self, kind: Kind, machines: &[Machine]) -> Vec<Miss> {
        match self {
            Self::Held => ground::lifts_fence(kind, machines),
            Self::HeldWithin => ground::lifts_fence_within(kind, machines),
            Self::Ground | Self::Run => Vec::new(),
        }
    }
}
