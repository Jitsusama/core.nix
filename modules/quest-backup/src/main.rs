//! The quest-backup command (src/lib.rs says what it is).

use std::process::ExitCode;

fn main() -> ExitCode {
    quest_backup::cli::main(&mut quest_backup::cli::Live::new())
}
