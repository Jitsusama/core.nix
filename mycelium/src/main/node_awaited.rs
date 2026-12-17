//! How long a process a pinned key started waits on this machine's
//! node, and what says no node serves at a socket yet.

use std::io;

/// How long a dialled link waits for this machine's node to settle its
/// realm, and how often it looks: under the thirty seconds its dialler
/// waits on a hello, which began before SSH connected, so a link that
/// joins in time is heard.
pub(super) const REALM_AWAITED: (std::time::Duration, std::time::Duration) = (
    std::time::Duration::from_secs(20),
    std::time::Duration::from_millis(250),
);
const _: () = assert!(
    REALM_AWAITED.0.as_secs() < mycelium::link::dial::HELLO_WITHIN.as_secs(),
    "a link waits on its node for less time than its dialler waits on a hello"
);

/// Whether `error` says no node serves at a socket yet: none stands
/// there, or what stood there has gone.
pub(super) fn unserved(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}
