//! The holds this node keeps word of where a boot can't take it.
//!
//! A hold's record, its socket and its holder live in the machine's
//! runtime folder and in its memory, so a boot ends every one, and
//! until 10 December 2026 nothing the node kept said afterwards what
//! it had held: each session stayed ended until a hand started it
//! again, and only where that hand knew its id and its folder.
//!
//! So at each look the node keeps a line for each hold here that one
//! session of this machine stands in ([`Shared::keep_holds`]), a file
//! a hold in a folder of its own state, beside its record of carries
//! ([`Kept`]), written whole under another name first: the hold's id,
//! the boot it was seen in, when it began, the folder its program
//! started in and the one its session says it runs in, whether it is
//! parked, the session that stands in it with its address and its
//! quest, the strictest fence that session said, was seen in or was
//! started in, and the words of its command that choose its model
//! ([`flags`]). A hold nobody stands in keeps the line of the one
//! session its command resumes that no hold seats
//! ([`Shared::resumed_alone`]): a pi a shell runs is that shell's
//! child, so its process is not its hold's, and a pi that runs names
//! no wake file. A session a host runs has no line: its host brings
//! it back itself, and a pi begun beside that would be a second
//! program writing the one log.
//!
//! A line is taken away at the look that finds its hold ended as
//! asked or its session carried from here since that hold began, and
//! at the first look two minutes or more after any other end of its
//! hold ([`OUTLIVED`]). A carry ordered before the hold began is one
//! its session came back from, and takes no line of it. A
//! machine going down ends every program on it, and a node that
//! lived a moment longer would read each of those as a session that
//! ended by itself; so an end nobody asked is kept beside its line
//! with its time, and the line goes only once the machine has
//! outlived that end. One whose session stands in a newer hold goes
//! once its own hold is gone, and no sooner: a session's id is its
//! seat's own word, so a seat in another hold that says it takes no
//! line of a hold that still lies here, and both are kept (a
//! security reader's row of 10 December 2026). A line of an earlier
//! boot is left as it stands otherwise: it says what the machine
//! held as it went down, for
//! whatever begins those sessions again, and nothing here begins
//! anything.
//!
//! A node told a folder keeps the lines there instead
//! ([`Kept::named`]): on a machine whose state a boot may replace,
//! as a room's is when its image is swapped, its unit names one on a
//! disk that is kept. That folder lies where another account may
//! write beside it, so the node makes it and none above it, and
//! reads and writes it only while it is its own account's alone.
//!
//! Either folder is opened once for each thing done in it, as a
//! folder and never through a link, and it is that opened folder
//! which is judged, listed, read and written ([`Kept::opened`]): a
//! name looked at and then used again could be another's folder by
//! the time it is used (a security reader's row of 10 December
//! 2026). A line is written under its other name in a file made
//! new, whatever lay under that name removed first, so a link laid
//! there has nothing of the node's written over.
//!
//! A line is read back to a length ([`LINE_MOST`]), so none is
//! written longer: why a session wasn't begun again is cut where it
//! is long ([`WHY_MOST`]), and a line still too long is not written,
//! which the log says. On 10 December 2026 a room's first boot kept
//! the seventeen thousand bytes of a refusal on each of two lines,
//! and neither could be read again. A file named as a line that
//! can't be read back is said once in the log with why
//! ([`Kept::read`]); it is left where it lies, for a hand.
//!
//! The line holds no command. A hold's command may carry the first
//! words its session was given, which can say anything, so of it
//! only four flags and the plain name after each are kept; the id of
//! the session is what begins it again.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::PathBuf;

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, Mode, OFlags};
use rustix::io::Errno;

use serde::{Deserialize, Serialize};

use super::{Shared, made_again, ran_in, record_own, shown_since, stands, tree_again, views};
use crate::carry::{easing, kept};
use crate::declared::Kind;
use crate::hold;
use crate::record::Session;
use crate::store::Store;

/// The folder the lines are kept in, beside the record of carries.
const FOLDER: &str = "comes-back";

