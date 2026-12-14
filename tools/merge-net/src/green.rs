//! The newest head that is green, said in a line of its own.
//!
//! A round's pass is said of the tests it ran. A test that runs long
//! goes on behind its round (`watch/trailing.rs`), so the round's line
//! names a head whose tests have not all ended: on 14 December the
//! round at ddd4b600 passed with tests behind it, its line was read as
//! the head being green and passed on as the commit to cut from, and
//! vm-desktop-looks then failed there twice. The state's `passed` is
//! no such word either: it is the head the next round compares with,
//! which a round that failed sets too.
//!
//! A round runs only the tests its head moved, so what a head is
//! reaches back past its own round. A head is green once
//!
//! - its round passed;
//! - each test handed to run behind that round passed there, on its
//!   first run or its second, or failed where main keeps it out, as a
//!   round's own tests do;
//! - each test still running behind an earlier round, which this
//!   head's round didn't run, has passed there: its result there is
//!   its result here;
//! - no test is broken that this head's round didn't run: one that
//!   failed or stalled twice, in a round, behind one or at main's
//!   newest head, and hasn't passed since, or one a hold stands on.
//!   A stall makes no hold and a failure makes one only once its
//!   search settles, so what broke is kept here as it is heard.
//!
//! The net says a head green then, once, and keeps it in `green.json`
//! with what it still waits on and what is broken. A head that can't
//! become green is said not to be, once, with why. A green never moves
//! back to an older head: a head that goes green lets go of every head
//! before it.
//!
//! What can't be known is left unsaid. A run no builder took goes to
//! the next round's head, and a run still waiting when a later round
//! begins takes that round's head, so the earlier head hears nothing
//! of it and is never said green; nor is a head after it whose round
//! didn't run that test. The newest `KEPT` heads are waited on.
//!
//! A test that broke is forgotten once it passes at that head or a
//! later one, runs in a round that passes there, is kept out by main
//! at such a round's head or is no longer a check there: a pass at an
//! older head, whose run ended late, forgets nothing. A break at
//! main's newest head, which may be past a round's head, counts
//! against that round's head all the same unless its round ran the
//! test: said as not green, it errs toward saying less.
//!
//! What is kept is said, never obeyed: no round, hold or search reads
//! it, so a file that can't be read or written costs a line in the
//! log and no round. One that can't be read is begun again from
//! nothing, which is said.
//!
//! One net writes the file. Two that overlap as one hands over to the
//! other may each write it, and the later write stands.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use crate::state::{State, now, short};

/// How many heads are waited on. A round takes about an hour and no
/// test runs eight rounds behind one.
const KEPT: usize = 8;

/// One read, change and write of `green.json` at a time: a round and
/// each run behind one end on threads of their own.
static WRITING: Mutex<()> = Mutex::new(());

/// How a test handed to run behind a round ended there, where it
/// broke nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    /// It passed, on its first run or its second.
    Passed,
    /// It failed twice where main lists it as quarantined, which fails
    /// no round either.
    KeptOut,
}

/// How a test broke at a head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broke {
    /// It failed twice.
    Failed,
    /// It was stopped twice before it ended.
    Stalled,
}

impl Broke {
    fn word(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Stalled => "stalled",
        }
    }
}

/// A head a round began at.
#[derive(Default)]
struct Wait {
    head: String,
    /// Every test handed to run behind its round.
    behind: Vec<String>,
    /// Those of them with no result at the head yet.
    left: Vec<String>,
    /// Those of them that failed where main keeps them out.
    kept_out: Vec<String>,
    /// The tests its round ran itself that an earlier head handed
    /// behind its own: judged here, whatever they come to there.
    own: Vec<String>,
    /// Whether its round has passed.
    round: bool,
    /// Whether it can no longer become green, which was said.
    dead: bool,
}

impl Wait {
    /// Whether this head judged `test` itself, in its round or behind
    /// it.
    fn ran(&self, test: &str) -> bool {
        self.behind.iter().chain(&self.own).any(|ran| ran == test)
    }
}

/// A test that failed or stalled twice at a head and hasn't passed
/// since.
struct Broken {
    test: String,
    head: String,
    how: String,
}

/// What `green.json` holds.
#[derive(Default)]
struct Kept {
    green: Option<String>,
    /// Oldest first.
    waits: Vec<Wait>,
    broken: Vec<Broken>,
}

