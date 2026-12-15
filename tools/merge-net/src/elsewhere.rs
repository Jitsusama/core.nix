//! A test's run sent to another machine.
//!
//! The net builds each test on the machine it runs on, beside every
//! other test of its round. On 9 December
//! vm-desktop-keeps-pace-in-places took 1865 s in the round at
//! 87913b900ef4 and was its last test to end, where the same evening
//! its subtests passed in 738 s on a machine that ran little else: a
//! test that measures pace was measured under its round's own load,
//! and the round was as long as it.
//!
//! A machine may keep folders through which a run is asked of other
//! machines: a folder holding a `run.sh`, moved whole into an inbox,
//! is run elsewhere; what the run wrote under `out/` is carried back,
//! and then a file named as the folder says how it ended, its first
//! line opening `rc=N`. `elsewhere.json`, in the net's state folder,
//! names those folders, the tests that go through them, each with the
//! seconds it takes on a quiet machine, the machines they are pinned
//! to and how many may be out at once. It is a list the machine's
//! keeper writes, so it grows a test at a time with no change here.
//! Where the file isn't there, nothing is sent.
//!
//! The run evaluates the check at the commit asked, from the flake
//! the net's own builders fetch, builds the derivation it evaluated
//! where that is the net's own, and says beside its log the commit,
//! the check, the machine, the derivation, its exit and its log's
//! hash. Only a pass is counted, and only where each of those is said
//! and agrees: the commit, the check and the derivation with what the
//! net asked and evaluated itself, the machine's name with the one
//! the run was pinned to, the exit with the one written at its end and
//! the hash with the log as carried. A run that failed, says less, or
//! isn't back within twice its quiet time is run here as every test
//! was, and the net's log says so: a test fails, is held flaky or is
//! listed only by runs made on the net's own machine, unless the plan
//! counts a failure where it was made (`second.rs`).
//!
//! Only the first run of a test at a commit is asked of another
//! machine, whether or not it went: a run that confirms a failure
//! made here is made here too, and a net that takes over a round
//! builds here what the net before it sent. After a run that wasn't
//! back in time nothing is sent for an hour, so machines that take
//! nothing cost a round one such wait and not one for each test.
//!
//! A plan may also send every test whose name opens some way, with no
//! machine named for it (`every.rs`), and the round then runs wider
//! than its own count, what is built here held to that count
//! (`gate.rs`).
//!
//! Not sent: a Mac's comparison, and a run of some of a test's
//! subtests alone, which a failure's confirming and a search's steps
//! ask for.
//!
//! A pass is counted on the word that the machines build alike. One
//! counted pass in ten is made again here, behind the rounds, and what
//! follows where it fails here is `again.rs`'s.

pub mod again;
mod every;
pub mod gate;
mod second;
mod told;

pub use second::failed_at;
pub use told::counted;

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use crate::state::short;

/// The file in the net's state folder that says what is sent and how.
pub const PLAN: &str = "elsewhere.json";

/// The folder in the net's state folder that keeps, for a commit and a
/// test, that one run of it went elsewhere, and where it ran: its
/// machine, that machine's own id and its log's hash, which `again.rs`
/// reads.
const NOTES: &str = "elsewhere";

/// The seconds between two looks for a run's end. A run takes ten
/// minutes or more, so five seconds adds nothing a round would notice,
/// and a look is one file asked for.
const LOOKS_EVERY: u64 = 5;

/// The seconds nothing is sent for after a run that wasn't back within
/// its bound. On a day the machines take nothing, each test sent waits
/// out its bound before it is built here; an hour between two tries
/// keeps that to one wait an hour, and a round is forty minutes.
const RESTS: u64 = 3600;

/// The note, among the notes, of when a run last wasn't back in time.
const LATE: &str = "late";

/// The most bytes read of what a run says of itself and of how it
/// ended: each is a few short lines.
const SMALL: u64 = 4096;