/// How long the machine must outlive an end nobody asked before the
/// line of that hold is taken away: two minutes, longer than a
/// machine takes to go down once it has begun ending its programs.
/// What it gives: the sessions a shutdown ended are still kept when
/// the machine is up again, and one that ended by itself while the
/// machine ran on is not.
const OUTLIVED: jiff::SignedDuration = jiff::SignedDuration::from_mins(2);

/// The most lines read at a look, and the longest one read.
const KEPT_MOST: usize = 1024;
const LINE_MOST: u64 = 16 << 10;

/// The most bytes a line keeps of why its session wasn't begun
/// again, and the most files a look says it couldn't read back.
const WHY_MOST: usize = 1 << 10;
const UNREAD_MOST: usize = 16;

/// The flags of a hold's command a line keeps, each with the word
/// after it: those that choose the model a session runs on, which a
/// session begun again by its id alone would otherwise choose anew.
const FLAGS: [&str; 4] = ["--model", "--models", "--provider", "--thinking"];

/// The longest word kept after one of [`FLAGS`].
const WORD_MOST: usize = 128;

/// How the log opens its word that the lines can't be kept.
const UNKEPT: &str = "the holds here aren't kept to come back after a boot: ";

/// What the node keeps of one hold a session stands in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Line {
    /// The hold's id, which names the line's file.
    pub id: String,
    /// The boot the hold was seen in.
    pub boot: String,
    /// When the hold began, as its record says.
    pub since: String,
    /// The folder the hold's program started in.
    pub folder: PathBuf,
    /// The folder its session says it runs in, as a start that brings
    /// one back reads it ([`ran_in`]), where it says one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<PathBuf>,
    /// Whether the hold is parked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
    /// The session that stands in it, by its own id.
    pub session: String,
    /// The address that session goes by.
    pub address: String,
    /// The quest it says it is on, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// The strictest fence the session said, was seen in or was
    /// started in, which only ever tightens while the same session
    /// stands in the hold; none where what it was seen in can't be
    /// told and no line said one before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<Kind>,
    /// The words of the hold's command that choose its model
    /// ([`flags`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<String>,
    /// When the hold ended with no end asked, where a look found it
    /// so ([`OUTLIVED`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// The last time the node began its session again after a boot,
    /// where it has: none on a line of the boot that keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<Again>,
    /// Where its folder stood, as this process learned it or a
    /// line before kept it ([`made_again::stands`]), by which a
    /// folder a boot took is made again ([`made_again::made`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stood: Option<made_again::Stood>,
    /// The tree its runs were cut, kept with these lines
    /// ([`tree_again`]), in which its session is begun again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<tree_again::Tree>,
    /// How many times its session, begun again in that tree, never
    /// ran and was marked to be asked again, where it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncut: Option<u32>,
    /// Whether the hold was marked as begun with no tree
    /// ([`hold::stood`]), so its session's log lies where it began.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub treeless: bool,
}

/// A start the node asked of a line's session after a boot, kept in
/// the line so it is asked once a boot and no more, but where it was
/// refused for a cause that may pass (`waits`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Again {
    /// The boot it was asked in.
    pub boot: String,
    /// When it was last asked.
    pub at: String,
    /// Why it began nothing, where it didn't: the opening of the
    /// refusal and a count of the rest, never the whole of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// How many times in that boot it was refused for a cause that
    /// may pass, where the last ask was: such a line is asked
    /// again, and one that says none is asked no more that boot.
    #[serde(default)]
    pub waits: u32,
    /// What this machine declared and lacked at that refusal, as
    /// one word a later look tells a change by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

/// The words of `command` a line keeps: each of [`FLAGS`] that a
/// plain name follows, with that name, the first of each. A plain
/// name is letters, digits and `. _ - / : ,`, at most [`WORD_MOST`]
/// of them, opening with none of `- / .` and climbing nowhere, so it
/// is a model's, a provider's or a level's name and no path, flag or
/// sentence. A flag written with `=` is not read; the caller gives
/// the script a shell runs as that shell's words
/// ([`hold::turn::words`]).
pub(super) fn flags(command: &[String]) -> Vec<String> {
    let plain = |word: &str| {
        (1..=WORD_MOST).contains(&word.len())
            && !word.starts_with(['-', '/', '.'])
            && !word.contains("..")
            && (word.bytes()).all(|byte| byte.is_ascii_alphanumeric() || b"._-/:,".contains(&byte))
    };
    FLAGS
        .iter()
        .filter_map(|flag| (command.windows(2)).find(|pair| pair[0] == *flag && plain(&pair[1])))
        .flat_map(|pair| pair.iter().cloned())
        .collect()
}

