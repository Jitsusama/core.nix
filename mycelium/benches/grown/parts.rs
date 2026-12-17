//! One realm run as parts, a part to a machine, so its nodes have a
//! network between them: what every part is given alike, and what
//! each makes of it.
//!
//! Each part is given the same file and makes the same cells and the
//! same day from the same seeds; worker `w` runs on part `w` modulo
//! how many parts there are, and each part starts its own workers'
//! nodes, holds its own cells and does what its own cells do, at the
//! times the day sets from one begin. The first part alone runs the
//! person's node.
//!
//! A link to a worker on another part's machine is dialled by the
//! program the file names, as `ssh` is: given the peer, the worker's
//! name and the realm. What answers there is the far part's
//! [`Parts::far_link_laid`], the one command a key between the
//! machines is held to (`far-link.sh`). Beside a link it takes two
//! words, and by them the parts keep step with no clock set
//! beforehand: each part says it is `ready` once its workers' nodes
//! are linked, and the first, once every other is and the person's
//! node holds every cell, tells each when the hold is to `begin`.
//! A part is ready until its hold is read, and none stops its nodes
//! while another is, so no part reads a link ended by another's end.

use std::cell::Cell;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::bounds::Measure;
use crate::home::REALM;

/// How long another part is waited on: to be ready, or to say when
/// the hold begins.
pub const READY_WITHIN: Duration = Duration::from_secs(1800);

/// How long before the hold begins the first part says when, and how
/// much longer for each cell of the realm: every part has its cells'
/// watches still to open.
const AHEAD: (Duration, Duration) = (Duration::from_secs(30), Duration::from_millis(5));

/// How much further on, or how long ago, a part takes the begin it
/// is told than the first part sets one: the telling's own time, and
/// how far two machines' clocks may be apart.
const TOLD_WITHIN: Duration = Duration::from_secs(120);

/// How long a part whose hold is read waits on the others' before it
/// stops its nodes.
const OVER_WITHIN: Duration = Duration::from_secs(300);

/// The command a dial from another part's machine runs, each `@NAME@`
/// to be filled.
const FAR_LINK: &str = include_str!("far-link.sh");

/// How long before its hold the first part says when, for a realm of
/// `cells` cells.
fn ahead(cells: usize) -> Duration {
    AHEAD.0 + AHEAD.1 * u32::try_from(cells).unwrap_or(u32::MAX)
}

/// What the command on another part's machine ended with, in words.
fn answer(status: Option<i32>) -> String {
    match status {
        Some(75) => "its nodes were not linked yet".to_owned(),
        Some(69) => "the run that laid its command had ended".to_owned(),
        Some(127) => "no command was laid there".to_owned(),
        Some(255) => "its machine was not reached".to_owned(),
        Some(status) => format!("its command ended with status {status}"),
        None => "the dial was killed".to_owned(),
    }
}

/// Writes `file` as `said` only where nothing is, so never through a
/// link another account laid in its place.
fn written_new(file: &Path, said: &str) -> io::Result<()> {
    let named = |error: io::Error| io::Error::other(format!("{}: {error}", file.display()));
    let mut new = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)
        .map_err(named)?;
    new.write_all(said.as_bytes()).map_err(named)
}

/// What every part is given alike, as the file says it.
#[derive(Deserialize)]
struct Given {
    /// Each part's machine in the parts' order, as the program that
    /// reaches it names it.
    peers: Vec<String>,
    /// The program that reaches a peer, by its whole path, and the
    /// words it is given before the peer.
    ssh: Vec<String>,
}

/// When the hold begins, on every part alike.
#[derive(Clone, Copy)]
pub struct Begin {
    /// As this process counts time.
    pub at: Instant,
    /// By the clock, in milliseconds since the epoch.
    pub clock: u64,
}

impl Begin {
    /// The begin `seconds` since the epoch, as this process counts
    /// time.
    fn at_clock(seconds: u64) -> Self {
        let clock = Duration::from_secs(seconds);
        let now = Instant::now();
        let at = match (UNIX_EPOCH + clock).duration_since(SystemTime::now()) {
            Ok(ahead) => now + ahead,
            // Already past: as far back as this process can count.
            Err(behind) => now.checked_sub(behind.duration()).unwrap_or(now),
        };
        Self {
            at,
            clock: u64::try_from(clock.as_millis()).unwrap_or(u64::MAX),
        }
    }

    /// Waits for the hold to begin, and says how long after it this
    /// part stood ready, which is none where it waited.
    pub fn awaited(self) -> Measure {
        let now = Instant::now();
        let late = now.saturating_duration_since(self.at);
        thread::sleep(self.at.saturating_duration_since(now));
        Measure::said(
            "rig",
            "this part stood ready this long after its hold was to begin",
            late.as_secs_f64(),
            "s",
        )
        .within(
            0.0,
            "a part that is late does in a burst what the day set for the time it missed, \
             and its cells miss what the others wrote meanwhile",
        )
    }
}

