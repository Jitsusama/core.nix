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
//! machines is held to. Beside a link it takes two words, and by them
//! the parts keep step with no clock set beforehand: each part says
//! it is `ready` once its workers' nodes are linked, and the first,
//! once every other is and the person's node holds every cell, tells
//! each when the hold is to `begin`.

use std::fs;
use std::io;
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
}

impl Parts {
    /// Part `part` of those `file` names, which lays the command a
    /// dial from another part's machine runs at `far_link`.
    pub fn read(file: &Path, part: usize, far_link: PathBuf) -> io::Result<Self> {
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
        Ok(Self {
            part,
            given,
            far_link,
        })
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

    /// Lays the command a dial from another part's machine runs. It
    /// takes two words and refuses anything else: a worker's name and
    /// the realm, for which it runs that worker's way in `here`,
    /// where only the workers of this part's machine have one;
    /// `ready` and how many machines the realm is spread over, which
    /// it answers once this part says it is ([`Parts::ready`]); or
    /// `begin` and a second since the epoch, which it keeps for this
    /// part to read ([`Parts::begin`]).
    pub fn far_link_laid(&self, here: &Path, machines: usize) -> io::Result<()> {
        self.far_link_gone();
        let said = format!(
            "#!/bin/sh\nset -f\nset -- $SSH_ORIGINAL_COMMAND\n\
             [ \"$#\" -eq 2 ] || exit 64\n\
             case \"$1\" in\n\
             ready) [ \"$2\" = {machines} ] && [ -e '{ready}' ] && exit 0; exit 75 ;;\n\
             begin) case \"$2\" in ''|*[!0-9]*) exit 64 ;; esac\n\
             echo \"$2\" > '{begin}'; exit ;;\n\
             tern-[0-9][0-9][0-9][0-9]) ;;\n\
             *) exit 64 ;;\n\
             esac\n\
             [ \"$2\" = {REALM} ] || exit 64\n\
             [ -x '{here}'/\"$1\" ] || exit 69\n\
             exec '{here}'/\"$1\" link \"$1\" \"$2\"\n",
            here = here.display(),
            ready = self.said("ready").display(),
            begin = self.said("begin").display(),
        );
        // Renamed into place, so a dial never runs half of it.
        let staged = self.said("laying");
        fs::write(&staged, said)?;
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
        ] {
            // One never laid is as gone as one removed.
            let _ = fs::remove_file(gone);
        }
    }

    /// Runs the command on part `part`'s machine with `words`, and
    /// says whether it answered well.
    fn asked(&self, part: usize, words: &[&str]) -> io::Result<bool> {
        let reaching = self.reaching(part);
        let Some((program, rest)) = reaching.split_first() else {
            return Ok(false);
        };
        let answered = Command::new(program)
            .args(rest)
            .args(words)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        Ok(answered.success())
    }

    /// The parts that are not this one.
    fn others(&self) -> impl Iterator<Item = usize> {
        (0..self.of()).filter(|&part| part != self.part)
    }

    /// Says this part's workers' nodes are started and linked, and as
    /// the first part waits until every other part says so of a realm
    /// spread over `machines` machines.
    pub fn ready(&self, machines: usize) -> io::Result<()> {
        fs::write(self.said("ready"), "")?;
        if !self.first() {
            return Ok(());
        }
        let begun = Instant::now();
        let asked = machines.to_string();
        for part in self.others() {
            while !self.asked(part, &["ready", &asked])? {
                if begun.elapsed() > READY_WITHIN {
                    return Err(io::Error::other(format!(
                        "part {part} had not said its nodes linked after {} s",
                        READY_WITHIN.as_secs()
                    )));
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
        Ok(())
    }

    /// When the hold of a realm of `cells` cells begins: as the first
    /// part, a while from now, told to every other; as another, what
    /// the first tells, waited for.
    pub fn begin(&self, cells: usize) -> io::Result<Begin> {
        if self.first() {
            let ahead = AHEAD.0 + AHEAD.1 * u32::try_from(cells).unwrap_or(u32::MAX);
            let clock = SystemTime::now() + ahead;
            let seconds = clock
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs());
            for part in self.others() {
                if !self.asked(part, &["begin", &seconds.to_string()])? {
                    return Err(io::Error::other(format!(
                        "part {part} did not take when the hold begins"
                    )));
                }
            }
            return Ok(Begin::at_clock(seconds));
        }
        let waited = Instant::now();
        loop {
            // Whole once its line is ended; half written, read again.
            let told = fs::read_to_string(self.said("begin")).unwrap_or_default();
            if let Some(seconds) = told.strip_suffix('\n').and_then(|told| told.parse().ok()) {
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
