//! Whether a machine's processors are saturated, as its own node
//! judges them from one measure to the next.

use std::sync::{Mutex, PoisonError};

use super::{SATURATES_AT, UNSATURATES_UNDER};
use crate::room::Room;

/// Whether a machine's processors are saturated, as its own node judges
/// them across its measures: saturated from [`SATURATES_AT`] until under
/// [`UNSATURATES_UNDER`], and between the two as it was last judged. Its
/// node says the verdict in its room, so every node places by the same
/// one and a replay reads what was decided.
#[derive(Debug, Default)]
pub struct Saturation(Mutex<bool>);

impl Saturation {
    /// Whether processors at `cpu` pressure are saturated, given what this
    /// judged last. A pressure that is no number changes nothing.
    pub fn judge(&self, cpu: f64) -> bool {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if cpu >= SATURATES_AT {
            *held = true;
        } else if cpu < UNSATURATES_UNDER {
            *held = false;
        }
        *held
    }

    /// Says this machine's verdict in `room`, its room as just measured.
    /// A host's room told to a machine within it keeps the host's verdict,
    /// where the host said one. No room, or a host's verdict, forgets this
    /// one's, so a reading of its own after either is never judged by one
    /// from before it.
    pub fn say(&self, room: Option<&mut Room>) {
        match room {
            Some(room) if room.saturated.is_none() => {
                room.saturated = Some(self.judge(room.pressure.cpu));
            }
            Some(_) | None => self.forget(),
        }
    }

    /// Forgets the verdict, so the next is judged afresh.
    fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = false;
    }
}