/// The words `kept` holds under `key`, where it holds a list of words
/// and nothing else there.
fn words(kept: &Value, key: &str) -> Result<Vec<String>, String> {
    let unread = || format!("`{key}` is no list of words");
    let listed = kept[key].as_array().ok_or_else(unread)?;
    let word = |word: &Value| word.as_str().map(str::to_owned).ok_or_else(unread);
    listed.iter().map(word).collect()
}

fn word(kept: &Value, key: &str) -> Result<String, String> {
    let held = kept[key].as_str().map(str::to_owned);
    held.ok_or_else(|| format!("`{key}` is no word"))
}

fn each<T>(
    kept: &Value,
    key: &str,
    read: impl Fn(&Value) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let listed = kept[key].as_array();
    let listed = listed.ok_or_else(|| format!("`{key}` is no list"))?;
    listed.iter().map(read).collect()
}

impl Kept {
    /// What the file holds: nothing where there is none, and an error
    /// where a part of it reads as anything but what `write` writes,
    /// so no misread part is taken for a head that waits on nothing.
    fn read(state: &State) -> Result<Self, String> {
        let text = match fs::read_to_string(path(state)) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error.to_string()),
        };
        let kept: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
        let green = match &kept["green"] {
            Value::Null => None,
            Value::String(head) => Some(head.clone()),
            _ => return Err("`green` is no commit".to_owned()),
        };
        let waits = each(&kept, "waits", |wait| {
            let flag = |key: &str| {
                wait[key]
                    .as_bool()
                    .ok_or(format!("`{key}` is no yes or no"))
            };
            Ok(Wait {
                head: word(wait, "head")?,
                behind: words(wait, "behind")?,
                left: words(wait, "left")?,
                kept_out: words(wait, "kept_out")?,
                own: words(wait, "own")?,
                round: flag("round")?,
                dead: flag("dead")?,
            })
        })?;
        let broken = each(&kept, "broken", |broken| {
            Ok(Broken {
                test: word(broken, "test")?,
                head: word(broken, "head")?,
                how: word(broken, "how")?,
            })
        })?;
        Ok(Self {
            green,
            waits,
            broken,
        })
    }

    fn write(&self, state: &State) -> Result<(), String> {
        let waits: Vec<Value> = self
            .waits
            .iter()
            .map(|wait| {
                json!({
                    "head": wait.head,
                    "behind": wait.behind,
                    "left": wait.left,
                    "kept_out": wait.kept_out,
                    "own": wait.own,
                    "round": wait.round,
                    "dead": wait.dead,
                })
            })
            .collect();
        let broken: Vec<Value> = self
            .broken
            .iter()
            .map(|broken| json!({ "test": broken.test, "head": broken.head, "how": broken.how }))
            .collect();
        let kept = json!({
            "green": self.green,
            "waits": waits,
            "broken": broken,
            "at": now(),
        });
        let text = serde_json::to_string_pretty(&kept).map_err(|error| error.to_string())?;
        crate::whole::write(&path(state), &(text + "\n"))
    }

    /// Where `head`'s wait is, made as the newest where there is none.
    fn at(&mut self, head: &str) -> usize {
        if let Some(at) = self.waits.iter().position(|wait| wait.head == head) {
            return at;
        }
        self.waits.push(Wait {
            head: head.to_owned(),
            ..Wait::default()
        });
        self.waits.len() - 1
    }

    /// Whether `one` came after `other`, as the heads were first
    /// heard of. A head no longer waited on is older than each that
    /// is; where `other` is such a head nothing tells, and it is
    /// taken to be the older, which forgets nothing.
    fn after(&self, one: &str, other: &str) -> bool {
        let at = |head: &str| self.waits.iter().position(|wait| wait.head == head);
        match (at(one), at(other)) {
            (Some(one), Some(other)) => one > other,
            (None, Some(_)) => false,
            (_, None) => true,
        }
    }

    /// Forget each broken test that `mended` names, by what was heard
    /// at `head`: one that broke at a later head stays broken.
    fn forget(&mut self, head: &str, mended: &dyn Fn(&str) -> bool) {
        let stays = |broken: &Broken| !mended(&broken.test) || self.after(&broken.head, head);
        let stays: Vec<bool> = self.broken.iter().map(stays).collect();
        let mut stays = stays.into_iter();
        self.broken.retain(|_| stays.next().unwrap_or(true));
    }

    /// The tests still running behind rounds before the one at `at`
    /// that its own head didn't judge.
    fn before(&self, at: usize) -> Vec<String> {
        let mut still = Vec::new();
        for test in self.waits[..at].iter().flat_map(|wait| &wait.left) {
            if !self.waits[at].ran(test) && !still.contains(test) {
                still.push(test.clone());
            }
        }
        still
    }

    /// Say the newest head green whose round passed and that waits on
    /// nothing, at its own head or before it, and let go of it and of
    /// every head before it.
    fn settle(&mut self) -> Option<String> {
        let ready = |wait: &Wait| wait.round && !wait.dead && wait.left.is_empty();
        let at = (0..self.waits.len())
            .rev()
            .find(|at| ready(&self.waits[*at]) && self.before(*at).is_empty())?;
        let wait = &self.waits[at];
        // A round begun again at the green head says nothing twice.
        if self.green.as_deref() == Some(wait.head.as_str()) {
            self.waits.drain(..=at);
            return None;
        }
        let passed: Vec<&str> = wait.behind.iter().map(String::as_str).collect();
        let passed: Vec<&str> = passed
            .into_iter()
            .filter(|test| !wait.kept_out.iter().any(|kept| kept == test))
            .collect();
        let mut line = format!("{} is green: its round passed", short(&wait.head));
        if wait.behind.is_empty() {
            line += ", and nothing ran behind it";
        }
        if !passed.is_empty() {
            line += ", and what ran long behind it passed there too: ";
            line += &passed.join(", ");
        }
        if !wait.kept_out.is_empty() {
            line += "; failed there twice, and kept out by main: ";
            line += &wait.kept_out.join(", ");
        }
        self.green = Some(wait.head.clone());
        self.waits.drain(..=at);
        Some(line)
    }

    /// Wait on the newest `KEPT` heads alone. A head let go with a
    /// test still to end there takes with it each later head that
    /// waited on that test, which is said.
    fn trim(&mut self) -> Vec<String> {
        let mut said = Vec::new();
        while self.waits.len() > KEPT {
            let old = self.waits.remove(0);
            for wait in &mut self.waits {
                let lost: Vec<&str> = old.left.iter().map(String::as_str).collect();
                let lost: Vec<&str> = lost.into_iter().filter(|test| !wait.ran(test)).collect();
                if wait.dead || lost.is_empty() {
                    continue;
                }
                wait.dead = true;
                said.push(format!(
                    "{} isn't said green: its round didn't run {}, of which nothing was heard \
                     from behind the round at {}",
                    short(&wait.head),
                    lost.join(", "),
                    short(&old.head)
                ));
            }
        }
        said
    }
}

