//! Why work went to no machine, in the words whoever asked reads.

use super::Miss;

/// Each machine's reasons, in words a person reads: `skiff lacks system
/// macos; tern is out of reach`.
#[must_use]
pub fn said(misses: &[Miss]) -> String {
    if misses.is_empty() {
        return "the realm knows no machine".to_owned();
    }
    misses
        .iter()
        .map(|miss| {
            let reasons: Vec<String> = miss.because.iter().map(ToString::to_string).collect();
            format!("{} {}", miss.machine, reasons.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}
