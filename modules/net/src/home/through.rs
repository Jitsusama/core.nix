//! A typed act asked of net's daemon on its socket, where this process
//! can't reach the devices itself. Every act needs a key net keeps sealed
//! by systemd's credential service, and a lock's the system's bus besides;
//! pi's agent fence keeps both from a session's commands and lets net's
//! socket through, so a fenced session's `home devices Hall heat 21` goes
//! to the daemon as a launcher row's act does (act.rs), and the daemon
//! judges it as it judges a row's: an unlock from a session's command is
//! refused there. What the daemon takes no ask for, a read, a pairing, a
//! lock's code, a TV's apps listed or words it would refuse, is left to
//! the command, which says why it can't, a fence among the reasons.
//!
//! Only a typed command comes here: the daemon runs a row's act through
//! the command in its own process, which reaches the devices itself, so
//! an ask never comes back to the daemon that made it.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

use super::act::ASK;

/// Where the credential service and the system's bus answer.
const CREDENTIALS: &str = "/run/systemd/io.systemd.Credentials";
const BUS: &str = "/run/dbus/system_bus_socket";

/// How long the daemon may take over an act: a TV's wake waits fifteen
/// seconds, and a lock that sleeps between its calls up to a minute and a
/// half before it's reached.
const PATIENCE: Duration = Duration::from_mins(2);

/// The one ask a command makes on its connection.
const ID: u64 = 1;

/// Whether this process reaches the devices itself: the credential
/// service and the system's bus both answer it.
#[must_use]
pub fn reaches_devices() -> bool {
    reaches_at(Path::new(CREDENTIALS), Path::new(BUS))
}

/// Whether both sockets take a connection, which is closed at once.
pub(super) fn reaches_at(credentials: &Path, bus: &Path) -> bool {
    [credentials, bus]
        .iter()
        .all(|socket| UnixStream::connect(socket).is_ok())
}

/// The daemon's ask for `act`, the words typed after a device's name,
/// made of the device `id`; none where the daemon takes no such ask, or
/// the command refuses its words, as an option only an unlock takes.
#[must_use]
pub fn asked(act: &[&str], id: &str) -> Option<Value> {
    let set = |control: &str, to: &str| json!({"ask": ASK, "do": "set", "device": id, "control": control, "to": to});
    let plain = |word: &&str| !word.starts_with('-');
    match act {
        [control @ ("mode" | "heat" | "cool" | "power"), to] if plain(to) => Some(set(control, to)),
        ["wake"] => Some(set("power", "on")),
        ["lock"] => Some(set("bolt", "locked")),
        ["unlock"] | ["unlock", "--yes"] => Some(set("bolt", "unlocked")),
        ["press", key] if plain(key) => {
            Some(json!({"ask": ASK, "do": "press", "device": id, "key": key}))
        }
        ["apps", act @ ("open" | "close"), app @ ..]
            if !app.is_empty() && app.iter().all(plain) =>
        {
            Some(json!({"ask": ASK, "do": act, "device": id, "app": app.join(" ")}))
        }
        _ => None,
    }
}

/// Asks `ask` of the daemon for the device called `name`, the words
/// typed `act`, and says what it answered.
pub fn act(context: &Context, ask: Value, act: &[&str], name: &str) -> Result<(), Failure> {
    let answer = asked_of(&socket()?, &ask)?;
    answered(&answer)?;
    let mut said = json!({"schema": "net.asked/1", "name": name, "done": true});
    said["device"] = ask["device"].clone();
    said["asked"] = ask;
    let line = format!("net's daemon did it: {name} {}", act.join(" "));
    let written = if context.format().is_json() {
        context.answer(&said)
    } else {
        context.say(&line)
    };
    written.map_err(|error| {
        Failure::new(Exit::Failed, "net couldn't write its answer").because(error.to_string())
    })
}

/// The daemon's socket, in the runtime folder.
fn socket() -> Result<PathBuf, Failure> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|runtime| !runtime.is_empty())
        .map(|runtime| PathBuf::from(runtime).join("daemons/net.sock"))
        .ok_or_else(|| Failure::new(Exit::Config, "XDG_RUNTIME_DIR isn't set"))
}

/// Writes `ask` on a connection to `socket` and reads lines until the
/// one answering it.
pub(super) fn asked_of(socket: &Path, ask: &Value) -> Result<Value, Failure> {
    let unreached = |error: std::io::Error| {
        Failure::new(Exit::Unavailable, "net's daemon couldn't be asked")
            .because(format!("{}: {error}", socket.display()))
            .try_this("a fenced session reaches it only where the machine lets net's socket in")
    };
    let mut stream = UnixStream::connect(socket).map_err(unreached)?;
    stream.set_read_timeout(Some(PATIENCE)).map_err(unreached)?;
    let mut line = ask.clone();
    line["id"] = json!(ID);
    writeln!(stream, "{line}").map_err(unreached)?;
    for read in BufReader::new(stream).lines() {
        let said: Value = serde_json::from_str(&read.map_err(unreached)?).map_err(|error| {
            Failure::new(Exit::Failed, "net's daemon answered what isn't JSON")
                .because(error.to_string())
        })?;
        if said["id"] == ID {
            return Ok(said);
        }
    }
    Err(Failure::new(
        Exit::Unavailable,
        "net's daemon hung up before it answered",
    ))
}

/// What the daemon's answer comes to: done, or its refusal as a failure,
/// an unlock it refused a session's command as refused (77), as the
/// command line refuses it.
pub(super) fn answered(answer: &Value) -> Result<(), Failure> {
    if answer["done"] == true {
        return Ok(());
    }
    let error = &answer["error"];
    let said = error["said"]
        .as_str()
        .or_else(|| error["message"].as_str())
        .unwrap_or("net's daemon didn't do it");
    let exit = match error["code"].as_str() {
        Some(who_asked::NOT_THE_PERSONS) => Exit::Refused,
        Some("bad-ask") => Exit::Usage,
        _ => Exit::Failed,
    };
    Err(Failure::new(exit, said.to_owned()).because("net's daemon said so"))
}

#[cfg(test)]
#[path = "through_tests.rs"]
mod tests;