fn path(state: &State) -> PathBuf {
    state.root.join("green.json")
}

fn writing() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The tests a hold stands on.
fn held(state: &State) -> Vec<String> {
    let holds = state.holds();
    let tests = holds.iter().filter_map(|hold| hold["test"].as_str());
    tests.map(str::to_owned).collect()
}

/// Read what is kept, change it, say the lines the change gives and
/// write it. What can't be read is begun again; what can't be written
/// is said. Neither stops what called this.
fn change(state: &State, change: impl FnOnce(&mut Kept) -> Vec<String>) {
    let _one = writing();
    let mut kept = Kept::read(state).unwrap_or_else(|why| {
        state.say(&format!(
            "green.json can't be read, so what the net kept of its green head is begun again \
             from nothing: {why}"
        ));
        Kept::default()
    });
    let mut said = change(&mut kept);
    said.extend(kept.trim());
    for line in said {
        state.say(&line);
    }
    if let Err(why) = kept.write(state) {
        state.say(&format!(
            "green.json can't be written, so what the net just said of a head is kept \
             nowhere: {why}"
        ));
    }
}

/// A round begins at `head` with `behind` handed to run behind it:
/// they may end before the round does, so they are waited on from
/// here, and the head takes its place after those heard of before
/// it. A round begun again at the head, as after one no builder
/// took a test of, adds what is new to what the head waits on; a
/// test with a result there already keeps it.
pub fn handed(state: &State, head: &str, behind: &[String]) {
    change(state, |kept| {
        let at = kept.at(head);
        let wait = &mut kept.waits[at];
        for test in behind {
            if !wait.behind.contains(test) {
                wait.behind.push(test.clone());
                wait.left.push(test.clone());
            }
        }
        wait.round = false;
        Vec::new()
    });
}