/// What `elsewhere.json` says.
#[derive(Debug)]
pub struct Plan {
    /// Lines written at the top of each `run.sh`, each a comment, read
    /// by what takes the folder: the cores a run asks for, and who asks.
    header: Vec<String>,
    /// The comment that pins a run to a machine, `{}` standing for it.
    pin: Option<String>,
    /// The machines runs are pinned to, each in turn.
    machines: Vec<String>,
    /// How many runs may be out at once.
    at_once: usize,
    /// Where a run's folder is made, on the inbox's own filesystem, so
    /// one rename moves it in whole.
    staging: PathBuf,
    /// Where a run's folder is moved to be taken.
    inbox: PathBuf,
    /// Where a file named as the folder says how its run ended.
    ended: PathBuf,
    /// Where a run's `out/` is carried back to, under the folder's name.
    carried: PathBuf,
    /// The tests sent, each with the seconds it takes on a quiet machine.
    tests: BTreeMap<String, u64>,
    /// How the names of tests sent open, each with the quiet seconds of
    /// a test that opens so and has no row in `tests`.
    every: BTreeMap<String, u64>,
    /// The comment lines a second run is laid under, where a failure is
    /// counted on the machine that made it.
    alone: Option<Vec<String>>,
}

impl Plan {
    /// The seconds `check` takes on a quiet machine, where it is sent.
    pub fn quiet(&self, check: &str) -> Option<u64> {
        self.tests
            .get(check)
            .copied()
            .or_else(|| every::quiet(&self.every, check))
    }

    /// How many more tests a round runs at once than its own count: as
    /// many as may be out at once, where every test of a kind is sent,
    /// and none where each test sent is named.
    pub fn wide(&self) -> usize {
        if self.every.is_empty() {
            0
        } else {
            self.at_once
        }
    }
}