/// Which part of a realm this run is, and what all its parts share.
pub struct Parts {
    part: usize,
    given: Given,
    far_link: PathBuf,
    /// What every part of one realm is asked alike, in one word.
    agreed: String,
    /// The second its hold began, once it is told.
    begun: Cell<Option<u64>>,
}

impl Drop for Parts {
    /// However the run ends, no command of it is left for a dial.
    fn drop(&mut self) {
        self.far_link_gone();
    }
}

impl Parts {
    /// Part `part` of those `file` names, which lays the command a
    /// dial from another part's machine runs at `far_link`, in a
    /// folder that is this account's alone, and answers `ready` only
    /// to a part asked the same realm, which `agreed` names in one
    /// word. What an earlier run left at `far_link` is taken away.
    pub fn read(file: &Path, part: usize, far_link: PathBuf, agreed: String) -> io::Result<Self> {
        let given: Given = serde_json::from_slice(&fs::read(file)?)?;
        if part >= given.peers.len() {
            return Err(io::Error::other(format!(
                "part {part} of {} named in {}",
                given.peers.len(),
                file.display()
            )));
        }
        // A worker's node finds a stand-in first where it looks for
        // `ssh`, so a bare name here would run that, not the program.
        let whole = given.ssh.first().is_some_and(|ssh| ssh.starts_with('/'));
        let quoted = given.ssh.iter().chain(&given.peers);
        let unquoted = |word: &str| !word.contains('\'');
        if !whole || !quoted.clone().all(|word| unquoted(word)) {
            return Err(io::Error::other(
                "the program that reaches a peer is named by its whole path, and neither \
                 its words nor a peer holds a quote",
            ));
        }
        if !far_link.to_str().is_some_and(unquoted) {
            return Err(io::Error::other(
                "where the command a dial runs is laid is named in words with no quote",
            ));
        }
        let plain = |letter: char| letter.is_ascii_alphanumeric() || "-.".contains(letter);
        if !agreed.chars().all(plain) {
            return Err(io::Error::other(format!(
                "{agreed} is no one word for what the parts are asked alike"
            )));
        }
        let parts = Self {
            part,
            given,
            far_link,
            agreed,
            begun: Cell::new(None),
        };
        // Found now, not once every node is started: a folder that
        // can't be written, and what a run that was killed left.
        parts.far_link_gone();
        let tried = parts.said("laying");
        written_new(&tried, "")?;
        fs::remove_file(tried)?;
        Ok(parts)
    }

    /// The second since the epoch this part's hold began, once told.
    pub fn begun(&self) -> Option<u64> {
        self.begun.get()
    }

    /// How many parts the realm is run as.
    pub fn of(&self) -> usize {
        self.given.peers.len()
    }

    /// Which of them this is.
    pub fn part(&self) -> usize {
        self.part
    }

    /// Whether this is the part that runs the person's node.
    pub fn first(&self) -> bool {
        self.part == 0
    }

    /// Whether worker `machine`'s node runs on this part's machine.
    pub fn here(&self, machine: usize) -> bool {
        machine % self.of() == self.part
    }

    /// The words that reach the part worker `machine` runs on.
    fn reaching(&self, machine: usize) -> Vec<&str> {
        let peer = &self.given.peers[machine % self.of()];
        self.given
            .ssh
            .iter()
            .chain(std::iter::once(peer))
            .map(String::as_str)
            .collect()
    }

    /// A way to the worker `name` whose node runs on another part's
    /// machine: a program a node runs for its link, which dials that
    /// machine and says which worker and realm it wants.
    pub fn way_to(&self, machine: usize, name: &str) -> String {
        let words: Vec<String> = self
            .reaching(machine)
            .iter()
            .map(|word| format!("'{word}'"))
            .collect();
        format!(
            "#!/bin/sh\n[ \"$1\" = link ] || exit 0\nexec {} {name} \"$3\"\n",
            words.join(" ")
        )
    }

    /// The file beside the command a dial runs that says `what`.
    fn said(&self, what: &str) -> PathBuf {
        let mut named = self.far_link.clone().into_os_string();
        named.push(".");
        named.push(what);
        PathBuf::from(named)
    }

