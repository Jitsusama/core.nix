//! The ends of lanes elsewhere a node relayed, and the goings it saw
//! were a move on, kept past its own life in one file, so a node
//! started again tells of neither as a lane lost
//! ([`crate::node::ended::lost`]).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::{fs, io};

use crate::forage;

/// How long an end this node relayed is kept: two days, twice as long
/// as an end may still be told, so none it relayed is told by a node
/// started since.
pub const RELAYED_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(48);

/// How long after an end was noted its hold is seen standing before
/// the note is let go: ten minutes, as a going settles before it is
/// told ([`crate::node::ended::lost::SETTLED_AFTER`]), and far past
/// the grace an end gives a hold ([`crate::hold::end::GRACE`]).
const STOOD_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// How many of this node's looks, one after another, see a hold
/// standing before the note of its end is let go: ten, at a look a
/// minute. Looks are counted, since one look may read a presence
/// its machine's link has yet to take away: where this machine
/// slept, was stopped or had its clock stepped, [`STOOD_AFTER`] is
/// past by its clock at the first look after, with the going of a
/// hold truly ended still unheard. That first look after is one of
/// a new run ([`LOOKS_APART`]).
const STOOD_LOOKS: u32 = 10;

/// How long after the look before it a look still counts on: two
/// minutes, twice what lies between two looks of a node that runs.
/// A look later than that, or one before the last by this machine's
/// clock, comes after a sleep, a stop or a step of the clock, and
/// is the look that may read what is there no more: every count
/// starts again with it, and it is the first of the new run. A
/// node with one such look in each [`STOOD_LOOKS`] lets no note
/// go, and keeps each for [`RELAYED_FOR`].
const LOOKS_APART: jiff::SignedDuration = jiff::SignedDuration::from_mins(2);

/// How long a going kept as a move on is kept: eight days, past the
/// week a store keeps what a session last said as it went.
const WENT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(192);

/// The most the file of relayed ends is read to, in bytes.
const RELAYED_MOST: u64 = 8 << 20;

/// When a node on this machine first kept word of lost lanes, and the
/// ends of holds elsewhere this node and those before it relayed
/// since, by machine and held id with when. Where it names a file
/// they are kept there past the node's life, a line each after the
/// line that says `first`: until 7 December 2026 the ends relayed were
/// kept for a node's life alone, so a node started again told each
/// starter of every lane it had ended on purpose in the last day, as
/// ended with no end asked.
#[derive(Debug)]
pub struct Relayed {
    first: jiff::Timestamp,
    /// Each end relayed, by machine and hold.
    ends: Mutex<HashMap<(String, String), Noted>>,
    /// When this node last looked for them standing, which no file
    /// keeps: a node started again has looked at none.
    looked: Mutex<Option<jiff::Timestamp>>,
    /// The goings that were a move on, by machine and session: the
    /// `at` of what the session last said there, and when it was
    /// seen standing on another machine after.
    went: Mutex<HashMap<(String, String), (String, jiff::Timestamp)>>,
    /// Where they are kept.
    kept: Option<PathBuf>,
}

/// What is kept of an end relayed: when, at how many of this node's
/// looks running its hold was seen standing since, which no file
/// keeps, and whether it went to the link unanswered.
type Noted = (jiff::Timestamp, u32, bool);

/// A line of the file of relayed ends.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum Line {
    /// When the file was first kept.
    First { first: jiff::Timestamp },
    /// An end relayed: the hold, its machine and when, and that no
    /// answer came to it, left out of one its machine answered.
    End {
        machine: String,
        held: String,
        at: jiff::Timestamp,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        unanswered: bool,
    },
    /// A going that was a move on: the session, the machine it left,
    /// the `at` of what it last said there, and when it was seen.
    Went {
        machine: String,
        session: String,
        said: String,
        at: jiff::Timestamp,
    },
}

