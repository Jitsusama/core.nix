//! The sessions the harness parked, read from the markers they left, and
//! what each still holds: its quest's scratch, its quest's trees and the
//! trees cut for it.

use crate::clock::Awake;
use crate::config::{Config, Source};
use crate::workspaces::QUEST_ID;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{Error, ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// How long a park holds what its session worked on, in seconds awake:
/// a session parked and never woken ages out, and its quest's scratch
/// with it. Awake, as every window of the guard's is: a machine asleep
/// through the week wakes with its sessions as parked as it left them.
const HOLDS: f64 = 7.0 * 86_400.0;

/// How far ahead of the clock a marker may be dated and still tell all
/// it should. One dated further never ages, so it's counted among those
/// that told less; it still holds, since a clock set back dates every
/// marker ahead.
const AHEAD: f64 = 3600.0;

/// The most of a marker that's read. The harness writes a few hundred
/// bytes; a larger one is nothing it wrote, and holds by its name alone.
const READ: u64 = 64 * 1024;

/// How long what a marker held is held past the first reading that
/// finds the marker gone, in seconds: a session woken clears its own
/// marker as it starts, and its record names its new process only a
/// moment later, so between the two nothing else says it goes on.
/// Counted from the reading that missed it and not from the last that
/// held it, since a survey may walk for an hour between the two, and a
/// step reads the markers for its look and again for each survey.
const LINGERS: f64 = 300.0;

/// What tells this boot from another where the clock can't: the token
/// its kernel minted for it, which a marker names as `boot`.
#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    /// The kernel's own for this boot, as the harness reads it.
    Read(String),
    /// One the kernel mints that couldn't be read now.
    Unread,
    /// None asked for: every marker is judged by its file's time.
    Unasked,
}

impl Token {
    /// This boot's, as the kernel's `line` for it says, trimmed, which
    /// is how the harness reads it: a line that says nothing is unread,
    /// and holds a marker that names any. On a Mac none is asked for,
    /// whatever the line: its markers are judged by their time alone,
    /// and its boot is its clock's zero, so there the week ends one.
    pub fn said(line: &str) -> Self {
        if cfg!(target_os = "macos") {
            return Self::Unasked;
        }
        match line.trim() {
            "" => Self::Unread,
            token => Self::Read(token.to_owned()),
        }
    }

    /// This boot's, read from the kernel's own file under `processes`,
    /// for a command, which has no tick to say it: the guard's own
    /// steps go by their tick's. One that won't read is unread.
    pub fn of(processes: &Path) -> Self {
        // The kernel's line is thirty-six letters; a longer one is no
        // token.
        const MOST: u64 = 256;
        let line = small(&processes.join("sys/kernel/random/boot_id"), MOST).ok();
        let line = line.and_then(|line| String::from_utf8(line).ok());
        Self::said(line.as_deref().unwrap_or_default())
    }

    /// Whether a marker is of the boot this token is of: by the boot it
    /// names, where it names one and this boot's is asked for, and by
    /// `since`, whether its file was written since the boot began,
    /// where it names none. One that names a boot while this boot's
    /// can't be read is taken as this boot's, since nothing says it
    /// isn't and a marker wrongly let go gives up what its session
    /// holds.
    fn made(&self, named: Option<&str>, since: bool) -> bool {
        match (named, self) {
            (Some(named), Self::Read(this)) => named == this,
            (Some(_), Self::Unread) => true,
            (None, _) | (_, Self::Unasked) => since,
        }
    }
}

/// The sessions parked now and the quests they had loaded, as the
/// harness's markers say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parks {
    pub sessions: HashSet<String>,
    /// The quests they named by an id, with a README or not: one there
    /// was none of as the markers were read may have one by the time its
    /// scratch is walked, and a name with none holds nothing.
    pub quests: HashSet<String>,
    /// The markers that told less than one should: those that couldn't be
    /// read as a JSON object or were too large to be, the folder of them
    /// where that can't be, those naming a quest by no id or one there's
    /// no README of, those dated over an hour ahead, those naming
    /// a boot while this boot's token was unread, and those a fault of
    /// the moment kept from being opened. Each keeps no less
    /// than a guard that read no marker kept. Counted with them, and
    /// holding nothing: one written since this boot that names
    /// another. A survey's line counts them all and names the first.
    pub untold: Vec<PathBuf>,
    /// Why the folder's listing failed, or stopped part way, by the
    /// folder: the markers it didn't reach say nothing, so what a
    /// reading before held is missed by none such
    /// (`Lingering::hold`), and no session a record names is ruled
    /// out as parked (`workspaces::resting`).
    pub short: Option<String>,
}

