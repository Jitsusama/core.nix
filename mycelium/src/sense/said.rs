//! How a receptor with no node socket, as a worker machine's reader
//! is, says how it stands: one line asked of the worker socket its
//! machine's node serves, `{"ReceptorSays": {...}}`, and one answered,
//! `{"Ok": "ReceptorSaid"}` where the node wrote the record into its
//! own receptors' folder, or why it didn't. The reader's own account
//! can't write that folder, so a record written in its own is read by
//! nobody.

use std::io;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::client::{line_within, written_within};

/// The longest answer read: a refusal's words.
const LONGEST_ANSWER: u64 = 64 << 10;

/// Says `says`, the seven fields of how a receptor stands, to the
/// node serving the worker socket at `socket`, waiting `within` to
/// write it and again to read its answer.
///
/// # Errors
///
/// When no node answers there, it answers late, partly or in no JSON,
/// or it refuses the say, in the node's words: a node from before it
/// took a say refuses it as no ask it knows.
pub fn said_on_worker(socket: &Path, says: &Value, within: Duration) -> io::Result<()> {
    let stream = UnixStream::connect(socket).map_err(|error| {
        let nowhere = format!("no node answers at {}: {error}", socket.display());
        io::Error::new(error.kind(), nowhere)
    })?;
    let mut line = serde_json::to_vec(&serde_json::json!({ "ReceptorSays": says }))
        .map_err(io::Error::other)?;
    line.push(b'\n');
    let mut reading = io::BufReader::new(&stream);
    let mut answered = || line_within(&stream, &mut reading, LONGEST_ANSWER, within);
    let answer = match written_within(&stream, &line, within) {
        Ok(()) => answered(),
        // A node that refused the ask unread and hung up left its
        // refusal to read behind the write that broke.
        Err(broke) => match answered() {
            Ok(left) if !left.is_empty() => Ok(left),
            _ => Err(broke),
        },
    }
    .map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "the node at {} didn't answer the say: {error}",
                socket.display()
            ),
        )
    })?;
    let unread = || {
        io::Error::other(format!(
            "the node at {} answered the say in no line of JSON",
            socket.display()
        ))
    };
    if !answer.ends_with(b"\n") {
        return Err(unread());
    }
    let answer: Value = serde_json::from_slice(&answer).map_err(|_| unread())?;
    if answer == serde_json::json!({"Ok": "ReceptorSaid"}) {
        return Ok(());
    }
    let why = answer
        .get("Err")
        .and_then(Value::as_str)
        .map_or_else(|| answer.to_string(), str::to_owned);
    Err(io::Error::other(format!(
        "the node at {} refused the say: {why}",
        socket.display()
    )))
}