impl Relayed {
    /// None relayed, first kept at `now`, and kept in `file` from
    /// here on where one is named.
    #[must_use]
    pub fn since(now: jiff::Timestamp, file: Option<PathBuf>) -> Self {
        Self {
            first: now,
            ends: Mutex::default(),
            looked: Mutex::default(),
            went: Mutex::default(),
            kept: file,
        }
    }

    /// What `file` keeps, and kept there from here on. Where nothing
    /// stands at `file` it is first kept at `now`, and written at
    /// once, so the node started next reads the same; where the
    /// folder it would stand in isn't there either it is written
    /// with the first end noted, and no error. A line that doesn't
    /// read as one is passed over. It is read where it is a
    /// plain file of [`RELAYED_MOST`] bytes at most, never through a
    /// link.
    ///
    /// # Errors
    ///
    /// Where the file is there and can't be read so or says no
    /// `first`, or isn't there and can't be written, naming it: its
    /// caller keeps it as first kept at `now`, which tells of less.
    pub fn kept_in(file: PathBuf, now: jiff::Timestamp) -> io::Result<Self> {
        let unread =
            |file: &Path, why: &str| io::Error::other(format!("{:?} {why}", file.display()));
        let Some(bytes) = forage::read_at_most(&file, RELAYED_MOST) else {
            return match fs::symlink_metadata(&file) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    // Where its folder isn't there, neither is the book
                    // of starts kept in it, so this node knows no cell
                    // to tell of anything: it is written with the
                    // first end noted, once the folder is made.
                    let unmade = file.parent().is_some_and(|folder| {
                        fs::symlink_metadata(folder)
                            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
                    });
                    let kept = Self::since(now, Some(file));
                    if unmade {
                        return Ok(kept);
                    }
                    kept.write().map(|()| kept)
                }
                _ => Err(unread(&file, "is no plain file of eight mebibytes at most")),
            };
        };
        let (mut first, mut ends, mut went) = (None, HashMap::new(), HashMap::new());
        let lines = bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.trim_ascii().is_empty());
        for line in lines {
            match serde_json::from_slice::<Line>(line) {
                Ok(Line::First { first: said }) => first = first.or(Some(said)),
                Ok(Line::End {
                    machine,
                    held,
                    at,
                    unanswered,
                }) => {
                    ends.insert((machine, held), (at, 0, unanswered));
                }
                Ok(Line::Went {
                    machine,
                    session,
                    said,
                    at,
                }) => {
                    went.insert((machine, session), (said, at));
                }
                Err(_) => {}
            }
        }
        let first = first.ok_or_else(|| unread(&file, "says no first"))?;
        Ok(Self {
            first,
            ends: Mutex::new(ends),
            looked: Mutex::new(None),
            went: Mutex::new(went),
            kept: Some(file),
        })
    }

    /// When a node on this machine first kept this.
    #[must_use]
    pub fn first(&self) -> jiff::Timestamp {
        self.first
    }

    /// Notes at `now` an end of the hold `held` on `machine` that
    /// this node relayed and that machine took, lets go those older
    /// than [`RELAYED_FOR`], and writes the rest to its file.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: the end is kept
    /// for this node's life all the same.
    pub fn noted(&self, machine: &str, held: &str, now: jiff::Timestamp) -> io::Result<()> {
        self.kept((machine, held), now, false)
    }

    /// Notes an end of the hold `held` on `machine` that this node
    /// asked at `asked` and that went to the link unanswered, as
    /// [`Self::noted`] notes one that machine took. The hold may
    /// have ended or may run on, so it is kept apart from an end
    /// answered ([`Self::unanswered`]) until one is
    /// ([`Self::noted`]); an end that machine answered since
    /// [`RELAYED_FOR`] before stays answered.
    ///
    /// # Errors
    ///
    /// As [`Self::noted`].
    pub fn asked(&self, machine: &str, held: &str, asked: jiff::Timestamp) -> io::Result<()> {
        self.kept((machine, held), asked, true)
    }

    /// Keeps an end of `held` on `machine` at `now`, as one that
    /// went `unanswered` or not, and writes what is kept.
    fn kept(
        &self,
        (machine, held): (&str, &str),
        now: jiff::Timestamp,
        unanswered: bool,
    ) -> io::Result<()> {
        {
            let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
            ends.retain(|_, (at, ..)| now.duration_since(*at).abs() <= RELAYED_FOR);
            let end = (machine.to_owned(), held.to_owned());
            let answered = ends.get(&end).is_some_and(|(.., unanswered)| !unanswered);
            ends.insert(end, (now, 0, unanswered && !answered));
        }
        self.write()
    }

    /// When this node asked the end of the hold `held` on `machine`
    /// that it keeps as gone to the link unanswered, within
    /// [`RELAYED_FOR`] of `now`, either side; none where it keeps no
    /// end of that hold, or one its machine answered.
    #[must_use]
    pub fn unanswered(
        &self,
        machine: &str,
        held: &str,
        now: jiff::Timestamp,
    ) -> Option<jiff::Timestamp> {
        self.ends
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(machine.to_owned(), held.to_owned()))
            .filter(|(at, _, unanswered)| {
                *unanswered && now.duration_since(*at).abs() <= RELAYED_FOR
            })
            .map(|(at, ..)| *at)
    }

    /// Whether an end of the hold `held` on `machine` is kept as
    /// relayed within [`RELAYED_FOR`] of `now`, either side. Until 8
    /// December 2026 how old one was went unread but as another was
    /// noted, so on a node that relays few a note outlasted its two
    /// days, and a hold lost long after was told to nobody.
    #[must_use]
    pub fn relayed(&self, machine: &str, held: &str, now: jiff::Timestamp) -> bool {
        self.ends
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(machine.to_owned(), held.to_owned()))
            .is_some_and(|(at, ..)| now.duration_since(*at).abs() <= RELAYED_FOR)
    }

    /// Takes one look at `standing`, the holds elsewhere a session
    /// runs in at `now` by machine and held id, and lets go the end
    /// noted of each that was noted [`STOOD_AFTER`] or more before
    /// and has stood at this look and each of the [`STOOD_LOOKS`]
    /// less one before it, each after the first of them no more
    /// than [`LOOKS_APART`] after the one before and not before it,
    /// and writes the rest. An end takes its
    /// hold within seconds, so one that stands that long after was
    /// ended by none this node relayed: the link dropped it, or its
    /// machine refused it too late to be heard. It answers those let
    /// go, and whether the file took it; they are let go for this
    /// node's life all the same. On 8 December 2026, until this,
    /// one look did it: a presence not yet taken away, read once by
    /// a node that slept through those minutes, let go the note of
    /// an end that took, and its lane was told as lost. Until later
    /// that day the count ran on through such a sleep, so that look
    /// could be the tenth. A look after a gap is the first of a new
    /// ten, and the log says so where a count is thrown away by it:
    /// a node with one late look in each ten lets no note go, and
    /// until that was said nothing told why. One task looks, once a
    /// minute, so the two locks here are taken by one caller at a
    /// time.
    pub fn stood<'a>(
        &self,
        standing: impl Iterator<Item = (&'a str, &'a str)>,
        now: jiff::Timestamp,
    ) -> (Vec<(String, String)>, io::Result<()>) {
        let mut stood = Vec::new();
        let before = (self.looked.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .replace(now);
        let since = before.map(|before| now.duration_since(before));
        let apart = since.is_some_and(|since| since.is_negative() || since > LOOKS_APART);
        let mut again = 0_usize;
        {
            let mut ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
            if ends.is_empty() {
                return (stood, Ok(()));
            }
            let standing: HashSet<(&str, &str)> = standing.collect();
            ends.retain(|(machine, held), (at, looks, _)| {
                if !standing.contains(&(machine.as_str(), held.as_str())) {
                    *looks = 0;
                    return true;
                }
                again += usize::from(apart && *looks > 0);
                *looks = if apart { 1 } else { looks.saturating_add(1) };
                let long = *looks >= STOOD_LOOKS && now.duration_since(*at) >= STOOD_AFTER;
                if long {
                    stood.push((machine.clone(), held.clone()));
                }
                !long
            });
            stood.sort();
        }
        if let (Some(since), true) = (since, again > 0) {
            said_again(since, again);
        }
        let written = if stood.is_empty() {
            Ok(())
        } else {
            self.write()
        };
        (stood, written)
    }

    /// Notes at `now` that `session`, which last said `said` on
    /// `machine` as it went from there, stands on another machine, so
    /// that going was a move on. Those older than [`WENT_FOR`] are let
    /// go, and the rest written where this one is new.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: the going is kept
    /// for this node's life all the same.
    pub fn went_on(
        &self,
        (machine, session): (&str, &str),
        said: &str,
        now: jiff::Timestamp,
    ) -> io::Result<()> {
        {
            let mut went = self.went.lock().unwrap_or_else(PoisonError::into_inner);
            let key = (machine.to_owned(), session.to_owned());
            if went.get(&key).is_some_and(|(kept, _)| kept == said) {
                return Ok(());
            }
            went.retain(|_, (_, at)| now.duration_since(*at).abs() <= WENT_FOR);
            went.insert(key, (said.to_owned(), now));
        }
        self.write()
    }

    /// Whether `session`'s going from `machine`, where it last said
    /// `said`, is kept as a move on.
    #[must_use]
    pub fn moved_on(&self, machine: &str, session: &str, said: &str) -> bool {
        self.went
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(machine.to_owned(), session.to_owned()))
            .is_some_and(|(kept, _)| kept == said)
    }

    /// Writes all it keeps to its file, where it names one, whole and
    /// then in its place ([`crate::carry::settle::put_whole`]).
    fn write(&self) -> io::Result<()> {
        let Some(file) = &self.kept else {
            return Ok(());
        };
        let ends = self.ends.lock().unwrap_or_else(PoisonError::into_inner);
        let went = self.went.lock().unwrap_or_else(PoisonError::into_inner);
        let first = Line::First { first: self.first };
        let ends = (ends.iter()).map(|((machine, held), (at, _, unanswered))| Line::End {
            machine: machine.clone(),
            held: held.clone(),
            at: *at,
            unanswered: *unanswered,
        });
        let went = went
            .iter()
            .map(|((machine, session), (said, at))| Line::Went {
                machine: machine.clone(),
                session: session.clone(),
                said: said.clone(),
                at: *at,
            });
        let mut lines = String::new();
        for line in std::iter::once(first).chain(ends).chain(went) {
            lines.push_str(&serde_json::to_string(&line).map_err(io::Error::other)?);
            lines.push('\n');
        }
        crate::carry::settle::put_whole(file, lines.as_bytes())
            .map_err(|error| io::Error::other(format!("{:?}: {error}", file.display())))
    }
}

