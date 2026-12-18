//! Root's bringing back of what a lent builder built (`nix-offload
//! bring`): a door of root's, a unit for each asking, that copies store
//! paths from a lent builder root vouches for into this machine's store,
//! over root's own link to that builder, whatever they're signed with.
//!
//! `there` builds on a lent builder as the lender's account, and what it
//! built came back through that account's Nix: unchecked while Nix here
//! trusted the account, then checked for a key the builders sign with,
//! which Nix here had to trust. A key a builder holds is read by whatever
//! reads that builder's secrets, so Nix here trusting it let its holder
//! sign anything into this store. Root's build hook already takes what a
//! builder root vouches for built, unchecked, over a link only root
//! holds. This takes what `there` built there the same way, so Nix here
//! trusts no builder's key, and the account none the more.
//!
//! What the asker says is held to what can't widen root's trust:
//!
//! - a lender, by its name, which must be one the machine's settings
//!   name, whose own URI, with root's key, is the store copied from, so
//!   the asker names no store, no user there and no key;
//! - the host key its own store pins, which root's lent file must vouch
//!   for under that lender now (`lines.rs`), so a builder root dropped,
//!   or never knew, brings nothing;
//! - store paths, by their shape, so no word is read as an option, a
//!   flake or a file;
//! - a port of this machine's, for a builder that handed over and is
//!   reached only through its own way (`ways.rs`): ssh is still held to
//!   the host key root vouches for, so whatever listens there, only that
//!   builder gets through.
//!
//! So nothing comes that root's hook couldn't have taken: what a builder
//! root vouches for holds as valid. Where it stops: that is as sound as
//! the builder's own store, here as for every build root sends, so a key
//! the builder's daemon trusts, a cache's among them, still signs into
//! this store through the builder.
//!
//! The copy's own words go on to the asker as they come, each line marked
//! as said, and a line of the door's own ends the answer: `ok`, or why
//! not. The unit ends clean once it has answered, since the asker is the
//! one told, and each asking is one line in root's journal, with the
//! copy's last words where it failed.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use terminal_kit::{Exit, Failure};

use crate::lines::{self, Settings};
use crate::{ended, there};

/// Where root is asked.
pub const SOCKET: &str = "/run/nix-offload-bring.sock";

/// The most one asking may say: its paths are a build's outputs, a few
/// hundred at most of about a hundred bytes each.
const ASKED_AT_MOST: usize = 1024 * 1024;

/// The most paths one asking may name.
const PATHS_AT_MOST: usize = 4096;

/// How long an asker may take to say what it asks.
const HEARD_WITHIN: Duration = Duration::from_secs(5);

/// How long an asker waits for the door to listen again, as the keeper's
/// asker does through a switch (`keep.rs`).
const REACHED_WITHIN: Duration = Duration::from_secs(30);

/// What a line of the copy's own words opens with on its way to the
/// asker, so none reads as the door's answer.
const SAID: &str = "said: ";

/// How the door's answer reads when everything asked for is here.
const BROUGHT: &str = "ok";

/// How often a copy's asker is looked at again for having left, which
/// is how long a copy that ended may be outlived by the thread watching
/// its asker.
const LEFT_ASKED_EACH: Duration = Duration::from_millis(250);

/// How many of the copy's last lines root's journal keeps of one that
/// failed.
const KEPT_LINES: usize = 5;

/// What root is asked to bring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The lender, as its ssh host is named.
    pub lender: String,
    /// Its builder's host key, as a known hosts line has it.
    pub host_key: String,
    /// The store paths to bring.
    pub paths: Vec<String>,
    /// The port of the builder's own way, for one that handed over.
    pub port: Option<u16>,
}

impl Asked {
    /// The one line that asks it, as [`heard`] reads.
    fn written(&self) -> String {
        serde_json::json!({
            "lender": self.lender,
            "hostKey": self.host_key,
            "paths": self.paths,
            "port": self.port,
        })
        .to_string()
    }
}