/// Whether a host runs `session`, as its presence says.
fn hosted(session: &Session) -> bool {
    (session.presence.get("hosted")).is_some_and(serde_json::Value::is_object)
}

/// Where the lines are kept: a folder of the node's own, made for its
/// account alone, a file a hold named by the hold's id.
#[derive(Debug, Clone)]
pub(super) struct Kept(PathBuf, bool);

impl Kept {
    /// The lines kept beside the record of carries at `carries`.
    pub(super) fn beside(carries: &std::path::Path) -> Self {
        Self(carries.with_file_name(FOLDER), false)
    }

    /// The lines kept in `folder`, one a node was told of: a folder
    /// made alone, none above it, since the disk it is named on may
    /// not be there yet and a folder made in its place would be
    /// hidden once it is; and one read or written only while it is
    /// this account's alone ([`Self::opened`]).
    pub(super) fn named(folder: &std::path::Path) -> Self {
        Self(folder.to_owned(), true)
    }

    /// The folder's name, as a refusal says it.
    pub(super) fn name(&self) -> std::path::Display<'_> {
        self.0.display()
    }

    /// Whether this is a folder the node was told and it isn't
    /// there, so no line can be kept: the one beside the carries is
    /// made with its first line, and is never unmade so.
    ///
    /// # Errors
    ///
    /// As [`Self::lines`].
    pub(super) fn unmade(&self) -> io::Result<bool> {
        Ok(self.1 && self.there()?.is_none())
    }

    /// Makes the folder, for this account alone: with what stands
    /// above it where it lies beside the record of carries, and by
    /// itself where it was named.
    ///
    /// # Errors
    ///
    /// When it can't be made, or a named one isn't this account's
    /// alone.
    pub(super) fn made(&self) -> io::Result<()> {
        self.made_open().map(drop)
    }

    /// The folder, made where it wasn't there, and opened
    /// ([`Self::opened`]).
    pub(super) fn made_open(&self) -> io::Result<OwnedFd> {
        let named = self.1;
        let made = (fs::DirBuilder::new().recursive(!named).mode(0o700)).create(&self.0);
        match made {
            Err(error) if named && error.kind() == io::ErrorKind::AlreadyExists => {}
            made => made?,
        }
        self.opened()
    }

    /// The folder, opened as a folder and never through a link, and
    /// where it was named, judged as it stands opened: this
    /// account's own, that no group and no other may enter, read or
    /// write. A named folder lies where another account may write
    /// beside it, as a room's worker may beside its node's, so one
    /// made there by another, or opened to others since, holds lines
    /// the node never wrote. What is judged is what is then listed,
    /// read and written, whatever its name is given to meanwhile.
    ///
    /// # Errors
    ///
    /// When it isn't there, is no folder or can't be opened, or is a
    /// named one that isn't this account's alone.
    fn opened(&self) -> io::Result<OwnedFd> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let folder = rustix::fs::open(&self.0, flags, Mode::empty())?;
        if !self.1 {
            return Ok(folder);
        }
        let found = rustix::fs::fstat(&folder)?;
        let own = rustix::process::geteuid().as_raw();
        // No bit below its owner's three: none for a group, none for others.
        if found.st_uid == own && found.st_mode.trailing_zeros() >= 6 {
            return Ok(folder);
        }
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "what stands there is no folder of this account's alone",
        ))
    }

    /// The folder opened, or none where it isn't there yet.
    pub(super) fn there(&self) -> io::Result<Option<OwnedFd>> {
        match self.opened() {
            Ok(folder) => Ok(Some(folder)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Every line that reads, at most [`KEPT_MOST`]: none where the
    /// folder isn't there yet. One that won't read, or names another
    /// hold than its file does, is passed over ([`Self::read`]).
    ///
    /// # Errors
    ///
    /// When the folder is there and can't be listed, or is a named
    /// one that isn't this account's alone.
    pub(super) fn lines(&self) -> io::Result<Vec<Line>> {
        self.read().map(|(lines, _)| lines)
    }

    /// Every line that reads, as [`Self::lines`] gives them, and
    /// beside them each file named as a hold's line that didn't,
    /// with why, at most [`UNREAD_MOST`] of them.
    ///
    /// What it gives: a line that can't be read back is no longer
    /// lost in silence; the look that finds it says so.
    ///
    /// # Errors
    ///
    /// As [`Self::lines`].
    pub(super) fn read(&self) -> io::Result<(Vec<Line>, Vec<String>)> {
        let Some(folder) = self.there()? else {
            return Ok((Vec::new(), Vec::new()));
        };
        let (mut lines, mut unread) = (Vec::new(), Vec::new());
        for entry in rustix::fs::Dir::read_from(&folder)? {
            if lines.len() == KEPT_MOST {
                break;
            }
            let entry = entry?;
            let name = entry.file_name().to_str().ok();
            let id = name.and_then(|name| name.strip_suffix(".json"));
            let Some(id) = id.filter(|id| hold::is_an_id(id)) else {
                continue;
            };
            match Self::line(&folder, id) {
                Ok(line) => lines.push(line),
                Err(why) if unread.len() < UNREAD_MOST => unread.push(format!("{id}.json: {why}")),
                Err(_) => {}
            }
        }
        Ok((lines, unread))
    }

    /// Whether the line kept of the hold `id`, and the folder it is
    /// kept in, are this node's account's alone to write
    /// ([`record_own`]): what a line says is believed as the record
    /// of carries is, only where no other account could have said
    /// it.
    pub(super) fn own(&self, id: &str) -> bool {
        record_own(&self.0.join(format!("{id}.json")))
    }

    /// The line kept in `folder` of the hold `id`, where one reads:
    /// a plain file, read never through a link, no longer than
    /// [`LINE_MOST`]. Where none does, why.
    fn line(folder: &OwnedFd, id: &str) -> Result<Line, String> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = rustix::fs::openat(folder, format!("{id}.json"), flags, Mode::empty())
            .map_err(|error| format!("it can't be opened: {}", io::Error::from(error)))?;
        let file = fs::File::from(file);
        let about = (file.metadata()).map_err(|error| format!("it can't be looked at: {error}"))?;
        if !about.is_file() {
            return Err("it is no plain file".to_owned());
        }
        if about.len() > LINE_MOST {
            let bytes = about.len();
            return Err(format!(
                "it is {bytes} bytes, and a line is read to {LINE_MOST}"
            ));
        }
        let mut said = Vec::new();
        (file.take(LINE_MOST).read_to_end(&mut said))
            .map_err(|error| format!("it can't be read: {error}"))?;
        (serde_json::from_slice::<Line>(&said).ok())
            .filter(|line| line.id == id)
            .ok_or_else(|| "it reads as no line of the hold it is named by".to_owned())
    }

    /// The bytes `line` is kept as, never more than are read back
    /// ([`LINE_MOST`]): why its session wasn't begun again is cut to
    /// [`WHY_MOST`] bytes, at a letter's end, saying how many more
    /// the log holds.
    ///
    /// # Errors
    ///
    /// When the line is longer than is read back even so, as one
    /// whose session says a quest or a folder of thousands of bytes.
    fn said(line: &Line) -> io::Result<Vec<u8>> {
        let long = (line.again.as_ref())
            .and_then(|again| again.why.as_deref())
            .filter(|why| why.len() > WHY_MOST);
        let said = match long {
            Some(why) => {
                let end = (0..=WHY_MOST).rev().find(|at| why.is_char_boundary(*at));
                let end = end.unwrap_or_default();
                let more = why.len() - end;
                let why = format!("{} ... ({more} bytes more, in the log)", &why[..end]);
                let again = line.again.clone().map(|again| Again {
                    why: Some(why),
                    ..again
                });
                serde_json::to_vec(&Line {
                    again,
                    ..line.clone()
                })
            }
            None => serde_json::to_vec(line),
        }
        .map_err(io::Error::other)?;
        if u64::try_from(said.len()).is_ok_and(|bytes| bytes <= LINE_MOST) {
            return Ok(said);
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "it would be {} bytes, and a line is read to {LINE_MOST}",
                said.len()
            ),
        ))
    }

    /// Keeps `line`, whole or not at all: written and synced under
    /// another name beside its place, in a file made new and never
    /// through a link, then renamed there, in a folder and a file
    /// this account alone may read or write. It is written no longer
    /// than it is read back ([`Self::said`]).
    ///
    /// # Errors
    ///
    /// When its id is none a hold could have, the line is longer
    /// than is read back, or the folder or the file can't be
    /// written.
    pub(super) fn keep(&self, line: &Line) -> io::Result<()> {
        if !hold::is_an_id(&line.id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a hold's id names its line",
            ));
        }
        let said = Self::said(line)?;
        let folder = self.made_open()?;
        let (writing, kept) = (format!(".{}.new", line.id), format!("{}.json", line.id));
        // One left under that name, by a write that never ended or
        // by another, goes first: a link there is removed, never
        // followed, and the file is made new.
        match rustix::fs::unlinkat(&folder, writing.as_str(), AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => {}
            Err(error) => return Err(error.into()),
        }
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let file =
            rustix::fs::openat(&folder, writing.as_str(), flags, Mode::from_raw_mode(0o600))?;
        let mut file = fs::File::from(file);
        file.write_all(&said)?;
        file.sync_all()?;
        Ok(rustix::fs::renameat(
            &folder,
            writing.as_str(),
            &folder,
            kept.as_str(),
        )?)
    }

    /// Takes the line of the hold `id` away, if one is kept.
    ///
    /// # Errors
    ///
    /// When a line is there and can't be removed.
    pub(super) fn take_away(&self, id: &str) -> io::Result<()> {
        let Some(folder) = self.there()? else {
            return Ok(());
        };
        match rustix::fs::unlinkat(&folder, format!("{id}.json"), AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

impl<S: Store> Shared<S> {
    /// Where this node keeps the lines of its holds: the folder it
    /// was told of, else beside its record of carries.
    pub(super) fn kept_holds(&self) -> Kept {
        (self.holds_kept.as_deref()).map_or_else(|| Kept::beside(&self.carries), Kept::named)
    }

    /// Keeps a line for each hold here that one of `sessions` stands
    /// in, and takes away each line whose hold is over, as the look
    /// at `now` finds them, by the rules this file opens with.
    /// Nothing is kept or taken away at a look that can't read this
    /// boot's id or list
    /// the lines, and a hold that can't be looked for keeps its line.
    /// The log says each line taken away and why, and once what
    /// keeps the lines from being kept. What it gives: after a boot
    /// the node still knows which sessions the machine held.
    pub(super) fn keep_holds(&self, sessions: &[Session], now: jiff::Timestamp) {
        // Lines of another boot are left as they stand, but for one
        // whose session stands in a newer hold: what begins those
        // sessions again keeps its own word in them ([`Again`]).
        let folder = self.kept_holds();
        let Some(boot) = crate::store::folders::boot_id() else {
            return self.holds_unkept("this boot's id can't be read");
        };
        let (kept, unread) = match folder.read() {
            Ok(read) => read,
            Err(error) => return self.holds_unkept(&format!("they can't be listed: {error}")),
        };
        self.lines_unread(&unread);
        folder.trees_gone(&self.held);
        let mut kept: HashMap<String, Line> =
            (kept.into_iter().map(|line| (line.id.clone(), line))).collect();
        let seated = self.seat_holds(&folder, &boot, sessions, &mut kept);
        let seats: HashMap<&str, &str> = (kept.values())
            .filter(|line| seated.contains(&line.id))
            .map(|line| (line.session.as_str(), line.id.as_str()))
            .collect();
        let (mut away, mut over) = (None, None);
        for line in kept.values() {
            if seated.contains(&line.id) {
                continue;
            }
            let Ok(lies) = hold::lies(&self.held, &line.id) else {
                continue;
            };
            // By its own hold alone: a session's id is its seat's own
            // word, so one said in another hold takes no line of a
            // hold that still lies here.
            if let Some(newer) = seats.get(line.session.as_str()).filter(|_| !lies) {
                let why = format!("its session stands in the hold {newer} since");
                self.forget(&folder, line, &why);
                continue;
            }
            if line.boot != boot {
                self.tree_unentered(&folder, line, &boot, sessions, now);
                continue;
            }
            let carried = (away.get_or_insert_with(|| self.carried_since())).get(&line.session);
            // A carry ordered before the hold began is one its session
            // came back from: it stood in this hold after.
            let began = line.since.parse::<jiff::Timestamp>().ok();
            if carried.is_some_and(|at| began.is_none_or(|began| began <= *at)) {
                self.forget(&folder, line, "its session was carried from here");
                continue;
            }
            if lies {
                continue;
            }
            let over = over.get_or_insert_with(|| hold::outcome::kept(&self.held));
            let outcome = over.iter().find(|one| one.id == line.id);
            if outcome.is_some_and(|one| one.asked) {
                self.forget(&folder, line, "it ended as asked");
                continue;
            }
            let said = line.ended.as_deref().or(outcome.map(|one| one.at.as_str()));
            let ended = said.and_then(|at| at.parse::<jiff::Timestamp>().ok());
            if ended.is_some_and(|ended| now.duration_since(ended) >= OUTLIVED) {
                self.forget(&folder, line, "it ended, and this machine outlived it");
            } else if line.ended.is_none() {
                let ended = Some(ended.unwrap_or(now).to_string());
                self.keep_line(
                    &folder,
                    &Line {
                        ended,
                        ..line.clone()
                    },
                );
            }
        }
    }

    /// When the newest carry of each session carried from here was
    /// ordered ([`Shared::carried_away`]): none where the carries
    /// can't be read, so no line is taken for a carry then.
    fn carried_since(&self) -> HashMap<String, jiff::Timestamp> {
        let Ok(away) = self.carried_away() else {
            return HashMap::new();
        };
        let mut newest = HashMap::new();
        for carry in kept::read(&self.carries, shown_since()).unwrap_or_default() {
            let session = carry.said("session");
            if !away.contains(session) {
                continue;
            }
            let at = newest.entry(session.to_owned()).or_insert(carry.at);
            *at = (*at).max(carry.at);
        }
        newest
    }

    /// Keeps the line of each hold here one of `sessions` stands in,
    /// where it differs from the one in `kept`; the holds so seated.
    /// A hold two sessions stand in is no one's seat, and keeps what
    /// it had, and a session a host runs seats none.
    fn seat_holds(
        &self,
        lines: &Kept,
        boot: &str,
        sessions: &[Session],
        kept: &mut HashMap<String, Line>,
    ) -> HashSet<String> {
        let here = |hold: &hold::Held| {
            let mut in_it = (sessions.iter())
                .filter(|one| one.machine == self.machine && stands(one) && !hosted(one))
                .filter(|one| one.held.as_deref() == Some(hold.id.as_str()));
            in_it.next().filter(|_| in_it.next().is_none())
        };
        let lying = hold::held(&self.held);
        let mut seated = HashSet::new();
        for hold in &lying {
            let seat = here(hold).or_else(|| self.resumed_alone(hold, &lying, sessions));
            let Some(seat) = seat else {
                continue;
            };
            seated.insert(hold.id.clone());
            let line = self.line_of(boot, hold, seat, kept.get(&hold.id));
            if kept.get(&hold.id) == Some(&line) {
                continue;
            }
            self.keep_line(lines, &line);
            kept.insert(hold.id.clone(), line);
        }
        seated
    }

    /// The session `hold` runs though nothing seats it there, among
    /// the holds `lying` here and `sessions`: nobody of this machine stands in
    /// that hold, it is no view of a host's session, its command
    /// names exactly one session of this machine that stands in no
    /// hold and no host runs, by the very word and never by one
    /// that only ends in its id ([`hold::turn::names`]), and no
    /// other hold nobody stands in names that session too.
    /// A hold another session stands in runs that one, whatever its
    /// command says, and a session two empty holds resume is
    /// neither's, since two lines of one session begin it by neither.
    ///
    /// What it gives: a session a shell runs, which the node can
    /// seat by neither its process nor a wake file, still comes
    /// back after a boot.
    fn resumed_alone<'a>(
        &self,
        hold: &hold::Held,
        lying: &[hold::Held],
        sessions: &'a [Session],
    ) -> Option<&'a Session> {
        let stands_here = |one: &&Session| one.machine == self.machine && stands(one);
        let empty = |hold: &hold::Held| {
            !(sessions.iter().filter(stands_here))
                .any(|one| one.held.as_deref() == Some(hold.id.as_str()))
        };
        let resumes =
            |hold: &hold::Held, one: &Session| hold::turn::names(&hold.command, easing::id(one));
        if !empty(hold) || views(hold) {
            return None;
        }
        let mut named = (sessions.iter().filter(stands_here))
            .filter(|one| one.held.is_none() && !hosted(one) && resumes(hold, one));
        let one = named.next().filter(|_| named.next().is_none())?;
        let twice =
            (lying.iter()).any(|other| other.id != hold.id && empty(other) && resumes(other, one));
        (!twice).then_some(one)
    }

    /// The line of `hold`, seen in `boot` with `seat` standing in it,
    /// given the line kept of it `before`, if any: the fence it ran
    /// in never loosens, and the model's words stay as they were,
    /// while the same session stands there.
    fn line_of(
        &self,
        boot: &str,
        hold: &hold::Held,
        seat: &Session,
        before: Option<&Line>,
    ) -> Line {
        let session = easing::id(seat).to_owned();
        let before = before.filter(|line| line.session == session);
        // One it says that this build can't read is taken as strict.
        let said = (seat.presence.get("fence"))
            .map(|kind| serde_json::from_value::<Kind>(kind.clone()).unwrap_or(Kind::Strict));
        let known = [
            said,
            hold::fenced_in(&self.held, &hold.id),
            before.and_then(|line| line.ran),
        ];
        let ran = match self.fences.strictest(&session) {
            Ok(seen) => Some(known.into_iter().flatten().fold(seen, Kind::max)),
            Err(_) => known.into_iter().flatten().max(),
        };
        let named = flags(&hold::turn::words(&hold.command));
        let (tree, treeless) = self.tree_kept_of(hold, before);
        let flags = match before {
            Some(line) if named.is_empty() => line.flags.clone(),
            _ => named,
        };
        Line {
            id: hold.id.clone(),
            boot: boot.to_owned(),
            since: hold.since.clone(),
            folder: hold.folder.clone(),
            cwd: ran_in(seat),
            parked: hold.parked,
            session,
            address: seat.address.clone(),
            quest: seat.quest.clone(),
            ran,
            flags,
            ended: None,
            again: None,
            // What this process learned, asked once a folder on a
            // thread no look waits on; until then, the kept word.
            stood: made_again::stands(&hold.folder).or(before.and_then(|line| line.stood)),
            tree,
            uncut: None,
            treeless,
        }
    }

    /// Keeps `line` among `lines`, the log saying once what keeps it
    /// from being kept.
    fn keep_line(&self, lines: &Kept, line: &Line) {
        if let Err(error) = lines.keep(line) {
            self.holds_unkept(&format!("a line can't be written: {error}"));
        }
    }

    /// Takes `line` away from `lines`, the log saying `why`.
    fn forget(&self, lines: &Kept, line: &Line, why: &str) {
        match lines.take_away(&line.id) {
            Ok(()) => said!(
                "the hold {} of {} is no longer kept to come back after a boot: {why}",
                line.id,
                line.session.escape_debug()
            ),
            Err(error) => self.holds_unkept(&format!("a line can't be taken away: {error}")),
        }
    }

    /// Says once in the log each of `unread`, a file named as a
    /// hold's line that can't be read back, with why
    /// ([`Kept::read`]).
    fn lines_unread(&self, unread: &[String]) {
        for file in unread {
            let why = format!(
                "the line kept in {file}; it isn't read, so no session comes back by it \
                 after a boot, and it is left where it lies"
            );
            if self.unreadable.first(&why) {
                said!("{why}");
            }
        }
    }

    /// Says once in the log that the lines can't be kept, and `why`.
    fn holds_unkept(&self, why: &str) {
        let why = format!("{UNKEPT}{why}");
        if self.unreadable.first(&why) {
            said!("{why}");
        }
    }
}
