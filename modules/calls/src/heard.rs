//! Keeps whether a call is on in this account's PipeWire in a file, for
//! root's readers, which can read the account's runtime folder but
//! shouldn't become the account to ask its PipeWire themselves.
//!
//! ```text
//! calls-heard [FILE]
//! ```
//!
//! It follows `pw-dump --monitor`, counting a call as src/lib.rs does, and
//! writes `on` or `off` to FILE, `$XDG_RUNTIME_DIR/calls-heard` unless
//! named, as soon as PipeWire's graph has been read and again every
//! `WRITE_EVERY`, so a reader takes a file older than a few of those as
//! unsure. It ends when PipeWire goes, for systemd to start it again, and
//! leaves the file to go stale meanwhile rather than say no call is on.
//! The first time it writes, it says it's ready and how long that took,
//! the line health reads to stamp a restart as come up. Ready means the
//! file is being kept, not that a call already on has been heard: a fresh
//! follower says off until a recording has lasted `calls::STARTS_AFTER`.
//! The time it says is mostly PipeWire's, whose first graph it waits for.
//!
//! The shaper asked a-call-is-on as root, which became each account to run
//! pw-dump, and a PipeWire that hung left a pw-dump running for each ask,
//! as the account, that root's shaper couldn't stop (shaper hears calls
//! async's F1); here the account follows its own PipeWire, and a pw-dump
//! that hangs is its own.

use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs};

use calls::{Call, Recording};
use serde_json::Value;
use terminal_kit::{Exit, Failure, Help};

/// How often the file is written again while nothing changes, so a reader
/// can tell a follower that's stopped from one with nothing new to say.
const WRITE_EVERY: Duration = Duration::from_secs(2);

/// The file's name in the runtime folder, where the shaper looks.
const FILE: &str = "calls-heard";

/// How long one pw-dump is followed before a fresh one takes over. A
/// PipeWire that hangs sends nothing, as a quiet graph does, so only a
/// fresh dump that never gives its first array can tell them apart: until
/// it does, nothing is written, and the file goes stale for its readers
/// rather than keep saying what was heard before the hang (calls heard by
/// account round 1's F3).
const FRESH_EVERY: Duration = Duration::from_secs(60);

fn help() -> Help {
    Help::new(
        "calls-heard",
        "keeps whether a call is on in this account in a file",
    )
    .example("calls-heard", "what its user service runs")
    .example("calls-heard /run/user/1000/calls-heard", "into this file")
    .argument("[file]", "where it writes, $XDG_RUNTIME_DIR/calls-heard")
    .exit(
        Exit::Unavailable,
        "PipeWire went, or pw-dump wouldn't start",
    )
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let args: Vec<&str> = context.args.iter().map(String::as_str).collect();
        let file = match args.as_slice() {
            [] => default_file()?,
            [file] if !file.starts_with('-') => PathBuf::from(file),
            [word, ..] => {
                return Err(Failure::new(
                    Exit::Usage,
                    format!("it takes one file at most, not {word}"),
                )
                .try_this("calls-heard --help"));
            }
        };
        follow(&file)
    })
}

/// `$XDG_RUNTIME_DIR/calls-heard`, or why there's none.
fn default_file() -> Result<PathBuf, Failure> {
    env::var_os("XDG_RUNTIME_DIR")
        .map(|runtime| Path::new(&runtime).join(FILE))
        .ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                "XDG_RUNTIME_DIR isn't set, so it has nowhere to write",
            )
            .try_this("calls-heard /run/user/1000/calls-heard")
        })
}

/// Follows PipeWire's graph until it goes, keeping `file` written, with a
/// fresh pw-dump each `FRESH_EVERY`; it never ends well, since it's meant
/// to run on.
fn follow(file: &Path) -> Result<(), Failure> {
    let mut keeper = Keeper::default();
    let mut starting = Some(Instant::now());
    loop {
        keeper.renew();
        follow_one(
            file,
            &mut keeper,
            &mut starting,
            Instant::now() + FRESH_EVERY,
        )?;
    }
}

