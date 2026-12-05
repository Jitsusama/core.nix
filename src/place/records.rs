//! What a node records in its own folder for every command on its machine
//! to read: the name the machine goes by and the realm it belongs to.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The name this machine's node goes by: `given`, as its `--machine`
/// says it, else the system's ([`named`]).
pub fn node_machine(given: Option<&str>) -> io::Result<String> {
    named(given, None, &nodename()).map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))
}

/// The name a command on this machine goes by: `given`, as its
/// `--machine` says it, else the one its node recorded in `state`, else
/// the system's ([`named`]). A link the other end starts here is given
/// no `--machine`, so the record is what names it as its node is named.
pub fn machine(given: Option<&str>, state: &Path) -> io::Result<String> {
    let recorded = recorded_machine(state)?;
    named(given, recorded.as_deref(), &nodename())
        .map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))
}

/// The system's name for this machine, its nodename.
fn nodename() -> String {
    rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned()
}

/// The name a machine goes by: `given`, as `--machine` says it, else
/// `recorded`, as its node keeps it, else `system`'s, up to its first
/// dot. Whichever it is must be a mesh name, since the store names files
/// by it; one that isn't is refused with how to name the machine instead,
/// as a guest whose system calls it `(none)` must be.
pub(super) fn named(
    given: Option<&str>,
    recorded: Option<&str>,
    system: &str,
) -> Result<String, String> {
    let mesh_name = |name: &str| crate::store::folders::safe(name).is_ok();
    if let Some(given) = given {
        return if mesh_name(given) {
            Ok(given.to_owned())
        } else {
            Err(format!(
                "--machine {given:?} is not a mesh name: use letters, digits, -, _ and @"
            ))
        };
    }
    if let Some(recorded) = recorded {
        return if mesh_name(recorded) {
            Ok(recorded.to_owned())
        } else {
            Err(format!(
                "this machine's node recorded its name as {recorded:?}, which is not a mesh \
                 name: pass --machine to name it"
            ))
        };
    }
    let short = system.split_once('.').map_or(system, |(short, _)| short);
    if mesh_name(short) {
        Ok(short.to_owned())
    } else {
        Err(format!(
            "this machine's system name, {short:?}, is not a mesh name, and nothing else \
             names it: pass --machine to name it"
        ))
    }
}

/// Where this machine's node, keeping its things in `state`, records the
/// name it goes by.
fn machine_record(state: &Path) -> PathBuf {
    state.join("machine")
}

/// Records in `state` that this machine's node goes by `name`, for every
/// command on the machine to go by it too. It is written whole, beside
/// its place and then moved there, so a command never reads half of it.
pub fn record_machine(state: &Path, name: &str) -> io::Result<()> {
    fs::create_dir_all(state)?;
    let record = machine_record(state);
    let staged = state.join(".machine.staged");
    fs::write(&staged, format!("{name}\n"))?;
    fs::rename(&staged, &record)
}

/// The name this machine's node recorded in `state`, if it has.
pub fn recorded_machine(state: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(machine_record(state)) {
        Ok(held) => Ok(Some(held.trim().to_owned()).filter(|name| !name.is_empty())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Settles that this machine belongs to `realm`, recording it in `state`
/// the first time. A machine has one mesh, so it belongs to one realm: a
/// second realm would carry the first one's messages into it. An empty
/// record names no realm, as a write cut short by a reset left one room's,
/// so it is settled afresh. The record is written aside, synced and
/// renamed into place under a lock, so no cut leaves it empty again and
/// two first settles can't each take a realm of their own. A realm
/// settled already is only read, so a command that changes nothing writes
/// nothing, and one run where the state is closed to writing still reads.
pub fn settle_realm(state: &Path, realm: &str) -> io::Result<()> {
    use std::io::Write as _;

    let marker = state.join("realm");
    if !held_realm(&marker)?.is_empty() {
        return joined_realm(state, realm);
    }
    fs::create_dir_all(state)?;
    // A file of its own, since the rename replaces the record's.
    let settling = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(state.join(".realm.lock"))?;
    settling.lock()?;
    match held_realm(&marker)?.as_str() {
        "" => {
            let staged = state.join(".realm.staged");
            let written = fs::File::create(&staged).and_then(|mut file| {
                file.write_all(format!("{realm}\n").as_bytes())?;
                file.sync_all()
            });
            if let Err(error) = written.and_then(|()| fs::rename(&staged, &marker)) {
                // What was staged is the realm at most; no record stands.
                let _ = fs::remove_file(&staged);
                return Err(error);
            }
            // The record is in place; a folder that won't sync only leaves
            // the rename to the system's own time.
            let _ = fs::File::open(state).and_then(|folder| folder.sync_all());
            Ok(())
        }
        _ => joined_realm(state, realm),
    }
}

/// Checks that this machine belongs to `realm` as its node's start settled
/// it, settling nothing. A link is let in under a key that pins a realm, so
/// where no realm is settled yet, an empty record included, it is refused
/// until the node starts rather than naming the machine's realm itself:
/// as `NotFound`, which a link waits out, where another realm's refusal
/// is `PermissionDenied`.
pub fn joined_realm(state: &Path, realm: &str) -> io::Result<()> {
    let marker = state.join("realm");
    let held = held_realm(&marker)?;
    if held == realm {
        return Ok(());
    }
    let (kind, stands) = if held.is_empty() {
        let unsettled = "has settled no realm yet".to_owned();
        (io::ErrorKind::NotFound, unsettled)
    } else {
        let another = format!("belongs to the {held} realm");
        (io::ErrorKind::PermissionDenied, another)
    };
    Err(io::Error::new(
        kind,
        format!(
            "this machine {stands}, so it can't join {realm}; {} says so",
            marker.display()
        ),
    ))
}

/// The realm `marker` records, empty where it names none.
fn held_realm(marker: &Path) -> io::Result<String> {
    match fs::read_to_string(marker) {
        Ok(held) => Ok(held.trim().to_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error),
    }
}
