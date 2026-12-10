//! Held sessions: a program run on a terminal that a holder of its own
//! keeps, so the window it started in can close and any terminal on this
//! machine can take it up again, as dtach does.
//!
//! Each holder is a process of its own, outside the node, since a service
//! manager restarting the node stops everything the node started; a node
//! that starts one as a systemd unit puts it in a scope of its own. It
//! serves one socket, `<id>.sock`, in the realm's folder of held sessions,
//! beside a record, `<id>.json`, saying what it holds; both go when the
//! program ends.
//!
//! A program that exits with [`holder::PARKED`] is parked, not ended: it
//! has let its memory go while it waits. Its holder keeps its terminal
//! and every window joined to it, and starts it again on the same
//! terminal when a key is typed in one of them or when its wake file,
//! `<id>.wake`, appears. The program is told that file in
//! `MYCELIUM_WAKE`, so whatever wakes it needs to know nothing of this
//! folder. One that says as it parks where its steers land, in
//! `<id>.steers` (told in `MYCELIUM_STEERS`), wakes too as one lands
//! there that would give it a turn ([`steering`]). One that exits with
//! [`holder::GONE`] having written `<id>.gone` (told in `MYCELIUM_GONE`),
//! its pi host away, is kept the same way, and also starts again by
//! itself after a pause, as its host may be back; any other exit ends it.
//! Whether its host was ever here since the holder started is kept in
//! `<id>.reached` (told in `MYCELIUM_REACHED`), which the program writes
//! once it finds its host, so the window can say which.
//!
//! - [`holder`]: the holder, keeping the program's terminal
//! - [`attach`]: a terminal joining a holder
//! - [`end`]: ending a held session for good, as its orchestrator or the
//!   person asks
//! - [`start`]: starting a holder in a process of its own
//! - [`fence`]: the fence its node says it started a hold in
//! - [`kept_path`]: which folders of a plain run's path it keeps
//! - [`modes`]: what the program asked of its terminal, for one joining
//! - [`title`]: the window title the program set last, for one joining
//! - [`environment`]: the person's environment now, given to each start
//! - [`journal`]: where a holder says how each run of its program ended
//! - [`outcome`]: how a hold ended, and the last its program showed, kept
//!   once it is gone as `<id>.ended`
//! - [`named`]: the commands a held session may start again by
//! - [`steering`]: the steers a parked program wakes for
//! - [`stood`]: the mark that a hold's run began with no tree
//! - [`turn`]: a resuming program's wait for its node to give it a turn
//!
//! What a joined terminal sends its holder is framed, as [`Said`]; what
//! the holder sends back is the modes the program asked for so far and
//! the title it set last, then the program's output as it came.

pub mod attach;
pub mod end;
pub mod environment;
pub mod fence;
pub mod holder;
pub mod joins;
pub mod journal;
pub mod kept_path;
pub mod modes;
pub mod named;
pub mod outcome;
pub mod start;
pub mod steering;
pub mod stood;
pub mod title;
pub mod turn;

pub use fence::{fenced_by, fenced_in, say_fenced};
pub use named::{AGAIN_SAID, WAKE_SAID, again, name_next, name_own, name_resume, next, resume};

use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use notify::Watcher;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::sync::mpsc;

use crate::record::Window;

/// What a holder keeps beside its socket, saying what it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    /// Its id, which names its socket.
    pub id: String,
    /// The program and its arguments.
    pub command: Vec<String>,
    /// The folder the program started in.
    pub folder: PathBuf,
    /// The holder's process.
    pub holder: u32,
    /// The program's process, or 0 while it is parked.
    pub pid: u32,
    /// Whether the program is parked, waiting to be started again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
    /// When it was started, as an RFC 3339 time.
    pub since: String,
    /// How many terminals are joined to it now, whether each said which
    /// window it is or not, as one joined from another machine doesn't.
    /// A holder from before the count says none: [`held`] then counts
    /// its joins' marks ([`joins`]), and none is not known, never nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined: Option<u32>,
    /// Since when no terminal is joined to it, as an RFC 3339 time: its
    /// start or when the last left; only at `joined` 0, none if none ever was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unjoined_since: Option<String>,
    /// The windows joined to it that said which they are, the latest
    /// last; each goes the moment its terminal leaves.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<Window>,
}

/// A terminal's size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// Its rows.
    pub rows: u16,
    /// Its columns.
    pub cols: u16,
}

