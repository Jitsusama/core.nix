//! What `mycelium holds self park` and `mycelium holds self freeze`
//! ask of the hold they run in, as its program parks: the mark that
//! keeps the hold however its run ends, and the program frozen where
//! it stands in place of quitting.

use std::io;
use std::path::Path;

use mycelium::hold;

use super::{asked_of_worker, print_line};

/// Has the node mark the hold this command runs in as parked, by
/// asking the worker socket it named: a program writes that mark just
/// before it quits to park, in a folder that on a worker machine is the node's
/// alone, so a session there can't. Where none is named, the mark is
/// written in the file its holder named it ([`hold::say_parked`]).
pub(super) fn park_own() -> io::Result<()> {
    if let Some(worker) = std::env::var_os(hold::start::WORKER_SOCKET_SAID) {
        let ask = serde_json::json!({"ParkOwn": {}});
        return asked_of_worker(Path::new(&worker), &ask);
    }
    // Where no worker socket is named, the folder of holds is this
    // account's own, and the holder named the mark's file to what it
    // holds: the command writes it as the program would.
    if hold::say_parked()? {
        return print_line(&serde_json::json!({"Ok": "Parked"}));
    }
    Err(io::Error::other(
        "this terminal runs in no hold, so there is none to mark parked: holds self park \
         is asked from within the hold it marks",
    ))
}

/// Has the node keep the hold this command runs in, marked parked,
/// with its program frozen where it stands, by asking the worker
/// socket it named. Every process of the hold is stopped, this
/// command among them, so its answer is read and printed once the
/// hold is woken and they run again; a refusal is read at once, and
/// what asked then quits to park as it did before. Only a machine's
/// node has one frozen, so where no socket is named none is.
pub(super) fn freeze_own() -> io::Result<()> {
    let Some(worker) = std::env::var_os(hold::start::WORKER_SOCKET_SAID) else {
        return Err(io::Error::other(
            "no worker socket is named here, and only a machine's node has a parked \
             program frozen, so park instead: quit once holds self park has marked it",
        ));
    };
    asked_of_worker(Path::new(&worker), &serde_json::json!({"FreezeOwn": {}}))
}