/// What the markers in `parked` say is parked now, each a JSON file
/// named for its session. On 10 December a guard took 2,511 entries a
/// quest had left beside its `tmp/` while its session was parked: a
/// parked session runs no process, and no host's roster need hold it, so
/// its quest read as nobody's. A marker holds from the boot it was
/// made in, as the harness reads one, since what would wake its session
/// goes with the machine. One that names its boot, in `boot`, is this
/// boot's where it names `token`, whenever the clock says the boot
/// began: the boot's time is the wall clock less the time since boot,
/// so a clock stepped forward by more than a park's age dates the boot
/// after the marker, and the guard then read as nobody's a quest whose
/// session the harness still held parked. One that names none is this
/// boot's where its file was written since `booted`. Either holds for
/// a week awake from its writing, by `awake`, so a session parked and
/// forgotten still ages out; the week is counted on the wall clock, so
/// a step forward of a week less a park's age still ends it. A Mac's
/// boot is its clock's zero and it is asked for
/// no token, so there the week alone ends one. A link is no marker. The
/// session is the one the file is named for, whatever it holds, and the
/// quest the one it says in `quest`, read whatever else it says.
/// `quests` is where each quest's README is; `booted` and `now` are
/// wall seconds.
pub fn read(
    parked: &Path,
    quests: &Path,
    (booted, now): (f64, f64),
    token: &Token,
    awake: &Awake,
) -> Parks {
    let mut found = Parks::default();
    let listed: Result<Vec<_>, Error> = fs::read_dir(parked).and_then(Iterator::collect);
    let entries = match listed {
        Ok(entries) => entries,
        // No folder holds no marker, as on a machine whose sessions never
        // park. A link to a folder that is gone is there, and won't list.
        Err(error) if error.kind() == ErrorKind::NotFound && !there(parked) => return found,
        // A listing that fails, at its start or part way, told of fewer
        // markers than there are, which the folder is counted for. It
        // is short whichever, and reads no marker: one way for both,
        // as no folder stops part way on demand to show the other.
        Err(error) => {
            found.untold.push(parked.to_path_buf());
            found.short = Some(format!("{}: {error}", crate::quoted(parked)));
            return found;
        }
    };
    for entry in entries {
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            // One gone since it was listed is a session woken, which
            // what the readings before held says for five minutes more.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            // One listed that can't be looked at still holds the session
            // it is named for, since whether it's a file of this boot
            // and this week went unread, and is counted.
            Err(_) => {
                if let Some(session) = path.file_stem().and_then(|name| name.to_str()) {
                    found.sessions.insert(session.to_owned());
                }
                found.untold.push(path);
                continue;
            }
        };
        let written = metadata
            .modified()
            .ok()
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .map(|since| since.as_secs_f64());
        let week = written.is_some_and(|at| awake.since(at.min(now), now) <= HOLDS);
        if !metadata.is_file() || !week {
            continue;
        }
        // A marker that can't be read as an object names no boot, so
        // is judged by its time, and no quest, so keeps of its quest's
        // what a guard that read none kept, and is counted. One that a
        // fault of the moment kept from being opened says nothing of
        // itself, a boot it names least of all, so it holds whatever
        // its time, as the harness's reading of its boot leaves one
        // untold. Its week has ended it above, by its file's time.
        let said = says(&path);
        let unopened = said.is_err();
        let said = said.ok().flatten();
        let said = said.as_ref().and_then(serde_json::Value::as_object);
        let named = said
            .and_then(|said| said.get("boot"))
            .and_then(serde_json::Value::as_str)
            .filter(|named| !named.is_empty());
        let since = written.is_some_and(|at| at >= booted);
        if !unopened && !token.made(named, since) {
            // One written since this boot that names another is let go,
            // as the harness lets it go, and counted: the clock went
            // back, or the harness reads another token than this does.
            if since {
                found.untold.push(path);
            }
            continue;
        }
        // One that names a boot this guard couldn't judge it by holds
        // with its boot untold. One it couldn't open names no quest,
        // and is counted for that.
        let unjudged = named.is_some() && *token == Token::Unread;
        let mut told = !unjudged && written.is_some_and(|at| at - now <= AHEAD);
        match path.file_stem().and_then(|name| name.to_str()) {
            Some(session) => {
                found.sessions.insert(session.to_owned());
            }
            None => told = false,
        }
        match said.map(|said| said.get("quest")) {
            // A session parks with no quest loaded too.
            Some(None | Some(serde_json::Value::Null)) => {}
            // Held with a README or not, as before the README was asked
            // for: it's asked for here as the survey begins and read
            // again when the quest's scratch is walked, minutes on.
            Some(Some(serde_json::Value::String(quest))) if QUEST_ID.is_match(quest) => {
                told &= quests.join(quest).join("README.md").is_file();
                found.quests.insert(quest.clone());
            }
            _ => told = false,
        }
        if !told {
            found.untold.push(path);
        }
    }
    found.untold.sort();
    found
}

