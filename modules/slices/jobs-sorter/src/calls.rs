//! Follows whether a call is on, for the door, which keeps more room
//! through one and lets nothing held into it (`src/door.rs`).
//!
//! A call is what modules/calls' crate counts as one: a program recording
//! from a microphone, Meet in a browser as much as Tuple. Tuple's own call
//! state misses a call in a browser, and on 9 November it was a Meet
//! call's microphone that went unread for 59 s. It reads `pw-dump
//! --monitor`, which prints PipeWire's graph as it changes, on a thread of
//! its own, so the sorter's loop never waits on PipeWire; the loop steps a
//! [`Call`] with what it heard, which says a call is on once the
//! recording has gone on two seconds.
//!
//! The hourly test call (modules/call-under-load) is followed apart, since
//! it records from no microphone PipeWire sees: its Chromiums use their
//! own fake devices. Unbraked, it measured a machine Joel's calls never
//! see, with builds and jobs at every processor, so its freezes said less
//! of his calls than they seemed to. While its media flows it names its
//! process in a file, `--test-call`, which is read each look. It brakes
//! builds, jobs and agents as a call does, and only that: the door neither holds
//! starts through it nor paces them after it, since it comes every hour,
//! night and day, and ten paced minutes after each would slow agents'
//! work a fifth of all time for a call nobody is in.

use calls::{Call, Recording};
use serde_json::Value;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

/// How long a pw-dump that ended waits before it's started again.
const AGAIN: Duration = Duration::from_secs(10);

/// How old a test call's file may be and still say a call is on: its
/// unit's whole run is bounded at ten minutes (`TimeoutStartSec`), so a
/// file left by a run killed past that, its process number since given to
/// another, holds nothing.
const TEST_LONGEST: Duration = Duration::from_mins(10);

/// Whether a call is on, from what the thread hears.
pub struct Calls {
    recording: Arc<AtomicBool>,
    call: Call,
    /// The file the hourly test call names its process in while its
    /// media flows.
    test_call: Option<PathBuf>,
}

impl Calls {
    /// Starts following PipeWire's graph with `pw_dump`, and the test
    /// call's file `test_call`, when there's one.
    pub fn follow(pw_dump: &Path, test_call: Option<&Path>) -> Calls {
        let recording = Arc::new(AtomicBool::new(false));
        let heard = Arc::clone(&recording);
        let pw_dump = pw_dump.to_path_buf();
        let followed = thread::Builder::new()
            .name("calls".into())
            .spawn(move || follow(&pw_dump, &heard));
        if let Err(error) = followed {
            eprintln!("jobs-sorter: calls can't be followed: {error}");
        }
        Calls {
            recording,
            call: Call::Off,
            test_call: test_call.map(Path::to_path_buf),
        }
    }

    /// Whether a call is on `now`.
    pub fn on(&mut self, now: Instant) -> bool {
        self.call.step(self.recording.load(Ordering::Relaxed), now);
        matches!(self.call, Call::On | Call::Ending(_))
    }

    /// Whether the hourly test call is on now.
    pub fn testing(&self) -> bool {
        self.test_call.as_deref().is_some_and(testing)
    }
}

/// Whether the test call's file at `file` says a call is on now.
fn testing(file: &Path) -> bool {
    // No file is the hour's usual state, no test call running, and one
    // that can't be read brakes nothing rather than brakes for ever.
    let Ok(said) = fs::read_to_string(file) else {
        return false;
    };
    let age = fs::metadata(file)
        .and_then(|file| file.modified())
        .ok()
        .and_then(|written| SystemTime::now().duration_since(written).ok());
    held(&said, age, |pid| {
        Path::new(&format!("/proc/{pid}")).exists()
    })
}

/// Whether a test call's file saying `said`, written `age` ago, holds a
/// call: it names one process, still `alive`, and was written within the
/// run's longest. A file whose age can't be told, or that says anything
/// else, holds none, so nothing left behind brakes builds for ever.
fn held(said: &str, age: Option<Duration>, alive: impl Fn(u32) -> bool) -> bool {
    let Ok(pid) = said.trim().parse::<u32>() else {
        return false;
    };
    pid > 0 && age.is_some_and(|age| age <= TEST_LONGEST) && alive(pid)
}

/// Reads pw-dump's arrays into `recording`, starting it again when it ends,
/// as it does when PipeWire restarts.
fn follow(pw_dump: &PathBuf, recording: &AtomicBool) {
    loop {
        match Command::new(pw_dump)
            .arg("--monitor")
            .arg("--no-colors")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(mut dump) => {
                if let Some(out) = dump.stdout.take() {
                    let mut heard = Recording::default();
                    let arrays = serde_json::Deserializer::from_reader(BufReader::new(out))
                        .into_iter::<Value>();
                    for array in arrays.map_while(Result::ok) {
                        heard.take(&array);
                        recording.store(heard.any(), Ordering::Relaxed);
                    }
                }
                let _ = dump.wait();
            }
            Err(error) => eprintln!("jobs-sorter: pw-dump wouldn't start: {error}"),
        }
        recording.store(false, Ordering::Relaxed);
        thread::sleep(AGAIN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A process every test takes as alive.
    const RUN: u32 = 4242;

    #[test]
    fn a_test_call_running_is_a_call() {
        let alive = |pid| pid == RUN;
        assert!(
            held("4242\n", Some(Duration::from_secs(30)), alive),
            "a fresh file naming a live run held no call"
        );
        assert!(
            held("4242", Some(TEST_LONGEST), alive),
            "a file as old as the run's longest held no call"
        );
    }

    #[test]
    fn a_test_calls_file_is_read_with_its_age_and_its_run() {
        let folder = std::env::temp_dir().join(format!("sorter-test-call-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("test-call");
        let missing = testing(&file);
        fs::write(&file, format!("{}\n", std::process::id())).unwrap();
        let running = testing(&file);
        let old = SystemTime::now() - TEST_LONGEST - Duration::from_mins(1);
        fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|opened| opened.set_modified(old))
            .unwrap();
        let stale = testing(&file);
        fs::remove_dir_all(&folder).unwrap();
        assert!(!missing, "no file held a call");
        assert!(running, "a fresh file naming this process held no call");
        assert!(!stale, "a file past the run's longest held a call");
    }

    #[test]
    fn what_a_test_call_left_behind_is_no_call() {
        let alive = |pid| pid == RUN;
        let fresh = Some(Duration::from_secs(30));
        assert!(
            !held("4242", Some(TEST_LONGEST + Duration::from_secs(1)), alive),
            "a file past the run's longest held a call"
        );
        assert!(!held("4243", fresh, alive), "a run gone held a call");
        assert!(!held("4242", None, alive), "a file of no age held a call");
        for said in ["", "0", "on", "4242 4243", "-4242"] {
            assert!(!held(said, fresh, |_| true), "{said:?} held a call");
        }
    }
}
