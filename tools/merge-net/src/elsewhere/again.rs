//! A pass counted from another machine, made again on this one.
//!
//! A pass made elsewhere is counted where the run built the net's own
//! derivation (`elsewhere.rs`), which says the two machines were asked
//! for the same build and not that they build alike. So one counted
//! pass in ten is built here too, and the first from a machine this
//! one hasn't been held against yet, as after either is made anew: a
//! machine is known by its name and its own id together, so one made
//! anew under its old name is another.
//!
//! The run is made beside the rounds and holds none: its pass was
//! counted when it came back, and stays counted. A run that fails here
//! is made once more. A pass then is said as a pass on a second run,
//! and tests go on being sent. A second failure says the machines
//! build apart: the plan is taken away, kept under another name, so
//! nothing more is sent until its keeper lays it again, and the net's
//! log says the hashes of the three logs.
//!
//! A failure is a run a builder took that ended otherwise than 0. One
//! no builder took, or that never ended, says nothing of the test and
//! is tried again later, three times at most. One that failed only in
//! subtests main lists as quarantined counts as a pass, as it does in
//! a round. A test that fails here under the rounds' load and passes
//! on a quiet machine can still fail twice: the line says the logs, so
//! its reader tells that from machines that build apart.
//!
//! Kept in each run's note, under `elsewhere/`: a line opening `again`
//! for what became of its pass. Kept under `again/`: the count of
//! passes since one was last made again, the machines a pass was made
//! again between, and the logs of two runs that failed. A keeper who
//! makes a machine anew in a way its id doesn't show removes
//! `again/seen`.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use super::{NOTES, PLAN};
use crate::state::short;
use crate::watch::untaken;

/// Of how many counted passes one is made again here: 1OGSE7's ruling
/// of 10 December. Two tests were sent then, so a run in five rounds.
pub const EVERY: u64 = 10;

/// The folder in the net's state folder that keeps the count, the
/// machines held against each other and the logs of runs made again.
const KEPT: &str = "again";

/// The plan's name once the machines are found to build apart.
pub const TAKEN: &str = "elsewhere.differs.json";

/// How many times a run that never ends is started before its pass is
/// left as counted: a builder away for an evening isn't asked each
/// minute of it.
const TRIES: usize = 3;

/// What making a pass again leans on outside its files.
pub struct With<'a> {
    /// This machine, by its name and its own id.
    pub here: &'a str,
    /// Build a check at a commit here, its log kept in a file: its
    /// exit, none where it couldn't be started or didn't end.
    pub run: &'a dyn Fn(&str, &str, &Path) -> Option<i32>,
    /// Whether a check's failed run, by its log, failed only in
    /// subtests main lists as quarantined.
    pub excused: &'a dyn Fn(&str, &Path) -> bool,
    /// Whether the net is leaving, so a run that didn't end was
    /// stopped by it.
    pub leaving: &'a dyn Fn() -> bool,
    /// A file's SHA-256, in hex, none where it can't be read.
    pub hash: &'a dyn Fn(&Path) -> Option<String>,
    /// Say something in the net's log.
    pub say: &'a dyn Fn(&str),
}

/// A pass counted from another machine, as its note keeps it.
struct Pass {
    /// The note's name: the commit, a dash and the check.
    name: String,
    /// The second its run was asked for.
    asked: u64,
    /// The machine it was made on, and that machine's own id.
    machine: String,
    id: String,
    /// Its log's hash.
    log: String,
    /// Why it is made again, where its note says it is owed.
    owed: Option<String>,
    /// How many runs of it here never ended.
    tried: usize,
}

impl Pass {
    fn commit(&self) -> &str {
        self.name.get(..40).unwrap_or(&self.name)
    }

    fn check(&self) -> &str {
        self.name.get(41..).unwrap_or("")
    }

    /// The line `again/seen` keeps once a pass from its machine was
    /// made again on `here`.
    fn pair(&self, here: &str) -> String {
        format!("{here} {} {}", self.machine, self.id)
    }

