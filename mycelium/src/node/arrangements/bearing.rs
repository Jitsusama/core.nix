//! The realm's bearing as the node keeps it: the person's standing
//! words to every session of the realm, one text, across the node's
//! restarts, and the file every session of the realm reads it from.
//!
//! One bearing is kept a realm, whole: a laying takes the place of the
//! one held and adds nothing to it. It is kept in a file of the
//! realm's own beside the carries, written before a laying is
//! answered, so what the node answers as kept is what its next start
//! reads. A file that reads as no bearing is moved aside as the node
//! starts, and none is kept until one is laid.
//!
//! The text alone is shown as `<realm>.bearing`, read-only and to any
//! account, in each folder the node is told ([`Kept::shown_in`]): the
//! folder of each socket it serves, since that is the one place of
//! the node's a session already knows. It is written whole beside
//! itself and renamed into place at each change and as the node
//! starts, so a reader never finds half of one; a node that keeps
//! none leaves no such file. A folder that can't take it is said in
//! the log and refuses nothing: the bearing is kept, and the next
//! start writes it again.
//!
//! One a link brought is kept with the machine that told it, only
//! where it was laid later than the one held and never from more than
//! 300 seconds past this node's clock, and only where its sum is its
//! text's own. What a node tells its links ([`Kept::told`]) is the one
//! it keeps, whoever laid it: a machine this one makes reads the same
//! words as this one.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

use super::super::own_file;
use super::kept::AHEAD;
use crate::wire::{Bearing, TEXT_MOST};

/// The one key of what a link tells that is a bearing and no
/// arrangement.
const KEY: &str = "bearing";

/// Who may read the file the text is shown as: any account, and none
/// may write it.
const SHOWN_TO: u32 = 0o444;

/// How the log names what the node's file of it holds.
const WORDS: own_file::Words = own_file::Words {
    one: "bearing",
    ask: "bearing",
};

/// Why a bearing isn't kept, in the words a refusal says between who
/// refuses and the way that works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// Its text says nothing.
    Empty,
    /// Its text is this many bytes, past [`TEXT_MOST`].
    Long(usize),
    /// Its text holds this letter, which doesn't show.
    Unshown(char),
    /// Its sum is not its text's own.
    Unsummed,
    /// It says it was laid more than [`AHEAD`] past this node's clock.
    Ahead,
    /// The node's file can't take it, for the reason said.
    Unwritten(String),
}

impl std::fmt::Display for Unkept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("its text says nothing; lay a file that holds the words"),
            Self::Long(bytes) => write!(
                f,
                "its text is {bytes} bytes and one holds {TEXT_MOST} at the most, since every \
                 session's prompt holds it; lay a shorter one"
            ),
            Self::Unshown(letter) => write!(
                f,
                "its text holds U+{:04X}, a letter that doesn't show; lay one of letters, line \
                 ends and tabs alone",
                u32::from(*letter)
            ),
            Self::Unsummed => f.write_str(
                "its sum is not its text's own, so its words changed on the way; it is kept \
                 when told again whole",
            ),
            Self::Ahead => write!(
                f,
                "it says it was laid more than {} seconds past this node's clock; set the \
                 clock of the machine it was laid at, or this one's, and it is kept when told \
                 again",
                AHEAD.as_secs()
            ),
            Self::Unwritten(why) => f.write_str(why),
        }
    }
}

/// What is held of the bearing, under one lock.
struct Held {
    /// The bearing kept, if any.
    one: Option<Bearing>,
    /// The folders its text is shown in.
    shown: Vec<PathBuf>,
}

/// The realm's bearing, as it is in the node's file.
pub struct Kept {
    file: PathBuf,
    /// The name its text is shown by in each folder: `<realm>.bearing`.
    shown_as: String,
    /// Whether `file` may be written: not where what stood there
    /// couldn't be read or moved aside.
    keeps: bool,
    held: Mutex<Held>,
}

