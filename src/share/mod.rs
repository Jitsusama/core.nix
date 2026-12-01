//! Shared files: a quest's record and scratch, the same on every machine
//! that shares the quest, so a session on any of them carries it on.
//!
//! What crosses is a quest's record and the folders of its scratch named
//! for sharing ([`tree`]), with each git clone in them carried as its
//! remote, for the other end to clone ([`clones`]).
//! Each file is kept by content, with a [`version::Version`] saying which
//! machines' changes it has seen. A newer version replaces a file whole;
//! two written apart are both kept and said to be ([`settle`]), except where a file's
//! own shape lets the two be merged, as a quest's journey's ([`journey`])
//! and its harness log's ([`log`]) do.

/// Says a line in the log as `eprintln!` would, with each control and
/// format character escaped as [`crate::declared::controls_escaped`] does.
/// Nearly every line of the exchange quotes what the other end sent (a
/// quest id, a file's key, a clone's remote or a path made of them), so
/// those words can't start a line that reads as this node's own or turn
/// the rest. Text already escaped is said as it is. Defined before the
/// modules below, it reaches each of them without a `use`.
macro_rules! said {
    ($($line:tt)*) => {
        eprintln!("{}", $crate::declared::controls_escaped(&format!($($line)*)))
    };
}

pub mod aside;
pub mod clones;
pub mod disk;
pub mod ended;
pub mod exchange;
pub mod forget;
pub mod journey;
pub mod ledger;
pub mod log;
pub mod pieces;
pub mod reached;
pub mod settle;
pub mod tree;
pub mod version;
pub mod watch;

#[cfg(test)]
mod tests {
    /// The code of `source` before its tests.
    fn code(source: &str) -> &str {
        source
            .split("\n#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or(source)
    }

    #[test]
    fn the_exchange_and_its_clones_say_each_line_escaped() {
        for (file, source) in [
            ("exchange.rs", include_str!("exchange.rs")),
            ("clones.rs", include_str!("clones.rs")),
        ] {
            let raw: Vec<&str> = code(source)
                .lines()
                .filter(|line| line.contains("eprintln!"))
                .collect();
            assert!(raw.is_empty(), "{file} says lines raw: {raw:?}");
        }
    }
}