/// The plan `text` says, or what is wrong with it.
pub fn plan(text: &str) -> Result<Plan, String> {
    let said: Value =
        serde_json::from_str(text).map_err(|error| format!("it isn't JSON: {error}"))?;
    let folder = |key: &str| {
        said[key]
            .as_str()
            .filter(|path| path.starts_with('/'))
            .map(PathBuf::from)
            .ok_or_else(|| format!("`{key}` names no folder by its whole path"))
    };
    let words = |key: &str| match &said[key] {
        Value::Null => Ok(Vec::new()),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<Vec<String>>>()
            .ok_or_else(|| format!("`{key}` holds something that isn't text")),
        _ => Err(format!("`{key}` isn't a list")),
    };
    let comment = |line: &str| line.starts_with('#') && !line.contains('\n');
    let header = words("header")?;
    if let Some(line) = header.iter().find(|line| !comment(line)) {
        return Err(format!("the header line `{line}` isn't one comment"));
    }
    let pin = match &said["pin"] {
        Value::Null => None,
        Value::String(line) if comment(line) && line.contains("{}") => Some(line.clone()),
        _ => return Err("`pin` isn't one comment holding `{}`".to_owned()),
    };
    let machines = words("machines")?;
    if let Some(machine) = machines.iter().find(|machine| !plain(machine)) {
        return Err(format!("the machine `{machine}` isn't a plain name"));
    }
    if pin.is_none() && !machines.is_empty() {
        return Err("`machines` names machines, where no `pin` pins a run to one".to_owned());
    }
    // A run on one machine of the plan is never taken for a run on
    // another, nor one named twice for two.
    let taken_for = machines.iter().enumerate().find_map(|(at, machine)| {
        machines
            .iter()
            .enumerate()
            .find(|(other, pinned)| *other != at && ran_where(machine, pinned))
            .map(|(_, pinned)| (machine, pinned))
    });
    if let Some((machine, pinned)) = taken_for {
        return Err(format!(
            "a run on the machine `{machine}` would be taken for one pinned to `{pinned}`"
        ));
    }
    let at_once = said["at_once"]
        .as_u64()
        .and_then(|count| usize::try_from(count).ok())
        .filter(|count| *count > 0)
        .ok_or("`at_once` isn't a count of one or more")?;
    let listed = match &said["tests"] {
        Value::Object(listed) => listed.clone(),
        // A plan that sends every test of a kind need name none.
        Value::Null if said["every"].is_object() => serde_json::Map::new(),
        _ => return Err("`tests` isn't a table of tests and their quiet seconds".to_owned()),
    };
    let tests = listed
        .iter()
        .map(|(test, quiet)| {
            quiet
                .as_u64()
                .filter(|seconds| *seconds > 0)
                .map(|seconds| (test.clone(), seconds))
                .ok_or_else(|| format!("`{test}` has no quiet seconds of one or more"))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(Plan {
        header,
        pin,
        machines,
        at_once,
        staging: folder("staging")?,
        inbox: folder("inbox")?,
        ended: folder("ended")?,
        carried: folder("carried")?,
        tests,
        every: every::openings(&said)?,
        alone: every::alone(&said)?,
    })
}

/// The plan kept in the state folder `state`: none where no file is
/// there, which sends nothing, and what is wrong with one that doesn't
/// read.
pub fn plan_in(state: &Path) -> Option<Result<Plan, String>> {
    match fs::read_to_string(state.join(PLAN)) {
        Ok(text) => Some(plan(&text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => Some(Err(error.to_string())),
    }
}

/// Whether the plan kept in the state folder `state` sends `check` to
/// another machine. No plan, and one that doesn't read, send nothing.
/// It asks the plan alone: `send` may still leave a listed test to be
/// built here, as after a run that wasn't back in time.
pub fn sends(state: &Path, check: &str) -> bool {
    matches!(plan_in(state), Some(Ok(plan)) if plan.quiet(check).is_some())
}

/// Whether a run that says it ran on `machine` ran where it was
/// `pinned`: the name is the pinned one whole, or ends with it past a
/// dash, as a machine named for its kind and then its own word is. A
/// name that merely ends in the same letters is another machine's.
fn ran_where(machine: &str, pinned: &str) -> bool {
    machine
        .strip_suffix(pinned)
        .is_some_and(|before| before.is_empty() || before.ends_with('-'))
}

/// Whether `word` is safe written as it stands into a script and a
/// file's name: letters, digits and `. _ / : -` alone, and something.
fn plain(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._/:-".contains(&byte))
}

/// What the net asks a run for.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// The commit, by its whole hash.
    pub commit: &'a str,
    /// The check built there.
    pub check: &'a str,
    /// The derivation the net itself evaluated for it.
    pub drv: &'a str,
    /// The flake a builder fetches the commit from.
    pub flake: &'a str,
    /// The checks' system.
    pub system: &'a str,
}

/// The name of the folder the `sent`th run this net sent, at the second
/// `at`, is laid under: none where it wouldn't be one that is taken,
/// lower-case letters, digits and `. _ -`, eighty at most. No name is
/// laid twice, since one seen before is never started.
pub fn tag(commit: &str, check: &str, at: u64, sent: usize) -> Option<String> {
    let tag = format!("net-{at}-{sent}-{}-{check}", short(commit));
    let fits = tag.len() <= 80
        && tag.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
        });
    fits.then_some(tag)
}

/// The `run.sh` that builds what `asked` names, pinned to `machine`
/// where one is given: none where a word of it isn't plain, or the
/// commit isn't a whole hash. It says what it built in `out/said`, a
/// key and a value a line, and keeps its log in `out/log`. It builds
/// the derivation it evaluated and said, and nothing where that isn't
/// the net's own, so a run the net would refuse costs no build.
pub fn script(plan: &Plan, machine: Option<&str>, asked: &Asked) -> Option<String> {
    let whole =
        asked.commit.len() == 40 && asked.commit.bytes().all(|byte| byte.is_ascii_hexdigit());
    let words = [
        asked.commit,
        asked.check,
        asked.flake,
        asked.system,
        asked.drv,
    ];
    if !whole || !words.into_iter().all(plain) {
        return None;
    }
    let mut lines = vec!["#!/usr/bin/env bash".to_owned()];
    lines.extend(plan.header.iter().cloned());
    if let (Some(pin), Some(machine)) = (&plan.pin, machine) {
        lines.push(pin.replace("{}", machine));
    }
    let attribute = format!("{}#checks.{}.{}", asked.flake, asked.system, asked.check);
    lines.extend([
        "# Laid by merge-net: one check built at one commit, and what was built said.".to_owned(),
        "mkdir -p out".to_owned(),
        ": > out/log".to_owned(),
        r#"said() { printf '%s %s\n' "$1" "$2" >> out/said; }"#.to_owned(),
        format!("said commit '{}'", asked.commit),
        format!("said check '{}'", asked.check),
        r#"said machine "$(hostname)""#.to_owned(),
        // A machine made anew under its old name says another id.
        r#"said id "$(cat /etc/machine-id 2> /dev/null)""#.to_owned(),
        format!("drv=$(nix eval --raw '{attribute}.drvPath' 2>> out/log) || exit 70"),
        r#"said drv "$drv""#.to_owned(),
        format!(r#"[ "$drv" = '{}' ] || exit 71"#, asked.drv),
        r#"nix build --no-link -L "$drv^*" >> out/log 2>&1"#.to_owned(),
        "code=$?".to_owned(),
        r#"said log "$(sha256sum < out/log | cut -d ' ' -f 1)""#.to_owned(),
        r#"said code "$code""#.to_owned(),
        r#"exit "$code""#.to_owned(),
    ]);
    Some(lines.join("\n") + "\n")
}

/// How many runs this net has out now, and how many it has sent.
#[derive(Debug, Default)]
pub struct Counts {
    out: AtomicUsize,
    sent: AtomicUsize,
}

impl Counts {
    /// Counts of nothing sent yet.
    pub const fn new() -> Self {
        Self {
            out: AtomicUsize::new(0),
            sent: AtomicUsize::new(0),
        }
    }
}

/// One run out, until it is dropped.
struct Out<'a>(&'a AtomicUsize);

impl Drop for Out<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// What a send leans on outside its files.
pub struct With<'a> {
    /// Whether nothing needs the run now.
    pub dropped: &'a dyn Fn() -> bool,
    /// Wait this many seconds.
    pub wait: &'a dyn Fn(u64),
    /// A file's SHA-256, in hex, none where it can't be read.
    pub hash: &'a dyn Fn(&Path) -> Option<String>,
    /// Say something in the net's log.
    pub say: &'a dyn Fn(&str),
    /// The second it is now.
    pub now: u64,
    /// This net's runs out and sent.
    pub counts: &'a Counts,
}

