//! A run or an act asked of the worker socket by a session a
//! worker machine's node holds, which has no node's socket: the one
//! ask, what it writes as it comes, and the input an act is fed
//! after it.

use std::io::{self, BufRead as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::ExitCode;

use mycelium::from_before;
use mycelium::wire::{NO_SUCH_ASK, Ran, Reply, Response};

use super::{DIDNT_RUN, run_said};

/// Asks the worker socket at `worker` the run `asked`, a machine and
/// a command or an act's name, as a machine's session does of the
/// machine beside its own: the node names the quest itself, as it
/// lists the session that asks. It writes
/// what the run writes as it comes and ends as it ended, or with
/// [`DIDNT_RUN`], saying why, where the node asked that machine nothing,
/// the machine ran nothing, or the node hung up before the run ended.
/// A refusal opens with the command's name as `says` it, and a node
/// from before it `took` the ask is said as that.
pub(super) fn run_below(
    worker: &Path,
    asked: &serde_json::Value,
    says: (&str, &str),
) -> io::Result<ExitCode> {
    fed_below(worker, asked, says, None)
}

/// Asks as [`run_below`] does, and feeds what was asked `input`
/// where there is one, an act's alone: in the lines that follow a
/// fed run's ask ([`mycelium::run::fed::sent`]), once the node says
/// it runs, from a thread of its own, so what the act says is read
/// meanwhile. A node that reads no such count in its ask is from
/// before it `took` one, and is said as that alone, the wire's
/// words left out; it is sent none of the input.
pub(super) fn fed_below(
    worker: &Path,
    asked: &serde_json::Value,
    (says, took): (&str, &str),
    input: Option<Vec<u8>>,
) -> io::Result<ExitCode> {
    let ask = serde_json::json!({"Run": asked});
    let mut stream = UnixStream::connect(worker).map_err(|error| {
        let why = format!("no node answers at {}: {error}", worker.display());
        io::Error::new(error.kind(), why)
    })?;
    let mut line = ask.to_string();
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut said = io::BufReader::new(&stream).lines();
    let unread = |error: serde_json::Error| io::Error::new(io::ErrorKind::InvalidData, error);
    let first = (said.next().transpose()?)
        .ok_or_else(|| io::Error::other("the node hung up with no answer"))?;
    match serde_json::from_str::<Reply>(&first).map_err(unread)? {
        Ok(Response::Running { .. }) => {}
        Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Err(why) if why.starts_with(NO_SUCH_ASK) => {
            let unfed = input.is_some() && why.contains("unknown field `fed`");
            let why = (!unfed).then_some(why.as_str());
            tell!("{says}: {}", from_before::told(took, why));
            return Ok(ExitCode::from(DIDNT_RUN));
        }
        Err(why) => {
            tell!("{says}: {why}");
            return Ok(ExitCode::from(DIDNT_RUN));
        }
    }
    if let Some(input) = input {
        let writing = stream.try_clone()?;
        std::thread::spawn(move || {
            // An act that ended before it read its input whole takes
            // no more of it, and what is read says how it ended.
            let _ = mycelium::run::fed::sent(writing, &input);
        });
    }
    loop {
        let ran = (said.next().transpose()?)
            .map(|line| serde_json::from_str::<Ran>(&line).map_err(unread))
            .transpose()?;
        if let Some(code) = run_said(ran)? {
            return Ok(ExitCode::from(code));
        }
    }
}
