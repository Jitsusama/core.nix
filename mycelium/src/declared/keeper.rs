//! One kept reading of a file, for a thread that must not wait on a
//! disk: the thread that serves a node reads what its machine declares
//! at most asks, and a file on a mount that has stopped answering
//! would hold every ask behind it for as long as the mount is silent.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The last reading of one file, of whatever a reader makes of it.
pub(super) struct Keeper<R> {
    /// The file last read, and what its reading gave.
    last: Option<(PathBuf, R)>,
}

impl<R: Send + 'static> Keeper<R> {
    /// A keeper that has read nothing yet.
    pub(super) const fn new() -> Self {
        Self { last: None }
    }

    /// Reads `file` by `reads` and keeps what it gave, answering the
    /// lines its log is owed.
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
        let _ = (within, now);
        self.last = Some((file.to_owned(), reads(file)));
        Vec::new()
    }

    /// What is kept of `file`: its last reading, or none where none
    /// of it was kept.
    pub(super) fn kept(&self, file: &Path) -> Option<&R> {
        (self.last.as_ref())
            .filter(|(read, _)| read == file)
            .map(|(_, kept)| kept)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};

    use super::*;

    /// The file every case here asks of, which none opens.
    const FILE: &str = "/etc/harbour/declared.json";

    /// Long past any reading that answers at all, so a case that
    /// wants its answer never gives up on it however busy its machine.
    const PATIENT: Duration = Duration::from_secs(120);

    /// No time at all: a reading that hasn't answered as it is asked
    /// is given up on at once.
    const AT_ONCE: Duration = Duration::ZERO;

    /// How long a reader that is never let go waits before it answers
    /// by itself, so a keeper that waits on it fails its case, never
    /// hangs it: a minute, so a room that stalls a case for seconds
    /// has no held reader answer in the middle of it.
    const HELD: Duration = Duration::from_secs(60);

    /// A reader that answers `said` at once.
    fn answering(said: &'static str) -> impl Fn(&Path) -> String + Clone + Send + 'static {
        move |_| said.to_owned()
    }

    /// A reader that answers `said` only once its `Sender` says so or
    /// is dropped, or by itself after [`HELD`].
    fn held(
        said: &'static str,
    ) -> (
        mpsc::Sender<()>,
        impl Fn(&Path) -> String + Clone + Send + 'static,
    ) {
        let (lets_go, waits) = mpsc::channel::<()>();
        let waits = Arc::new(Mutex::new(waits));
        let reader = move |_: &Path| {
            let _ = (waits.lock().expect("its own")).recv_timeout(HELD);
            said.to_owned()
        };
        (lets_go, reader)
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
}