/// What a joined terminal says to its holder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// Bytes typed, for the program.
    Typed(Vec<u8>),
    /// The terminal's size, first on joining and again on each change.
    Size(Size),
    /// The window the terminal is, once on joining, if it can say.
    Window(Window),
}

const TYPED: u8 = 0;
const SIZE: u8 = 1;
const WINDOW: u8 = 2;

impl Said {
    /// The frame this is sent as: a tag, a length of two bytes, and what
    /// it carries. Bytes typed past a frame's length go in several.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut frames = Vec::new();
        match self {
            Self::Typed(bytes) => {
                for piece in bytes.chunks(usize::from(u16::MAX)) {
                    frames.push(TYPED);
                    frames.extend_from_slice(&length(piece).to_be_bytes());
                    frames.extend_from_slice(piece);
                }
            }
            Self::Size(size) => {
                frames.push(SIZE);
                frames.extend_from_slice(&4u16.to_be_bytes());
                frames.extend_from_slice(&size.rows.to_be_bytes());
                frames.extend_from_slice(&size.cols.to_be_bytes());
            }
            Self::Window(window) => {
                // A window is a few short names, far under a frame's length.
                let body = serde_json::to_vec(window).unwrap_or_default();
                frames.push(WINDOW);
                frames.extend_from_slice(&length(&body).to_be_bytes());
                frames.extend_from_slice(&body);
            }
        }
        frames
    }

    /// The next frame from `reading`, or nothing once it has closed.
    pub async fn read(reading: &mut (impl AsyncRead + Unpin)) -> io::Result<Option<Self>> {
        let mut head = [0u8; 3];
        match reading.read_exact(&mut head).await {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(error) => return Err(error),
        }
        let mut body = vec![0u8; usize::from(u16::from_be_bytes([head[1], head[2]]))];
        reading.read_exact(&mut body).await?;
        match (head[0], body.as_slice()) {
            (TYPED, _) => Ok(Some(Self::Typed(body))),
            (SIZE, [r0, r1, c0, c1]) => Ok(Some(Self::Size(Size {
                rows: u16::from_be_bytes([*r0, *r1]),
                cols: u16::from_be_bytes([*c0, *c1]),
            }))),
            (WINDOW, _) => serde_json::from_slice(&body)
                .map(|window| Some(Self::Window(window)))
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
            (tag, _) => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("a terminal sent a frame this holder doesn't know, tagged {tag}"),
            )),
        }
    }
}

fn length(piece: &[u8]) -> u16 {
    u16::try_from(piece.len()).unwrap_or(u16::MAX)
}

/// A new holder's id: short, and unlike any other held on this machine.
#[must_use]
pub fn new_id() -> String {
    let seed = format!(
        "{}-{}",
        jiff::Timestamp::now().as_nanosecond(),
        std::process::id()
    );
    blake3::hash(seed.as_bytes()).to_hex()[..8].to_owned()
}

/// What `mycelium holds` reads in an id's place as the asker's own
/// hold, so no holder has it as its id.
const OWN: &str = "self";

/// Whether `id` is one a holder could have: 1 to 64 letters and
/// digits alone, so it names nothing outside the held folder and
/// reads as one word wherever it is said; and never [`OWN`], which
/// said beside `holds ID end` ends the hold of whoever runs it.
#[must_use]
pub fn is_an_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric()) && id != OWN
}

/// The socket of the session held as `id` in `dir`.
#[must_use]
pub fn socket(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.sock"))
}

/// The file whose appearing wakes the session held as `id` in `dir`
/// while it is parked.
#[must_use]
pub fn wake(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.wake"))
}

/// The file a program held as `id` in `dir` may write, as it parks,
/// saying where its steers land and which wake it ([`steering::Steers`]).
#[must_use]
pub fn steers(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.steers"))
}

/// The file a program held as `id` in `dir` writes as it exits
/// [`holder::GONE`], saying its pi host is away, as attach does: a
/// program exiting so for a reason of its own, as one whose tools are
/// unavailable may, writes none and ends as any other. It holds the
/// writer's pid and how its host is gone ([`Gone::said`]), so the holder
/// heeds only the program it started, never a process under it.
#[must_use]
pub fn gone(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.gone"))
}

/// How a held program's pi host is gone, as it says in [`gone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    /// The host was there since the holder started, and has gone, as it
    /// does as it stops or restarts.
    Away,
    /// No host by its name has been here since the holder started, as for
    /// a mistyped realm or a host taken away, or one not yet started.
    Unseen,
}

