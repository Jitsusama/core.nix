//! A realm's bearing: the person's standing words to every session of
//! the realm, as an asker lays one at the node's socket and as the
//! node answers the one it keeps.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The most bytes of a bearing's text. Every session of the realm
/// holds the text in its prompt, so a longer one costs each of them.
pub const TEXT_MOST: usize = 16_384;

/// The words a realm's bearing is to be, whole, for
/// [`super::Request::LayBearing`]: they take the place of the bearing
/// the node keeps, and nothing is added to it. The ask names no
/// instant and no sum: the node stamps its own clock and sums the text
/// itself, and answers the bearing as it keeps it
/// ([`super::Response::Bearing`]).
///
/// The socket reads any text. The node refuses an empty one, one past
/// [`TEXT_MOST`] bytes and one that holds a letter that doesn't show;
/// it refuses any at a machine another made, and any from a fenced
/// asker. A node that knows no such ask refuses it whole, as any it
/// can't read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayBearing {
    /// The bearing's words, whole.
    pub text: String,
}

/// A realm's bearing as a node keeps it: the person's standing words
/// to every session of the realm, whole, with the sum of their bytes
/// and when they were laid.
///
/// One that can't be read whole is none, and so is one that says more
/// than this node reads: a reader that took what it could would hand
/// every session words nobody laid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bearing {
    /// Its words, whole.
    pub text: String,
    /// The SHA-256 of the text's bytes, in 64 lowercase hex letters,
    /// as `sha256sum` says it of a file that holds the text alone.
    pub sha256: String,
    /// When it was laid, by the clock of the node it was laid at.
    pub at: Timestamp,
    /// The machine whose link brought it to the node that keeps it,
    /// which that node writes itself; none on one laid at the node
    /// that keeps it, and none as a node tells another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl Bearing {
    /// The bearing `text` is, laid at `at`, summed here.
    #[must_use]
    pub fn of(text: String, at: Timestamp) -> Self {
        let sha256 = sum_of(&text);
        Self {
            text,
            sha256,
            at,
            from: None,
        }
    }

    /// Whether its sum is its text's own, as the node that laid it
    /// wrote it: one whose words changed on the way says another.
    #[must_use]
    pub fn sums(&self) -> bool {
        self.sha256 == sum_of(&self.text)
    }
}

/// The SHA-256 of `text`'s bytes, in lowercase hex.
#[must_use]
pub fn sum_of(text: &str) -> String {
    use std::fmt::Write as _;
    let sum = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(sum.len() * 2);
    for byte in sum {
        // Writing to a string never fails.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