/// How a send ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Sent {
    /// The run passed there and is counted.
    Passed,
    /// The run failed there, with this exit, and is counted.
    Failed(i32),
    /// Nothing needs the run now.
    Dropped,
    /// It runs here, and the net's log says why.
    Here,
}

/// The note that one run of `check` at `commit` went elsewhere.
fn note(state: &Path, commit: &str, check: &str) -> PathBuf {
    state.join(NOTES).join(format!("{commit}-{check}"))
}

/// Keep that a run of `check` at `commit` was asked of another machine
/// at the second `now`: whether it is the first there, which alone may
/// go.
fn claimed(state: &Path, commit: &str, check: &str, now: u64) -> bool {
    let note = note(state, commit, check);
    // A folder that can't be made leaves the note unwritten, which reads
    // as a run asked for already: the test then runs here, as it always
    // did.
    let _ = fs::create_dir_all(state.join(NOTES));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(note)
        .and_then(|mut note| writeln!(note, "asked {now}"))
        .is_ok()
}

/// The seconds left, at the second `now`, of the hour nothing is sent
/// for after a run that wasn't back in time: none where none is.
fn resting(state: &Path, now: u64) -> Option<u64> {
    // No note, or one that doesn't read as a second, is no run late.
    let late: u64 = fs::read_to_string(state.join(NOTES).join(LATE))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    let left = (late + RESTS).saturating_sub(now);
    (left > 0).then_some(left)
}

