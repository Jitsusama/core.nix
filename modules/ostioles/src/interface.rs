//! The ostioles daemon as its clients know it, in the shell's daemon
//! interface (docs/daemons.md), which daemon-serve answers for it: the
//! one kind of record it keeps, a `window` for each ostiole open, under
//! the key its own window serves it by. Its one ask of its own, a show of
//! a cell, is show.rs's.

use daemon_serve::asks::Domain;

/// The kind of record this daemon keeps, and each window serves of itself.
pub const WINDOW: &str = "window";

/// What daemon-serve serves it as.
pub const DOMAIN: Domain = Domain {
    name: "ostioles",
    kinds: &[WINDOW],
    sole: &[],
    named_only: &[],
};

/// The key a window's record is served by: its kind and its process, which
/// names its socket too.
#[must_use]
pub fn key_of(process: u32) -> String {
    format!("{WINDOW}:{process}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_keyed_by_its_process() {
        assert_eq!(key_of(4312), "window:4312");
        assert_eq!(DOMAIN.kind_of(&key_of(4312)), Some(WINDOW));
    }
}