/// Says in the log that a look `since` after the one before threw
/// away the looks counted toward letting `again` notes go. How long
/// after is said to the second, since a look two and a half minutes
/// late said as `2m after` would read as one that was in time.
fn said_again(since: jiff::SignedDuration, again: usize) {
    let came = if since.is_negative() {
        "before".to_owned()
    } else {
        format!("{}m {}s after", since.as_mins(), since.as_secs() % 60)
    };
    said!(
        "this look came {came} the one before, so the looks that saw a hold stand after its \
         end was relayed count again from this one, for {again} of the ends noted; looks more \
         than {}m apart let no such note go",
        LOOKS_APART.as_mins()
    );
}

/// What `file` keeps of the ends relayed ([`Relayed::kept_in`]), or,
/// where it can't be read, none, first kept at `now`, which the log
/// says.
#[must_use]
pub fn relayed_in(file: &Path, now: jiff::Timestamp) -> Relayed {
    Relayed::kept_in(file.to_path_buf(), now).unwrap_or_else(|error| {
        said!(
            "the ends of lanes elsewhere this node relayed can't be kept, so it tells of no \
             lane that ended before now, and one started again may tell of an end asked \
             through this one: {error}"
        );
        Relayed::since(now, Some(file.to_path_buf()))
    })
}