impl Gone {
    /// What [`say_gone`] writes for the process `pid`.
    #[must_use]
    pub fn said(self, pid: u32) -> String {
        let how = match self {
            Self::Away => "away",
            Self::Unseen => "unseen",
        };
        format!("{pid} {how}\n")
    }

    /// How the gone file `said` says the host is gone, if the process
    /// `pid` wrote it: one another process wrote says nothing. One
    /// written as nothing is an older attach's, which named no writer,
    /// as one still on the path after a rollback writes it, and says the
    /// host is away, as that attach meant.
    #[must_use]
    pub fn heard(said: &str, pid: u32) -> Option<Self> {
        let mut words = said.split_whitespace();
        let Some(writer) = words.next() else {
            return Some(Self::Away);
        };
        if writer.parse::<u32>().ok()? != pid {
            return None;
        }
        Some(match words.next() {
            Some("unseen") => Self::Unseen,
            _ => Self::Away,
        })
    }
}

/// Says to the holder of the program running this, if any, that its pi
/// host is gone, and how, as it is about to exit [`holder::GONE`].
pub fn say_gone(how: Gone) {
    if let Some(gone) = std::env::var_os(GONE_SAID) {
        // A holder not told ends the window, as it did before it kept one
        // for a pi host away: nothing worse than that follows.
        let _ = fs::write(gone, how.said(std::process::id()));
    }
}

/// What a held program is told the path of [`gone`] in.
pub const GONE_SAID: &str = "MYCELIUM_GONE";

/// The file a program held as `id` in `dir` writes just before it
/// quits to park, so its holder keeps it parked however that quit ends:
/// pi's own end may hang, as one did on a name lookup on 2026-11-21,
/// until a signal ends it, which says no [`holder::PARKED`].
#[must_use]
pub fn parked(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.parked"))
}

/// The file an end asked for writes for the hold `id` in `dir` just
/// before it tells the program to end, so its holder keeps the end as
/// asked, though the program's own signal reaches the holder before the
/// holder is told.
#[must_use]
pub fn ending(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.ending"))
}

/// The file the node writes for the hold `id` in `dir` once it holds,
/// naming the fence it started it in ([`say_fenced`]): the node's own
/// word for it, where no session's account may write `dir`, as on a
/// room, whose sessions run as an account of their own.
#[must_use]
pub fn fenced(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.fenced"))
}

/// What a held program is told the path of [`parked`] in.
pub const PARKED_SAID: &str = "MYCELIUM_PARKED";

/// What a held program is told the id of its hold in.
pub const HELD_SAID: &str = "MYCELIUM_HELD";

/// Marks the hold of the program running this as parked, in the file
/// its holder named it ([`PARKED_SAID`]), as that program does just
/// before it quits to park: written empty, over nothing, so a mark
/// that stands is left, a link there isn't followed and nothing waits
/// on a pipe in its place. False where no holder named it one, as a
/// program in no hold is named none.
///
/// # Errors
///
/// When the mark can't be written, so what quits to park next never
/// takes it for marked.
pub fn say_parked() -> io::Result<bool> {
    use rustix::fs::{Mode, OFlags};
    let Some(mark) = std::env::var_os(PARKED_SAID).filter(|mark| !mark.is_empty()) else {
        return Ok(false);
    };
    let marking = OFlags::WRONLY
        | OFlags::CREATE
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::NOCTTY
        | OFlags::CLOEXEC;
    rustix::fs::open(Path::new(&mark), marking, Mode::RUSR | Mode::WUSR)?;
    Ok(true)
}

/// The file a program held as `id` in `dir` writes, naming its pi host,
/// once that host answers it ([`say_reached`]), kept until the holder
/// ends, so a later run that finds none knows its host was here and is
/// away, rather than never here at all.
#[must_use]
pub fn reached(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.reached"))
}

/// Says to the holder of the program running this, if any, that its pi
/// host `host` answered it.
pub fn say_reached(host: &str) {
    if let Some(reached) = std::env::var_os(REACHED_SAID) {
        // Unsaid, a later run finding no socket says its host was never
        // here, and the window still waits for it.
        let _ = fs::write(reached, host);
    }
}

