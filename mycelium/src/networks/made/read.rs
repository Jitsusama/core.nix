//! Reading a node: what its socket is asked for the mycelium, and what
//! is made of its answer. The node's own socket answers for the realm;
//! a worker socket answers a worker's session for this machine, and for
//! the realm only where its node lets that session read it, which is
//! said beside what was read.

use super::{
    BUILDERS_ASKED, Duration, FORMED_ASKED, KEEPING, Mycelium, Path, RECEPTORS_ASKED, Sessions,
    Value, WOVEN_ASKED, asks, io, kept, swarm, woven,
};

/// Reads the mycelium from the node at `socket` in the daemon interface,
/// giving up on any read or write taking longer than `within`. A worker
/// socket speaks it for these kinds to a worker's session its node lets
/// read the realm, and hangs up on one it doesn't.
///
/// # Errors
///
/// When no node answers, or it answers in a way it shouldn't, or holds no
/// teams, as a node too old for them doesn't.
pub fn read(socket: &Path, realm: &str, within: Duration) -> io::Result<Mycelium> {
    let asked = asks();
    let reading = swarm::asking(socket, within, &asked)?;
    // Teams, machines and receptors are few, but sessions are thousands,
    // so each is made its cell as it is read rather than all held first.
    let (mut teams, mut sessions, mut machines) = (Vec::new(), Sessions::default(), Vec::new());
    let (mut receptors, mut builders, mut tied) = (Vec::new(), Vec::new(), Vec::new());
    let answers = kept::answered(reading, WOVEN_ASKED, KEEPING, |id, record| match id {
        1 => teams.push(record),
        2 => sessions.add(&record),
        3 => machines.push(record),
        RECEPTORS_ASKED => receptors.push(record),
        BUILDERS_ASKED => builders.push(record),
        WOVEN_ASKED => tied.extend(woven::read(&record)),
        _ => {
            if let Some(name) = record["name"].as_str() {
                sessions.formed.insert(name.to_owned());
            }
        }
    })?;
    // A node too old to hold receptors, know builders, keep the networks
    // formed or weave its ties refuses their asks, and is read for the
    // rest; its mycelium senses nothing outside, is drawn without
    // builders, shows a tree only while two cells hold it, and holds no
    // network of ties.
    let optional = [RECEPTORS_ASKED, BUILDERS_ASKED, FORMED_ASKED, WOVEN_ASKED];
    if let Some(why) = answers
        .iter()
        .filter(|(id, _)| !optional.contains(*id))
        .find_map(|(_, answer)| answer["error"]["message"].as_str())
    {
        return Err(io::Error::other(format!(
            "the node can't say its networks ({why}); it may need updating"
        )));
    }
    Ok(Mycelium::whole(realm, &teams, sessions, &machines, &receptors, &builders).with_ties(&tied))
}

/// Reads the mycelium of this machine alone through the worker socket
/// at `socket`, as every session the node holds on a worker may, one it
/// refuses the realm included, which can't open the node's own socket: the node's sessions on this machine and
/// the machine itself, with no teams, receptors, builders or ties.
///
/// # Errors
///
/// When no node answers there, or it refuses, as it does a process it
/// holds in no hold.
pub fn read_here(socket: &Path, realm: &str, within: Duration) -> io::Result<Mycelium> {
    read_on_worker(socket, realm, within).map(|(here, _)| here)
}

/// How far the node lets a hold read through its worker socket.
#[derive(Debug, PartialEq, Eq)]
pub enum Reach {
    /// The realm whole, as [`read`] reads it there.
    Realm,
    /// This machine alone, and why, in the node's words; a node from
    /// before it said says nothing.
    Here(Option<String>),
}

/// The most bytes of a worker socket's answer to a read of its cells
/// that are read. It is this reader's bound alone: the node holds what
/// it answers to none, and a machine's cells come to far less.
const CELLS_AT_MOST: u64 = 16 << 20;

