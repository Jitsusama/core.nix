//! `nix-offload borrow --quest QUEST [--size small|large] [--hours H]
//! [--session ADDRESS] [--on MACHINE] -- COMMAND...`: borrows a builder
//! through the machine that lends, and runs COMMAND with Nix told of it.
//!
//! It makes a key of its own for this lend alone, in the runtime folder,
//! which no other machine sees; leaves what it asks, the size, the hours
//! and the key's public half, in the quest's scratch
//! `handover/lends/<id>/`; shares the quest and has mycelium start
//! `nix-offload lend` on the machine named, by `--on`, or
//! `nix-offload/gates-on` under XDG's config folder, as `ask` finds it; and
//! waits for `result.json` to come back beside it (`lend.rs`). A session
//! on a lent machine, which is told `MYCELIUM_WORKER_SOCKET` and has no
//! node socket of its own, asks its node there instead, which relays the
//! lend to the machine that made it, already holding the quest; it leaves
//! its request in the scratch that node shares, `PI_QUEST_WORKSPACES`,
//! and is refused at once without one, and with `--on`. With a
//! builder lent, COMMAND runs with `NIX_CONFIG` naming it as a builder,
//! and `NIX_OFFLOAD_BORROWED` as a store to build on directly, for a Nix
//! whose daemon doesn't take this account's builders. The key goes when
//! COMMAND ends, and the builder once it's been idle a quarter of an hour.

use std::env;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write as _};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use terminal_kit::{Exit, Failure};

use super::ask::{Said, configured_machine, failed, failed_by, judged, started_in, starting};
use super::lend::{LONGEST_HOURS, Lent, Loan, Outcome, Size};
use super::{LENDS, REQUEST, RESULT};

/// How long it waits for the lend's result: the helper waits up to a
/// quarter of an hour for a builder to say it's ready, in each of the
/// zones it tries.
const LONGEST: Duration = Duration::from_mins(40);
/// How often it looks for the result.
const LOOKING: Duration = Duration::from_secs(5);
/// How long a worker's node may take to answer a lend it relays: its
/// link waits 90 s for the machine that made it, and a little past that.
const WORKER_ANSWERS_WITHIN: Duration = Duration::from_mins(3);
/// What a lend asked of a worker's node names as its lender: the node
/// knows which machine that is, and asks no other.
const MAKER: &str = "the machine that made this one";
/// What a call asked wrongly is told to type.
const HELP: &str = "nix-offload borrow --help";

/// What `borrow` was told.
#[derive(Debug, PartialEq, Eq)]
struct Asked {
    quest: String,
    size: Size,
    hours: u64,
    session: Option<String>,
    on: Option<String>,
    command: Vec<String>,
}

/// Reads `borrow`'s arguments, or says what's wrong with them.
fn asked(arguments: &[String]) -> Result<Asked, String> {
    let ours = arguments
        .iter()
        .position(|word| word == "--")
        .ok_or("it needs -- and the command to run")?;
    let command = arguments[ours + 1..].to_vec();
    if command.is_empty() {
        return Err("it needs a command after --".to_owned());
    }
    let (mut quest, mut size, mut hours, mut session, mut on) = (None, Size::Small, 2, None, None);
    let mut words = arguments[..ours].iter();
    while let Some(word) = words.next() {
        let given = words
            .next()
            .ok_or_else(|| format!("{word} needs a value"))?;
        match word.as_str() {
            "--quest" if super::plain_quest(given) => quest = Some(given.clone()),
            "--size" => size = Size::named(given).ok_or("--size is small or large")?,
            "--hours" => {
                hours = given
                    .parse()
                    .ok()
                    .filter(|hours| (1..=LONGEST_HOURS).contains(hours))
                    .ok_or_else(|| format!("--hours is from 1 to {LONGEST_HOURS}"))?;
            }
            "--session" if super::plain_session(given) => session = Some(given.clone()),
            "--on" => on = Some(given.clone()),
            other => return Err(format!("it doesn't take {other} {given}")),
        }
    }
    Ok(Asked {
        quest: quest.ok_or("it needs --quest and a hypha's id")?,
        size,
        hours,
        session,
        on,
        command,
    })
}