    /// What a line says of it first.
    fn told(&self) -> String {
        format!(
            "{} at {}, a pass counted from {}",
            self.check(),
            short(self.commit()),
            self.machine
        )
    }
}

/// What a note says of its run, for a look.
enum Note {
    /// No counted pass yet: its run is out still, or never passed there.
    Open,
    /// Nothing more is done with it: counted, made again, or kept by a
    /// build before this one, whose notes name no log.
    Settled,
    /// A counted pass not yet counted here, or owed a run.
    Counted(Pass),
}

/// What the note `name` in `folder` says.
fn note(folder: &Path, name: &str) -> Note {
    // One that doesn't read is looked at again, as a run still out is.
    let Ok(kept) = fs::read_to_string(folder.join(name)) else {
        return Note::Open;
    };
    let of = |key: &str| {
        kept.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
            .map(|value| value.trim().to_owned())
    };
    let named = name.len() > 41 && name.is_char_boundary(40) && name.is_char_boundary(41);
    // The machine's line is the note's last as a run comes back, so one
    // read while it is written on, short of its end, is read again.
    let whole = named && kept.ends_with('\n');
    let Some(machine) = of("machine").filter(|machine| whole && !machine.is_empty()) else {
        return Note::Open;
    };
    let again: Vec<&str> = kept
        .lines()
        .filter_map(|line| line.strip_prefix("again "))
        .collect();
    let owed = again.iter().find_map(|line| line.strip_prefix("owed "));
    let ended = again
        .iter()
        .any(|line| !line.starts_with("owed ") && *line != "tried");
    let (Some(log), false) = (of("log"), ended) else {
        return Note::Settled;
    };
    Note::Counted(Pass {
        name: name.to_owned(),
        asked: of("asked")
            .and_then(|at| at.parse().ok())
            .unwrap_or_default(),
        machine,
        id: of("id").unwrap_or_default(),
        log,
        owed: owed.map(str::to_owned),
        tried: again.iter().filter(|line| **line == "tried").count(),
    })
}

/// Write `line` on at the end of `file`, made where it isn't there.
fn add(file: &Path, line: &str) -> std::io::Result<()> {
    fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .and_then(|mut file| writeln!(file, "{line}"))
}

/// Keep in `pass`'s note what became of it.
fn keep(state: &Path, pass: &Pass, what: &str) {
    // A line not kept leaves the pass to be counted or made once more
    // by the net that follows this one: a run too many, never one too
    // few.
    let _ = add(
        &state.join(NOTES).join(&pass.name),
        &format!("again {what}"),
    );
}

/// The machines a pass was made again between, a line each.
fn seen(state: &Path) -> Vec<String> {
    // No file is no machine held against this one yet.
    let kept = fs::read_to_string(state.join(KEPT).join("seen")).unwrap_or_default();
    kept.lines().map(str::to_owned).collect()
}

/// Keep that a pass was made again between the machines of `pair`, or
/// where they were found to `differ`, that none was: the next pass
/// from that machine is its first again.
fn hold(state: &Path, pair: &str, differ: bool) {
    let mut held = seen(state);
    let stands = held.iter().any(|line| line == pair);
    if stands != differ {
        return;
    }
    held.retain(|line| line != pair);
    if !differ {
        held.push(pair.to_owned());
    }
    let mut lines = held.join("\n");
    if !lines.is_empty() {
        lines.push('\n');
    }
    // Not kept, a machine's next pass is made again once more than it
    // need be, or after two that differed, counted first: a run too
    // many, or one nine passes late.
    let _ = fs::write(state.join(KEPT).join("seen"), lines);
}