/// Follows one pw-dump until `until`, keeping `file` written by `keeper`;
/// it fails when PipeWire goes first. `starting` holds when the follower
/// started until its first write, which says it's ready and takes it.
fn follow_one(
    file: &Path,
    keeper: &mut Keeper,
    starting: &mut Option<Instant>,
    until: Instant,
) -> Result<(), Failure> {
    let gone = |what: &str| Failure::new(Exit::Unavailable, what.to_owned());
    let mut dump = Command::new("pw-dump")
        .arg("--monitor")
        .arg("--no-colors")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| gone("pw-dump wouldn't start").because(error.to_string()))?;
    let out = dump
        .stdout
        .take()
        .ok_or_else(|| gone("pw-dump gave nothing to read"))?;

    // pw-dump's arrays are read on a thread of their own, so the file is
    // written again on time between them.
    let (arrays, heard) = mpsc::channel();
    thread::spawn(move || {
        for array in serde_json::Deserializer::from_reader(BufReader::new(out)).into_iter::<Value>()
        {
            let Ok(array) = array else { break };
            if arrays.send(array).is_err() {
                break;
            }
        }
    });

    let ended = loop {
        let now = Instant::now();
        if now >= until {
            break false;
        }
        if let Some(said) = keeper.due(now) {
            match write(file, said) {
                Ok(()) => {
                    // Said and not checked: the file is the work, and a
                    // stderr that refuses the line mustn't end it.
                    if let Some(at) = starting.take() {
                        let _ = writeln!(io::stderr(), "<6>{}", ready(file, at.elapsed()));
                    }
                }
                Err(why) => eprintln!("<4>couldn't write {}: {why}", file.display()),
            }
        }
        let wait = keeper.wait(now).min(until.saturating_duration_since(now));
        match heard.recv_timeout(wait) {
            Ok(array) => keeper.take(&array, Instant::now()),
            Err(mpsc::RecvTimeoutError::Timeout) => keeper.step(Instant::now()),
            Err(mpsc::RecvTimeoutError::Disconnected) => break true,
        }
    };
    // Stopped before it's waited on, so one that hangs can't hold this.
    let _ = dump.kill();
    let _ = dump.wait();
    if ended {
        return Err(gone("PipeWire went"));
    }
    Ok(())
}

/// What's heard of the account's calls, and when the file was last
/// written: nothing is written until the graph's first array is read, so
/// a follower just started doesn't say no call is on before it knows.
struct Keeper {
    recording: Recording,
    call: Call,
    read: bool,
    written: Option<(bool, Instant)>,
}

impl Default for Keeper {
    fn default() -> Self {
        Keeper {
            recording: Recording::default(),
            call: Call::Off,
            read: false,
            written: None,
        }
    }
}

impl Keeper {
    /// Takes one of pw-dump's arrays heard at `now`.
    fn take(&mut self, array: &Value, now: Instant) {
        self.recording.take(array);
        self.read = true;
        self.step(now);
    }

    /// Starts over for a fresh pw-dump: nothing is written until its graph
    /// is read, while the call, which that graph only goes on with, is
    /// kept as it stands.
    fn renew(&mut self) {
        self.recording = Recording::default();
        self.read = false;
    }

    /// Steps the call at `now`, for one that starts or ends between arrays;
    /// a graph not yet read says nothing of it.
    fn step(&mut self, now: Instant) {
        if self.read {
            self.call.step(self.recording.any(), now);
        }
    }

    /// Whether a call is on as it stands, a call app reconnecting still in
    /// it.
    fn on(&self) -> bool {
        matches!(self.call, Call::On | Call::Ending(_))
    }

    /// What's to be written at `now`, if anything: once the graph is read,
    /// whether a call is on when it's changed or `WRITE_EVERY` has passed.
    fn due(&mut self, now: Instant) -> Option<bool> {
        if !self.read {
            return None;
        }
        let on = self.on();
        if let Some((said, at)) = self.written
            && said == on
            && now.saturating_duration_since(at) < WRITE_EVERY
        {
            return None;
        }
        self.written = Some((on, now));
        Some(on)
    }

    /// How long to wait at `now` for the next array: until the file is due
    /// again, or the call's own wait to start or end, whichever is sooner.
    /// Before the graph is read nothing is due, so it waits a whole while
    /// rather than none, which would spin a core for as long as a fresh
    /// pw-dump stays silent (calls heard by account round 2's F35).
    fn wait(&self, now: Instant) -> Duration {
        if !self.read {
            return WRITE_EVERY;
        }
        let again = self.written.map_or(WRITE_EVERY, |(_, at)| {
            WRITE_EVERY.saturating_sub(now.saturating_duration_since(at))
        });
        self.call.due(now).map_or(again, |due| due.min(again))
    }
}

/// The line said once `file` is first written, `took` after the start, in
/// the shape health reads as a service that came up.
fn ready(file: &Path, took: Duration) -> String {
    format!(
        "calls-heard: ready in {} ms, keeping {}",
        took.as_millis(),
        file.display()
    )
}