/// Whether the pi host `host` answered the program running this in an
/// earlier run since its holder started ([`say_reached`]); one another
/// host answered says no, and one no holder runs is never told, so says
/// it was.
#[must_use]
pub fn reached_before(host: &str) -> bool {
    reached_in(
        std::env::var_os(REACHED_SAID).as_deref().map(Path::new),
        host,
    )
}

/// Whether the file at `reached`, told to the program running this, says
/// `host` answered it; with none told, no holder runs it, so it was.
fn reached_in(reached: Option<&Path>, host: &str) -> bool {
    reached.is_none_or(|reached| read_small(reached).is_some_and(|said| said == host))
}

/// The few bytes a program under a holder writes to tell it something,
/// read without following a link and only from a plain file, so that
/// nothing under the program can make the holder wait on a pipe, read
/// without end, or take a terminal as its own; none when there's no such
/// file.
#[must_use]
pub fn read_small(path: &Path) -> Option<String> {
    let file = open_small(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    said_small(file)
}

/// What stands at `path`, opened to be read as [`read_small`] reads.
fn open_small(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{Mode, OFlags};
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    Ok(fs::File::from(rustix::fs::open(
        path,
        flags,
        Mode::empty(),
    )?))
}

/// The few bytes [`read_small`] takes of `file`.
fn said_small(file: fs::File) -> Option<String> {
    use std::io::Read as _;
    // A pid and a word, or a host's name, with room to spare.
    const SAID_MOST: u64 = 256;
    let mut said = String::new();
    file.take(SAID_MOST).read_to_string(&mut said).ok()?;
    Some(said)
}

/// What a held program is told the path of [`reached`] in.
pub const REACHED_SAID: &str = "MYCELIUM_REACHED";

/// The most bytes of a record that are read: past what any command a
/// kernel starts, and the windows joined to it, come to.
pub(crate) const RECORD_MOST: u64 = 8 << 20;

/// What the record at `path` says is held, read as [`read_small`]
/// reads: without waiting, through no link and only from a plain file
/// of at most [`RECORD_MOST`] bytes; none where it is none of those.
pub(crate) fn recorded(path: &Path) -> Option<Held> {
    use std::io::Read as _;
    let file = open_small(path).ok()?;
    let looked = file.metadata().ok()?;
    if !looked.is_file() {
        return None;
    }
    // Its length is asked first, so one that goes on costs no read;
    // the read is bounded all the same, since a file may grow.
    if looked.len() > RECORD_MOST {
        say_longer(path);
        return None;
    }
    let mut said = Vec::new();
    let read = file.take(RECORD_MOST + 1).read_to_end(&mut said).ok()?;
    if u64::try_from(read).is_ok_and(|read| read > RECORD_MOST) {
        say_longer(path);
        return None;
    }
    serde_json::from_slice(&said).ok()
}

/// Says in the log that the record at `path` is passed over as longer
/// than is read, once for each path while this process runs, since
/// what is held is read again and again: a hold whose holder may well
/// run then stands in no list, which nothing else would say.
fn say_longer(path: &Path) {
    use std::collections::HashSet;
    use std::sync::{LazyLock, Mutex, PoisonError};
    static SAID: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
    let first = SAID
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.to_owned());
    if first {
        crate::lines::say(&format!(
            "the record {} is longer than the {RECORD_MOST} bytes read of one, so its hold \
             is in no list while it is, though its holder may run; this is said once",
            path.display()
        ));
    }
}

/// Every session held in `dir` whose holder still runs, oldest first.
/// A record that is a pipe, a link or a file that goes on is passed
/// over as one that doesn't parse is, so nothing left among them
/// holds up whoever reads what is held; one passed over for its
/// length is said in the log, once.
#[must_use]
pub fn held(dir: &Path) -> Vec<Held> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut all: Vec<Held> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .filter_map(|entry| recorded(&entry.path()))
        .filter(|one| socket(dir, &one.id).exists() && runs(one.holder))
        .map(joins::counting(dir))
        .collect();
    all.sort_by(|a, b| a.since.cmp(&b.since));
    all
}

