//! One kept reading of a file, for a thread that must not wait on a
//! disk: the thread that serves a node reads what its machine declares
//! at most asks, and a file on a mount that has stopped answering
//! would hold every ask behind it for as long as the mount is silent.
//!
//! So the disk is asked on a thread of its own, which is waited on
//! only so long. A reading that hasn't answered by then is given up
//! on: what was last read is served, or nothing where nothing was,
//! and while that reading is still out none is started beside it, so
//! one thread waits on a silent file however many ask and however
//! long it is silent. Nothing ends that thread but its file's answer.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::Declared;
use super::raw::Raw;

/// How long a reading of what a machine declares is waited on before
/// it is given up on. A disk that answers at all gives a file this
/// small in far less, a network's under load too, and the one ask
/// that meets a silence still answers its asker. A test waits longer
/// than any machine that runs its cases is slow, since none of their
/// files is silent and a reading given up on there would read as a
/// file that declares nothing.
pub(super) const ANSWERS_WITHIN: Duration = Duration::from_secs(if cfg!(test) { 120 } else { 5 });

/// How long a file stays silent before the log, kept only so long,
/// is told of it again.
const SILENCE_SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// A reading given up on, whose file hasn't answered yet.
struct Out<R> {
    /// Where its answer arrives, if its file ever gives one.
    answers: mpsc::Receiver<R>,
    /// When it was asked.
    asked: Instant,
    /// When the log was last told of it.
    said: Instant,
    /// How many readings since then found it still out.
    found: u32,
}

/// The last reading of one file, of whatever a reader makes of it,
/// and the reading of it that is still out. It keeps one file's, as
/// a process reads one: asked of another, it forgets the first, and
/// a reading of the first still out is waited on by nothing.
pub(super) struct Keeper<R> {
    /// The file it keeps a reading of.
    file: Option<PathBuf>,
    /// What the last reading that answered gave.
    last: Option<R>,
    /// The reading given up on, until its file answers.
    out: Option<Out<R>>,
}

impl<R: Send + 'static> Keeper<R> {
    /// A keeper that has read nothing yet.
    pub(super) const fn new() -> Self {
        Self {
            file: None,
            last: None,
            out: None,
        }
    }

    /// Asks a reading of `file` by `reads`, on a thread of its own,
    /// and waits `within` for it, keeping what it gave; or serves
    /// what is kept, waiting on nothing, while a reading it gave up
    /// on is still out at `now`. It answers the lines its log is
    /// owed: of a reading given up on, once; of a file still silent,
    /// each [`SILENCE_SAID_EVERY`]; of its answer, which is kept and
    /// after which the file is asked anew, since what answered was
    /// asked before the silence; and of a reading that ended with no
    /// answer.
    pub(super) fn reads<F>(
        &mut self,
        file: &Path,
        reads: F,
        within: Duration,
        now: Instant,
    ) -> Vec<String>
    where
        F: Fn(&Path) -> R + Clone + Send + 'static,
    {
        if self.file.as_deref() != Some(file) {
            *self = Self::new();
            self.file = Some(file.to_owned());
        }
        let mut lines = Vec::new();
        if let Some(out) = &mut self.out {
            let silent = now.saturating_duration_since(out.asked);
            match out.answers.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {
                    out.found += 1;
                    if now.saturating_duration_since(out.said) >= SILENCE_SAID_EVERY {
                        lines.push(format!(
                            "what {} declares has had no answer for {} min, as {} reading{} \
                             since this was last said found too",
                            file.display(),
                            silent.as_secs() / 60,
                            out.found,
                            if out.found == 1 { "" } else { "s" },
                        ));
                        (out.said, out.found) = (now, 0);
                    }
                    return lines;
                }
                // What answered late is newer than what was kept, and
                // all that is ever read of a file whose every answer is.
                Ok(read) => {
                    self.last = Some(read);
                    lines.push(format!(
                        "what {} declares is read again: its file, asked {} s ago, has answered",
                        file.display(),
                        silent.as_secs(),
                    ));
                }
                Err(mpsc::TryRecvError::Disconnected) => lines.push(ended(file)),
            }
            self.out = None;
        }
        lines.extend(self.asks(file, reads, within, now));
        lines
    }

    /// One reading of `file` asked and waited on, as [`Self::reads`]
    /// says, and the line its log is owed where it didn't answer.
    fn asks<F>(&mut self, file: &Path, reads: F, within: Duration, now: Instant) -> Option<String>
    where
        F: Fn(&Path) -> R + Clone + Send + 'static,
    {
        let (answer, answers) = mpsc::channel();
        let here = reads.clone();
        let reader = {
            let file = file.to_owned();
            move || {
                // Its asker may have given up on it and gone.
                let _ = answer.send(reads(&file));
            }
        };
        let named = std::thread::Builder::new().name("reads-declared".to_owned());
        if let Err(why) = named.spawn(reader) {
            // A machine out of threads still answers what it declares,
            // as it did before a reading had a thread of its own.
            self.last = Some(here(file));
            return Some(format!(
                "no thread could be started to read what {} declares ({why}), so the thread \
                 that asks reads it",
                file.display()
            ));
        }
        match answers.recv_timeout(within) {
            Ok(read) => {
                self.last = Some(read);
                None
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                self.out = Some(Out {
                    answers,
                    asked: now,
                    said: now,
                    found: 0,
                });
                let served = if self.last.is_some() {
                    ", so it is read as it last was"
                } else {
                    " and no reading of it is kept, so it is read as declaring nothing"
                };
                Some(format!(
                    "what {} declares had no answer within {} s{served} until its file answers",
                    file.display(),
                    within.as_secs(),
                ))
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Some(ended(file)),
        }
    }

    /// What is kept of `file`: its last reading that answered, or
    /// none where none of it was kept.
    pub(super) fn kept(&self, file: &Path) -> Option<&R> {
        (self.last.as_ref()).filter(|_| self.file.as_deref() == Some(file))
    }
}

