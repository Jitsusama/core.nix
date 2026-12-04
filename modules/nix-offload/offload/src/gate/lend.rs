//! `nix-offload lend QUEST ID WORKER`: lends the worker mycelium names a
//! builder of its own, on the machine that holds the cloud's keys, as its
//! node starts it for a worker the node's `--lends-for` lists.
//!
//! A worker, such as a cloud machine made for agents, holds no key to the
//! cloud and none to the lending machine's builders, and shouldn't: so it asks the
//! machine that does, as a gate is asked (`borrow.rs`). What it may ask is
//! a fixed grammar ([`Loan`]): a size from the list here, the hours it
//! wants, at most [`LONGEST_HOURS`], and one bare ed25519 key, the only
//! one the builder will take. Every word that reaches the cloud is this
//! machine's own: the builder's name is made here, its machine type and
//! disks are the helper's for the size, and the worker's name and quest go
//! only to a label and the journal.
//!
//! One cap counts this machine's own lent builders and every builder lent
//! to a worker together, `most` in `nix-offload/lending`, and a lend past
//! it is refused, never queued. Each lend is journalled with the worker
//! that asked, its run time and the cap. The builder ends at its run time
//! by the cloud's own clock, and sooner once it says it's been idle a
//! quarter of an hour, which [`holds`] watches from a unit of its own, so
//! the lend outlives the node's start of it (terms agreed 3 December).

use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};
use terminal_kit::{Exit, Failure};

use super::answer::{Refusal, UNREACHED, locked, owned, unlinked};
use super::folder::GateFolder;
use super::{LARGEST_REQUEST, LENDS, NOT_NOW, REFUSED, REQUEST, RESULT};

/// The most hours a builder is lent for, as the helper takes it.
pub const LONGEST_HOURS: u64 = 12;
/// How long a lent builder may say it's idle before it's given back.
const IDLE: u64 = 15 * 60;
/// How often its holder asks how long it's been idle.
const ASKING: Duration = Duration::from_mins(1);
/// How many asks in a row may go unanswered before it's given back.
const UNANSWERED: u32 = 15;
/// How long a lend's record counts with no holder of it running: longer
/// than borrow waits for its result, 40 minutes, which outlasts the
/// helper's tries in every zone and its quarter-hour wait for the builder
/// to say it's ready, so a lend still being made is never taken for one
/// that's gone, its key deleted and the cap counted short.
const MAKING: Duration = Duration::from_mins(45);
/// How long `lend` waits for the worker's request to cross.
const CROSSING: Duration = Duration::from_mins(2);
/// Where root's lines name this machine's own lent builders, one a line.
const LENT_HERE: &str = "/run/nix-offload-lines/lent";
/// What a call asked wrongly is told to type.
const HELP: &str = "nix-offload lend --help";

/// A builder's size, from the helper's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// Eight jobs.
    Small,
    /// Sixteen jobs.
    Large,
}

impl Size {
    /// As the request and the helper say it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Large => "large",
        }
    }

    /// The size `word` names, if it's one.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        [Self::Small, Self::Large]
            .into_iter()
            .find(|size| size.word() == word)
    }
}

/// What a worker asks a lend for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loan {
    /// The builder's size.
    pub size: Size,
    /// How many hours it's wanted for, from 1 to [`LONGEST_HOURS`].
    pub hours: u64,
    /// The one key the builder takes, `ssh-ed25519 KEY`, with no options.
    pub key: String,
    /// The session that asked, when it has an address.
    pub session: Option<String>,
}

/// Whether `key` is one bare ed25519 public key, `ssh-ed25519 KEY` and
/// nothing else: no options, no comment and no second key, so the helper's
/// line for it can't say more than the node does.
#[must_use]
pub fn plain_key(key: &str) -> bool {
    let Some(body) = key.strip_prefix("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI") else {
        return false;
    };
    body.len() == 43
        && body
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/')
}