/// Whether `path` is a store path by its shape: the store, a hash of 32
/// of Nix's own letters and a name of the characters Nix lets one hold,
/// so none is an option, a flake's reference or a file elsewhere.
fn store_path(path: &str) -> bool {
    const HASH: &str = "0123456789abcdfghijklmnpqrsvwxyz";
    let Some(rest) = path.strip_prefix("/nix/store/") else {
        return false;
    };
    let Some((hash, name)) = rest.split_once('-') else {
        return false;
    };
    hash.len() == 32
        && hash.chars().all(|letter| HASH.contains(letter))
        && !name.is_empty()
        && name.len() <= 211
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "+-._?=".contains(letter))
}

/// What `line` asks, checked: a lender's name of a host's characters, a
/// host key, store paths and no more of them than [`PATHS_AT_MOST`], and
/// a port or none.
pub fn heard(line: &str) -> Result<Asked, String> {
    let asked: serde_json::Value =
        serde_json::from_str(line).map_err(|error| format!("not JSON: {error}"))?;
    let text = |name: &str| {
        asked[name]
            .as_str()
            .map(str::to_owned)
            .ok_or(format!("names no {name}"))
    };
    let lender = text("lender")?;
    let named = !lender.is_empty()
        && lender
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-.".contains(letter));
    if !named {
        return Err("names a lender that isn't a host's name".to_owned());
    }
    let paths = asked["paths"]
        .as_array()
        .ok_or("names no paths")?
        .iter()
        .map(|path| match path.as_str() {
            Some(path) if store_path(path) => Ok(path.to_owned()),
            _ => Err(format!("{path} isn't a store path")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if paths.is_empty() {
        return Err("names no paths".to_owned());
    }
    if paths.len() > PATHS_AT_MOST {
        return Err(format!("names more than {PATHS_AT_MOST} paths"));
    }
    let port = match &asked["port"] {
        serde_json::Value::Null => None,
        port => Some(
            port.as_u64()
                .and_then(|port| u16::try_from(port).ok())
                .filter(|port| *port != 0)
                .ok_or("names a port that isn't one")?,
        ),
    };
    Ok(Asked {
        lender,
        host_key: text("hostKey")?,
        paths,
        port,
    })
}

/// The store root copies what was `asked` for from: the URI `settings`
/// name the asked lender's builder by, reached with root's key and held
/// to the asked host key, while `vouched`, root's lent file, names that
/// key under that lender. Why not, otherwise.
pub fn source(settings: &Settings, vouched: &str, asked: &Asked) -> Result<String, String> {
    let lender = &asked.lender;
    let Some(lent) = settings
        .lent
        .iter()
        .find(|lent| lines::lender_of(&lent.uri) == lender)
    else {
        return Err(format!("this machine names no lender {lender}"));
    };
    if !there::names(vouched, lender, &asked.host_key) {
        return Err(format!(
            "root doesn't vouch for a builder of {lender}'s with that host key"
        ));
    }
    // A URI naming either would have Nix read two, and which it heeds is
    // its own to say.
    let (_, query) = lent.uri.split_once('?').unwrap_or((&lent.uri, ""));
    if query
        .split('&')
        .any(|pair| pair.starts_with("ssh-key=") || pair.starts_with("base64-ssh-public-host-key="))
    {
        return Err(format!(
            "the settings' URI for {lender} names a key of its own"
        ));
    }
    let joined = if query.is_empty() && !lent.uri.contains('?') {
        '?'
    } else {
        '&'
    };
    Ok(format!(
        "{}{joined}ssh-key={}&base64-ssh-public-host-key={}",
        lent.uri,
        settings.key,
        lines::base64(asked.host_key.as_bytes())
    ))
}

/// The copy of what was `asked` for from `source`, run by `nix`, taking
/// each path however it's signed, as root may. Through the asked port
/// where one is, ssh's own options, `sshopts`, ahead of it.
fn copying(nix: &str, source: &str, asked: &Asked, sshopts: Option<&str>) -> Command {
    let mut copy = Command::new(nix);
    copy.args(["--extra-experimental-features", "nix-command", "copy"])
        .args(["--no-check-sigs", "--from", source])
        .args(&asked.paths)
        // ssh's files go in TMPDIR, which the unit keeps private.
        .env("TMPDIR", "/tmp")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(port) = asked.port {
        copy.env(
            "NIX_SSHOPTS",
            there::through_port(sshopts, port, &asked.lender),
        );
    }
    copy
}

/// One line `asking` says, within `within` and [`ASKED_AT_MOST`], so a
/// slow or endless asker holds a unit no longer than that.
fn line_within(asking: &mut UnixStream, within: Duration) -> Result<String, String> {
    let deadline = Instant::now() + within;
    let (mut said, mut read) = (Vec::new(), [0; 16 * 1024]);
    loop {
        if let Some(end) = said.iter().position(|byte| *byte == b'\n') {
            said.truncate(end);
            return String::from_utf8(said).map_err(|_| "not text".to_owned());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(format!("said no whole line within {within:?}"));
        }
        asking
            .set_read_timeout(Some(left))
            .map_err(|error| error.to_string())?;
        match asking.read(&mut read) {
            Ok(0) => return Err("left before a whole line".to_owned()),
            Ok(count) => said.extend_from_slice(&read[..count]),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::Interrupted
                        | io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                ) => {}
            Err(error) => return Err(error.to_string()),
        }
        if said.len() > ASKED_AT_MOST {
            return Err("asks too much at once".to_owned());
        }
    }
}

/// Hear one asking out on `asking`, bring what it may, and answer it:
/// the door's last line to the asker, and what root's journal is told.
/// `nix` runs the copy, and `sshopts` are its ssh's own.
fn answered(
    mut asking: UnixStream,
    settings: &Settings,
    nix: &str,
    sshopts: Option<&str>,
) -> (String, String) {
    let refused = |why: String| {
        (
            format!("refused: {why}"),
            format!("refused an asking: {why}"),
        )
    };
    let asked = match line_within(&mut asking, HEARD_WITHIN).and_then(|line| heard(&line)) {
        Ok(asked) => asked,
        Err(why) => return refused(why),
    };
    let file = settings.into.join(lines::LENT);
    let vouched = match fs::read_to_string(&file) {
        Ok(vouched) => vouched,
        Err(error) => return refused(format!("{} can't be read: {error}", file.display())),
    };
    let source = match source(settings, &vouched, &asked) {
        Ok(source) => source,
        Err(why) => return refused(why),
    };
    let about = format!(
        "{} path{} from {}'s builder{}",
        asked.paths.len(),
        if asked.paths.len() == 1 { "" } else { "s" },
        asked.lender,
        asked.port.map_or_else(String::new, |port| format!(
            ", through its way on port {port}"
        )),
    );
    let mut copy = match copying(nix, &source, &asked, sshopts).spawn() {
        Ok(copy) => copy,
        Err(error) => {
            return (
                format!("failed: root couldn't run {nix}: {error}"),
                format!("couldn't run {nix} to bring {about}: {error}"),
            );
        }
    };
    // An asker that leaves ends its copy: nothing waits for it, and a
    // unit left copying would hold root's link for a run that was killed.
    let running = Arc::new(Mutex::new(Some(copy.id())));
    if let Ok(watched) = asking.try_clone() {
        let running = Arc::clone(&running);
        std::thread::spawn(move || {
            loop {
                let gone = left(&watched, LEFT_ASKED_EACH);
                let Ok(running) = running.lock() else {
                    return;
                };
                let Some(copy) = *running else {
                    return;
                };
                if gone {
                    if let Ok(copy) = libc::pid_t::try_from(copy) {
                        // SAFETY: the copy is this process's own child,
                        // not yet waited for while its id is still held
                        // under this lock, so the id is its.
                        unsafe { libc::kill(copy, libc::SIGTERM) };
                    }
                    return;
                }
            }
        });
    }
    let mut last = std::collections::VecDeque::new();
    if let Some(said) = copy.stderr.take() {
        let mut said = BufReader::new(said);
        let mut line = Vec::new();
        while said.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
            let text = String::from_utf8_lossy(&line).trim_end().to_owned();
            // An asker that left is found by the thread above; the copy's
            // words are still read to their end, so it never waits on a
            // full pipe.
            let _ = writeln!(asking, "{SAID}{text}");
            if last.len() == KEPT_LINES {
                last.pop_front();
            }
            last.push_back(text);
            line.clear();
        }
    }
    let ended = copy.wait();
    if let Ok(mut running) = running.lock() {
        *running = None;
    }
    match ended {
        Ok(status) if status.success() => (BROUGHT.to_owned(), format!("brought {about}")),
        Ok(status) => (
            format!("failed: root's copy ended with {status}"),
            format!(
                "couldn't bring {about}: the copy ended with {status}, last saying: {}",
                Vec::from(last).join(" | ")
            ),
        ),
        Err(error) => (
            format!("failed: root couldn't wait for its copy: {error}"),
            format!("couldn't bring {about}: {error}"),
        ),
    }
}

/// Whether the other end of `asking` has left it whole, waited for up to
/// `within`. One that only ended what it says, as an asker piping its
/// line in does, hasn't left: it still reads its answer.
fn left(asking: &UnixStream, within: Duration) -> bool {
    let mut asked = libc::pollfd {
        fd: asking.as_raw_fd(),
        // Nothing to read is waited for, so only a connection hung up or
        // broken wakes this.
        events: 0,
        revents: 0,
    };
    let within = i32::try_from(within.as_millis()).unwrap_or(i32::MAX);
    // SAFETY: one pollfd, alive for the call, for a connection held open.
    let ready = unsafe { libc::poll(&raw mut asked, 1, within) };
    ready > 0 && asked.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

/// `nix-offload bring --config PATH`, as its socket's unit starts it for
/// one asking, the connection its standard input: answers it by the
/// lines' settings in `config`.
pub fn bringing(config: Option<String>) -> Result<(), Failure> {
    let Some(config) = config else {
        return Err(ended::asked_wrongly("bring needs --config", "bring"));
    };
    let settings = fs::read_to_string(&config)
        .map_err(|error| error.to_string())
        .and_then(|text| lines::settings(&text))
        .map_err(|error| {
            Failure::new(Exit::Config, format!("{config} can't be read")).because(error)
        })?;
    let mut asking = io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .map(UnixStream::from)
        .map_err(|error| {
            Failure::new(
                Exit::Failed,
                format!("bring is started on a connection: {error}"),
            )
        })?;
    let sshopts = std::env::var("NIX_SSHOPTS").ok();
    let (answer, noted) = match asking.try_clone() {
        Ok(answering) => answered(answering, &settings, "nix", sshopts.as_deref()),
        Err(error) => (
            format!("failed: {error}"),
            format!("couldn't answer: {error}"),
        ),
    };
    // In plain words, as a door's are: a refusal is the asker's to read,
    // and a line marked an error would read as root's own fault.
    eprintln!("nix-offload: {noted}");
    // An asker that left reads no answer, which is no fault of the unit's.
    let _ = writeln!(asking, "{answer}");
    Ok(())
}

/// The door `there` asks: root's, or the one `NIX_OFFLOAD_BRING` names
/// for a test, while a socket is there; none on a machine without it.
/// Set empty, the variable is ignored. The crate's own tests never ask
/// the machine's door.
pub fn door() -> Option<PathBuf> {
    use std::os::unix::fs::FileTypeExt;
    let door = match std::env::var_os("NIX_OFFLOAD_BRING") {
        Some(door) if !door.is_empty() => PathBuf::from(door),
        _ if cfg!(test) => return None,
        _ => PathBuf::from(SOCKET),
    };
    fs::metadata(&door)
        .is_ok_and(|door| door.file_type().is_socket())
        .then_some(door)
}

/// Ask root, at `door`, to bring what's `asked`, passing the copy's own
/// words on to `said` as they come. Why it didn't come, otherwise.
pub fn ask(door: &Path, asked: &Asked, said: &mut impl Write) -> Result<(), String> {
    let mut root = crate::keep::reach(door, REACHED_WITHIN)
        .map_err(|error| format!("couldn't reach {}: {error}", door.display()))?;
    writeln!(root, "{}", asked.written()).map_err(|error| error.to_string())?;
    let mut answer = None;
    for line in BufReader::new(root).lines() {
        let line = line.map_err(|error| error.to_string())?;
        match line.strip_prefix(SAID) {
            Some(copys) => {
                let _ = writeln!(said, "{copys}");
            }
            None => answer = Some(line),
        }
    }
    match answer.as_deref() {
        Some(BROUGHT) => Ok(()),
        Some(why) => Err(why.to_owned()),
        None => Err("root's door said nothing".to_owned()),
    }
}

#[cfg(test)]
mod tests;
