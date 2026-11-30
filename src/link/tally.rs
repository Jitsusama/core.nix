//! What a link sends, counted by the kind of frame: how many of each and
//! how many bytes their lines took. A realm's links once ran a third of a
//! home uplink, and nothing said which frames it went on, so each end
//! counts every line it writes, keeps the count in its store each minute
//! and as it ends, and `mycelium health` says it for each link up and
//! summed over them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Frame;

/// How many frames of one kind went, and the bytes their lines took,
/// each line's newline counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// How many frames.
    pub frames: u64,
    /// How many bytes.
    pub bytes: u64,
}

impl Count {
    /// This count with `other` added.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            frames: self.frames.saturating_add(other.frames),
            bytes: self.bytes.saturating_add(other.bytes),
        }
    }
}

/// What one link has sent since it began, by the kind of frame.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// When the link began, in milliseconds since the epoch.
    pub since: i64,
    /// What went of each kind, by the kind's name as the line says it.
    pub kinds: BTreeMap<String, Count>,
}

impl Tally {
    /// Nothing sent yet, by a link that began `since`.
    #[must_use]
    pub const fn since(since: i64) -> Self {
        Self {
            since,
            kinds: BTreeMap::new(),
        }
    }

    /// Counts a line of `bytes` that said a frame of `kind`.
    pub fn count(&mut self, kind: &str, bytes: usize) {
        let line = Count {
            frames: 1,
            bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
        };
        let counted = self.kinds.entry(kind.to_owned()).or_default();
        *counted = counted.and(line);
    }

    /// Every kind's count together.
    #[must_use]
    pub fn whole(&self) -> Count {
        self.kinds
            .values()
            .fold(Count::default(), |all, one| all.and(*one))
    }
}

/// A link's way out, and the tally of what was written to it.
pub struct Counted<W> {
    /// Where the lines go.
    pub writing: W,
    /// What has gone.
    pub tally: Tally,
}

impl<W> Counted<W> {
    /// `writing`, with nothing written to it yet by a link begun `since`.
    pub const fn new(writing: W, since: i64) -> Self {
        Self {
            writing,
            tally: Tally::since(since),
        }
    }
}

/// The name a line says `frame`'s kind by, as the tally counts it. Every
/// kind is named, so one added later is counted under its own name.
#[must_use]
pub const fn kind(frame: &Frame) -> &'static str {
    match frame {
        Frame::Hello(_) => "Hello",
        Frame::Have { .. } => "Have",
        Frame::Message { .. } => "Message",
        Frame::Presence { .. } => "Presence",
        Frame::Patch { .. } => "Patch",
        Frame::Ended { .. } => "Ended",
        Frame::Share(_) => "Share",
        Frame::Machine(_) => "Machine",
        Frame::Start { .. } => "Start",
        Frame::Steer { .. } => "Steer",
        Frame::Update { .. } => "Update",
        Frame::Take { .. } => "Take",
        Frame::Carry { .. } => "Carry",
        Frame::End { .. } => "End",
        Frame::Follow { .. } => "Follow",
        Frame::Replies(_) => "Replies",
        Frame::Run { .. } => "Run",
        Frame::Ran { .. } => "Ran",
        Frame::Taken { .. } => "Taken",
        Frame::Unrun { .. } => "Unrun",
        Frame::Lend { .. } => "Lend",
        Frame::Lent { .. } => "Lent",
        Frame::Unlend { .. } => "Unlend",
        Frame::Started { .. } => "Started",
        Frame::HandedOver => "HandedOver",
        Frame::Carries { .. } => "Carries",
        Frame::Hands(_) => "Hands",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_is_named_as_its_line_says_it() {
        // Proves the tally names each kind as the line's own tag, so what
        // health says reads against a captured line.
        let frames = [
            Frame::HandedOver,
            Frame::Ended {
                session: "a".to_owned(),
            },
            Frame::Taken { ask: 1 },
        ];
        for frame in frames {
            let line = serde_json::to_value(&frame).expect("a frame writes");
            let tag = match &line {
                serde_json::Value::String(tag) => tag.clone(),
                serde_json::Value::Object(fields) => fields.keys().next().expect("a tag").clone(),
                other => panic!("a frame is a tag or an object: {other}"),
            };
            assert_eq!(kind(&frame), tag, "{line}");
        }
    }

    #[test]
    fn a_tally_counts_each_kinds_frames_and_bytes_and_their_whole() {
        // Proves each kind's frames and bytes are counted apart and summed
        // whole.
        let mut tally = Tally::since(5);
        tally.count("Presence", 300);
        tally.count("Presence", 200);
        tally.count("Message", 60_000);
        assert_eq!(
            tally.kinds["Presence"],
            Count {
                frames: 2,
                bytes: 500
            }
        );
        assert_eq!(
            tally.kinds["Message"],
            Count {
                frames: 1,
                bytes: 60_000
            }
        );
        assert_eq!(
            tally.whole(),
            Count {
                frames: 3,
                bytes: 60_500
            }
        );
        assert_eq!(tally.since, 5);
    }
}
