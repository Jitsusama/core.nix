//! What a door lock says, as the record keeps it: where its bolt is, its
//! battery, its mode and how it locks by itself, read over Bluetooth with
//! the owner's code (src/locks/). A lock isn't on the network, so it is
//! kept beside the devices rather than among them, by its Bluetooth
//! address.

use serde::{Deserialize, Serialize};

/// A lock whose code is kept here, as it last read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    /// `mac:` and its Bluetooth address in lowercase, the shape every
    /// device's id in the house has.
    pub id: String,
    /// What it calls itself over Bluetooth, as `BlueZ` keeps it.
    pub name: String,
    /// Whether the last try reached it; one silent keeps what it last said,
    /// with `read_at`.
    pub answering: bool,
    /// When it was last read, none before its first read.
    pub read_at: Option<u64>,
    /// Where its bolt is: locked, unlocked or jammed.
    pub bolt: Option<String>,
    /// How much battery it has left: high, medium, low or critical.
    pub battery: Option<String>,
    /// What it lets in: normal, passage (every code and none) or lockout
    /// (none but the owner's).
    pub mode: Option<String>,
    /// Whether its keypad's beeps are off.
    pub muted: Option<bool>,
    /// How many seconds after unlocking it locks by itself, none where it
    /// doesn't.
    pub auto_lock_s: Option<u16>,
    /// Why the last try didn't reach it, while it's silent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}