/// A lend's id: forty lowercase hex digits, from the kernel's randomness.
fn new_id() -> Result<String, String> {
    let mut bytes = [0u8; 20];
    fs::File::open("/dev/urandom")
        .and_then(|mut random| random.read_exact(&mut bytes))
        .map_err(|error| format!("/dev/urandom: {error}"))?;
    Ok(bytes
        .iter()
        .fold(String::with_capacity(40), |mut id, byte| {
            let _ = write!(id, "{byte:02x}");
            id
        }))
}

/// A folder only this account enters, holding this lend's key, taken
/// away whole when it's dropped, so the key outlives no lend.
struct Keys {
    folder: PathBuf,
}

impl Drop for Keys {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl Keys {
    /// A new key pair for lend `id` in the runtime folder, and its public
    /// half, or why not.
    fn made(id: &str) -> Result<(Self, String), String> {
        let runtime = env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|folder| folder.is_absolute())
            .ok_or("XDG_RUNTIME_DIR isn't an absolute folder, so no key can be kept apart")?;
        let folder = runtime.join(format!("nix-offload-borrow-{}", &id[..12]));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
        let keys = Self { folder };
        let made = Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
            .arg(keys.private())
            .stdin(Stdio::null())
            .status()
            .map_err(|error| format!("ssh-keygen couldn't start: {error}"))?;
        if !made.success() {
            return Err(format!("ssh-keygen ended {made}"));
        }
        let public = fs::read_to_string(keys.folder.join("key.pub"))
            .map_err(|error| format!("its public key: {error}"))?;
        let public = public
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ");
        Ok((keys, public))
    }

    fn private(&self) -> PathBuf {
        self.folder.join("key")
    }
}

/// The machines line Nix reads for `lent`, reached with `key`.
fn machines_line(lent: &Lent, key: &Path) -> Option<String> {
    let host = crate::lines::carried(&lent.host_key)?;
    Some(format!(
        "ssh-ng://room@{} x86_64-linux {} {} 1 kvm,nixos-test,big-parallel,benchmark - {host}\n",
        lent.address,
        key.display(),
        lent.jobs
    ))
}

/// The store `lent` is, to build on directly, reached with `key`.
fn store(lent: &Lent, key: &Path) -> Option<String> {
    let host = crate::lines::carried(&lent.host_key)?;
    Some(format!(
        "ssh-ng://room@{}?ssh-key={}&base64-ssh-public-host-key={host}",
        lent.address,
        key.display()
    ))
}

/// The lend's result once it's there, waited for at most [`LONGEST`].
fn waited(folder: &Path, id: &str) -> Option<Outcome> {
    let since = Instant::now();
    loop {
        // A result not there yet is the lend still making its builder, so
        // it's looked for again until LONGEST, which then says none came.
        let outcome = fs::read_to_string(folder.join(RESULT))
            .ok()
            .and_then(|text| Outcome::parse(&text, id));
        if outcome.is_some() || since.elapsed() >= LONGEST {
            return outcome;
        }
        thread::sleep(LOOKING);
    }
}

/// What mycelium is asked to start `lend` on `on` with, for `quest`'s
/// lend `id`, in the lend's folder `folder`: a start naming no folder
/// begins in that machine's home, which the node's fence refuses, as a
/// gate's does (`ask.rs`).
fn lending(quest: &str, on: &str, id: &str, folder: &Path) -> Vec<String> {
    starting(on, folder, &["nix-offload", "lend", quest, id])
}

/// Which way a borrow asks for its lend, and where it leaves its request.
#[derive(Debug, PartialEq, Eq)]
enum Road {
    /// Through this machine's node, of the machine `on`, the request in
    /// this machine's `scratches`, shared with the quest.
    Node { on: String, scratches: PathBuf },
    /// Through the worker's node at `socket`, of the machine that made
    /// this one, the request in `scratches`, the scratch that node shares.
    Worker { socket: PathBuf, scratches: PathBuf },
}

impl Road {
    /// The machine asked to lend, as a message names it.
    fn lender(&self) -> &str {
        match self {
            Self::Node { on, .. } => on,
            Self::Worker { .. } => MAKER,
        }
    }

    /// The folder each quest's scratch is in, on this road.
    fn scratches(&self) -> &Path {
        match self {
            Self::Node { scratches, .. } | Self::Worker { scratches, .. } => scratches,
        }
    }
}

