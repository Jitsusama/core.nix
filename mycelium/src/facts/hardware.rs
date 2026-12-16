//! What a machine is made of: its processor, its graphics and neural
//! processors, and what it runs on.

use serde::{Deserialize, Serialize};

use super::AcceleratorKind;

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