/// Whether `worker` is a name mycelium pins a link to: a lowercase letter,
/// then up to 62 lowercase letters, digits and dashes, as the helper's
/// label takes it.
#[must_use]
pub fn plain_worker(worker: &str) -> bool {
    let mut bytes = worker.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && worker.len() <= 63
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

impl Loan {
    /// As `borrow` writes it.
    #[must_use]
    pub fn json(&self) -> String {
        let mut fields = Map::new();
        fields.insert("size".to_owned(), Value::from(self.size.word()));
        fields.insert("hours".to_owned(), Value::from(self.hours));
        fields.insert("key".to_owned(), Value::from(self.key.clone()));
        if let Some(session) = &self.session {
            fields.insert("session".to_owned(), Value::from(session.clone()));
        }
        Value::Object(fields).to_string()
    }

    /// The loan `text` asks, or why it isn't one: every field of the
    /// grammar, plain, and no other.
    ///
    /// # Errors
    ///
    /// When it isn't a JSON object of exactly these fields, or a field
    /// isn't plain.
    pub fn parse(text: &str) -> Result<Self, String> {
        let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(text) else {
            return Err("the request isn't a JSON object".to_owned());
        };
        let known = ["size", "hours", "key", "session"];
        if let Some(other) = fields.keys().find(|key| !known.contains(&key.as_str())) {
            return Err(format!(
                "the request says {other}, which a lend doesn't take"
            ));
        }
        let size = fields
            .get("size")
            .and_then(Value::as_str)
            .and_then(Size::named)
            .ok_or("the request's size isn't small or large")?;
        let hours = fields
            .get("hours")
            .and_then(Value::as_u64)
            .filter(|hours| (1..=LONGEST_HOURS).contains(hours))
            .ok_or_else(|| format!("the request's hours aren't from 1 to {LONGEST_HOURS}"))?;
        let key = fields
            .get("key")
            .and_then(Value::as_str)
            .filter(|key| plain_key(key))
            .ok_or("the request's key isn't one bare ssh-ed25519 key")?;
        let session = match fields.get("session") {
            None => None,
            Some(Value::String(session)) if super::plain_session(session) => Some(session.clone()),
            Some(_) => return Err("the request's session isn't a mesh address".to_owned()),
        };
        Ok(Self {
            size,
            hours,
            key: key.to_owned(),
            session,
        })
    }
}

/// A builder lent, as `result.json` holds it and `borrow` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lent {
    /// The builder's name in the cloud.
    pub builder: String,
    /// Its address, on the network the worker is on.
    pub address: String,
    /// Its host key, `ssh-ed25519 KEY`.
    pub host_key: String,
    /// How many builds it takes at once.
    pub jobs: u32,
    /// When the cloud ends it, in seconds since the epoch.
    pub until: u64,
}

/// What a lend came to: a builder, or why none, with the code it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// A builder was lent.
    Lent(Lent),
    /// None was, for this reason, ending with this code.
    Refused(u8, String),
}

impl Outcome {
    /// As `result.json` holds it, for the lend `id`.
    #[must_use]
    pub fn json(&self, id: &str) -> String {
        match self {
            Self::Lent(lent) => serde_json::json!({
                "id": id,
                "exit": 0,
                "builder": lent.builder,
                "address": lent.address,
                "host_key": lent.host_key,
                "jobs": lent.jobs,
                "until": lent.until,
            }),
            Self::Refused(exit, why) => serde_json::json!({ "id": id, "exit": exit, "said": why }),
        }
        .to_string()
    }

    /// What `text` says the lend `id` came to, or nothing when it isn't
    /// that lend's result.
    #[must_use]
    pub fn parse(text: &str, id: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        if value.get("id")?.as_str()? != id {
            return None;
        }
        let exit = u8::try_from(value.get("exit")?.as_u64()?).ok()?;
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
        if exit != 0 {
            return Some(Self::Refused(exit, text("said")?));
        }
        Some(Self::Lent(Lent {
            builder: text("builder")?,
            address: text("address")?,
            host_key: text("host_key")?,
            jobs: u32::try_from(value.get("jobs")?.as_u64()?).ok()?,
            until: value.get("until")?.as_u64()?,
        }))
    }
}

