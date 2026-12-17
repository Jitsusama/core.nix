//! Whether a machine's node takes a bulk stream, as the machine
//! declares it. A stand-in the cases that ask it are built over: it
//! reads nothing yet.

use super::Declared;

/// Whether the machine whose own record is `there` takes a bulk
/// stream.
pub fn takes_bulk(there: Option<&Declared>) -> bool {
    let _ = there;
    todo!("nothing reads the word yet")
}