/// What a borrow is told of where it runs, besides its arguments.
struct Told {
    /// `MYCELIUM_WORKER_SOCKET`, which a session on a lent machine is told.
    socket: Option<OsString>,
    /// `PI_QUEST_WORKSPACES`, the scratch that session's node shares.
    workspaces: Option<OsString>,
    /// The machine `nix-offload/gates-on` names.
    configured: Option<String>,
    /// This machine's own scratches, as every other command keeps them.
    scratches: Option<PathBuf>,
}

impl Told {
    /// What this process is told.
    fn here() -> Self {
        Self {
            socket: env::var_os("MYCELIUM_WORKER_SOCKET"),
            workspaces: env::var_os("PI_QUEST_WORKSPACES"),
            configured: configured_machine(),
            scratches: super::scratches(),
        }
    }
}

/// The absolute path `told` names, if it names one.
fn absolute(told: Option<OsString>) -> Option<PathBuf> {
    told.map(PathBuf::from).filter(|path| path.is_absolute())
}

/// The road a borrow asked with `on` takes, as `told` says, or why none.
/// A session told an absolute worker socket has no node socket, so it
/// asks there, of the machine that made this one alone, and needs the
/// scratch its node shares: a request left anywhere else never crosses,
/// and the borrow would wait its whole 40 minutes for nothing. Every
/// other borrow asks the machine `--on` or the configuration names.
fn road(on: Option<String>, told: Told) -> Result<Road, Failure> {
    if let Some(socket) = absolute(told.socket) {
        if let Some(on) = on {
            return Err(crate::ended::usage(format!(
                "--on names {on}, but a session on a lent machine borrows from the machine that \
                 made it alone"
            ))
            .try_this(HELP));
        }
        let Some(scratches) = absolute(told.workspaces) else {
            return Err(failed(
                Exit::Config,
                "borrow has nowhere its node shares to leave its request",
                "PI_QUEST_WORKSPACES names no absolute folder, so the request would never cross",
                "Start the session as its machine's node starts one, which names it.",
            ));
        };
        return Ok(Road::Worker { socket, scratches });
    }
    let Some(on) = on.or(told.configured) else {
        return Err(failed(
            Exit::Config,
            "borrow doesn't know which machine lends",
            "neither --on nor nix-offload/gates-on names one",
            "Name it with --on, or set jitsusama.nix-offload.gatesOn in the machine's home.",
        ));
    };
    let Some(scratches) = told.scratches else {
        return Err(failed(
            Exit::Config,
            "borrow has nowhere to leave its request",
            super::NO_SCRATCH,
            "Set HOME, or XDG_CACHE_HOME, to an absolute folder.",
        ));
    };
    Ok(Road::Node { on, scratches })
}

/// Lend `id` of `quest` asked of the worker's node at `socket`, which
/// relays it to the machine that made this one, exactly as that machine's
/// gate admits it, and answers one line as it does; or why not.
fn asked_of_worker(socket: &Path, quest: &str, id: &str) -> Result<(), Said> {
    let failed = |error: io::Error| Said::Failed(format!("{}: {error}", socket.display()));
    let mut stream = UnixStream::connect(socket).map_err(failed)?;
    stream
        .set_read_timeout(Some(WORKER_ANSWERS_WITHIN))
        .map_err(failed)?;
    let ask = serde_json::json!({"Lend": {"quest": quest, "id": id}});
    writeln!(stream, "{ask}").map_err(failed)?;
    let mut said = String::new();
    BufReader::new(stream)
        .read_line(&mut said)
        .map_err(failed)?;
    eprint!("{said}");
    judged(false, &said, "the worker socket hung up without an answer")
}

/// Whether `quest`'s scratch is already there on a worker's `road`, as
/// its node makes it when the quest is given; or why not. A folder made
/// here instead would be one no node shares, under a stale or mistyped
/// `PI_QUEST_WORKSPACES`, and the borrow would wait its whole 40 minutes
/// on it. A borrow on its own road makes its scratch as every command
/// does.
fn shared(road: &Road, quest: &str) -> Result<(), Failure> {
    let scratch = road.scratches().join(quest);
    if matches!(road, Road::Worker { .. }) && !scratch.is_dir() {
        return Err(failed(
            Exit::Config,
            "borrow has no shared scratch for its hypha",
            &format!(
                "{} isn't there, so its node shares no scratch of {quest} there",
                scratch.display()
            ),
            "Check PI_QUEST_WORKSPACES names the folder the node keeps its hyphae's scratch in.",
        ));
    }
    Ok(())
}

