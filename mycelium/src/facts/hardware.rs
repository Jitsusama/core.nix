//! What a machine is made of: its processor, its graphics and neural
//! processors, and what it runs on.

use serde::{Deserialize, Serialize};

use super::{AcceleratorKind, Sources};
use crate::{declared, within};

/// A machine's processor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cpu {
    /// Its name, such as "Intel(R) Core(TM) Ultra X7 358H".
    pub model: Option<String>,
    /// How many it runs at once: the machine's, not what this process may
    /// use.
    pub cores: Option<u32>,
    /// The share of the last few seconds its cores spent busy, 0 to 1, as
    /// [`busy`](crate::busy) counts it; unknown from a node too old to say,
    /// a system that doesn't count it, or before a stretch has passed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<f64>,
}

/// A graphics or neural processor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accelerator {
    /// Which kind.
    pub kind: AcceleratorKind,
    /// The driver that runs it, such as `xe` or `intel_vpu`.
    pub driver: String,
}

/// What a machine runs on, as it was measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Power {
    /// Whether it runs on its battery, with nothing plugged in.
    pub on_battery: bool,
    /// How full its battery is, in percent, or unknown where it has none.
    pub charge: Option<u8>,
}

/// What this machine runs on, read alone and as [`super::measure`] reads
/// it: a machine within another has that one's power while that one's word
/// stands. Not cheap where it is read: a laptop's battery is read from its
/// embedded controller, and each read blocks until it answers, so the node
/// asks once a minute, never as each session changes, and Linux reads its
/// supplies once in half a minute where their listing is whole.
#[must_use]
pub fn power(sources: &Sources) -> Option<Power> {
    let around = sources
        .declared
        .as_deref()
        .and_then(declared::kept)
        .and_then(|declared| declared.within)
        .and_then(|within| within::told(&within.file, jiff::Timestamp::now()));
    match around {
        Some(around) => around.power,
        None => super::here::power(),
    }
}
