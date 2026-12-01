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
    /// The code of `source` but for its tests module, whose lines are
    /// indented, so the first line closing at the margin after its start
    /// closes it.
    fn code(source: &str) -> String {
        let Some((before, tests)) = source.split_once("\n#[cfg(test)]\nmod tests {\n") else {
            return source.to_owned();
        };
        let after = tests.split_once("\n}\n").map_or("", |(_, after)| after);
        format!("{before}\n{after}")
    }

    /// What says a line, or writes to the log, other than through `said!`:
    /// the node's own stderr, or a child's left to write to it.
    const RAW: [&str; 7] = [
        "print!(",
        "println!(",
        "write!(",
        "writeln!(",
        "stderr()",
        "Stdio::inherit",
        "dbg!(",
    ];

    #[test]
    fn the_exchange_and_its_clones_print_only_through_said() {
        for (file, source) in [
            ("exchange.rs", include_str!("exchange.rs")),
            ("clones.rs", include_str!("clones.rs")),
        ] {
            let code = code(source);
            let raw: Vec<&str> = code
                .lines()
                .filter(|line| RAW.iter().any(|printing| line.contains(printing)))
                .collect();
            assert!(
                raw.is_empty(),
                "{file} prints other than through said!: {raw:?}"
            );
            // A child whose stderr is never set writes to the log, so each
            // one started sets it to a pipe or to nothing.
            let started = code.matches("Command::new(").count();
            let set = code.matches(".stderr(Stdio::piped())").count()
                + code.matches(".stderr(Stdio::null())").count();
            assert!(
                started <= set,
                "{file} starts {started} children but keeps {set} from the log"
            );
        }
    }

    #[test]
    fn the_guard_reads_the_code_on_both_sides_of_the_tests() {
        let source = "fn a() {}\n#[cfg(test)]\nmod tests_support {}\n\
                      #[cfg(test)]\nmod tests {\n    fn t() { eprintln!(\"ok\") }\n}\n\
                      fn b() { eprint!(\"raw\") }\n";
        let code = code(source);
        assert!(code.contains("mod tests_support"), "{code}");
        assert!(!code.contains("\"ok\""), "{code}");
        assert!(code.contains("eprint!(\"raw\")"), "{code}");
    }
}