/// A marker a fault of the moment kept from being opened or read.
#[derive(Debug, PartialEq)]
struct Unopened;

/// What the marker at `path` says, where it's a file of no more than
/// `READ` bytes holding JSON, so one swapped for a link or a pipe, or
/// grown, since it was listed is read as neither. `Unopened` is a
/// fault of the moment (`passing`), which says nothing of the file:
/// this process out of open files, say. Read as a marker that names
/// no boot, it was judged by its time, and a clock stepped forward
/// then let go a park of this boot for as long as the fault lasted.
fn says(path: &Path) -> Result<Option<serde_json::Value>, Unopened> {
    match small(path, READ) {
        Ok(text) => Ok(serde_json::from_slice(&text).ok()),
        Err(error) if passing(&error) => Err(Unopened),
        // One that can't be opened or read for what it is says
        // nothing, which its caller counts: it holds by its name alone.
        Err(_) => Ok(None),
    }
}

/// Whether something is at `path`: itself, a link to nowhere among
/// what may be, or past a folder above it that is a link to one that
/// is gone, as a state folder kept on a volume that isn't mounted.
/// What lies past such a link is there and can't be reached: read as
/// no folder, it held no session, no roster and no marker, and every
/// session read as ended. A folder above that is there holds no such
/// entry, and so does one that isn't: nothing tells that from a
/// machine the harness never ran on.
pub(crate) fn there(path: &Path) -> bool {
    let found = |at: &Path| fs::symlink_metadata(at).ok();
    if found(path).is_some() {
        return true;
    }
    let mut folders = path.ancestors().skip(1);
    let nearest = folders.find_map(|above| Some((above, found(above)?)));
    nearest.is_some_and(|(above, kind)| kind.is_symlink() && fs::metadata(above).is_err())
}

/// Whether a failure is a fault of the moment, which says nothing of
/// the file it met: one of the six the harness's reading of a marker's
/// boot takes so (`isPassingFault`, in
/// `harness/lib/internal/files/errno.ts`), so the two judge one
/// marker's boot alike. One more, as a marker gone since it was listed,
/// held a session that had woken.
pub(crate) fn passing(error: &Error) -> bool {
    const PASSING: [i32; 6] = [
        libc::EMFILE,
        libc::ENFILE,
        libc::EAGAIN,
        libc::EBUSY,
        libc::EINTR,
        libc::ENOMEM,
    ];
    (error.raw_os_error()).is_some_and(|fault| PASSING.contains(&fault))
}