/// Whether anything of a hold lies in `dir` as `id`, its record or
/// its socket, whether or not a holder runs for it. It is asked by
/// name and reads no record, so what [`held`] passes over to hold no
/// reader up, a record that won't parse or is longer than is read, a
/// holder that died, a socket not yet made, is still found. An `id`
/// no holder could have ([`is_an_id`]) names nothing here.
///
/// # Errors
///
/// When the record or the socket can't be looked for, as where `dir`
/// can't be searched: what lies there can't be told, and whoever asks
/// says what it takes that to mean.
pub fn lies(dir: &Path, id: &str) -> io::Result<bool> {
    let there = |path: PathBuf| match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    };
    if !is_an_id(id) {
        return Ok(false);
    }
    Ok(there(dir.join(format!("{id}.json")))? || there(socket(dir, id))?)
}

/// How many sessions held in `dir` run now, parked ones aside: what a
/// machine's most counts of them ([`crate::facts::Machine::holds`]).
#[must_use]
pub fn running(dir: &Path) -> u32 {
    let running = held(dir).iter().filter(|one| !one.parked).count();
    u32::try_from(running).unwrap_or(u32::MAX)
}

/// Watches `dir`, made if it isn't there, telling `changed` each time what
/// is held there changes: a session held or let go, or a window joined or
/// left. The watch lasts as long as what this answers is kept.
pub fn watch(dir: &Path) -> io::Result<(notify::RecommendedWatcher, mpsc::UnboundedReceiver<()>)> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let (tell, told) = joins::telling(dir);
    let heard = tell.clone();
    let mut watcher = crate::watching::watcher(move |event: notify::Result<notify::Event>| {
        heard.heard(changes_a_record(&event));
    })
    .map_err(io::Error::other)?;
    watcher
        .watch(dir, notify::RecursiveMode::NonRecursive)
        .map_err(io::Error::other)?;
    tell.waits();
    Ok((watcher, told))
}

/// Whether `event` may change what is held: a record or a join's mark
/// written, renamed or removed, or events missed. Opening or reading one
/// changes nothing, and answering one would have the node read again without end:
/// the watch asks for none (`watching`), and this keeps out any a backend
/// says anyway.
fn changes_a_record(event: &notify::Result<notify::Event>) -> bool {
    let Ok(event) = event else {
        return true;
    };
    if event.need_rescan() {
        return true;
    }
    let only_looked = matches!(
        event.kind,
        notify::EventKind::Access(_)
            | notify::EventKind::Modify(notify::event::ModifyKind::Metadata(_))
    );
    !only_looked
        && event.paths.iter().any(|path| {
            path.extension()
                .is_some_and(|ext| ext == "json" || ext == joins::MARK)
                && !path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with('.'))
        })
}

fn runs(pid: u32) -> bool {
    i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .is_some_and(|pid| rustix::process::test_kill_process(pid).is_ok())
}