/// The tests with a run at `commit` that passed on another machine
/// and was counted, each with the machine, by the notes kept under
/// `state`.
pub fn ran_at(state: &Path, commit: &str) -> Vec<(String, String)> {
    // A folder not there holds no note: nothing was ever sent.
    let Ok(notes) = fs::read_dir(state.join(NOTES)) else {
        return Vec::new();
    };
    let mut ran: Vec<(String, String)> = notes
        .filter_map(Result::ok)
        .filter_map(|note| {
            let name = note.file_name().into_string().ok()?;
            let check = name.strip_prefix(commit)?.strip_prefix('-')?;
            // A note that doesn't read names no machine, as one whose
            // run never passed there.
            let kept = fs::read_to_string(note.path()).ok()?;
            let machine = kept
                .lines()
                .find_map(|line| line.strip_prefix("machine "))?;
            Some((check.to_owned(), machine.to_owned()))
        })
        .collect();
    ran.sort();
    ran
}

/// What a round's line says of `ran`, its tests with a pass counted
/// from another machine: nothing where there are none.
pub fn said(ran: &[(String, String)]) -> String {
    if ran.is_empty() {
        return String::new();
    }
    let each: Vec<String> = ran
        .iter()
        .map(|(check, machine)| format!("{check} on {machine}"))
        .collect();
    format!(
        "; a pass of these was counted from another machine: {}",
        each.join(", ")
    )
}

/// Make the folder `tag` holding `script` as its `run.sh`, and move it
/// into the inbox whole.
fn lay(plan: &Plan, tag: &str, script: &str) -> Result<(), String> {
    let made = plan.staging.join(tag);
    let failed = |what: &str, error: std::io::Error| format!("{what} {}: {error}", made.display());
    fs::create_dir_all(&plan.staging).map_err(|error| failed("making the folder of", error))?;
    // A folder standing under the name already is someone else's, and
    // its `run.sh` would be theirs: it is refused, not taken over.
    fs::create_dir(&made).map_err(|error| failed("making", error))?;
    fs::write(made.join("run.sh"), script).map_err(|error| failed("writing run.sh in", error))?;
    fs::rename(&made, plan.inbox.join(tag)).map_err(|error| failed("moving in", error))
}

/// Ask that the run `tag` not be started, where nothing has taken it.
fn withdraw(plan: &Plan, tag: &str) {
    let laid = plan.inbox.join(tag);
    if laid.is_dir() {
        // One taken between the look and the write runs on, and what it
        // comes to is left where it's carried: nothing reads it.
        let _ = fs::write(laid.join(".withdraw"), "");
    }
}

/// The few short lines of `file`: why not, where it doesn't read or
/// holds more than a run writes there.
fn small(file: &Path) -> Result<String, String> {
    let failed = |error: io::Error| format!("{} doesn't read: {error}", file.display());
    if fs::metadata(file).map_err(failed)?.len() > SMALL {
        return Err(format!("{} holds more than {SMALL} bytes", file.display()));
    }
    fs::read_to_string(file).map_err(failed)
}

/// Whether the run `tag` has ended: its file is there and its first
/// line is whole, so one seen between its making and its writing is
/// waited on.
fn ended(plan: &Plan, tag: &str) -> bool {
    // A file not there yet, or not read, is a run still out.
    small(&plan.ended.join(tag)).is_ok_and(|text| text.contains('\n'))
}

/// A run counted from another machine.
struct Back {
    /// The machine it was made on, by its name.
    machine: String,
    /// That machine's own id, `-` where it said none that is plain.
    id: String,
    /// Its log's hash.
    log: String,
    /// Its exit: nought, or a failure's where the plan counts one
    /// where it was made.
    exit: i32,
}

/// One run laid for another machine.
struct Laid<'a> {
    /// The folder it was laid under.
    tag: &'a str,
    /// The machine it is pinned to, where the plan pins.
    pinned: Option<&'a str>,
    /// Whether it is the test's second run, after a failure counted
    /// where it was made.
    second: bool,
    /// The seconds it may take.
    bound: u64,
}

