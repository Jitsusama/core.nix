//! What a node asks of the account its machine's sessions run as, of
//! an ended quest's scratch: `pi-carry shed`.
//!
//! On a machine whose sessions run as another account than its node,
//! a folder a session made for itself alone is one the node can
//! neither enter nor make writable, and a temporary folder kept apart
//! from the scratches is one it can't see. So once the node's own
//! taking of an ended quest's scratch has ended, the scratch gone,
//! absent or stuck, it asks that account to take what is left, by
//! the quest's id and never a path. The node stays the judge: it
//! asks only of a quest it found ended at both ends of a link, and
//! believes an answer only of its own scratch of that quest.
//!
//! Which machine that is, the process that sweeps judges for itself,
//! by who keeps the machine's folder of scratches: a link another
//! machine dials is a process of its own, started with nothing its
//! node was told, and it sweeps as its node does. The program is
//! `pi-carry`, by name, off that process's own PATH.
//!
//! Asks go one at a time, on a thread of their own, so no link waits
//! on one and many quests ending together start one program at a
//! time. An ask is kept in memory alone, that of the process that
//! swept: a node that starts afresh, or a link that ends, asks of
//! no hypha it stopped sharing before.
//!
//! That account lets no scratch go while a session of its hypha is
//! still held on the machine, and a session may stand long past its
//! hypha's end. So a scratch that stays after its asks, where the
//! link last read such a session here, is kept by name and asked
//! of afresh as the link reads that session gone: by what the
//! machine holds, and by no count of minutes.

#[cfg(test)]
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;

/// How long after an answer that a scratch stays, or that its removal
/// is unfinished, it is asked of again: as long as the node's own
/// taking waits on a scratch in use.
pub const ASKED_AGAIN: Duration = Duration::from_secs(60);

/// How many times a quest's scratch is asked of before it is said to
/// stay and left to the machine's own sweep.
pub const ASKED_AT_MOST: u32 = 5;

/// How many characters of the reason the program gives the log says.
const WHY_SAID: usize = 300;

/// The asking this process does, made at the first sweep that asks.
#[cfg(not(test))]
static HERE: std::sync::OnceLock<Arc<Sheds>> = std::sync::OnceLock::new();

/// The asking the process that sweeps `scratches`, its machine's
/// folder of scratches, does: through `pi-carry`, where another
/// account than its own keeps that folder, and none where its own
/// does, since its own taking is then all. It is judged here, where
/// the sweep runs, and not as a node starts, because the end of a
/// link another machine dials sweeps in a process its node never
/// spoke to.
#[cfg(not(test))]
pub(crate) fn here(scratches: &Path) -> Option<Arc<Sheds>> {
    let me = rustix::process::geteuid().as_raw();
    anothers(scratches, me)
        .then(|| Arc::clone(HERE.get_or_init(|| Sheds::new(crate::carry::PI_CARRY))))
}

#[cfg(test)]
thread_local! {
    /// The asking a case gives the exchanges its own thread runs, and
    /// the account they run as.
    static IN_CASE: RefCell<Option<(Arc<Sheds>, u32)>> = const { RefCell::new(None) };
}

/// The asking a case gave its own thread, judged as the account it
/// named, and none otherwise: a case's exchange asks no program of
/// the machine that runs it.
#[cfg(test)]
pub(crate) fn here(scratches: &Path) -> Option<Arc<Sheds>> {
    let (sheds, me) = IN_CASE.with(|given| given.borrow().clone())?;
    anothers(scratches, me).then_some(sheds)
}

/// Has the exchanges this case's thread runs ask through `sheds`,
/// as an account that keeps no folder, for as long as what it
/// returns is held.
#[cfg(test)]
#[must_use]
pub(crate) fn in_this_case(sheds: &Arc<Sheds>) -> InCase {
    in_this_case_as(sheds, u32::MAX)
}

/// Has the exchanges this case's thread runs ask through `sheds`,
/// as the account `me`, for as long as what it returns is held.
#[cfg(test)]
#[must_use]
pub(crate) fn in_this_case_as(sheds: &Arc<Sheds>, me: u32) -> InCase {
    IN_CASE.with(|given| *given.borrow_mut() = Some((Arc::clone(sheds), me)));
    InCase
}