/// The builder `asked` wants, asked for by `road`, or why not, already
/// said.
fn borrowed(asked: &Asked, road: &Road, id: &str, key: String) -> Result<Lent, Failure> {
    shared(road, &asked.quest)?;
    let folder = road.scratches().join(&asked.quest).join(LENDS).join(id);
    let on = road.lender();
    let loan = Loan {
        size: asked.size,
        hours: asked.hours,
        key,
        session: asked.session.clone(),
    };
    fs::create_dir_all(&folder)
        .map_err(|error| error.to_string())
        .and_then(|()| super::write_whole(&folder, REQUEST, loan.json().as_bytes()))
        .map_err(|why| {
            failed(
                Exit::Bug,
                "borrow couldn't leave its request",
                &why,
                "Check the hypha's scratch folder.",
            )
        })?;
    let what = "borrow couldn't ask for a builder";
    match road {
        // Its node relays the lend to the machine that made this one,
        // which gave it the quest, so nothing is shared, and the start
        // names no folder, since that machine's gate refuses one.
        Road::Worker { socket, .. } => {
            asked_of_worker(socket, &asked.quest, id).map_err(|said| {
                failed_by(
                    said,
                    what,
                    "Check `mycelium machines` reaches the machine that made this one.",
                )
            })?;
        }
        Road::Node { .. } => started_in(
            &asked.quest,
            on,
            &folder,
            &lending(&asked.quest, on, id, &folder),
            what,
        )?,
    }
    eprintln!(
        "nix-offload: asked {on} for a {} builder; waiting for it",
        asked.size.word()
    );
    match waited(&folder, id) {
        Some(Outcome::Lent(lent)) => Ok(lent),
        Some(Outcome::Refused(exit, why)) => Err(Failure::new(
            Exit::of(exit).unwrap_or(Exit::Refused),
            format!("{on} lent no builder"),
        )
        .because(why)),
        None => Err(failed(
            Exit::TryAgain,
            "borrow had no builder in time",
            &format!(
                "{on} said nothing within {} s in {}",
                LONGEST.as_secs(),
                folder.display()
            ),
            "Ask again later.",
        )),
    }
}

/// `borrow`: a builder lent through the machine that lends, and the
/// command run with it, ending as the command did.
///
/// # Errors
///
/// When it was asked wrongly, no builder was lent, or the command failed.
pub fn borrow(arguments: &[String]) -> Result<(), Failure> {
    let asked = asked(arguments).map_err(|why| {
        crate::ended::usage(format!("borrow can't read that: {why}")).try_this(HELP)
    })?;
    // The machine that gates is the one that lends: both need the keys a
    // worker hasn't.
    let road = road(asked.on.clone(), Told::here())?;
    let on = road.lender();
    let id =
        new_id().map_err(|why| Failure::new(Exit::Bug, "borrow can't make an id").because(why))?;
    let (keys, public) = Keys::made(&id)
        .map_err(|why| Failure::new(Exit::Bug, "borrow can't make a key").because(why))?;
    let lent = borrowed(&asked, &road, &id, public)?;
    let (Some(line), Some(store)) = (
        machines_line(&lent, &keys.private()),
        store(&lent, &keys.private()),
    ) else {
        return Err(Failure::new(
            Exit::Bug,
            format!("{on} lent {} with a host key Nix can't carry", lent.builder),
        ));
    };
    let machines = keys.folder.join("machines");
    fs::write(&machines, line)
        .map_err(|error| Failure::new(Exit::Bug, format!("{}: {error}", machines.display())))?;
    eprintln!(
        "nix-offload: {} at {} is lent until {}",
        lent.builder, lent.address, lent.until
    );
    let config = format!(
        "{}\nbuilders = @{}\nbuilders-use-substitutes = true\n",
        env::var("NIX_CONFIG").unwrap_or_default(),
        machines.display()
    );
    let status = Command::new(&asked.command[0])
        .args(&asked.command[1..])
        .env("NIX_CONFIG", config)
        .env("NIX_OFFLOAD_BORROWED", store)
        .status()
        .map_err(|error| {
            Failure::new(
                Exit::NotFound,
                format!("{} couldn't start: {error}", asked.command[0]),
            )
        })?;
    drop(keys);
    crate::ended::passed(status.code().unwrap_or(1), || {
        format!("{} failed", asked.command[0])
    })
}

#[cfg(test)]
mod tests;
