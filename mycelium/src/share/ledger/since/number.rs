//! The number a ledger's whole names itself by: how one is read
//! from a whole, made for a whole written now, and written as the
//! whole's first key.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::super::Ledger;

/// The number a whole names itself by, read from wherever it stands
/// in one.
#[derive(Deserialize)]
struct Named {
    #[serde(default)]
    whole: Option<u64>,
}

/// A ledger as its whole is written: its number first, then each of
/// its own keys.
#[derive(Serialize)]
pub(super) struct Numbered<'a> {
    pub(super) whole: u64,
    #[serde(flatten)]
    pub(super) ledger: &'a Ledger,
}

/// The number a whole's `text` names itself by, or nothing where it
/// names none, as one written by a mycelium that keeps no lines.
pub(in super::super) fn number_of(text: &[u8]) -> Option<u64> {
    // As this build writes it, the number is the whole's first key,
    // and is read with no pass over the rest; a whole a hand or a
    // tool wrote again may name it anywhere.
    if let Some(rest) = text.strip_prefix(br#"{"whole":"#) {
        let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        return std::str::from_utf8(rest.get(..digits)?).ok()?.parse().ok();
    }
    let named: Option<Named> = serde_json::from_slice(text).ok();
    named.and_then(|named| named.whole)
}

/// A number for a whole written now, which no whole before it had:
/// the clock's, or one past `before` where the clock stands behind.
pub(super) fn number_anew(before: Option<u64>) -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |since| {
        u64::try_from(since.as_nanos()).unwrap_or(u64::MAX)
    });
    now.max(before.map_or(1, |before| before.saturating_add(1)))
}
