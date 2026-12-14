//! What a machine is made of beyond its processor: its graphics and
//! neural processors, and what it runs on.

use serde::{Deserialize, Serialize};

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

/// The kinds of accelerator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AcceleratorKind {
    /// A graphics processor.
    Gpu,
    /// A neural processor.
    Npu,
}