/// Writes `on` or `off` to `file`, whole: it's written beside and moved
/// over, so a reader never reads half of it.
fn write(file: &Path, on: bool) -> std::io::Result<()> {
    let fresh = file.with_extension("new");
    fs::write(&fresh, if on { "on\n" } else { "off\n" })?;
    fs::rename(&fresh, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A graph with one program recording from the microphone, or none.
    fn graph(recording: bool) -> Value {
        if !recording {
            return json!([]);
        }
        json!([{
            "id": 41,
            "type": "PipeWire:Interface:Node",
            "info": {
                "state": "running",
                "props": {
                    "media.class": "Stream/Input/Audio",
                    "application.process.binary": "chrome",
                }
            }
        }])
    }

    // A follower just started hasn't read the graph, so it says nothing
    // rather than no call; once read, it says so at once.
    #[test]
    fn nothing_is_written_before_the_graph_is_read() {
        let (mut keeper, start) = (Keeper::default(), Instant::now());
        assert_eq!(keeper.due(start), None, "written before the graph was read");
        keeper.take(&graph(false), start);
        assert_eq!(keeper.due(start), Some(false));
    }

    // Unchanged, the file is written again every WRITE_EVERY, and not
    // between, so a reader can tell a stopped follower by its age.
    #[test]
    fn an_unchanged_answer_is_written_again_every_while() {
        let (mut keeper, start) = (Keeper::default(), Instant::now());
        keeper.take(&graph(false), start);
        assert_eq!(keeper.due(start), Some(false));
        assert_eq!(keeper.due(start + WRITE_EVERY / 2), None, "written early");
        assert_eq!(keeper.wait(start + WRITE_EVERY / 2), WRITE_EVERY / 2);
        assert_eq!(keeper.due(start + WRITE_EVERY), Some(false), "not again");
    }

    // A program recording counts as a call once it has gone on for
    // calls::STARTS_AFTER, and that's written as soon as it does.
    #[test]
    fn a_call_is_written_once_its_recording_goes_on() {
        let (mut keeper, start) = (Keeper::default(), Instant::now());
        keeper.take(&graph(true), start);
        assert_eq!(
            keeper.due(start),
            Some(false),
            "a moment's recording is a call"
        );
        let on = start + calls::STARTS_AFTER;
        keeper.step(on);
        assert_eq!(
            keeper.due(on),
            Some(true),
            "a call that went on wasn't written"
        );
    }

    // A fresh pw-dump writes nothing until its graph is read, so one that
    // hangs lets the file go stale, and a call on before it stays on
    // meanwhile rather than ending for a graph not yet seen.
    #[test]
    fn a_fresh_dump_writes_nothing_until_its_graph_is_read() {
        let (mut keeper, start) = (Keeper::default(), Instant::now());
        keeper.take(&graph(true), start);
        let on = start + calls::STARTS_AFTER;
        keeper.step(on);
        assert_eq!(keeper.due(on), Some(true), "the call wasn't heard");
        keeper.renew();
        let later = on + WRITE_EVERY * 10;
        keeper.step(later);
        assert_eq!(
            keeper.due(later),
            None,
            "written before the fresh graph was read"
        );
        assert_eq!(
            keeper.wait(later),
            WRITE_EVERY,
            "waiting on a silent fresh dump would spin"
        );
        keeper.take(&graph(true), later);
        assert_eq!(
            keeper.due(later),
            Some(true),
            "the call ended across a fresh dump"
        );
    }

    // A fresh dump forgets the old graph, so a recording gone while
    // PipeWire hung ends the call rather than holding it on for good
    // (calls heard by account round 3's F66).
    #[test]
    fn a_fresh_dump_forgets_a_recording_gone_meanwhile() {
        let (mut keeper, start) = (Keeper::default(), Instant::now());
        keeper.take(&graph(true), start);
        let on = start + calls::STARTS_AFTER;
        keeper.step(on);
        assert_eq!(keeper.due(on), Some(true), "the call wasn't heard");
        keeper.renew();
        let fresh = on + WRITE_EVERY;
        keeper.take(&graph(false), fresh);
        let ended = fresh + calls::ENDS_AFTER + Duration::from_secs(1);
        keeper.step(ended);
        assert_eq!(
            keeper.due(ended),
            Some(false),
            "a recording the fresh graph lacks kept the call on"
        );
    }

    // The ready line says how long the start took in the words health's
    // reading of the journal looks for, ahead of the file's name.
    #[test]
    fn the_ready_line_says_how_long_the_start_took() {
        let line = ready(
            Path::new("/run/user/1000/calls-heard"),
            Duration::from_millis(37),
        );
        assert_eq!(
            line, "calls-heard: ready in 37 ms, keeping /run/user/1000/calls-heard",
            "the ready line isn't in the shape health reads"
        );
    }

    // The file is replaced whole, and says the word a reader matches.
    #[test]
    fn the_file_says_on_or_off() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join(FILE);
        write(&file, true).expect("written");
        assert_eq!(fs::read_to_string(&file).expect("read"), "on\n");
        write(&file, false).expect("written");
        assert_eq!(fs::read_to_string(&file).expect("read"), "off\n");
        assert!(
            !file.with_extension("new").exists(),
            "the fresh copy was left"
        );
    }
}