/// What the log is told of a reading of `file` whose thread ended
/// and gave nothing, which is no silence to wait out.
fn ended(file: &Path) -> String {
    format!(
        "the reading of what {} declares ended with no answer, so what was last read of it \
         stands",
        file.display()
    )
}

/// What this process last read of what its machine declares.
#[cfg(not(test))]
static KEEPER: std::sync::Mutex<Keeper<Raw>> = std::sync::Mutex::new(Keeper::new());

#[cfg(test)]
thread_local! {
    /// As a process's, kept by a test's thread for itself, as it keeps
    /// its lines, so no test is served what another read.
    static KEEPER: std::cell::RefCell<Keeper<Raw>> =
        const { std::cell::RefCell::new(Keeper::new()) };
}

/// What `look` makes of this process's keeper, held for as long as it
/// looks: a reading is asked, kept and said as one step.
pub(super) fn keeper_held<T>(look: impl FnOnce(&mut Keeper<Raw>) -> T) -> T {
    #[cfg(not(test))]
    return look(
        &mut KEEPER
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    #[cfg(test)]
    KEEPER.with_borrow_mut(look)
}

/// What the configuration at `file` declares, as [`super::read`] reads
/// and says it, for a thread that must not wait on its disk: its file
/// is asked on another and waited on five seconds at most, and while
/// it gives no answer what it last gave is read, or nothing known
/// where it gave nothing yet, which its log is told. One ask waits
/// that long for each silence, and none after it until the file
/// answers. A reader that must tell a file never read from one that
/// declares nothing asks [`known`].
#[must_use]
pub fn kept(file: &Path) -> Option<Declared> {
    known(file).ok().flatten()
}

/// That what a file declares isn't known: the reading of it was
/// given up on, or ended with no answer, and none of it is kept. A
/// file that isn't there, that can't be read, or that says nothing
/// a reader takes, is known to declare nothing, and is never said
/// so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotKnown;

/// What the configuration at `file` declares, read and waited on as
/// [`kept`] reads it, for a reader that judges otherwise where
/// nothing is known of the file than where it declares nothing.
///
/// # Errors
///
/// [`NotKnown`] while the file has given no answer and no reading of
/// it is kept.
pub fn known(file: &Path) -> Result<Option<Declared>, NotKnown> {
    keeper_held(|keeper| known_of(keeper, file, Raw::of, ANSWERS_WITHIN, Instant::now()))
}

/// What `file` declares by the reading `keeper` keeps of it once it
/// is asked one by `reads` at `now`, waited on `within`, as [`known`]
/// says.
fn known_of<F>(
    keeper: &mut Keeper<Raw>,
    file: &Path,
    reads: F,
    within: Duration,
    now: Instant,
) -> Result<Option<Declared>, NotKnown>
where
    F: Fn(&Path) -> Raw + Clone + Send + 'static,
{
    let raw = asked(keeper, file, reads, within, now).ok_or(NotKnown)?;
    Ok(super::takes_fault_kept(|fault| raw.declared(file, fault)))
}

/// What `keeper` keeps of `file` once it is asked a reading by
/// `reads` at `now`, waited on `within` ([`Keeper::reads`]), with the
/// lines that owes its log said.
pub(super) fn asked<'k, F>(
    keeper: &'k mut Keeper<Raw>,
    file: &Path,
    reads: F,
    within: Duration,
    now: Instant,
) -> Option<&'k Raw>
where
    F: Fn(&Path) -> Raw + Clone + Send + 'static,
{
    for line in keeper.reads(file, reads, within, now) {
        said!("{line}");
    }
    keeper.kept(file)
}