/// The run `tag` made, where what came back is counted against
/// `asked` and `pinned`, a pass or, where the plan counts one there, a
/// failure, its log written on to `log` under a line naming the machine
/// and what was carried taken away: else why it isn't counted, what was
/// carried left where it is.
fn taken_back(
    plan: &Plan,
    tag: &str,
    asked: &Asked,
    pinned: Option<&str>,
    log: &Path,
    with: &With,
) -> Result<Back, String> {
    let out = plan.carried.join(tag).join("out");
    let end = small(&plan.ended.join(tag))?;
    let said = small(&out.join("said"))?;
    let carried = out.join("log");
    let hash = (with.hash)(&carried);
    let (machine, exit) = if plan.alone.is_some() {
        let (machine, exit) = told::agreed(&end, &said, hash.as_deref(), asked, pinned)?;
        match (exit != 0).then(|| told::not_the_tests(exit)).flatten() {
            Some(why) => return Err(why),
            None => (machine, exit),
        }
    } else {
        (counted(&end, &said, hash.as_deref(), asked, pinned)?, 0)
    };
    // The log goes from one file to the other and is never held whole:
    // a VM test's log runs to megabytes.
    let mut from =
        fs::File::open(&carried).map_err(|error| format!("its log doesn't read: {error}"))?;
    fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(log)
        .and_then(|mut log| {
            writeln!(log, "merge-net: run on {machine} as {tag}; its log follows")?;
            io::copy(&mut from, &mut log).map(|_| ())
        })
        .map_err(|error| format!("its log couldn't be kept in {}: {error}", log.display()))?;
    // What was carried is kept in `log` now; a folder that stays costs
    // only its room, and the next run's has another name.
    let _ = fs::remove_dir_all(plan.carried.join(tag));
    let id = said
        .lines()
        .find_map(|line| line.strip_prefix("id "))
        .map(str::trim)
        .filter(|id| plain(id))
        .unwrap_or("-");
    Ok(Back {
        machine,
        id: id.to_owned(),
        // Counted, so the log carried has a hash that reads.
        log: hash.unwrap_or_default(),
        exit,
    })
}

/// Wait for the run `laid` to end: the seconds waited, or how the
/// send ended where it didn't end in time or nothing needs it now.
fn awaited(
    plan: &Plan,
    state: &Path,
    laid: &Laid,
    asked: &Asked,
    with: &With,
) -> Result<u64, Sent> {
    let (check, at, tag, bound) = (asked.check, short(asked.commit), laid.tag, laid.bound);
    let mut waited = 0;
    while !ended(plan, tag) {
        if (with.dropped)() {
            withdraw(plan, tag);
            return Err(Sent::Dropped);
        }
        if waited >= bound {
            withdraw(plan, tag);
            if laid.second {
                // It waited for a machine that runs nothing else, which
                // says nothing of whether machines take runs.
                (with.say)(&format!(
                    "{check} at {at}, sent as {tag} for a machine to itself, wasn't back in \
                     {bound} s; it runs here, and other runs are sent as before"
                ));
                return Err(Sent::Here);
            }
            // A note not written leaves the next run sent as this one
            // was, to wait out its own bound.
            let _ = fs::write(
                state.join(NOTES).join(LATE),
                (with.now + waited).to_string(),
            );
            (with.say)(&format!(
                "{check} at {at}, sent as {tag}, wasn't back in {bound} s; it runs here, and \
                 nothing is sent for {RESTS} s"
            ));
            return Err(Sent::Here);
        }
        (with.wait)(LOOKS_EVERY);
        waited += LOOKS_EVERY;
    }
    Ok(waited)
}