impl Kept {
    /// What `realm`'s own file beside `carries` says its bearing is,
    /// none where there is no such file yet or it holds no one bearing
    /// that is sound: one realm's node never reads another's.
    pub fn beside(carries: &Path, realm: &str) -> Self {
        let file = carries.with_file_name(format!("bearing-{realm}.json"));
        let (mut listed, keeps) = own_file::read::<Bearing>(&file, &WORDS);
        let one = listed.pop().filter(|one| {
            let sound = listed.is_empty() && sound(&one.text).is_ok() && one.sums();
            if !sound {
                said!(
                    "{} holds no one bearing whose sum is its text's own; none is held from \
                     it, and the next one laid takes its place",
                    file.display()
                );
            }
            sound
        });
        Self {
            file,
            shown_as: format!("{realm}.{KEY}"),
            keeps,
            held: Mutex::new(Held {
                one,
                shown: Vec::new(),
            }),
        }
    }

    /// The bearing kept as a node tells it to the machines it reaches,
    /// the machine a link brought it from left out: none where none is
    /// kept.
    pub fn told(&self) -> Option<Value> {
        let held = self.lock();
        let one = held.one.as_ref()?;
        Some(json!({KEY: {"text": one.text, "sha256": one.sha256, "at": one.at}}))
    }

    /// A keeper that keeps none and may be laid none: what
    /// arrangements read from a file named whole have, since no
    /// realm's file is named beside it.
    pub fn nowhere() -> Self {
        Self {
            file: PathBuf::new(),
            shown_as: String::new(),
            keeps: false,
            held: Mutex::new(Held {
                one: None,
                shown: Vec::new(),
            }),
        }
    }

    /// Shows the bearing's text in `folder` from now on, as
    /// `<realm>.bearing`, and writes it there now where it isn't shown
    /// there yet: no file where none is kept, one left there by a
    /// node that kept one taken away.
    pub fn shown_in(&self, folder: &Path) {
        let mut held = self.lock();
        if held.shown.iter().any(|shown| shown == folder) {
            return;
        }
        held.shown.push(folder.to_owned());
        self.show(&held, folder);
    }

    /// Keeps `text` as the bearing, laid at this node at `now`, in
    /// place of the one held, and answers it as kept with whether it
    /// is another than the one held: written to the node's file before
    /// this answers, then shown. Stamped the instant past the one
    /// held where that one says it was laid later, so this one is the
    /// later wherever both are read. The text held, laid again at this
    /// node, is answered as it is kept, the node's file left as it is
    /// and the text shown again.
    ///
    /// Refused, what stood standing, where the text isn't sound
    /// ([`sound`]) and where the node's file can't take it.
    pub fn laid(&self, text: String, now: Timestamp) -> Result<(Bearing, bool), Unkept> {
        sound(&text)?;
        let mut held = self.lock();
        let mut one = Bearing::of(text, now);
        if let Some(stands) = &held.one {
            if stands.from.is_none() && stands.sha256 == one.sha256 {
                for folder in &held.shown {
                    self.show(&held, folder);
                }
                return Ok((stands.clone(), false));
            }
            let past = stands.at.checked_add(SignedDuration::from_millis(1)).ok();
            one.at = past.map_or(now, |past| past.max(now));
        }
        self.keep(&mut held, one).map(|one| (one, true))
    }

    /// Takes `one`, which a link brought from the machine `from`, at
    /// `now`, and answers the one then kept with whether it is another
    /// than the one held: `one` with `from`, where it was laid later
    /// than the one held, written to the node's file before this
    /// answers and then shown; and else the one held, which stays.
    ///
    /// Refused, what stood standing, where its text isn't sound
    /// ([`sound`]), where its sum is not its text's own, where it says
    /// it was laid more than [`AHEAD`] past `now`, and where the
    /// node's file can't take it.
    pub fn heard(
        &self,
        mut one: Bearing,
        from: &str,
        now: Timestamp,
    ) -> Result<(Bearing, bool), Unkept> {
        sound(&one.text)?;
        if !one.sums() {
            return Err(Unkept::Unsummed);
        }
        if one.at.duration_since(now) > AHEAD {
            return Err(Unkept::Ahead);
        }
        let mut held = self.lock();
        if let Some(stays) = held.one.as_ref().filter(|held| held.at >= one.at) {
            return Ok((stays.clone(), false));
        }
        one.from = Some(from.to_owned());
        self.keep(&mut held, one).map(|one| (one, true))
    }

