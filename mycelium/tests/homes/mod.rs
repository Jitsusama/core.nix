//! A home for a test whose processes bind sockets under it: a socket's
//! path is bound whole, so a home far down a long temporary folder
//! leaves none of them bound.

use std::path::Path;

/// The longest path a socket binds at on every system the tests run
/// on: a Mac's is the shorter, 104 bytes with the byte that ends it.
const BINDS_WITHIN: usize = 103;

/// How long a home's own name is, with the slash before it.
const NAMED: usize = 8;

/// A temporary home under which a socket `below` bytes down, counted
/// from the home's own name, still binds: in the temporary folder
/// where that is short enough for it, and in `/tmp` where it isn't.
pub fn short_home(below: usize) -> tempfile::TempDir {
    let fits = |within: &Path| within.as_os_str().len() + NAMED + below <= BINDS_WITHIN;
    let named = std::env::temp_dir();
    let within = if fits(&named) { named } else { "/tmp".into() };
    tempfile::Builder::new()
        .prefix("h")
        .rand_bytes(NAMED - 2)
        .tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}
