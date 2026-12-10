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
//! Kept in each run's note, under `elsewhere/`: a line opening `again`
//! for what became of its pass. Kept under `again/`: the count of
//! passes since one was last made again, the machines held against
//! each other, and the logs of the runs made here. A keeper who makes
//! a machine anew in a way its id doesn't show removes `again/seen`.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use super::{NOTES, PLAN};
use crate::state::short;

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
    let Some(machine) = of("machine").filter(|_| named) else {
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

/// Count `pass`, and say why it is made again here where it is: the
/// first from its machine against this one, or the tenth since one was
/// made again.
fn due(state: &Path, pass: &Pass, here: &str) -> Option<String> {
    let kept = state.join(KEPT);
    // A folder that can't be made keeps no count and no machine, so
    // every pass reads as a machine's first and is made again.
    let _ = fs::create_dir_all(&kept);
    let pair = format!("{here} {} {}", pass.machine, pass.id);
    // No file is no machine held against this one yet.
    let seen = fs::read_to_string(kept.join("seen")).unwrap_or_default();
    if !seen.lines().any(|line| line == pair) {
        // Not kept, the machine's next pass is its first again.
        let _ = add(&kept.join("seen"), &pair);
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
    // Not kept, the count stands where it stood, and a run is made
    // again later than the tenth.
    let _ = fs::write(
        kept.join("count"),
        if tenth { 0 } else { count }.to_string(),
    );
    tenth.then(|| format!("the {EVERY}th counted since one was made again"))
}

/// Take the plan in `state` away, so nothing more is sent: what is
/// said of it.
fn take_away(state: &Path) -> String {
    let plan = state.join(PLAN);
    match fs::rename(&plan, state.join(TAKEN)).or_else(|_| fs::remove_file(&plan)) {
        Ok(()) => format!(
            "{PLAN} is taken away, kept as {TAKEN} where it could be, and no test is sent until \
             its keeper lays it again"
        ),
        Err(error) => format!(
            "{PLAN} COULDN'T BE TAKEN AWAY ({error}), so tests are sent still: its keeper \
             removes it"
        ),
    }
}

/// Build `pass` here, as `why` says, and once more where it fails:
/// whether what became of it is settled, which a run that never ended
/// leaves open until it has been tried three times.
fn make(state: &Path, pass: &Pass, why: &str, with: &With) -> bool {
    let told = pass.told();
    let log = |nth: u8| state.join(KEPT).join(format!("{}.{nth}.log", pass.name));
    let run = |nth: u8| (with.run)(pass.commit(), pass.check(), &log(nth));
    let hash = |nth: u8| (with.hash)(&log(nth)).unwrap_or_else(|| "unread".to_owned());
    (with.say)(&format!("{told}, is made again here, {why}"));
    let exits = match run(1) {
        Some(0) => Some((0, None)),
        Some(first) => {
            (with.say)(&format!(
                "{told}, failed here with exit {first}; it is made once more before the \
                 machines are said to build apart"
            ));
            run(2).map(|second| (first, Some(second)))
        }
        None => None,
    };
    let (what, said) = match exits {
        Some((_, None)) => ("passed", "passed here too".to_owned()),
        Some((_, Some(0))) => (
            "passed on a second run",
            "passed here on a second run, so tests go on being sent".to_owned(),
        ),
        Some((first, Some(second))) => (
            "differs",
            format!(
                "(its log {}) failed here twice, with exits {first} and {second} (logs {} and \
                 {}), so THE MACHINES BUILD APART: {}",
                pass.log,
                hash(1),
                hash(2),
                take_away(state)
            ),
        ),
        None if pass.tried + 1 >= TRIES => (
            "given up",
            format!("had no run here that ended in {TRIES} tries, and is left as counted"),
        ),
        None => {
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