/// Count `pass`, and say why it is made again here where it is: the
/// first from its machine against this one, or the tenth since one was
/// made again.
fn due(state: &Path, pass: &Pass, here: &str) -> Option<String> {
    let kept = state.join(KEPT);
    // A folder that can't be made keeps no count and no machine, so
    // every pass reads as a machine's first and is made again.
    let _ = fs::create_dir_all(&kept);
    if !seen(state).contains(&pass.pair(here)) {
        return Some(format!(
            "the first from {} since it or this machine was made",
            pass.machine
        ));
    }
    // No count, or one that doesn't read, is none counted yet.
    let count = fs::read_to_string(kept.join("count"))
        .ok()
        .and_then(|count| count.trim().parse::<u64>().ok())
        .unwrap_or(0)
        + 1;
    let tenth = count >= EVERY;
    // Written beside and moved over, so a disk too full to keep it
    // leaves the count where it stood, and a run is made again later
    // than the tenth, rather than leaving an empty count that starts
    // from nothing at each pass.
    let fresh = kept.join("count.new");
    let _ = fs::write(&fresh, if tenth { 0 } else { count }.to_string())
        .and_then(|()| fs::rename(&fresh, kept.join("count")));
    tenth.then(|| format!("the {EVERY}th counted since one was made again"))
}

/// Take the plan in `state` away, so nothing more is sent: what is
/// said of it.
fn take_away(state: &Path) -> String {
    let plan = state.join(PLAN);
    let gone = |error: &std::io::Error| error.kind() == std::io::ErrorKind::NotFound;
    match fs::rename(&plan, state.join(TAKEN)).or_else(|_| fs::remove_file(&plan)) {
        Ok(()) => format!(
            "{PLAN} is taken away, kept as {TAKEN} where it could be, and no test is sent until \
             its keeper lays it again"
        ),
        Err(error) if gone(&error) => {
            format!("{PLAN} was gone already, so no test is sent until its keeper lays it again")
        }
        Err(error) => format!(
            "{PLAN} COULDN'T BE TAKEN AWAY ({error}), so tests are sent still: its keeper \
             removes it"
        ),
    }
}

/// How a run made here ended, by its exit and its log.
enum Ran {
    /// It ended 0, and whether its log shows anything built for it.
    Passed { built: bool },
    /// It failed only in subtests main lists as quarantined.
    Excused,
    /// A builder took it and it failed, with this exit.
    Failed(i32),
    /// It says nothing of the test: no builder took it, or it couldn't
    /// be started or didn't end.
    Unread,
}

/// What became of a pass made again here.
enum End {
    /// It holds here too: what its note keeps and what is said of it.
    Holds(&'static str, &'static str),
    /// It failed here twice, with these exits.
    Differs(i32, i32),
    /// No run of it here said anything of the test.
    Unread,
}

/// Whether the log of a run that ended 0 shows nix building something
/// for it: where it shows nothing built, what was asked for was in this
/// machine's store already, and no run was made.
fn built(log: &Path) -> bool {
    // A log that doesn't read shows nothing built.
    fs::read(log).is_ok_and(|said| {
        String::from_utf8_lossy(&said)
            .lines()
            .any(|line| line.contains("building '/nix/store/"))
    })
}

/// Build `pass` here, and once more where it fails: what became of it.
fn runs(state: &Path, pass: &Pass, with: &With) -> End {
    let told = pass.told();
    let run = |nth: u8| {
        let log = log_of(state, pass, nth);
        // A run writes on at its log's end, and an earlier try's words
        // aren't this run's; one not there is nothing to remove.
        let _ = fs::remove_file(&log);
        match (with.run)(pass.commit(), pass.check(), &log) {
            None => Ran::Unread,
            exit if untaken(exit) => Ran::Unread,
            Some(0) => Ran::Passed { built: built(&log) },
            Some(_) if (with.excused)(pass.check(), &log) => Ran::Excused,
            Some(exit) => Ran::Failed(exit),
        }
    };
    match run(1) {
        Ran::Passed { built: true } => End::Holds("passed", "passed here too"),
        Ran::Passed { built: false } => End::Holds(
            "passed, built before",
            "ended 0 here with nothing built, so this machine built it before and no run was \
             made",
        ),
        Ran::Excused => End::Holds(
            "passed but for quarantined subtests",
            "failed here only in subtests main lists as quarantined, which counts as a pass",
        ),
        Ran::Unread => End::Unread,
        Ran::Failed(first) => {
            (with.say)(&format!(
                "{told}, failed here with exit {first}; it is made once more before the \
                 machines are said to build apart"
            ));
            match run(2) {
                Ran::Passed { .. } | Ran::Excused => End::Holds(
                    "passed on a second run",
                    "passed here on a second run, so tests go on being sent",
                ),
                Ran::Failed(second) => End::Differs(first, second),
                Ran::Unread => End::Unread,
            }
        }
    }
}