/// Why the worker socket at `socket` gave no line to read `within`
/// the time it had, from the `error` its read or its ask ended in,
/// which names neither the node nor the wait.
fn unanswered(socket: &Path, within: Duration, error: &io::Error) -> io::Error {
    let node = socket.display();
    match error.kind() {
        io::ErrorKind::InvalidData => io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "the node at {node} said more than {CELLS_AT_MOST} bytes in one line, so it \
                 was read no further"
            ),
        ),
        kind @ (io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => io::Error::new(
            kind,
            format!("the node at {node} didn't answer within {within:?}"),
        ),
        // The node's socket failing is never this command's output
        // failing, so it keeps no kind that reads as that.
        _ => io::Error::other(format!(
            "the node at {node} wasn't asked or didn't answer: {error}"
        )),
    }
}

/// Reads the mycelium of this machine alone through the worker socket
/// at `socket`, as [`read_here`] does, and how far the node says the
/// hold that asks reads: so one refused the realm is told from one whose
/// read of it failed. The ask is written whole within `within` and the
/// answer read whole within it, however often a little more comes,
/// and one of more than [`CELLS_AT_MOST`] bytes is refused. Reaching
/// the socket is held to no time.
///
/// # Errors
///
/// As [`read_here`], and when the node doesn't answer in time, says
/// too much or hangs up before its answer ends, each told as that.
pub fn read_on_worker(
    socket: &Path,
    realm: &str,
    within: Duration,
) -> io::Result<(Mycelium, Reach)> {
    use crate::client::{line_within, written_within};
    let stream = std::os::unix::net::UnixStream::connect(socket).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("no node answers at {}: {error}", socket.display()),
        )
    })?;
    let mut reading = io::BufReader::new(&stream);
    let line = written_within(&stream, b"{\"Cells\":{}}\n", within)
        .and_then(|()| line_within(&stream, &mut reading, CELLS_AT_MOST, within))
        .map_err(|error| unanswered(socket, within, &error))?;
    // A node that went before its answer ended said nothing whole,
    // which is told apart from one that answered what can't be read.
    if !line.ends_with(b"\n") {
        let how = if line.is_empty() {
            "before it answered"
        } else {
            "part way through its answer"
        };
        let left = format!("the node at {} hung up {how}", socket.display());
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, left));
    }
    let answer: Value = serde_json::from_slice(&line).map_err(io::Error::other)?;
    if let Some(why) = answer["Err"].as_str() {
        return Err(io::Error::other(format!(
            "the node won't say this machine's cells: {why}"
        )));
    }
    let cells = &answer["Ok"]["Cells"];
    // The socket is told by whichever node started this process, so a
    // read asked of another realm would draw that node's cells under a
    // name they aren't of.
    // Either refusal ends with what asks it: the realm it is of, or
    // that no call does and who is told.
    // The realm a socket says is its answerer's word and is said back
    // as the realm to ask under, so one that isn't a realm's name, as this
    // program holds one it is asked by (letters, digits, `-` and `_`,
    // opening with no `-`), is read as none.
    let named = |its: &&str| {
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
        !its.is_empty() && !its.starts_with('-') && its.bytes().all(plain)
    };
    let Some(its) = cells["realm"].as_str().filter(named) else {
        return Err(io::Error::other(format!(
            "the worker socket here names no realm, so it isn't read as {realm}'s. No call reads \
             it from here and it isn't the person's to mend: tell your orchestrator, as a finding"
        )));
    };
    if its != realm {
        return Err(io::Error::other(format!(
            "the worker socket here is of the realm {its}, not {realm}: ask the same again \
             under the realm {its}"
        )));
    }
    let mut sessions = Sessions::default();
    for session in cells["sessions"].as_array().into_iter().flatten() {
        sessions.add(session);
    }
    let machines = cells["machines"].as_array().cloned().unwrap_or_default();
    let reach = if cells["whole"] == true {
        Reach::Realm
    } else {
        Reach::Here(cells["alone"].as_str().map(str::to_owned))
    };
    Ok((
        Mycelium::whole(realm, &[], sessions, &machines, &[], &[]),
        reach,
    ))
}