/// What the file at `path` holds, where it's a file of no more than
/// `most` bytes: opened once, never through a link and never waited
/// on, and read no further than that.
pub(crate) fn small(path: &Path, most: u64) -> Result<Vec<u8>, Error> {
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut text = Vec::new();
    file.take(most + 1).read_to_end(&mut text)?;
    if u64::try_from(text.len()).is_ok_and(|read| read > most) {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(text)
}

/// What each workspaces source of `config` that names markers reads of
/// them, by the source's name: read once, as a survey or a look at the
/// trees begins, so the scratch and the trees are judged by one reading
/// taken beside the one of the processes. A session woken as a survey
/// walked was otherwise read as neither parked nor running.
pub fn read_each(
    config: &Config,
    clock: (f64, f64),
    token: &Token,
    awake: &Awake,
) -> BTreeMap<String, Parks> {
    config
        .sources
        .iter()
        .filter_map(|(name, source)| match source {
            Source::Workspaces {
                quests,
                parked: Some(parked),
                ..
            } => Some((name.clone(), read(parked, quests, clock, token, awake))),
            _ => None,
        })
        .collect()
}

/// When a reading first found a name's marker gone, in monotonic
/// seconds, and nothing while a marker holds it.
type Missed = Option<f64>;

/// What markers held lately, by its source and its name, against when a
/// reading first missed it.
#[derive(Debug, Default)]
pub struct Lingering {
    sessions: HashMap<(String, String), Missed>,
    quests: HashMap<(String, String), Missed>,
}

impl Lingering {
    /// Notes what `read` holds at `now`, in monotonic seconds, and adds
    /// to it what a marker held until a reading within the last five
    /// minutes first found it gone: a daemon reads the markers each
    /// minute, so what one held stays held until its session's record
    /// can say it runs. The five minutes count from the first reading
    /// that missed the marker, however long after the last that held
    /// it: a survey may walk for an hour, and the readings of the step
    /// after it, its look and each of its surveys, are the first that
    /// could miss a session woken under it. One at an earlier second
    /// than that first holds too, since a clock set back says nothing of
    /// five minutes gone. A marker whose week ended lingers as one gone
    /// does. A reading whose listing failed or stopped part way missed
    /// nothing: the fault of the moment that keeps a marker from being
    /// opened fails the listing as readily, which then read no marker
    /// at all, and five minutes on every parked session was let go. So
    /// what the readings before held stays held while a source's
    /// listing is short, and the five minutes count from the first
    /// whole reading that finds a marker gone. Kept in memory alone: a
    /// guard that starts reads what the markers say then.
    pub fn hold(&mut self, read: &mut BTreeMap<String, Parks>, now: f64) {
        for (source, parks) in read.iter() {
            for session in &parks.sessions {
                let name = (source.clone(), session.clone());
                self.sessions.insert(name, None);
            }
            for quest in &parks.quests {
                let name = (source.clone(), quest.clone());
                self.quests.insert(name, None);
            }
        }
        let read_now = |source: &str| read.get(source);
        let short = |source: &str| read_now(source).is_some_and(|parks| parks.short.is_some());
        self.sessions.retain(|(source, session), missed| {
            let held = read_now(source).is_some_and(|parks| parks.sessions.contains(session));
            held || short(source) || now - *missed.get_or_insert(now) <= LINGERS
        });
        self.quests.retain(|(source, quest), missed| {
            let held = read_now(source).is_some_and(|parks| parks.quests.contains(quest));
            held || short(source) || now - *missed.get_or_insert(now) <= LINGERS
        });
        for (source, session) in self.sessions.keys() {
            if let Some(parks) = read.get_mut(source) {
                parks.sessions.insert(session.clone());
            }
        }
        for (source, quest) in self.quests.keys() {
            if let Some(parks) = read.get_mut(source) {
                parks.quests.insert(quest.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{passing, says};
    use std::ffi::CString;
    use std::io::{Error, ErrorKind};
    use std::os::unix::ffi::OsStrExt;
    use std::time::Duration;

    // The faults of the moment are the harness's six and no other. One
    // fewer judged by its time a marker the harness leaves untold; one
    // more, as a marker gone or one the guard may not read, held for
    // a fault that says what the file is.
    #[test]
    fn a_fault_of_the_moment_is_one_of_the_harness_s_six_and_no_other() {
        let of = |fault: i32| passing(&Error::from_raw_os_error(fault));
        let passes = [
            libc::EMFILE,
            libc::ENFILE,
            libc::EAGAIN,
            libc::EBUSY,
            libc::EINTR,
            libc::ENOMEM,
        ]
        .map(of);
        let stays = [libc::ENOENT, libc::EACCES, libc::ELOOP, libc::EIO].map(of);
        let unnumbered = passing(&ErrorKind::InvalidData.into());
        assert_eq!(
            (passes, stays, unnumbered),
            ([true; 6], [false; 4], false),
            "one of the six faults of the moment wasn't read as one; or a marker gone, \
             refused, behind a link or unreadable was; or a failure of no number was"
        );
    }

    // `read` passes over a link and a pipe before it opens one, so what
    // `says` refuses is one swapped in between the two: a link to a whole
    // marker says nothing, and a pipe nobody writes to says nothing at
    // once, where an open that waited would hold the guard's step for
    // good. The pipe is read on a thread of its own, which a writer lets
    // go where it did wait.
    #[test]
    fn a_marker_swapped_for_a_link_or_a_pipe_says_nothing_and_is_never_waited_on() {
        let home = tempfile::tempdir().unwrap();
        let whole = home.path().join("whole.json");
        std::fs::write(&whole, r#"{"quest":"QEST-20200101-HELDAA"}"#).unwrap();
        assert!(
            (says(&whole).ok().flatten())
                .is_some_and(|said| said["quest"] == "QEST-20200101-HELDAA"),
            "a whole marker said nothing"
        );
        let link = home.path().join("link.json");
        std::os::unix::fs::symlink(&whole, &link).unwrap();
        assert_eq!(
            says(&link).ok(),
            Some(None),
            "a marker was read through a link, or a link read as a fault of the moment"
        );
        let pipe = home.path().join("pipe.json");
        let name = CString::new(pipe.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "no pipe could be made"
        );
        let (said, heard) = std::sync::mpsc::channel();
        let read = pipe.clone();
        let reader = std::thread::spawn(move || said.send(says(&read).ok()));
        let idle = Duration::from_secs(5);
        let timed = test_pace::Timed::start();
        let told = heard.recv_timeout(timed.allowed(idle));
        if told.is_err() {
            // Opened to write, which ends the reader's wait.
            drop(std::fs::OpenOptions::new().write(true).open(&pipe));
        }
        reader.join().unwrap().unwrap();
        assert_eq!(
            told,
            Ok(Some(None)),
            "a pipe named as a marker was waited on or read: {}",
            timed.said(idle)
        );
    }
}