/// `test` broke at `head`: in its round, behind it, or at main's
/// newest head. The head is not green, and neither is a later head
/// whose round passed without running the test.
pub fn broke(state: &State, head: &str, test: &str, how: Broke) {
    change(state, |kept| {
        let at = kept.at(head);
        // A break at a later head is the newer word of the test.
        let newer = |broken: &Broken| broken.test == test && kept.after(&broken.head, head);
        if !kept.broken.iter().any(newer) {
            kept.broken.retain(|broken| broken.test != test);
            kept.broken.push(Broken {
                test: test.to_owned(),
                head: head.to_owned(),
                how: how.word().to_owned(),
            });
        }
        let mut said = Vec::new();
        let wait = &mut kept.waits[at];
        wait.left.retain(|left| left != test);
        if !wait.dead {
            wait.dead = true;
            said.push(format!(
                "{} isn't green: {test} {} there twice",
                short(head),
                how.word()
            ));
        }
        for later in &mut kept.waits[at + 1..] {
            if later.round && !later.dead && !later.ran(test) {
                later.dead = true;
                said.push(format!(
                    "{} isn't green: {test} {} twice at {}, and its round didn't run it",
                    short(&later.head),
                    how.word(),
                    short(head)
                ));
            }
        }
        said
    });
}

/// `test` ended as `came` at `head`, behind its round.
pub fn heard(state: &State, head: &str, test: &str, came: Came) {
    change(state, |kept| {
        kept.forget(head, &|broken| broken == test);
        if let Some(wait) = kept.waits.iter_mut().find(|wait| wait.head == head) {
            wait.left.retain(|left| left != test);
            let listed = wait.kept_out.iter().any(|kept_out| kept_out == test);
            if came == Came::KeptOut && !listed {
                wait.kept_out.push(test.to_owned());
            }
        }
        kept.settle().into_iter().collect()
    });
}

/// The round at `head` passed, having run `ran` itself with `behind`
/// handed to run behind it. `gone` says whether a test is kept out by
/// main at the head or is no check there, and so can't be broken
/// there.
pub fn passed_round(
    state: &State,
    head: &str,
    (behind, ran): (&[String], &[String]),
    gone: &dyn Fn(&str) -> bool,
) {
    let in_round = |test: &str| ran.iter().any(|ran| ran == test);
    change(state, |kept| {
        let at = kept.at(head);
        kept.forget(head, &|broken| in_round(broken) || gone(broken));
        if kept.waits[at].dead {
            return Vec::new();
        }
        let before: Vec<&String> = kept.waits[..at]
            .iter()
            .flat_map(|wait| &wait.behind)
            .collect();
        let own: Vec<String> = ran
            .iter()
            .filter(|ran| before.contains(ran))
            .cloned()
            .collect();
        let wait = &mut kept.waits[at];
        for test in behind {
            if !wait.behind.contains(test) {
                wait.behind.push(test.clone());
                wait.left.push(test.clone());
            }
        }
        wait.own = own;
        wait.round = true;
        let mut unmoved: Vec<String> = Vec::new();
        let unrun = |test: &str| !wait.ran(test) && !in_round(test);
        for broken in kept.broken.iter().filter(|broken| unrun(&broken.test)) {
            let at = short(&broken.head);
            unmoved.push(format!("{} ({} twice at {at})", broken.test, broken.how));
        }
        let broke = |test: &String| kept.broken.iter().any(|broken| &broken.test == test);
        for test in held(state) {
            if unrun(&test) && !broke(&test) {
                unmoved.push(format!("{test} (a hold stands on it)"));
            }
        }
        if !unmoved.is_empty() {
            wait.dead = true;
            return vec![format!(
                "{} isn't green: its round passed without running what is broken and hasn't \
                 passed since: {}",
                short(head),
                unmoved.join(", ")
            )];
        }
        let still = kept.before(at);
        if !still.is_empty() {
            return vec![format!(
                "{} isn't said green before these, which its round didn't run and which run \
                 behind rounds before it, end there: {}",
                short(head),
                still.join(", ")
            )];
        }
        kept.settle().into_iter().collect()
    });
}

/// The round at `head` failed, which the round says of each test.
pub fn failed_round(state: &State, head: &str) {
    change(state, |kept| {
        let at = kept.at(head);
        if kept.waits[at].dead {
            return Vec::new();
        }
        kept.waits[at].dead = true;
        vec![format!("{} isn't green: its round failed", short(head))]
    });
}

/// The newest head kept as green, for `status`.
pub fn newest(state: &State) -> Option<String> {
    let _one = writing();
    match Kept::read(state) {
        Ok(kept) => kept.green,
        Err(why) => {
            state.say(&format!("green.json can't be read: {why}"));
            None
        }
    }
}

#[cfg(test)]
mod tests;