/// How this machine lends, as `nix-offload/lending` in XDG's config says:
/// the helper that makes builders, and the most lent at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lending {
    /// The helper, by its absolute path.
    pub helper: PathBuf,
    /// The most builders lent at once, this machine's own and workers'.
    pub most: usize,
    /// What each builder lent to a worker is named from, a time in
    /// seconds after it, as the helper takes one.
    pub prefix: String,
}

impl Lending {
    /// What `text` says, or nothing when it isn't a lending.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let helper = PathBuf::from(value.get("helper")?.as_str()?);
        let most = usize::try_from(value.get("most")?.as_u64()?).ok()?;
        let prefix = value.get("prefix")?.as_str()?.to_owned();
        let plain = prefix.ends_with('-') && prefix.len() <= 40 && plain_worker(&prefix);
        (helper.is_absolute() && plain).then_some(Self {
            helper,
            most,
            prefix,
        })
    }

    /// As the home module writes it, where it does.
    fn configured() -> Option<Self> {
        Self::parse(&super::configured("lending")?)
    }
}

/// Where a lend keeps its own: under this machine's state, with a record
/// of each builder lent and the key it takes.
struct Places {
    state: PathBuf,
}

impl Places {
    fn of(state: &Path) -> Self {
        Self {
            state: state.join("nix-offload/lends"),
        }
    }

    fn owned(&self) -> Result<(), Refusal> {
        if let Some(parent) = self.state.parent() {
            owned(parent)?;
        }
        owned(&self.state)?;
        owned(&self.state.join("live"))
    }

    fn record(&self, builder: &str) -> PathBuf {
        self.state.join("live").join(builder)
    }

    fn key(&self, builder: &str) -> PathBuf {
        self.state.join("live").join(format!("{builder}.pub"))
    }