#[cfg(test)]
pub(super) mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};

    use super::*;

    /// The file every case here asks of, which none opens.
    const FILE: &str = "/etc/harbour/declared.json";

    /// Long past any reading that answers at all, so a case that
    /// wants its answer never gives up on it however busy its machine.
    pub(in crate::declared) const PATIENT: Duration = Duration::from_secs(120);

    /// No time at all: a reading that hasn't answered as it is asked
    /// is given up on at once.
    pub(in crate::declared) const AT_ONCE: Duration = Duration::ZERO;

    /// How long a reader that is never let go waits before it answers
    /// by itself, so a keeper that waits on it fails its case, never
    /// hangs it: a minute, so a machine that stalls a case for seconds
    /// has no held reader answer in the middle of it.
    pub(in crate::declared) const HELD: Duration = Duration::from_secs(60);

    /// A reader that answers `said` at once.
    fn answering(said: &'static str) -> impl Fn(&Path) -> String + Clone + Send + 'static {
        move |_| said.to_owned()
    }

    /// A reader that reads as `reads` does only once its `Sender` says
    /// so or is dropped, or by itself after [`HELD`].
    pub(in crate::declared) fn held_as<R>(
        reads: impl Fn(&Path) -> R + Clone + Send + 'static,
    ) -> (
        mpsc::Sender<()>,
        impl Fn(&Path) -> R + Clone + Send + 'static,
    ) {
        let (lets_go, waits) = mpsc::channel::<()>();
        let waits = Arc::new(Mutex::new(waits));
        let reader = move |file: &Path| {
            let _ = (waits.lock().expect("its own")).recv_timeout(HELD);
            reads(file)
        };
        (lets_go, reader)
    }

    /// A reader that answers `said` only once it is let go, as
    /// [`held_as`] holds one.
    fn held(
        said: &'static str,
    ) -> (
        mpsc::Sender<()>,
        impl Fn(&Path) -> String + Clone + Send + 'static,
    ) {
        held_as(answering(said))
    }

    /// A keeper that read `FILE` as `one` in time, and when it did.
    fn kept_one() -> (Keeper<String>, Instant) {
        let (mut keeper, now) = (Keeper::new(), Instant::now());
        let lines = keeper.reads(Path::new(FILE), answering("one"), PATIENT, now);
        assert_eq!(
            lines,
            Vec::<String>::new(),
            "a reading in time says no line"
        );
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("one")
        );
        (keeper, now)
    }

    // The node's serving thread read what its machine declares itself,
    // so a file that never answered held it for good. A reading past
    // its time is given up on: the reading kept before it is served,
    // and the log is told once.
    #[test]
    fn a_reading_that_doesnt_answer_in_time_is_given_up_and_the_last_kept_is_served() {
        let (mut keeper, now) = kept_one();
        let (lets_go, silent) = held("late");
        let lines = keeper.reads(Path::new(FILE), silent, AT_ONCE, now);
        assert_eq!(
            lines,
            [format!(
                "what {FILE} declares had no answer within 0 s, so it is read as it last was \
                 until its file answers"
            )],
            "the log is told what is served, and until when"
        );
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("one"),
            "the reading kept before it"
        );
        drop(lets_go);
    }

    // And where nothing was kept, nothing is known of the file, which
    // is what a file that isn't there reads as: said so.
    #[test]
    fn a_reading_given_up_with_none_kept_is_read_as_declaring_nothing() {
        let (mut keeper, now) = (Keeper::new(), Instant::now());
        let (lets_go, silent) = held("late");
        let lines = keeper.reads(Path::new(FILE), silent, AT_ONCE, now);
        assert_eq!(
            lines,
            [format!(
                "what {FILE} declares had no answer within 0 s and no reading of it is kept, \
                 so it is read as declaring nothing until its file answers"
            )],
            "the log is told nothing is known of it"
        );
        assert_eq!(keeper.kept(Path::new(FILE)), None, "nothing is kept");
        drop(lets_go);
    }

    // While the reading given up on is still out, no ask waits and no
    // second reading is started: one thread waits on the file, however
    // many ask. The log, kept only so long, is told again each hour.
    #[test]
    fn while_its_file_is_silent_no_reading_is_started_and_the_log_is_told_each_hour() {
        let (mut keeper, now) = kept_one();
        let (lets_go, silent) = held("late");
        let _ = keeper.reads(Path::new(FILE), silent, AT_ONCE, now);
        let asked = Arc::new(AtomicUsize::new(0));
        let counted = {
            let asked = asked.clone();
            move |_: &Path| {
                asked.fetch_add(1, Ordering::SeqCst);
                "never".to_owned()
            }
        };
        let later = now + Duration::from_secs(59 * 60);
        for _ in 0..3 {
            let lines = keeper.reads(Path::new(FILE), counted.clone(), PATIENT, later);
            assert_eq!(
                lines,
                Vec::<String>::new(),
                "nothing more is said within the hour"
            );
        }
        let lines = keeper.reads(
            Path::new(FILE),
            counted,
            PATIENT,
            now + Duration::from_secs(60 * 60),
        );
        assert_eq!(
            lines,
            [format!(
                "what {FILE} declares has had no answer for 60 min, as 4 readings since this \
                 was last said found too"
            )],
            "told again after an hour, with how many found the same"
        );
        assert_eq!(asked.load(Ordering::SeqCst), 0, "no reading was started");
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("one")
        );
        drop(lets_go);
    }

    // Once the file answers, the log is told, and the reading asked
    // then is a new one: what answered was asked before the silence.
    #[test]
    fn once_its_file_answers_the_log_is_told_and_it_is_read_anew() {
        let (mut keeper, now) = kept_one();
        let (lets_go, silent) = held("old");
        let _ = keeper.reads(Path::new(FILE), silent, AT_ONCE, now);
        lets_go.send(()).expect("its reader waits");
        let later = now + Duration::from_secs(7);
        // The answer crosses from its thread in its own time, so the
        // file is asked until it shows, and no longer than a reading
        // is waited on.
        let began = Instant::now();
        let lines = loop {
            let lines = keeper.reads(Path::new(FILE), answering("new"), PATIENT, later);
            if !lines.is_empty() {
                break lines;
            }
            assert!(began.elapsed() < PATIENT, "its answer never showed");
            std::thread::yield_now();
        };
        assert_eq!(
            lines,
            [format!(
                "what {FILE} declares is read again: its file, asked 7 s ago, has answered"
            )],
            "the log is told the silence ended"
        );
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("new"),
            "read anew, since what answered was asked before the silence"
        );
    }

    // What a file answers after it was given up on is still what it
    // gave, and newer than what was kept: it is kept, so a file that
    // answers a little late each time is read all the same, where its
    // every answer was thrown away and it was never read at all.
    #[test]
    fn what_answers_late_is_kept_where_the_reading_after_it_is_silent_too() {
        let (mut keeper, now) = kept_one();
        let (lets_go, late) = held("late");
        let _ = keeper.reads(Path::new(FILE), late, AT_ONCE, now);
        lets_go.send(()).expect("its reader waits");
        let (still, silent) = held("later");
        let later = now + Duration::from_secs(7);
        // The answer crosses from its thread in its own time, so the
        // file is asked until it shows, and no longer than a reading
        // is waited on.
        let began = Instant::now();
        let lines = loop {
            let lines = keeper.reads(Path::new(FILE), silent.clone(), AT_ONCE, later);
            if !lines.is_empty() {
                break lines;
            }
            assert!(began.elapsed() < PATIENT, "its answer never showed");
            std::thread::yield_now();
        };
        assert_eq!(
            lines,
            [
                format!(
                    "what {FILE} declares is read again: its file, asked 7 s ago, has answered"
                ),
                format!(
                    "what {FILE} declares had no answer within 0 s, so it is read as it last \
                     was until its file answers"
                ),
            ],
            "the log is told the silence ended, and that the next began"
        );
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("late"),
            "what answered late, which is newer than what was kept before it"
        );
        drop(still);
    }

    // A reading that ends with no answer, as one whose thread failed,
    // is no silence to wait out: said, and what was kept stands.
    #[test]
    fn a_reading_that_ends_with_no_answer_is_said_and_what_was_kept_stands() {
        let (mut keeper, now) = kept_one();
        let fails = |_: &Path| -> String { panic!("a reader that fails") };
        let lines = keeper.reads(Path::new(FILE), fails, PATIENT, now);
        assert_eq!(
            lines,
            [format!(
                "the reading of what {FILE} declares ended with no answer, so what was last \
                 read of it stands"
            )],
            "the log is told"
        );
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("one")
        );
        let lines = keeper.reads(Path::new(FILE), answering("two"), PATIENT, now);
        assert_eq!(lines, Vec::<String>::new(), "the next is a reading as any");
        assert_eq!(
            keeper.kept(Path::new(FILE)).map(String::as_str),
            Some("two")
        );
    }

    // A reader that judges otherwise where nothing is known of a file
    // is told the two apart: a reading given up on with none kept is
    // not known, and no file that declares nothing.
    #[test]
    fn a_file_whose_reading_is_given_up_with_none_kept_isnt_known() {
        let (lets_go, silent) = held_as(Raw::of);
        let mut keeper = Keeper::new();
        let known = known_of(
            &mut keeper,
            Path::new(FILE),
            silent,
            AT_ONCE,
            Instant::now(),
        );
        assert_eq!(
            known,
            Err(NotKnown),
            "a file that gave no answer, none of it kept, isn't known"
        );
        drop(lets_go);
    }

    // A file that isn't there answered: it is known, and declares
    // nothing.
    #[test]
    fn a_file_that_isnt_there_is_known_to_declare_nothing() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let known = known_of(&mut Keeper::new(), &file, Raw::of, PATIENT, Instant::now());
        assert_eq!(
            known,
            Ok(None),
            "a file not there is known to declare nothing"
        );
    }

    // And one that declares is known by what it declares.
    #[test]
    fn a_file_that_declares_is_known_by_what_it_declares() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let declared = serde_json::json!({
            "reach": ["harbour"], "outlives": [], "costs_money": true, "taints": []
        });
        std::fs::write(&file, declared.to_string()).expect("the configuration is written");
        let known = known_of(&mut Keeper::new(), &file, Raw::of, PATIENT, Instant::now());
        assert_eq!(
            known.map(|declared| declared.map(|declared| (declared.reach, declared.costs_money))),
            Ok(Some((vec!["harbour".to_owned()], true))),
            "a file that answered is known by what it declares"
        );
    }
}