    /// Lays the command a dial from another part's machine runs
    /// (`far-link.sh`). It takes two words and refuses anything else:
    /// a worker's name and the realm, for which it runs that worker's
    /// way in `here`, where only the workers of this part's machine
    /// have one; `ready` and the word for what every part is asked
    /// alike, which it answers while this part says it is
    /// ([`Parts::ready`], [`Parts::over`]); or `begin` and a second
    /// since the epoch, which it keeps once for this part to read
    /// ([`Parts::begin`]). It answers only while this process lives.
    pub fn far_link_laid(&self, here: &Path) -> io::Result<()> {
        let Some(here) = here.to_str().filter(|here| !here.contains('\'')) else {
            return Err(io::Error::other(
                "the folder a realm is laid in is named in words with no quote",
            ));
        };
        self.far_link_gone();
        let said = FAR_LINK
            .replace("@PID@", &std::process::id().to_string())
            .replace("@AGREED@", &self.agreed)
            .replace("@READY@", &self.said("ready").display().to_string())
            .replace("@BEGIN@", &self.said("begin").display().to_string())
            .replace("@REALM@", REALM)
            .replace("@HERE@", here);
        // Renamed into place, so a dial never runs half of it.
        let staged = self.said("laying");
        written_new(&staged, &said)?;
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o700))?;
        fs::rename(staged, &self.far_link)
    }

    /// Takes away the command a dial from another machine runs and
    /// what it kept, so none reaches a realm whose nodes are stopped.
    pub fn far_link_gone(&self) {
        for gone in [
            self.far_link.clone(),
            self.said("ready"),
            self.said("begin"),
            self.said("laying"),
        ] {
            // One never laid is as gone as one removed.
            let _ = fs::remove_file(gone);
        }
    }

    /// Runs the command on part `part`'s machine with `words`, and
    /// says what it ended with, none where a signal ended the dial.
    fn asked(&self, part: usize, words: &[&str]) -> io::Result<Option<i32>> {
        let reaching = self.reaching(part);
        let Some((program, rest)) = reaching.split_first() else {
            return Ok(None);
        };
        let answered = Command::new(program)
            .args(rest)
            .args(words)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        Ok(answered.code())
    }

    /// The parts that are not this one.
    fn others(&self) -> impl Iterator<Item = usize> {
        (0..self.of()).filter(|&part| part != self.part)
    }

    /// Says this part's workers' nodes are started and linked, and as
    /// the first part waits until every other part says so of the
    /// same realm, saying each minute which it waits on and why. A
    /// part asked another realm ends the wait at once.
    pub fn ready(&self) -> io::Result<()> {
        written_new(&self.said("ready"), "")?;
        if !self.first() {
            return Ok(());
        }
        let begun = Instant::now();
        let mut said = begun;
        for part in self.others() {
            loop {
                let status = self.asked(part, &["ready", &self.agreed])?;
                match status {
                    Some(0) => break,
                    Some(65) => {
                        return Err(io::Error::other(format!(
                            "part {part} is asked another realm than this ({}): every part \
                             is given the same cells, hold, day and workers beside",
                            self.agreed
                        )));
                    }
                    _ => {}
                }
                if begun.elapsed() > READY_WITHIN {
                    return Err(io::Error::other(format!(
                        "part {part} had not said its nodes linked after {} s: asked last, {}",
                        READY_WITHIN.as_secs(),
                        answer(status)
                    )));
                }
                if said.elapsed() > Duration::from_secs(60) {
                    println!("waiting on part {part}: {}", answer(status));
                    said = Instant::now();
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
        Ok(())
    }

    /// Says this part's hold is read, and waits a while until every
    /// other part's is: a part that stopped its nodes sooner would
    /// end links another part is still counting.
    pub fn over(&self) {
        // One never said is as gone as one removed.
        let _ = fs::remove_file(self.said("ready"));
        let begun = Instant::now();
        let held = |part| matches!(self.asked(part, &["ready", &self.agreed]), Ok(Some(0)));
        while begun.elapsed() < OVER_WITHIN && self.others().any(held) {
            thread::sleep(Duration::from_secs(2));
        }
    }

    /// When the hold of a realm of `cells` cells begins: as the first
    /// part, a while from now, told to every other; as another, what
    /// the first tells, waited for, and refused where it is further
    /// from now than the first part sets one.
    pub fn begin(&self, cells: usize) -> io::Result<Begin> {
        let now = || {
            let since = SystemTime::now().duration_since(UNIX_EPOCH);
            since.map_or(0, |since| since.as_secs())
        };
        if self.first() {
            let seconds = now() + ahead(cells).as_secs();
            for part in self.others() {
                let status = self.asked(part, &["begin", &seconds.to_string()])?;
                if status != Some(0) {
                    return Err(io::Error::other(format!(
                        "part {part} did not take when the hold begins: {}",
                        answer(status)
                    )));
                }
            }
            self.begun.set(Some(seconds));
            return Ok(Begin::at_clock(seconds));
        }
        let waited = Instant::now();
        loop {
            // Whole once its line is ended; half written, read again.
            let told = fs::read_to_string(self.said("begin")).unwrap_or_default();
            let told: Option<u64> = told.strip_suffix('\n').and_then(|told| told.parse().ok());
            if let Some(seconds) = told {
                let (now, slack) = (now(), TOLD_WITHIN.as_secs());
                if seconds > now + ahead(cells).as_secs() + slack || seconds + slack < now {
                    return Err(io::Error::other(format!(
                        "the hold was told to begin at {seconds}, and it is {now} here: \
                         further off than the first part sets one, or than clocks that \
                         agree are apart"
                    )));
                }
                self.begun.set(Some(seconds));
                return Ok(Begin::at_clock(seconds));
            }
            if waited.elapsed() > READY_WITHIN {
                return Err(io::Error::other(format!(
                    "the first part had not said when the hold begins after {} s",
                    READY_WITHIN.as_secs()
                )));
            }
            thread::sleep(Duration::from_millis(200));
        }
    }
}