    /// Adds `line` to the journal of lends; a journal that can't be
    /// written loses a line, never the lend.
    fn journal(&self, line: &Value) {
        if let Ok(mut file) = unlinked()
            .create(true)
            .append(true)
            .open(self.state.join("journal.jsonl"))
        {
            let _ = writeln!(file, "{line}");
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The unit that holds `builder`'s lend, as [`started_holder`] names it.
fn unit(builder: &str) -> String {
    format!("nix-offload-lend-{builder}")
}

/// Whether `builder`'s holder is running, as systemd says.
fn held(builder: &str) -> bool {
    Command::new("systemctl")
        .args(["--user", "is-active", "--quiet", &unit(builder)])
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// The builders lent to workers now, by their records: a record whose
/// holder isn't running and that's older than [`MAKING`] is a lend that
/// ended without saying so, and goes.
fn live(places: &Places, prefix: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(places.state.join("live")) else {
        return Vec::new();
    };
    let mut builders = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let key = Path::new(&name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pub"));
        if !name.starts_with(prefix) || key {
            continue;
        }
        let young = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .is_ok_and(|made| made.elapsed().is_ok_and(|age| age < MAKING));
        if young || held(&name) {
            builders.push(name);
        } else {
            let _ = fs::remove_file(entry.path());
            let _ = fs::remove_file(places.key(&name));
        }
    }
    builders
}

/// How many of this machine's own builders are lent, a line each in
/// root's lines, `lent` where a test names its own, or `None` when that
/// can't be read. The lines make the file at boot, so one missing is a
/// machine whose own builders can't be counted, and the cap then lends
/// nothing rather than counting them as none.
fn lent_here(lent: &Path) -> Option<usize> {
    // A file that can't be read is None, never zero, so the cap lends nothing.
    fs::read_to_string(lent)
        .ok()
        .map(|text| text.lines().filter(|line| !line.trim().is_empty()).count())
}

/// A record and key for a new builder, made while the lends are locked so
/// the cap counts it, or why not: refused at the cap, never queued.
fn reserved(
    places: &Places,
    lending: &Lending,
    lent: &Path,
    loan: &Loan,
    record: &Value,
) -> Result<(String, usize), Refusal> {
    let _lock = locked(&places.state.join("lock"))
        .map_err(|error| (UNREACHED, format!("the lends' lock: {error}")))?;
    let live = live(places, &lending.prefix);
    let Some(here) = lent_here(lent) else {
        return Err((
            NOT_NOW,
            format!(
                "this machine's own lent builders can't be counted from {}, so none is lent",
                lent.display()
            ),
        ));
    };
    let counted = live.len() + here;
    if counted >= lending.most {
        return Err((
            NOT_NOW,
            format!(
                "{counted} builders are lent, this machine's and workers', and {} is the most",
                lending.most
            ),
        ));
    }
    let mut stamp = now();
    let prefix = &lending.prefix;
    while live.contains(&format!("{prefix}{stamp}")) {
        stamp += 1;
    }
    let builder = format!("{prefix}{stamp}");
    let written = |path: PathBuf, text: String| {
        unlinked()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .and_then(|mut file| file.write_all(text.as_bytes()))
            .map_err(|error| (UNREACHED, format!("{}: {error}", path.display())))
    };
    written(places.key(&builder), format!("{}\n", loan.key))?;
    written(places.record(&builder), record.to_string())?;
    Ok((builder, counted))
}

/// What the helper's `room` said of the builder it made: a `NAME VALUE`
/// line each for its zone, address, host key, jobs and price.
fn made(said: &str, builder: &str, until: u64) -> Option<Lent> {
    let value = |name: &str| {
        said.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
            .map(str::trim)
    };
    let address = value("address")?;
    let plain_address = address.split('.').count() == 4
        && address.split('.').all(|part| {
            !part.is_empty() && part.len() <= 3 && part.bytes().all(|b| b.is_ascii_digit())
        });
    let host_key = value("host-key")?;
    (plain_address && plain_key_of_host(host_key)).then(|| Lent {
        builder: builder.to_owned(),
        address: address.to_owned(),
        host_key: host_key.to_owned(),
        jobs: value("jobs")
            .and_then(|jobs| jobs.parse().ok())
            .unwrap_or(1),
        until,
    })
}

/// Whether `key` is a host key a machines line can carry.
fn plain_key_of_host(key: &str) -> bool {
    key.strip_prefix("ssh-ed25519 ")
        .is_some_and(|body| !body.is_empty() && crate::lines::carried(body).is_some())
}

/// The helper run with `arguments`, what it printed, or why it failed: its
/// own words went to the journal already, on stderr.
fn helper(lending: &Lending, arguments: &[&str]) -> Result<String, Refusal> {
    let output = Command::new(&lending.helper)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| (UNREACHED, format!("the helper couldn't start: {error}")))?;
    let code = output
        .status
        .code()
        .and_then(|code| u8::try_from(code).ok());
    match code {
        Some(0) => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        Some(64) => Err((REFUSED, "the helper refused what it was asked".to_owned())),
        _ => Err((
            UNREACHED,
            format!("the helper ended {}, lending nothing", output.status),
        )),
    }
}

/// The unit that holds `builder` until it's idle or its run time ends,
/// started apart from this run, so the lend outlives the node's start of
/// it; or why not.
fn started_holder(builder: &str, seconds: u64) -> Result<(), Refusal> {
    let program = std::env::current_exe()
        .map_err(|error| (UNREACHED, format!("nix-offload can't find itself: {error}")))?;
    let mut command = Command::new("systemd-run");
    command.args([
        "--user",
        "--quiet",
        "--collect",
        &format!("--unit={}", unit(builder)),
        &format!("--property=RuntimeMaxSec={}", seconds + 600),
    ]);
    for name in ["PATH", "HOME", "XDG_CONFIG_HOME", "XDG_STATE_HOME"] {
        if let Some(value) = std::env::var_os(name) {
            let mut setting = std::ffi::OsString::from(format!("--setenv={name}="));
            setting.push(value);
            command.arg(setting);
        }
    }
    let status = command
        .arg("--")
        .arg(program)
        .args(["holds-lend", builder])
        .stdin(Stdio::null())
        .status()
        .map_err(|error| (UNREACHED, format!("systemd-run couldn't start: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err((
            UNREACHED,
            format!("systemd-run ended {status}, holding nothing"),
        ))
    }
}

/// The builder `loan` asks for, made and held, or why not; whatever was
/// made of it is given back when it can't be held.
fn lent(
    places: &Places,
    lending: &Lending,
    loan: &Loan,
    record: &Value,
) -> Result<(Lent, usize), Refusal> {
    let (builder, counted) = reserved(places, lending, Path::new(LENT_HERE), loan, record)?;
    let seconds = loan.hours * 3600;
    let until = now() + seconds;
    let worker = record["worker"].as_str().unwrap_or_default();
    let key = places.key(&builder).to_string_lossy().into_owned();
    let made = helper(
        lending,
        &[
            "room",
            &builder,
            &seconds.to_string(),
            &key,
            loan.size.word(),
            worker,
        ],
    )
    .and_then(|said| {
        made(&said, &builder, until).ok_or((
            UNREACHED,
            "the helper didn't say where the builder is".to_owned(),
        ))
    })
    .and_then(|made| started_holder(&builder, seconds).map(|()| made));
    if made.is_err() {
        let _ = helper(lending, &["room-down", &builder]);
        let _ = fs::remove_file(places.record(&builder));
        let _ = fs::remove_file(places.key(&builder));
    }
    made.map(|made| (made, counted + 1))
}

/// The lend's folder under `scratches` once its request is there, waited
/// for at most [`CROSSING`].
fn arrived(scratches: &Path, quest: &str, id: &str) -> Option<GateFolder> {
    let since = Instant::now();
    loop {
        if let Ok(folder) = GateFolder::open_within(scratches, quest, LENDS, id)
            && folder.holds(REQUEST)
        {
            return Some(folder);
        }
        if since.elapsed() >= CROSSING {
            return None;
        }
        thread::sleep(Duration::from_secs(2));
    }
}

/// `lend`: a builder for the worker that asked, or why not, left beside
/// its asking.
///
/// # Errors
///
/// When it was asked wrongly, the request isn't there, or no builder was
/// lent, as `result.json` says too.
pub fn lend(arguments: &[String], state: &Path) -> Result<(), Failure> {
    let [quest, id, worker] = arguments else {
        return Err(crate::ended::usage("lend takes a quest, an id and a worker").try_this(HELP));
    };
    if !super::plain_quest(quest) || !super::plain_commit(id) || !plain_worker(worker) {
        return Err(crate::ended::usage(
            "lend takes a quest's id, forty lowercase hex digits and a worker's name",
        )
        .try_this(HELP));
    }
    let Some(scratches) = super::scratches() else {
        return Err(
            Failure::new(Exit::Config, "lend has no request to find").because(super::NO_SCRATCH)
        );
    };
    let Some(folder) = arrived(&scratches, quest, id) else {
        return Err(Failure::new(
            Exit::NotFound,
            format!("lend found no request for {id}, or found a link on the way to it"),
        )
        .because("`nix-offload borrow` on the worker leaves it there and starts this"));
    };
    let places = Places::of(state);
    let outcome = lending(
        &places,
        &folder,
        [quest.as_str(), id.as_str(), worker.as_str()],
    );
    if let Err(error) = folder.write_whole(RESULT, outcome.json(id).as_bytes()) {
        eprintln!("nix-offload: lend couldn't leave its result: {error}");
    }
    match outcome {
        Outcome::Lent(lent) => {
            println!("lent {} at {} to {worker}", lent.builder, lent.address);
            Ok(())
        }
        Outcome::Refused(exit, why) => {
            println!("{why}");
            crate::ended::coded(exit, || format!("no builder was lent to {worker}"))
        }
    }
}

/// What lending to `worker` for `quest`'s lend `id` came to, journalled
/// with all three, so a lend is found by the id its worker holds.
fn lending(places: &Places, folder: &GateFolder, [quest, id, worker]: [&str; 3]) -> Outcome {
    let loan = folder
        .read(REQUEST, LARGEST_REQUEST)
        .and_then(|bytes| Loan::parse(&String::from_utf8_lossy(&bytes)))
        .map_err(|why| (REFUSED, why));
    let lending = Lending::configured().ok_or((
        super::answer::UNTRUSTED,
        "nix-offload/lending names no helper and cap, so this machine lends nothing".to_owned(),
    ));
    let mut line = serde_json::json!({
        "at": now(),
        "quest": quest,
        "id": id,
        "worker": worker,
    });
    let outcome = loan.and_then(|loan| {
        line["session"] = Value::from(loan.session.clone());
        line["size"] = Value::from(loan.size.word());
        line["seconds"] = Value::from(loan.hours * 3600);
        let lending = lending?;
        line["most"] = Value::from(lending.most);
        places.owned()?;
        lent(places, &lending, &loan, &line)
    });
    let outcome = match outcome {
        Ok((lent, counted)) => {
            line["builder"] = Value::from(lent.builder.clone());
            line["counted"] = Value::from(counted);
            line["exit"] = Value::from(0);
            Outcome::Lent(lent)
        }
        Err((exit, why)) => {
            line["exit"] = Value::from(exit);
            line["said"] = Value::from(why.clone());
            Outcome::Refused(exit, why)
        }
    };
    if places.owned().is_ok() {
        places.journal(&line);
    }
    outcome
}

/// What a holder does with what its builder said of how long it's been
/// idle, `said`, at `now`, its lend ending at `until`.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    /// It's still in use: ask again in a minute.
    Wait,
    /// Give it back, for this reason.
    GiveBack(&'static str),
    /// It's gone already.
    Gone,
}

fn next(said: Option<&str>, unanswered: u32, now: u64, until: u64) -> Next {
    if now >= until {
        return Next::GiveBack("its run time ended");
    }
    match said.map(str::trim) {
        Some("gone") => Next::Gone,
        Some(idle) if idle.parse::<u64>().is_ok_and(|idle| idle >= IDLE) => {
            Next::GiveBack("it was idle a quarter of an hour")
        }
        None if unanswered >= UNANSWERED => Next::GiveBack("it didn't say how idle it was"),
        Some(_) | None => Next::Wait,
    }
}

/// `holds-lend BUILDER`: holds a builder `lend` made until it's been idle
/// [`IDLE`], its run time ends, or it's gone, then gives it back and takes
/// its record and key away.
///
/// # Errors
///
/// When it was asked wrongly, or there's no lend of that builder here.
pub fn holds(arguments: &[String], state: &Path) -> Result<(), Failure> {
    let [builder] = arguments else {
        return Err(crate::ended::usage("holds-lend takes a builder's name"));
    };
    if !plain_worker(builder) {
        return Err(crate::ended::usage(
            "holds-lend takes a builder's plain name",
        ));
    }
    let places = Places::of(state);
    // No record readable is no lend of that builder here, said as NotFound below.
    let record = fs::read_to_string(places.record(builder))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let (Some(record), Some(lending)) = (record, Lending::configured()) else {
        return Err(Failure::new(
            Exit::NotFound,
            format!("no lend of {builder} is here"),
        ));
    };
    let until = record["at"].as_u64().unwrap_or(0) + record["seconds"].as_u64().unwrap_or(0);
    let mut unanswered = 0;
    let why = loop {
        let said = helper(&lending, &["room-idle", builder]).ok();
        unanswered = if said.is_some() { 0 } else { unanswered + 1 };
        match next(said.as_deref(), unanswered, now(), until) {
            Next::Wait => thread::sleep(ASKING),
            Next::Gone => break "it was gone",
            Next::GiveBack(why) => {
                if helper(&lending, &["room-down", builder]).is_ok() {
                    break why;
                }
                thread::sleep(ASKING);
            }
        }
    };
    let _ = fs::remove_file(places.record(builder));
    let _ = fs::remove_file(places.key(builder));
    let mut line = record;
    line["at"] = Value::from(now());
    line["builder"] = Value::from(builder.clone());
    line["given_back"] = Value::from(why);
    places.journal(&line);
    println!("gave {builder} back: {why}");
    Ok(())
}

#[cfg(test)]
mod tests;