/// Whether `scratches`, a machine's folder of scratches, is kept by
/// another account than `me`.
fn anothers(scratches: &Path, me: u32) -> bool {
    // A folder that can't be read holds no scratch to ask of.
    fs::metadata(scratches).is_ok_and(|kept| kept.uid() != me)
}

/// A case's asking, which ends with it: a thread that runs a case
/// after this one asks through nothing.
#[cfg(test)]
pub(crate) struct InCase;

#[cfg(test)]
impl Drop for InCase {
    fn drop(&mut self) {
        IN_CASE.with(|given| *given.borrow_mut() = None);
    }
}

/// The asks of `pi-carry shed` a node makes, and those that wait.
pub struct Sheds {
    program: PathBuf,
    waiting: Mutex<Waiting>,
    /// Whether the log said that the program didn't run, or can't
    /// shed: said once a process, a node's or a link's own, since
    /// every ask after would say the same.
    unrun: AtomicBool,
    held: Mutex<Held>,
}

/// The hyphae this machine holds a session of, as the link last
/// read, and each scratch that stayed after its asks while one of
/// its hypha's was among them.
#[derive(Default)]
struct Held {
    here: BTreeSet<String>,
    stayed: BTreeMap<String, PathBuf>,
}

/// The asks yet to make, and whether a thread makes them.
#[derive(Default)]
struct Waiting {
    asks: VecDeque<Ask>,
    draining: bool,
    #[cfg(test)]
    drain: Option<thread::JoinHandle<()>>,
}

/// One quest's scratch to ask of.
struct Ask {
    id: String,
    scratch: PathBuf,
    /// How many times it has been asked of.
    tried: u32,
    due: Instant,
}

/// What follows an ask.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// Nothing more is asked of this scratch.
    Done,
    /// It is asked of again, this long on.
    Again(Duration),
}

/// A line `pi-carry shed` prints, each word read as the text or
/// number it is and as nothing where it is anything else.
#[derive(Deserialize, Default)]
struct Line {
    #[serde(default, deserialize_with = "text")]
    kind: Option<String>,
    #[serde(default, deserialize_with = "text")]
    path: Option<String>,
    #[serde(default, deserialize_with = "text")]
    did: Option<String>,
    #[serde(default, deserialize_with = "text")]
    why: Option<String>,
    #[serde(default, deserialize_with = "number")]
    bytes: Option<u64>,
}

/// The text `said` is, and none where it is anything else.
fn text<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    crate::heard::word(said).map(|said| said.as_str().map(str::to_owned))
}

/// The whole number `said` is, and none where it is anything else.
fn number<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<u64>, D::Error> {
    crate::heard::word(said).map(|said| said.as_u64())
}