/// Where the log of the `nth` run of `pass` made here is kept.
fn log_of(state: &Path, pass: &Pass, nth: u8) -> std::path::PathBuf {
    state.join(KEPT).join(format!("{}.{nth}.log", pass.name))
}

/// Build `pass` here, as `why` says, and once more where it fails:
/// whether what became of it is settled, which a run that says nothing
/// of the test leaves open until it has been tried three times. The
/// logs of two runs that failed are kept; any other run's is removed,
/// its pass said and nothing left to read it for.
fn make(state: &Path, pass: &Pass, why: &str, with: &With) -> bool {
    let told = pass.told();
    let hash = |nth: u8| (with.hash)(&log_of(state, pass, nth)).unwrap_or_else(|| "unread".into());
    (with.say)(&format!("{told}, is made again here, {why}"));
    let end = runs(state, pass, with);
    if !matches!(end, End::Differs(..)) {
        // One not there was never written.
        let _ = fs::remove_file(log_of(state, pass, 1));
        let _ = fs::remove_file(log_of(state, pass, 2));
    }
    let (what, said) = match end {
        End::Holds(what, said) => {
            hold(state, &pass.pair(with.here), false);
            (what, said.to_owned())
        }
        End::Differs(first, second) => {
            hold(state, &pass.pair(with.here), true);
            (
                "differs",
                format!(
                    "(its log {}) failed here twice, with exits {first} and {second} (logs {} \
                     and {}), so THE MACHINES BUILD APART: {}",
                    pass.log,
                    hash(1),
                    hash(2),
                    take_away(state)
                ),
            )
        }
        // Stopped by the net as it leaves, which is no try: the net
        // that follows makes it again.
        End::Unread if (with.leaving)() => return false,
        End::Unread if pass.tried + 1 >= TRIES => (
            "given up",
            format!("had no run here that ended in {TRIES} tries, and is left as counted"),
        ),
        End::Unread => {
            keep(state, pass, "tried");
            (with.say)(&format!(
                "{told}, had no run here that ended, try {} of {TRIES}; it stays owed",
                pass.tried + 1
            ));
            return false;
        }
    };
    keep(state, pass, what);
    (with.say)(&format!("{told}, {said}"));
    true
}

/// Look once at the notes under `state`: count each pass that came
/// back since the last look, oldest first, and make again here those
/// it falls to. `known` holds the notes nothing more is done with, so
/// a look reads only what is new.
pub fn look(state: &Path, known: &mut BTreeSet<String>, with: &With) {
    let folder = state.join(NOTES);
    // A folder not there holds no note: nothing was ever sent.
    let Ok(notes) = fs::read_dir(&folder) else {
        return;
    };
    let mut passes = Vec::new();
    for name in notes
        .filter_map(Result::ok)
        .filter_map(|note| note.file_name().into_string().ok())
    {
        if known.contains(&name) {
            continue;
        }
        match note(&folder, &name) {
            Note::Open => {}
            Note::Settled => {
                known.insert(name);
            }
            Note::Counted(pass) => passes.push(pass),
        }
    }
    passes.sort_by(|one, other| (one.asked, &one.name).cmp(&(other.asked, &other.name)));
    for pass in passes {
        let why = pass.owed.clone().or_else(|| {
            let why = due(state, &pass, with.here);
            let what = why
                .as_ref()
                .map_or_else(|| "counted".to_owned(), |why| format!("owed {why}"));
            keep(state, &pass, &what);
            why
        });
        if why.is_none_or(|why| make(state, &pass, &why, with)) {
            known.insert(pass.name);
        }
    }
}

#[cfg(test)]
mod tests;