#[cfg(test)]
mod record_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{AccessKind, AccessMode, CreateKind, EventKind, ModifyKind};

    #[test]
    fn a_gone_file_is_heard_only_from_its_writer_and_says_how() {
        assert_eq!(Gone::heard(&Gone::Away.said(7), 7), Some(Gone::Away));
        assert_eq!(
            Gone::heard(&Gone::Unseen.said(7), 7),
            Some(Gone::Unseen),
            "a host never here is told apart from one away"
        );
        assert_eq!(
            Gone::heard(&Gone::Away.said(8), 7),
            None,
            "one another process wrote says nothing"
        );
        assert_eq!(
            Gone::heard("\n", 7),
            Some(Gone::Away),
            "one written as nothing is an older attach's, saying its host is away"
        );
        assert_eq!(
            Gone::heard("7 lost\n", 7),
            Some(Gone::Away),
            "and a word it doesn't know says away, as an attach of before did"
        );
    }

    #[test]
    fn what_a_held_program_says_is_read_only_from_a_plain_file_and_only_so_far() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let plain = root.path().join("plain");
        fs::write(&plain, "4100 away\n").expect("a file written");
        assert_eq!(read_small(&plain).as_deref(), Some("4100 away\n"));
        let long = root.path().join("long");
        fs::write(&long, "7".repeat(100_000)).expect("a file written");
        assert_eq!(
            read_small(&long).map(|said| said.len()),
            Some(256),
            "one that goes on is read only so far"
        );
        let linked = root.path().join("linked");
        std::os::unix::fs::symlink(&plain, &linked).expect("a link made");
        assert_eq!(read_small(&linked), None, "a link is never followed");
        let pipe = root.path().join("pipe");
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe made");
        assert_eq!(read_small(&pipe), None, "nor is a pipe waited on");
        assert_eq!(read_small(&root.path().join("none")), None);
    }

    #[test]
    fn a_host_was_reached_only_as_the_file_names_it() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let reached = root.path().join("window1.reached");
        assert!(
            !reached_in(Some(&reached), "harbour-background"),
            "none written says no host has answered"
        );
        fs::write(&reached, "harbour-background").expect("a file written");
        assert!(
            reached_in(Some(&reached), "harbour-background"),
            "the host it names answered"
        );
        assert!(
            !reached_in(Some(&reached), "harbour-attended"),
            "another host never did"
        );
        assert!(
            reached_in(None, "harbour-background"),
            "a program no holder runs is never told, so says it was"
        );
    }

    #[test]
    fn only_a_records_change_is_told_never_its_reading() {
        let at = |kind: EventKind, name: &str| {
            Ok(notify::Event::new(kind).add_path(PathBuf::from("/run/work.held").join(name)))
        };
        let cases = [
            (EventKind::Create(CreateKind::File), "ab12.json", true),
            (EventKind::Modify(ModifyKind::Any), "ab12.json", true),
            (
                EventKind::Access(AccessKind::Open(AccessMode::Read)),
                "ab12.json",
                false,
            ),
            (
                EventKind::Access(AccessKind::Close(AccessMode::Read)),
                "ab12.json",
                false,
            ),
            (EventKind::Access(AccessKind::Read), "ab12.json", false),
            (EventKind::Create(CreateKind::File), ".ab12.json", false),
            (EventKind::Create(CreateKind::File), "ab12.sock", false),
        ];
        for (kind, name, told) in cases {
            assert_eq!(
                changes_a_record(&at(kind, name)),
                told,
                "{kind:?} of {name}"
            );
        }
        assert!(
            changes_a_record(&Err(notify::Error::generic("the queue overflowed"))),
            "a watch that failed may have missed a change"
        );
    }

    #[test]
    fn the_sessions_held_running_are_counted_and_a_parked_one_isnt() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        assert_eq!(running(dir.path()), 0, "nothing is held in an empty folder");
        let hold = |id: &str, parked: bool, holder: u32| {
            let one = Held {
                id: id.to_owned(),
                command: vec!["pi".to_owned()],
                folder: dir.path().to_owned(),
                holder,
                pid: if parked { 0 } else { holder },
                parked,
                since: "2026-11-23T13:11:00Z".to_owned(),
                joined: None,
                unjoined_since: None,
                windows: Vec::new(),
            };
            fs::write(
                dir.path().join(format!("{id}.json")),
                serde_json::to_vec(&one).expect("a record"),
            )
            .expect("the record written");
            fs::write(socket(dir.path(), id), b"").expect("its socket stands in");
        };
        hold("ab12", false, std::process::id());
        hold("cd34", false, std::process::id());
        hold("ef56", true, std::process::id());
        hold("gh78", false, u32::MAX);
        assert_eq!(
            running(dir.path()),
            2,
            "the two whose holder runs and aren't parked are counted, the parked one and the \
             one whose holder has gone aren't"
        );
    }

    #[tokio::test]
    async fn what_a_terminal_says_crosses_whole() {
        let long = vec![b'x'; usize::from(u16::MAX) + 10];
        let said = [
            Said::Size(Size {
                rows: 30,
                cols: 100,
            }),
            Said::Typed(b"echo hi\r".to_vec()),
            Said::Typed(long.clone()),
            Said::Window(
                serde_json::from_value(serde_json::json!({"terminal": "kitty", "id": "13",
                    "within": "unix:@kitty-6753", "app_id": "pi-session.4"}))
                .expect("a window reads"),
            ),
        ];
        let sent: Vec<u8> = said.iter().flat_map(Said::encode).collect();
        let mut reading = sent.as_slice();
        let mut heard = Vec::new();
        while let Some(one) = Said::read(&mut reading).await.expect("frames read") {
            heard.push(one);
        }
        assert_eq!(
            heard[..2],
            said[..2],
            "a size and a few bytes cross as sent"
        );
        assert_eq!(heard.last(), said.last(), "a window crosses as it was said");
        let typed: Vec<u8> = heard[2..heard.len() - 1]
            .iter()
            .flat_map(|one| match one {
                Said::Typed(bytes) => bytes.clone(),
                Said::Size(_) | Said::Window(_) => Vec::new(),
            })
            .collect();
        assert_eq!(
            typed, long,
            "bytes past one frame's length cross in several"
        );
    }
}