impl Sheds {
    /// The asking of `program`, with nothing waiting.
    #[must_use]
    pub fn new(program: impl Into<PathBuf>) -> Arc<Self> {
        Arc::new(Self {
            program: program.into(),
            waiting: Mutex::default(),
            unrun: AtomicBool::new(false),
            held: Mutex::default(),
        })
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes `hyphae` as those this machine holds a session of now,
    /// and asks afresh of each scratch that stayed while a session
    /// of its hypha was held here and is among them no longer: the
    /// sessions' account lets a scratch go only once no session of
    /// its hypha is here.
    pub(crate) fn held_here(self: &Arc<Self>, hyphae: &BTreeSet<String>) {
        let freed: Vec<(String, PathBuf)> = {
            let mut held = self.held();
            if held.here != *hyphae {
                held.here.clone_from(hyphae);
            }
            let stayed = std::mem::take(&mut held.stayed);
            let (still, freed): (BTreeMap<_, _>, BTreeMap<_, _>) =
                stayed.into_iter().partition(|(id, _)| hyphae.contains(id));
            held.stayed = still;
            freed.into_iter().collect()
        };
        for (id, scratch) in freed {
            self.ask(&id, &scratch);
        }
    }

    /// Whether a session of hypha `id` was held here as the link last
    /// read, and `scratch`, which stayed, is kept to be asked of once
    /// that session is gone.
    fn asked_again_later(&self, id: &str, scratch: &Path) -> bool {
        let mut held = self.held();
        let here = held.here.contains(id);
        if here {
            held.stayed.insert(id.to_owned(), scratch.to_owned());
        }
        here
    }

    /// Asks of quest `id`'s scratch, `scratch` on this machine, once
    /// the asks before it are made: on a thread of its own, started
    /// where none makes them. One already waiting is asked of once.
    pub(crate) fn ask(self: &Arc<Self>, id: &str, scratch: &Path) {
        let mut waiting = self.waiting();
        if waiting.asks.iter().any(|ask| ask.id == id) {
            return;
        }
        waiting.asks.push_back(Ask {
            id: id.to_owned(),
            scratch: scratch.to_owned(),
            tried: 0,
            due: Instant::now(),
        });
        if waiting.draining {
            return;
        }
        let sheds = Arc::clone(self);
        let drain = thread::Builder::new()
            .name("shed".to_owned())
            .spawn(move || sheds.drain());
        match drain {
            Ok(drain) => {
                waiting.draining = true;
                #[cfg(test)]
                {
                    waiting.drain = Some(drain);
                }
                // It ends by itself once nothing waits, so nothing joins it.
                #[cfg(not(test))]
                drop(drain);
            }
            Err(error) => {
                waiting.asks.clear();
                said!(
                    "no thread could be started to ask the account this machine's sessions \
                     run as to take {id}'s scratch away, so that scratch is asked of no \
                     more: {error}"
                );
            }
        }
    }

    /// Makes each waiting ask, the one due soonest first, until none
    /// waits.
    fn drain(&self) {
        loop {
            let mut ask = {
                let mut waiting = self.waiting();
                let soonest = (0..waiting.asks.len()).min_by_key(|at| waiting.asks[*at].due);
                let Some(ask) = soonest.and_then(|at| waiting.asks.remove(at)) else {
                    waiting.draining = false;
                    return;
                };
                ask
            };
            thread::sleep(ask.due.saturating_duration_since(Instant::now()));
            ask.tried += 1;
            if let Next::Again(after) = self.asked(&ask.id, &ask.scratch, ask.tried) {
                ask.due = Instant::now() + after;
                self.waiting().asks.push_back(ask);
            }
        }
    }

    /// Asks the program to shed quest `id`, whose scratch on this
    /// machine is `scratch`, for the `tried`th time, says in the log
    /// what came of it where that is more than a scratch already gone,
    /// and answers what follows. What the program says is believed
    /// only of `scratch` itself.
    pub(crate) fn asked(&self, id: &str, scratch: &Path, tried: u32) -> Next {
        let ran = Command::new(&self.program)
            .args(["shed", id])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let ran = match ran {
            Ok(ran) => ran,
            Err(error) => {
                self.unrun_said(&format!(
                    "pi-carry didn't run to take {id}'s scratch away as the account this \
                     machine's sessions run as: {error}"
                ));
                return Next::Done;
            }
        };
        if matches!(ran.status.code(), Some(2 | 64)) {
            self.unrun_said(&format!(
                "pi-carry here can't take {id}'s scratch away as the account this machine's \
                 sessions run as: it answered `shed` as an ask made wrongly"
            ));
            return Next::Done;
        }
        let said = String::from_utf8_lossy(&ran.stdout);
        let of = |kind: &str| {
            let mut lines = said.lines().filter_map(line_of);
            lines.rfind(|line| line.kind.as_deref() == Some(kind))
        };
        let Some(line) = of("scratch") else {
            let why = why_said(of("failed").and_then(|line| line.why));
            said!(
                "the account this machine's sessions run as was asked to take {id}'s \
                 scratch here away, and said nothing of it: {why}"
            );
            return Next::Done;
        };
        let path = line.path.clone().unwrap_or_default();
        if !same(Path::new(&path), scratch) {
            said!(
                "the account this machine's sessions run as answered of {path:?} where it \
                 was asked of {id}'s scratch at {}, so nothing it said is believed",
                scratch.display()
            );
            return Next::Done;
        }
        let stays = |why: Option<String>| {
            let why = why_said(why);
            let times = if tried == 1 {
                "once".to_owned()
            } else {
                format!("{tried} times")
            };
            let then = if self.asked_again_later(id, scratch) {
                "is asked again once no session of the hypha is held here"
            } else {
                "is asked no more"
            };
            said!(
                "{id}'s scratch at {} stays, though the account this machine's sessions \
                 run as was asked {times} to take it away, and {then}: {why}",
                scratch.display()
            );
            Next::Done
        };
        match line.did.as_deref() {
            Some("gone") => Next::Done,
            Some("let go") => {
                said!(
                    "{id}'s scratch here, which this node couldn't empty, is taken away by \
                     the account this machine's sessions run as: {} bytes",
                    line.bytes.unwrap_or_default()
                );
                Next::Done
            }
            Some("listed") if tried < ASKED_AT_MOST => Next::Again(Duration::ZERO),
            Some("stays" | "kept") if tried < ASKED_AT_MOST => Next::Again(ASKED_AGAIN),
            _ => stays(line.why),
        }
    }

    /// Says `line` in the log, the first time alone.
    fn unrun_said(&self, line: &str) {
        if !self.unrun.swap(true, Ordering::Relaxed) {
            said!("{line}; said once by each process that asks, until it starts afresh");
        }
    }

    /// Waits until no ask waits and the thread that made them ended.
    #[cfg(test)]
    pub(crate) fn rests(&self) {
        loop {
            let drain = self.waiting().drain.take();
            let Some(drain) = drain else { return };
            drain.join().expect("the asks are made");
        }
    }
}

/// The reason the program gave, as the log says it: its first
/// [`WHY_SAID`] characters, or that it gave none.
fn why_said(why: Option<String>) -> String {
    let why = why.unwrap_or_else(|| "it gave no reason".to_owned());
    why.chars().take(WHY_SAID).collect()
}

/// The line `said` is, where it reads as one.
fn line_of(said: &str) -> Option<Line> {
    serde_json::from_str(said).ok()
}

/// Whether `path`, as the program names a scratch, is `scratch`: the
/// same name in the same folder, each folder read as what it leads
/// to, since the program may name a link's end and the scratch itself
/// may be gone.
fn same(path: &Path, scratch: &Path) -> bool {
    if path == scratch {
        return true;
    }
    let within = |path: &Path| {
        // A folder that can't be read through is no folder to hold
        // another against, so such a path is the same as nothing.
        let folder = fs::canonicalize(path.parent()?).ok()?;
        Some((folder, path.file_name()?.to_owned()))
    };
    within(path).is_some_and(|said| Some(said) == within(scratch))
}

/// A `pi-carry` in `dir` that writes down what it is given, a line
/// each time, in `given` beside it, then runs `body`.
#[cfg(test)]
pub(crate) fn stand_in(dir: &Path, body: &str) -> PathBuf {
    let text = dir.join("shed.sh");
    let given = dir.join("given");
    let script = format!("#!/bin/sh\necho \"$*\" >> {}\n{body}\n", given.display());
    fs::write(&text, script).expect("the program's text is written");
    let program = dir.join("pi-carry");
    // Put in place by a process of its own: a file this process
    // wrote can be held open by another test's fork, which would
    // keep it from running.
    let mut put = Command::new("install");
    put.arg("-m755").arg(&text).arg(&program);
    let put = put.status().expect("install runs");
    assert!(put.success(), "wanted the program put in place");
    program
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "QEST-20261126-SKIFF1";

    /// A folder, the scratch of [`ID`] in it, and a program there that
    /// answers `did` of that scratch with `more` among its words, and
    /// exits with `code`.
    fn answering(did: &str, more: &str, code: u8) -> (tempfile::TempDir, PathBuf, Arc<Sheds>) {
        let dir = tempfile::tempdir().expect("a folder");
        let scratch = dir.path().join("scratch").join(ID);
        fs::create_dir_all(&scratch).expect("the scratch is made");
        let path = scratch.display();
        let body = format!(
            "echo '{{\"kind\":\"scratch\",\"path\":\"{path}\",\"did\":\"{did}\"{more}}}'\n\
             echo '{{\"kind\":\"shed\",\"hypha\":\"{ID}\"}}'\nexit {code}"
        );
        let sheds = Sheds::new(stand_in(dir.path(), &body));
        (dir, scratch, sheds)
    }

    /// The lines the log said of the sessions' account.
    fn said() -> Vec<String> {
        crate::lines::said_holding("the account this machine's sessions run as")
    }

    #[test]
    fn a_scratch_the_sessions_account_lets_go_is_said_with_its_bytes() {
        let (_dir, scratch, sheds) = answering("let go", ",\"bytes\":4096", 0);
        assert_eq!(
            (sheds.asked(ID, &scratch, 1), said()),
            (
                Next::Done,
                vec![format!(
                    "{ID}'s scratch here, which this node couldn't empty, is taken away by \
                     the account this machine's sessions run as: 4096 bytes"
                )]
            ),
            "the log says what the sessions' account took, and nothing more is asked"
        );
    }

    #[test]
    fn a_scratch_already_gone_there_is_asked_of_once_and_said_by_no_line() {
        let (dir, scratch, sheds) = answering("gone", "", 0);
        sheds.ask(ID, &scratch);
        sheds.rests();
        // A program never asked wrote nothing down, which reads as that.
        let given = fs::read_to_string(dir.path().join("given")).unwrap_or_default();
        let again = sheds.asked(ID, &scratch, 2);
        assert_eq!(
            (given, again, said()),
            (format!("shed {ID}\n"), Next::Done, Vec::new()),
            "the program is asked by the quest's id, once, and the log says nothing of it"
        );
    }

    #[test]
    fn a_scratch_only_listed_is_asked_of_again_at_once() {
        let (_dir, scratch, sheds) = answering("listed", ",\"bytes\":4096", 1);
        assert_eq!(
            (sheds.asked(ID, &scratch, 1), said()),
            (Next::Again(Duration::ZERO), Vec::new()),
            "a machine's first ask only lists, so the next is made at once, unsaid"
        );
    }

    #[test]
    fn a_scratch_that_stays_is_asked_of_a_minute_on_and_five_times_at_most() {
        let (_dir, unfinished, kept) = answering("kept", "", 1);
        let first = kept.asked(ID, &unfinished, 1);
        let (_dir, scratch, sheds) = answering("stays", ",\"why\":\"a process works in it\"", 1);
        let fourth = sheds.asked(ID, &scratch, 4);
        let fifth = (sheds.asked(ID, &scratch, 5), said());
        let stays = format!(
            "{ID}'s scratch at {} stays, though the account this machine's sessions run as \
             was asked 5 times to take it away, and is asked no more: a process works in it",
            scratch.display()
        );
        let again = Next::Again(ASKED_AGAIN);
        assert_eq!(
            (first, fourth, fifth),
            (again, Next::Again(ASKED_AGAIN), (Next::Done, vec![stays])),
            "one whose removal is unfinished, or that stays, is asked of again a minute on, \
             up to the fifth ask, which says that it stays, and why"
        );
    }

    #[test]
    fn an_answer_of_another_folder_is_believed_of_nothing() {
        let (dir, scratch, sheds) = answering("let go", ",\"bytes\":4096", 0);
        let other = dir.path().join("other").join(ID);
        let believed = format!(
            "the account this machine's sessions run as answered of {:?} where it was asked \
             of {ID}'s scratch at {}, so nothing it said is believed",
            scratch.display().to_string(),
            other.display()
        );
        assert_eq!(
            (sheds.asked(ID, &other, 1), said()),
            (Next::Done, vec![believed]),
            "what is said of a folder that isn't this node's scratch takes nothing as gone"
        );
    }

    #[test]
    fn an_answer_that_names_no_scratch_is_said_with_its_why() {
        let dir = tempfile::tempdir().expect("a folder");
        let body = "echo '{\"kind\":\"failed\",\"why\":\"its record here is live\"}'\nexit 1";
        let sheds = Sheds::new(stand_in(dir.path(), body));
        let nothing = format!(
            "the account this machine's sessions run as was asked to take {ID}'s scratch \
             here away, and said nothing of it: its record here is live"
        );
        assert_eq!(
            (sheds.asked(ID, &dir.path().join(ID), 1), said()),
            (Next::Done, vec![nothing]),
            "an answer with no line of the scratch is said with the reason it gave"
        );
    }

    #[test]
    fn a_program_that_doesnt_run_is_said_once_for_all_it_is_asked() {
        let dir = tempfile::tempdir().expect("a folder");
        let sheds = Sheds::new(dir.path().join("no-such"));
        let asked = [
            sheds.asked(ID, &dir.path().join(ID), 1),
            sheds.asked("QEST-20261126-SKIFF2", &dir.path().join(ID), 1),
        ];
        let said = said();
        assert_eq!(
            (asked, said.len()),
            ([Next::Done, Next::Done], 1),
            "wanted one line for both asks, and got {said:?}"
        );
    }

    #[test]
    fn only_a_scratch_that_stayed_under_a_session_held_here_is_asked_of_again_as_it_goes() {
        const OTHER: &str = "QEST-20261126-SKIFF2";
        let dir = tempfile::tempdir().expect("a folder");
        let scratches = dir.path().join("scratch");
        for id in [ID, OTHER] {
            fs::create_dir_all(scratches.join(id)).expect("the scratch is made");
        }
        let held = dir.path().join("held");
        fs::write(&held, "").expect("the mark is written");
        // It answers that the scratch stays while the mark lies
        // there, and that it is gone once the mark is.
        let body = format!(
            "did=gone; [ -e {} ] && did=stays\n\
             echo \"{{\\\"kind\\\":\\\"scratch\\\",\\\"path\\\":\\\"{}/$2\\\",\
             \\\"did\\\":\\\"$did\\\",\\\"why\\\":\\\"a session is here\\\"}}\"\nexit 0",
            held.display(),
            scratches.display()
        );
        let sheds = Sheds::new(stand_in(dir.path(), &body));
        sheds.held_here(&BTreeSet::from([ID.to_owned()]));
        let last = [
            sheds.asked(ID, &scratches.join(ID), ASKED_AT_MOST),
            sheds.asked(OTHER, &scratches.join(OTHER), ASKED_AT_MOST),
        ];
        fs::remove_file(&held).expect("the mark is taken away");
        sheds.held_here(&BTreeSet::new());
        sheds.rests();
        let given = fs::read_to_string(dir.path().join("given")).expect("the asks are read");
        let stays = |id: &str, then: &str| {
            format!(
                "{id}'s scratch at {} stays, though the account this machine's sessions run \
                 as was asked 5 times to take it away, and {then}: a session is here",
                scratches.join(id).display()
            )
        };
        let again = "is asked again once no session of the hypha is held here";
        assert_eq!(
            (last, given, said()),
            (
                [Next::Done, Next::Done],
                format!("shed {ID}\nshed {OTHER}\nshed {ID}\n"),
                vec![stays(ID, again), stays(OTHER, "is asked no more")]
            ),
            "wanted the scratch that stayed while a session of its hypha was held here asked \
             of once more as that session went, and the other asked of no more"
        );
    }

    #[test]
    fn scratches_another_account_keeps_are_asked_of_and_ones_own_are_not() {
        let dir = tempfile::tempdir().expect("a folder");
        let keeper = fs::metadata(dir.path()).expect("the folder is read").uid();
        let gone = dir.path().join("no-such");
        assert_eq!(
            (
                anothers(dir.path(), keeper + 1),
                anothers(dir.path(), keeper),
                anothers(&gone, keeper + 1),
            ),
            (true, false, false),
            "wanted the asking judged by who keeps the scratches, where the sweep runs: \
             asked where another account keeps them, and not where this one does or \
             where there are none"
        );
    }
}