    /// Holds `one` in place of the one held, written to the node's
    /// file first, and shows it in each folder.
    fn keep(&self, held: &mut MutexGuard<'_, Held>, one: Bearing) -> Result<Bearing, Unkept> {
        if !self.keeps {
            return Err(Unkept::Unwritten(
                "this node couldn't read its file of the bearing when it started and has left \
                 it as it is; its log says why, and it keeps one once the file is put right \
                 and it starts again"
                    .to_owned(),
            ));
        }
        if let Err(error) = own_file::written(&self.file, &[&one], &WORDS) {
            said!(
                "{} can't be written ({error}); a bearing is refused, and what stood there \
                 stands",
                self.file.display()
            );
            return Err(Unkept::Unwritten(format!(
                "this node's file of the bearing couldn't be written ({error}), so what it \
                 held stands; lay it again once it can be"
            )));
        }
        held.one = Some(one.clone());
        for folder in &held.shown {
            self.show(held, folder);
        }
        Ok(one)
    }

    /// Writes the text held to `folder` as `<realm>.bearing`, or takes
    /// that file away where none is held, and says in the log where it
    /// couldn't.
    fn show(&self, held: &Held, folder: &Path) {
        let shown = folder.join(&self.shown_as);
        let done = match &held.one {
            Some(one) => written(&shown, one.text.as_bytes()),
            None => match fs::remove_file(&shown) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            },
        };
        if let Err(error) = done {
            said!(
                "{} can't be written ({error}), so a session that reads this realm's bearing \
                 there reads what stood; it is written again as the node starts",
                shown.display()
            );
        }
    }

    fn lock(&self) -> MutexGuard<'_, Held> {
        // A panic while holding it leaves what was held as it was
        // before the laying that panicked, so carrying on is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What `told`, which a link's end hands a node as an arrangement,
/// says a bearing is, where it is one: what it holds under its one
/// key, `bearing`. None of anything else, which is an arrangement's
/// to read.
pub fn told_in(told: &Value) -> Option<&Value> {
    let said = told.as_object().filter(|said| said.len() == 1)?;
    said.get(KEY)
}

/// Whether `text` is one a bearing holds: it says something, in
/// [`TEXT_MOST`] bytes at the most, and every letter of it shows or
/// is a line's end or a tab, so what a session's prompt holds is what
/// the person reads of the file at a terminal.
fn sound(text: &str) -> Result<(), Unkept> {
    if text.trim().is_empty() {
        return Err(Unkept::Empty);
    }
    if text.len() > TEXT_MOST {
        return Err(Unkept::Long(text.len()));
    }
    let shows = |letter: &char| !letter.is_control() || matches!(letter, '\n' | '\t');
    match text.chars().find(|letter| !shows(letter)) {
        Some(letter) => Err(Unkept::Unshown(letter)),
        None => Ok(()),
    }
}

/// Writes `text` to `shown` whole, beside it first and renamed into
/// place, readable by any account and written by none, whatever mask
/// the node runs under. A write that fails leaves nothing beside it.
fn written(shown: &Path, text: &[u8]) -> io::Result<()> {
    let mut beside = shown.as_os_str().to_owned();
    beside.push(".new");
    let beside = PathBuf::from(beside);
    // One left by a node that stopped mid-write may not be opened to
    // write, being read-only.
    let _ = fs::remove_file(&beside);
    let laid = (fs::File::options().write(true).create_new(true))
        .mode(SHOWN_TO)
        .open(&beside)
        .and_then(|mut new| {
            new.write_all(text)?;
            new.set_permissions(fs::Permissions::from_mode(SHOWN_TO))?;
            new.sync_all()
        });
    let placed = laid.and_then(|()| fs::rename(&beside, shown));
    if placed.is_err() {
        let _ = fs::remove_file(&beside);
    }
    placed
}