/// Count what the run `laid` came to, `waited` seconds after it went:
/// a pass, a failure where the plan counts one where it was made, or a
/// run that is the caller's to make here.
fn came_back(
    (plan, state): (&Plan, &Path),
    laid: &Laid,
    waited: u64,
    asked: &Asked,
    log: &Path,
    with: &With,
) -> Sent {
    let (check, at, tag) = (asked.check, short(asked.commit), laid.tag);
    let back = match taken_back(plan, tag, asked, laid.pinned, log, with) {
        Ok(back) => back,
        Err(why) => {
            (with.say)(&format!(
                "{check} at {at} came back as {tag} and isn't counted, since {why}; it runs here"
            ));
            return Sent::Here;
        }
    };
    let ran_on = &back.machine;
    if back.exit != 0 {
        let first = second::failed_on(state, asked.commit, check);
        if laid.second && first.as_deref() == Some(ran_on.as_str()) {
            (with.say)(&format!(
                "{check} at {at} failed on {ran_on} as {tag}, with exit {}, in {waited} s, the \
                 machine its first failure was made on, so it isn't counted as the second; it \
                 runs here",
                back.exit
            ));
            return Sent::Here;
        }
        second::keep_failure(state, asked.commit, check, ran_on);
        let which = if laid.second {
            "the second of two, which make it red"
        } else {
            "the first of two, and its second run is asked of a machine to itself"
        };
        (with.say)(&format!(
            "{check} at {at} failed on {ran_on} as {tag}, with exit {}, in {waited} s, its \
             derivation the net's own: {which}",
            back.exit
        ));
        return Sent::Failed(back.exit);
    }
    // A note not written on names no machine in the round's line,
    // and its pass is never made again here; the line below still
    // names the machine. The three lines go in one write, the
    // machine's last, so a note read with it whole holds the
    // other two.
    let lines = format!("log {}\nid {}\nmachine {ran_on}\n", back.log, back.id);
    let _ = fs::OpenOptions::new()
        .append(true)
        .open(note(state, asked.commit, check))
        .and_then(|mut note| note.write_all(lines.as_bytes()));
    (with.say)(&format!(
        "{check} at {at} passed on {ran_on} as {tag}, in {waited} s, its derivation the net's \
         own{}",
        if laid.second {
            ", on its second run"
        } else {
            ""
        }
    ));
    Sent::Passed
}

/// Send the run `asked` names to another machine as `plan` says, wait
/// for it twice the `quiet` seconds its test takes, and count a pass
/// that comes back, its log kept in `log`. Whatever keeps it from being
/// counted is said, and the run is then the caller's to make here.
/// Where the plan counts a failure where it was made, a failure that
/// comes back is counted too, and the test's second run goes the same
/// way, asking for a machine to itself (`second.rs`).
pub fn send(plan: &Plan, state: &Path, quiet: u64, asked: &Asked, log: &Path, with: &With) -> Sent {
    let (check, at) = (asked.check, short(asked.commit));
    let here = |why: &str| {
        (with.say)(&format!(
            "{check} at {at} isn't sent to another machine, since {why}; it runs here"
        ));
        Sent::Here
    };
    let sent = with.counts.sent.fetch_add(1, Ordering::Relaxed);
    let machine =
        (!plan.machines.is_empty()).then(|| plan.machines[sent % plan.machines.len()].as_str());
    let second = if claimed(state, asked.commit, check, with.now) {
        false
    } else if plan.alone.is_some() && second::claimed(state, asked.commit, check, with.now) {
        true
    } else {
        return here("a run of it at this commit was asked of one already");
    };
    if let Some(left) = resting(state, with.now) {
        return here(&format!(
            "a run sent wasn't back in time, and nothing is sent for {left} s more"
        ));
    }
    let Some(tag) = tag(asked.commit, check, with.now, sent) else {
        return here("its name makes no folder's name that is taken");
    };
    let Some(script) = script(plan, machine, asked) else {
        return here("a word of what it asks isn't plain");
    };
    let script = match &plan.alone {
        Some(lines) if second => second::under_first(&script, lines),
        _ => script,
    };
    let _out = Out(&with.counts.out);
    if with.counts.out.fetch_add(1, Ordering::Relaxed) >= plan.at_once {
        return here(&format!("{} runs are out already", plan.at_once));
    }
    if let Err(why) = lay(plan, &tag, &script) {
        return here(&why);
    }
    let bound = quiet.saturating_mul(2);
    (with.say)(&format!(
        "{check} at {at} goes to another machine as {tag}{}: back within {bound} s, or it runs \
         here",
        machine.map_or_else(String::new, |machine| format!(", pinned to {machine}"))
    ));
    let laid = Laid {
        tag: &tag,
        pinned: machine,
        second,
        bound,
    };
    match awaited(plan, state, &laid, asked, with) {
        Ok(waited) => came_back((plan, state), &laid, waited, asked, log, with),
        Err(ended) => ended,
    }
}

#[cfg(test)]
mod tests;
