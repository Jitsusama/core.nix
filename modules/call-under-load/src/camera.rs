//! Whether Joel's camera gives a picture before each of his meetings, so a
//! call that would open on none, as his Meet at 09:39 on 23 Nov did, is
//! told to him before he joins rather than seen by those he meets.
//!
//! Each minute its timer runs `call-under-load camera`. When a meeting of
//! his starts between 18 and 22 minutes from now, no call is on, no
//! meeting is on or less than 15 minutes off while it reads, and that
//! meeting wasn't checked yet, it takes the camera his programs take:
//! one plugged in that he can open, as Joel chose for the camera program,
//! and otherwise the machine's own. Only a loopback, which hands its frames
//! to every reader at once, is read, through PipeWire as Tuple reads it:
//! for five frames past its splash, each dropped, so nothing it sees is
//! kept, and given two minutes, since the built-in's first frame can take
//! 40 s under memory pressure. Read directly, a camera can give frames that
//! PipeWire still refuses a reader, as it refused Tuple at 10:01 on 3 Dec
//! when Chromium had left the loopback's rate unreduced. Any other
//! camera is only asked what it sends and never read, since a USB camera
//! gives its frames to one program at a time and Meet must always get it.
//! Frames arriving is what's checked, not what's in them. When the camera
//! gives nothing, a notice from Camera says so, with the meeting and how
//! soon it starts; when PipeWire lists no source for it, the notice says
//! that instead, as nothing was read. A notice that isn't the day's first
//! camera warning says so.
//!
//! Long because each way a check can go wrong under load, a relay mending
//! itself, a camera not there yet, systemd slow to answer, is a case its
//! tests replay beside the code that decides it.

use crate::gate::{Calendar, Call, Meeting};
use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const MIN_MS: u64 = 60_000;
/// How long before a meeting, and through it, no camera is read, since
/// Joel may be setting up and a camera in use is one he sees and didn't
/// start, as at 09:51 on 24 Nov.
const UNREAD_MS: u64 = 15 * MIN_MS;
/// The longest a check takes from its first question to its last: up to
/// three asks of a-call-is-on, systemd's budget each side of the read,
/// PipeWire's for its graph and the read's own wait come to exactly 180 s,
/// with no slack, so a longer ask needs a longer window too.
const READ_MS: u64 = 3 * MIN_MS;
/// The soonest a meeting may start for its check to begin: any later and
/// the check could still be reading inside the quarter hour.
const SOONEST_MS: u64 = UNREAD_MS + READ_MS;
/// The latest: 22 minutes out, so a fault worth a second look found at the
/// first run still has the minute it needs, with a minute's slack, before
/// the window closes.
const LEAD_MS: u64 = SOONEST_MS + 4 * MIN_MS;
/// How long a loopback is given to send its frames.
pub const WAIT: Duration = Duration::from_secs(120);
/// How long any other camera is given to answer.
const ANSWER: Duration = Duration::from_secs(10);
/// How many frames make a picture: more than one, so a camera that sends a
/// frame and stalls isn't taken for one that works.
const FRAMES: u32 = 5;
/// How many frames may be the splash, so the read asks for them and five
/// more: a relay hands its splash to the
/// loopback until it hears a reader, then stops it before the camera's
/// setup, so only the first frames may be the splash. Three seconds of
/// them at 30 a second gives a loaded relay time to hear the reader,
/// while a camera whose first frame takes 40 s needs only a little over
/// a frame a second after it to give the rest inside the wait. A longer
/// skip trades a missed splash for a slow camera told falsely, and which
/// is likelier waits on the relay and camera measured under load.
const SPLASH: u32 = 90;
/// What Tuple asked PipeWire for when it was refused: its formats, any
/// size, 1 to 30 fps.
const TUPLES_ASK: &str = "video/x-raw,format={I420,NV12,YUY2},framerate=[1/1,30/1]";
/// How long systemd has to say which run the relay is on, each side of
/// the read, and PipeWire which source the loopback is: one ask may take
/// all of it, as an answer slowed by load needs, and one that fails at
/// once is asked again a second later until it's spent. The three 15 s
/// asks keep the whole check inside its unit's four minutes.
const SHOWN: Duration = Duration::from_secs(15);
/// How long a failed ask waits before the next, so a bus that refused
/// one isn't asked again in the same moment.
const PAUSE: Duration = Duration::from_secs(1);
/// How long a meeting's check is remembered, so each is checked once.
const KEPT_MS: u64 = 24 * 60 * MIN_MS;

/// Why a camera gave no picture.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    /// Nothing came before its time was up.
    Silent,
    /// The program ended without one, saying how.
    Ended(String),
    /// The relay feeding the loopback started again while it was read, so
    /// what came may be its placeholder rather than the camera.
    Restarted,
    /// Frames came, but systemd couldn't say, as under the heaviest load,
    /// whether the relay started again while they did, so they may be its
    /// placeholder. It says nothing sure of the camera.
    Unsure,
    /// The machine's camera, or the file naming it, isn't there.
    Missing,
    /// PipeWire lists no video source for the camera, so a program that
    /// takes it through PipeWire finds none, though its device may stand
    /// and give frames to one that opens it directly, as on 9 December.
    /// Nothing was read, so it says nothing of the camera's picture.
    Unoffered,
    /// PipeWire couldn't be asked, as under the heaviest load, which camera
    /// it offers the loopback as, or its answer couldn't be read. It says
    /// nothing of the camera.
    Unlisted,
    /// The machine slept or stalled, so the read was cut short or never
    /// begun rather than run into the quarter hour before a meeting. It
    /// says nothing of the camera.
    Paused,
}

/// What a check comes to.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The camera gave what it was asked for.
    Fine,
    /// Joel is told, and the meeting kept as checked once he is.
    Tell(Fault),
    /// Read again next minute: a relay mending itself, a camera not there
    /// yet or one that couldn't be opened while its relay starts may be
    /// fine by then, and the window has a minute to spare. Only a camera
    /// silent for the whole wait is told at once.
    Again(Fault),
    /// The read ended inside the quarter hour before the meeting or after
    /// it began, or was cut short by a pause with no minute left to look
    /// again, which only a suspend or a stall brings about, or gave frames
    /// its relay couldn't be asked about with no minute left. It's kept as
    /// checked and only journalled: the fault may be the pause's or the
    /// stall's, and a notice now would be late or false.
    Late(Fault),
}

/// Whether the next minute's check could fall outside the window, so a
/// fault seen now must be told now. The next run is given a minute's
/// slack past its own, since under load it can start late.
pub fn last_chance(start: u64, now: u64) -> bool {
    start < now + SOONEST_MS + 2 * MIN_MS
}

/// What a check of the meeting starting at `start`, ended at `now`, comes
/// to.
pub fn settled(gave: Result<(), Fault>, start: u64, now: u64) -> Outcome {
    match gave {
        Ok(()) => Outcome::Fine,
        Err(fault) if start < now + UNREAD_MS => Outcome::Late(fault),
        Err(
            fault @ (Fault::Restarted
            | Fault::Unsure
            | Fault::Unlisted
            | Fault::Missing
            | Fault::Unoffered
            | Fault::Ended(_)
            | Fault::Paused),
        ) if !last_chance(start, now) => Outcome::Again(fault),
        // A pause, frames a stalled systemd couldn't vouch for, or a
        // PipeWire that couldn't be asked, say nothing of the camera, so
        // none is ever told as dead.
        Err(fault @ (Fault::Paused | Fault::Unsure | Fault::Unlisted)) => Outcome::Late(fault),
        Err(fault) => Outcome::Tell(fault),
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::Silent => f.write_str("nothing came"),
            Fault::Ended(how) => f.write_str(how),
            Fault::Restarted => f.write_str("its relay started again while it was read"),
            Fault::Unsure => f.write_str(
                "frames came, but systemd couldn't say whether its relay started again meanwhile",
            ),
            Fault::Missing => f.write_str("it isn't there"),
            Fault::Unoffered => f.write_str("PipeWire lists no video source for it"),
            Fault::Unlisted => f.write_str("PipeWire couldn't be asked which camera it is"),
            Fault::Paused => f.write_str("the machine slept or stalled, so it wasn't read in time"),
        }
    }
}

/// The system unit that feeds a machine's camera to its loopback, as the
/// XPS 14's does (hardware/dell-xps-14-da14260/camera/camera.nix). It
/// restarts itself when a reader has had no frame for 20 s, so a restart
/// while the loopback is read means the camera gave nothing.
const RELAY: &str = "camera.service";

/// The relay's run, by systemd's id for it, empty on a machine with no
/// such unit or none running, or nothing when systemd couldn't be asked,
/// as under the load that stalls a camera, in the time it's given.
pub fn relay_run() -> Option<String> {
    let args = ["show", "--value", "--property=InvocationID", RELAY].map(String::from);
    answered("systemctl", &args, SHOWN, PAUSE).ok()
}

/// What systemd shows when asked `args`, once it answers inside
/// `deadline`; nothing where it refused or the machine's load kept the
/// answer past it.
pub fn shown(args: &[String], deadline: Duration) -> Option<String> {
    said("systemctl", args, deadline).ok()
}

/// Why a program gave no answer.
#[derive(Debug, PartialEq, Eq)]
enum Unheard {
    /// It couldn't run, or ended failing: a PipeWire that isn't running
    /// refuses at once, and so refuses Tuple too.
    Refused,
    /// It was still running when its time was up, as one slowed by load is.
    Cut,
}

/// What `program` printed once one of its runs answered inside `budget`,
/// asked as [`asked_until`] asks.
fn answered(
    program: &str,
    args: &[String],
    budget: Duration,
    pause: Duration,
) -> Result<String, Unheard> {
    asked_until(budget, pause, |left| said(program, args, left))
}

/// What `ask` answered once one of its asks did inside `budget`: an ask
/// may take what's left of it, and one that failed is asked again after
/// `pause` while any is left. With no answer, the last ask that said
/// something of the program says why: a refusal, or load cutting it
/// short. An ask cut at the budget's end says only that the time ran out,
/// so it never hides a refusal before it; with nothing else said, or no
/// ask begun, it was cut, since the program may only be slow.
fn asked_until(
    budget: Duration,
    pause: Duration,
    mut ask: impl FnMut(Duration) -> Result<String, Unheard>,
) -> Result<String, Unheard> {
    let until = Instant::now() + budget;
    let mut unheard = Unheard::Cut;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(unheard);
        }
        match ask(left) {
            Ok(answer) => return Ok(answer),
            Err(Unheard::Cut) if Instant::now() >= until => {}
            Err(kind) => unheard = kind,
        }
        thread::sleep(pause.min(until.saturating_duration_since(Instant::now())));
    }
}

/// What `program` printed, trimmed, once it exits 0 inside `deadline`, or
/// why not: it couldn't run or failed, or was slowed past the deadline. It's
/// read as it's said, since PipeWire's graph is more than a pipe holds,
/// and a program left to fill one would never end. What the machine's load
/// does to a run is taken as slow, not refused: no room to start it, and
/// the SIGKILL the kernel's OOM killer and systemd-oomd end it with.
fn said(program: &str, args: &[String], deadline: Duration) -> Result<String, Unheard> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| unstarted(error.kind()))?;
    let mut out = child.stdout.take().ok_or(Unheard::Refused)?;
    // Read as bytes, so an answer that isn't UTF-8 is still an answer.
    let heard = thread::spawn(move || {
        let mut text = Vec::new();
        out.read_to_end(&mut text)
            .map(|_| String::from_utf8_lossy(&text).into_owned())
    });
    let until = Instant::now() + deadline;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(None) if Instant::now() < until => thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Unheard::Cut);
            }
            Ok(Some(status)) if killed_by_load(status) => return Err(Unheard::Cut),
            Ok(Some(_)) | Err(_) => return Err(Unheard::Refused),
        }
    }
    let text = heard
        .join()
        .map_err(|_| Unheard::Refused)?
        .map_err(|_| Unheard::Refused)?;
    Ok(text.trim().to_owned())
}

/// SIGKILL's number, the same on every Linux, so the crate needs no libc
/// for it.
const SIGKILL: i32 = 9;

/// Whether a run ended by the kill the kernel's OOM killer and systemd-oomd
/// give, which load brings about. Any other signal, such as a crash's
/// SIGSEGV or SIGABRT, is the program's own failure, and one that crashes
/// on every ask refuses as surely as one that exits failing.
fn killed_by_load(status: std::process::ExitStatus) -> bool {
    status.signal() == Some(SIGKILL)
}

/// Why a program couldn't be started: no room for it, as under the load a
/// check runs beside, is slow; anything else, such as no such program, is
/// a refusal.
fn unstarted(kind: ErrorKind) -> Unheard {
    match kind {
        ErrorKind::WouldBlock | ErrorKind::OutOfMemory | ErrorKind::Interrupted => Unheard::Cut,
        _ => Unheard::Refused,
    }
}

/// PipeWire's graph, or the fault its not coming says: refused, PipeWire
/// has stopped and would refuse Tuple too, so it's told;
/// cut, it may only be slow, so the camera is asked again.
fn listed(dump: Result<String, Unheard>) -> Result<String, Fault> {
    dump.map_err(|unheard| match unheard {
        Unheard::Cut => Fault::Unlisted,
        Unheard::Refused => Fault::Ended("PipeWire refused to say its cameras".to_owned()),
    })
}

/// The serial PipeWire offers `camera` to readers by, from `pw-dump`'s
/// `dump`: the video source its V4L2 node is, as Tuple and Meet choose it,
/// or none where it lists no such source. A dump that can't be read, or a
/// source listed with no serial to read it by, is PipeWire not asked:
/// neither says it lists no source (#9287's round, F3).
pub fn serial(dump: &str, camera: &Path) -> Result<Option<u64>, Fault> {
    let objects: Vec<serde_json::Value> =
        serde_json::from_str(dump).map_err(|_| Fault::Unlisted)?;
    let source = objects.iter().find_map(|object| {
        let props = object.pointer("/info/props")?;
        let source = props.get("media.class")?.as_str()? == "Video/Source";
        let node = props.get("api.v4l2.path")?.as_str()?;
        (source && Path::new(node) == camera).then_some(props)
    });
    let Some(props) = source else {
        return Ok(None);
    };
    let serial = props
        .get("object.serial")
        .and_then(serde_json::Value::as_u64);
    serial.map(Some).ok_or(Fault::Unlisted)
}

/// What a read came to, given the relay's run before and after it: frames
/// from a relay that started again in between aren't the camera's, and a
/// camera that couldn't be opened, or that PipeWire didn't offer, then was
/// only between runs. A run that
/// couldn't be asked may hide a restart, whose new run's splash would pass
/// for a picture, so frames then are unsure: read again while a minute is
/// spare, and only journalled at the last chance, since systemd stalls
/// under the load a check runs beside and telling Joel his camera is dead
/// when it gave frames would be false. A camera that couldn't be opened
/// while the relay couldn't be asked is said as it is.
pub fn judged(
    gave: Result<(), Fault>,
    before: Option<&str>,
    after: Option<&str>,
) -> Result<(), Fault> {
    let known = before.is_some() && after.is_some();
    match gave {
        Ok(()) if !known => Err(Fault::Unsure),
        Ok(()) | Err(Fault::Ended(_) | Fault::Unoffered) if known && before != after => {
            Err(Fault::Restarted)
        }
        gave => gave,
    }
}

/// Whether a check begun at `now` could hold a camera inside the quarter
/// hour before any meeting or during one, as one between two meetings
/// close together would, so no check begins.
pub fn near(calendar: &Calendar, now: u64) -> Option<&Meeting> {
    calendar.meetings.iter().find(|meeting| {
        meeting.start.saturating_sub(UNREAD_MS) < now + READ_MS && now < meeting.end
    })
}

/// The latest time a read begun after `now` may end: the quarter hour
/// before the soonest meeting not yet over. `near` judged the check when it
/// began, but a suspend or stall since can bring the read itself closer.
pub fn read_by(calendar: &Calendar, now: u64) -> u64 {
    calendar
        .meetings
        .iter()
        .filter(|meeting| now < meeting.end)
        .map(|meeting| meeting.start.saturating_sub(UNREAD_MS))
        .min()
        .unwrap_or(u64::MAX)
}

/// Whether a read begun at `now` ends by `by` even if it takes its whole
/// wait.
pub fn in_time(now: u64, by: u64) -> bool {
    now.saturating_add(WAIT.as_secs() * 1000) <= by
}

/// The soonest meeting due its check at `now`, of those not in `checked`.
pub fn due<'a>(calendar: &'a Calendar, now: u64, checked: &[u64]) -> Option<&'a Meeting> {
    calendar
        .meetings
        .iter()
        .filter(|meeting| {
            meeting.start >= now + SOONEST_MS
                && meeting.start <= now + LEAD_MS
                && !checked.contains(&meeting.start)
        })
        .min_by_key(|meeting| meeting.start)
}

/// Whether the camera may be checked: only when `a-call-is-on` said no
/// call is on, since a call has its camera and an answer it couldn't give
/// may be one.
pub fn clear(call: &Call) -> bool {
    *call == Call::Off
}

/// The meetings' starts already checked, from `file`, those of the last day.
pub fn checked(file: &Path, now: u64) -> Vec<u64> {
    let starts: Vec<u64> = fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    starts
        .into_iter()
        .filter(|start| start + KEPT_MS > now)
        .collect()
}

/// Adds `start` to the starts checked in `file`, whole or not at all.
pub fn remember(file: &Path, mut starts: Vec<u64>, start: u64) -> std::io::Result<()> {
    starts.push(start);
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let part = file.with_extension("json.part");
    fs::write(&part, serde_json::to_string(&starts)?)?;
    fs::rename(&part, file)
}

/// Which camera Joel's programs take, with root standing for `/`: a USB
/// camera he can open whose port says it's removable, as one on his desk
/// is, and otherwise the machine's `device`, or the device a file of that
/// name names, as one made at boot is. One he can't open is left out, as a
/// camera another program shares out is.
pub fn which(root: &Path, device: Option<&str>) -> Option<PathBuf> {
    let by_id = root.join("dev/v4l/by-id");
    let mut nodes: Vec<PathBuf> = fs::read_dir(&by_id)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|node| {
            node.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("usb-") && name.ends_with("-video-index0"))
        })
        .collect();
    nodes.sort();
    let plugged = nodes.into_iter().find(|node| {
        let Some(video) = fs::read_link(node)
            .ok()
            .and_then(|to| to.file_name().map(ToOwned::to_owned))
        else {
            return false;
        };
        let port = root
            .join("sys/class/video4linux")
            .join(video)
            .join("device/../removable");
        // Opening a camera's node starts nothing; only reading it would.
        fs::read_to_string(port).is_ok_and(|said| said.trim() == "removable")
            && fs::File::open(node).is_ok()
    });
    if plugged.is_some() {
        return plugged;
    }
    let device = device?;
    // Only a plain file is read: reading a camera's own node would read
    // its frames. Nothing there yet, as while the relay restarts and its
    // runtime folder is gone, is no camera to check this minute.
    let named = root.join(device.trim_start_matches('/'));
    let meta = fs::metadata(&named).ok()?;
    if meta.is_file() {
        let text = fs::read_to_string(&named).ok()?;
        let text = text.trim();
        return (!text.is_empty()).then(|| PathBuf::from(text));
    }
    Some(PathBuf::from(device))
}

/// Whether `camera`, with root standing for `/`, is a loopback: a device
/// no hardware stands behind, which hands each frame to every reader.
pub fn loopback(root: &Path, camera: &Path) -> bool {
    let node = root.join(camera.strip_prefix("/").unwrap_or(camera));
    let Some(video) = fs::canonicalize(node)
        .ok()
        .and_then(|node| node.file_name().map(ToOwned::to_owned))
    else {
        return false;
    };
    let (Ok(root), Ok(class)) = (
        fs::canonicalize(root),
        fs::canonicalize(root.join("sys/class/video4linux").join(video)),
    ) else {
        return false;
    };
    class
        .strip_prefix(root)
        .is_ok_and(|class| class.starts_with("sys/devices/virtual"))
}

/// The programs the camera is read and asked through, `gst-launch-1.0`
/// and `v4l2-ctl`, by links the package names for what they do
/// (package.nix). The desktop names a camera's reader by its program's
/// name, PipeWire's included, and a camera lit up by a program called
/// `gst-launch-1.0` doesn't say why it came on, so the reader says it's a
/// check.
const READER: &str = "camera-check";
const ASKER: &str = "camera-ask";

/// What `READER` is asked of PipeWire's camera `node`: its splash and five
/// frames more, as Tuple asks, each dropped. A node gone since it was
/// named, as a relay starting again leaves, gives the read nothing rather
/// than PipeWire's session manager linking the default camera in its
/// place, which would read another camera as this one (its
/// `linking/find-defined-target.lua`).
pub fn through_pipewire(node: u64) -> Vec<String> {
    [
        "-q".to_owned(),
        "pipewiresrc".to_owned(),
        format!("target-object={node}"),
        "stream-properties=props,node.dont-fallback=(string)true".to_owned(),
        "!".to_owned(),
        TUPLES_ASK.to_owned(),
        "!".to_owned(),
        "fakesink".to_owned(),
        format!("num-buffers={}", SPLASH + FRAMES),
    ]
    .into()
}

/// What `ASKER` is asked of a camera that isn't a loopback: only what it
/// sends.
pub fn asked(camera: &Path) -> Vec<String> {
    let device = camera.to_string_lossy().into_owned();
    ["--device", device.as_str(), "--get-fmt-video"]
        .map(str::to_owned)
        .into()
}

/// The longest a meeting's title is told, so a long one never pushes out
/// what Joel should do.
const TITLE: usize = 60;

/// Text with the characters a notice's body reads as markup written out,
/// so a meeting's title, which anyone inviting him sets, is only words,
/// and cut to `TITLE` characters.
fn plain(text: &str) -> String {
    let text: String = if text.chars().count() > TITLE {
        text.chars().take(TITLE - 3).chain("...".chars()).collect()
    } else {
        text.to_owned()
    };
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// What a camera that gave no picture is told as: a notice's summary and
/// its body, saying which meeting, how soon, and what the camera did, in
/// Joel's words rather than the program's, which the journal keeps. One
/// PipeWire doesn't offer is told as that, since no picture was read. A
/// telling after `earlier` others in a day says it isn't the first.
pub fn told(
    meeting: &Meeting,
    now: u64,
    read: bool,
    fault: &Fault,
    earlier: usize,
) -> (String, String) {
    let minutes = meeting.start.saturating_sub(now).div_ceil(MIN_MS);
    let camera = match (read, fault) {
        (true, Fault::Silent) => "The camera gave no picture in 2 minutes",
        (true, Fault::Ended(_)) => "The camera couldn't be opened",
        (true, Fault::Restarted) => "The camera gave no picture and had to start again",
        (true, Fault::Unsure) => "The camera's picture couldn't be told from its placeholder",
        (_, Fault::Missing) => "The camera isn't there",
        (_, Fault::Unoffered) => "PipeWire lists no video source for the camera",
        (true, Fault::Unlisted) => "The camera couldn't be found in time",
        (true, Fault::Paused) => "The camera couldn't be read in time",
        (false, _) => "The camera didn't answer",
    };
    let (summary, more) = if *fault == Fault::Unoffered {
        (
            "PipeWire doesn't offer your camera",
            " A call that takes it through PipeWire finds none; its picture wasn't read.",
        )
    } else {
        ("Your camera gives no picture", "")
    };
    let again = again(earlier).map_or_else(String::new, |nth| format!(" It's {nth}."));
    (
        summary.to_string(),
        format!(
            "{camera}, and {} starts in {minutes} min.{more} Choose another camera in the \
             call, or join with video off.{again}",
            plain(&meeting.title)
        ),
    )
}

/// How a telling after `earlier` others in a day says it isn't the first,
/// as the one at 15:41 on 9 December didn't, though the same fault was
/// told at 09:41: warnings that keep coming are a pattern worth his
/// knowing. It counts warnings, whatever each found, and says no more
/// than that: no telling keeps which fault it was (#9287's round, F1).
pub fn again(earlier: usize) -> Option<String> {
    match earlier {
        0 => None,
        1 => Some("the day's second camera warning".to_owned()),
        2 => Some("the day's third camera warning".to_owned()),
        more => Some(format!("camera warning {} of the day", more + 1)),
    }
}

/// The journal's line for what a check `found` before the meeting named
/// `title`, told after `earlier` other warnings in the day, which is said
/// after the meeting so it doesn't read as its second (#9287's round, F2).
pub fn journalled(found: &str, title: &str, earlier: usize) -> String {
    let again = again(earlier).map_or_else(String::new, |nth| format!("; {nth}"));
    format!("{found} before {title}{again}")
}

/// The last line `program` said on its errors, for the journal, at most
/// 200 characters.
fn last_said(child: &mut std::process::Child) -> String {
    use std::io::Read as _;
    let mut said = String::new();
    if let Some(mut errors) = child.stderr.take() {
        let _ = errors.read_to_string(&mut said);
    }
    let line = said.lines().rev().find(|line| !line.trim().is_empty());
    line.unwrap_or_default().trim().chars().take(200).collect()
}

/// Runs `program` with `args`, done when it exits 0 within `deadline`.
pub fn within(program: &str, args: &[String], deadline: Duration) -> Result<(), Fault> {
    within_until(program, args, deadline, None)
}

/// As `within`, but cut too once the wall clock reaches `cut`, so a read
/// never runs past the time it had to end by, however slow its start.
fn within_until(
    program: &str,
    args: &[String],
    deadline: Duration,
    cut: Option<SystemTime>,
) -> Result<(), Fault> {
    // The wall clock's deadline too, since the monotonic one stands still
    // across a suspend and a read woken by it would light the camera when
    // the meeting is near. Both are set before the spawn, so a start slowed
    // by load counts against them rather than after them.
    let until = Instant::now() + deadline;
    let latest = SystemTime::now() + deadline;
    let wall = cut.map_or(latest, |cut| cut.min(latest));
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match unstarted(error.kind()) {
            // No room to start the read is the machine's stall, not the
            // camera's fault.
            Unheard::Cut => Fault::Paused,
            Unheard::Refused => Fault::Ended(format!("{program} couldn't run: {error}")),
        })?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            // A read the OOM killer ended says nothing of the camera.
            Ok(Some(status)) if killed_by_load(status) => return Err(Fault::Paused),
            Ok(Some(status)) => {
                let said = last_said(&mut child);
                return Err(Fault::Ended(format!("{program} ended {status}: {said}")));
            }
            Ok(None) if Instant::now() < until && SystemTime::now() < wall => {
                thread::sleep(Duration::from_millis(100));
            }
            Ok(None) => {
                // Cut by the wall clock alone means the machine slept, its
                // clock stepped forward or the time to end by came, not that
                // the program gave nothing in its time. Judged before the
                // kill, whose wait can be slow under load.
                let paused = Instant::now() < until;
                let _ = child.kill();
                let _ = child.wait();
                return Err(if paused { Fault::Paused } else { Fault::Silent });
            }
            Err(error) => return Err(Fault::Ended(error.to_string())),
        }
    }
}

/// Whether `camera` gives a picture: read when it's a loopback, and
/// otherwise only asked whether it answers, which a camera another
/// program holds still does. A read that couldn't end by `by`, the epoch
/// milliseconds `read_by` gives, isn't begun.
pub fn gives(camera: &Path, read: bool, by: u64) -> Result<(), Fault> {
    if !read {
        return within(ASKER, &asked(camera), ANSWER);
    }
    let before = relay_run();
    let dump = listed(answered("pw-dump", &[], SHOWN, PAUSE))?;
    // A source missing while its relay started again is only between runs.
    let Some(node) = serial(&dump, camera)? else {
        return judged(
            Err(Fault::Unoffered),
            before.as_deref(),
            relay_run().as_deref(),
        );
    };
    // Judged last before the read, since the asks before it can be slow
    // and a suspend among them would light the camera near the meeting.
    if !in_time(epoch_ms(), by) {
        return Err(Fault::Paused);
    }
    let cut = SystemTime::UNIX_EPOCH.checked_add(Duration::from_millis(by));
    let gave = within_until(READER, &through_pipewire(node), WAIT, cut);
    // A camera silent the whole wait is told whichever run it was on, so
    // the relay isn't asked again and the notice isn't held up.
    if gave == Err(Fault::Silent) {
        return gave;
    }
    judged(gave, before.as_deref(), relay_run().as_deref())
}

/// The wall clock's time, in milliseconds since the epoch.
fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn at(starts: &[u64]) -> Calendar {
        Calendar {
            read: 0,
            meetings: starts
                .iter()
                .map(|&start| Meeting {
                    title: format!("meeting {start}"),
                    start,
                    end: start + 30 * MIN_MS,
                })
                .collect(),
        }
    }

    fn stand_in(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("camera-{name}-{}", std::process::id()))
    }

    #[test]
    fn the_soonest_meeting_is_checked_once_between_18_and_22_minutes_before() {
        let now = 100 * MIN_MS;
        let calendar = at(&[
            now + 23 * MIN_MS,
            now + 19 * MIN_MS + 30_000,
            now + 18 * MIN_MS - 1,
            now + 19 * MIN_MS,
        ]);
        let start = |m: Option<&Meeting>| m.map(|m| m.start);
        assert_eq!(
            start(due(&calendar, now, &[])),
            Some(now + 19 * MIN_MS),
            "the soonest meeting in the window wasn't the one due"
        );
        assert_eq!(
            start(due(&calendar, now, &[now + 19 * MIN_MS])),
            Some(now + 19 * MIN_MS + 30_000),
            "a meeting already checked was checked again"
        );
        assert_eq!(
            start(due(
                &calendar,
                now + MIN_MS,
                &[now + 19 * MIN_MS, now + 19 * MIN_MS + 30_000]
            )),
            Some(now + 23 * MIN_MS),
            "a meeting 22 minutes out wasn't due"
        );
        assert_eq!(
            start(due(&at(&[now + 18 * MIN_MS]), now, &[])),
            Some(now + 18 * MIN_MS),
            "a meeting 18 minutes out wasn't due"
        );
        assert_eq!(
            start(due(&at(&[now + 18 * MIN_MS - 1]), now, &[])),
            None,
            "a meeting under 18 minutes out was checked, its read running into the quarter hour"
        );
        assert_eq!(
            start(due(&at(&[now + 22 * MIN_MS + 1]), now, &[])),
            None,
            "a meeting over 22 minutes out was checked"
        );
    }

    #[test]
    fn a_check_s_longest_run_fits_between_its_window_and_the_quarter_hour() {
        // Systemd each side of the read, and PipeWire for its graph.
        let longest =
            crate::gate::ASKING * u32::try_from(crate::call::UNSURE).unwrap() + 3 * SHOWN + WAIT;
        assert!(
            u128::from(READ_MS) >= longest.as_millis(),
            "a check can take {longest:?}, past the {READ_MS} ms the window keeps for it"
        );
        assert_eq!(
            SOONEST_MS,
            UNREAD_MS + READ_MS,
            "the window's soonest start lets a read run into the quarter hour"
        );
    }

    #[test]
    fn no_check_reads_a_camera_during_a_meeting_or_its_quarter_hour_before() {
        let now = 100 * MIN_MS;
        let start = |m: Option<&Meeting>| m.map(|m| m.start);
        // The one due: its quarter hour begins after the read has ended.
        let due_alone = at(&[now + 18 * MIN_MS]);
        assert_eq!(
            start(near(&due_alone, now)),
            None,
            "the meeting due its check kept its own check from running"
        );
        // Another meeting on now, ending ten minutes before the one due.
        let on = at(&[now - 20 * MIN_MS, now + 20 * MIN_MS]);
        assert_eq!(
            start(near(&on, now)),
            Some(now - 20 * MIN_MS),
            "a camera was read during a meeting"
        );
        // Another starting in 17 minutes, whose quarter hour the read's
        // three minutes would reach.
        let soon = at(&[now + 17 * MIN_MS + 59_999, now + 19 * MIN_MS]);
        assert_eq!(
            start(near(&soon, now)),
            Some(now + 17 * MIN_MS + 59_999),
            "a read ran into another meeting's quarter hour before it"
        );
        let ended = at(&[now - 30 * MIN_MS]);
        assert_eq!(
            start(near(&ended, now)),
            None,
            "a meeting already over kept the camera from its check"
        );
    }

    #[test]
    fn a_read_paused_until_near_a_meeting_is_never_begun() {
        let now = 100 * MIN_MS;
        let two = at(&[now - 30 * MIN_MS, now + 25 * MIN_MS, now + 18 * MIN_MS]);
        let by = read_by(&two, now);
        assert_eq!(
            by,
            now + 3 * MIN_MS,
            "the read's end wasn't the quarter hour before the soonest meeting not yet over"
        );
        assert!(
            in_time(now, by),
            "a read begun with its whole wait to spare was refused"
        );
        // As after a suspend during the asks before it: a minute and a
        // second later, the read's wait would reach the quarter hour.
        assert!(
            !in_time(now + MIN_MS + 1_000, by),
            "a read whose wait reached the quarter hour was begun"
        );
        assert_eq!(
            read_by(&at(&[]), now),
            u64::MAX,
            "no meeting at all kept a read from beginning"
        );
    }

    #[test]
    fn the_camera_waits_unless_a_call_is_surely_off() {
        assert!(
            clear(&Call::Off),
            "no call on kept the camera from its check"
        );
        assert!(!clear(&Call::On), "a call on had its camera checked");
        assert!(
            !clear(&Call::Unknown("no answer".into())),
            "an answer that couldn't tell was taken for no call"
        );
    }

    #[test]
    fn a_check_is_remembered_for_a_day() {
        let root = stand_in("kept");
        let file = root.join("camera-checked.json");
        let now = KEPT_MS + 10;
        assert!(
            checked(&file, now).is_empty(),
            "no file read as checks made"
        );
        remember(&file, vec![5], now + MIN_MS).unwrap();
        let kept = checked(&file, now);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            kept,
            [now + MIN_MS],
            "a check wasn't remembered, or one over a day old was kept"
        );
    }

    /// A stand-in USB camera numbered `n` under `root`, its port saying
    /// `port`, with a node that can be opened when `opens`.
    fn usb(root: &Path, n: u32, port: &str, opens: bool) {
        let sys = root.join(format!("sys/devices/usb{n}/port"));
        fs::create_dir_all(sys.join("interface")).unwrap();
        fs::write(sys.join("removable"), port).unwrap();
        let class = root.join(format!("sys/class/video4linux/video{n}"));
        fs::create_dir_all(&class).unwrap();
        symlink(sys.join("interface"), class.join("device")).unwrap();
        let by_id = root.join("dev/v4l/by-id");
        fs::create_dir_all(&by_id).unwrap();
        // One he can't open is there but refused, as a camera another
        // program shares out is.
        let node = root.join(format!("dev/video{n}"));
        fs::write(&node, "").unwrap();
        if !opens {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&node, fs::Permissions::from_mode(0o000)).unwrap();
        }
        symlink(
            format!("../../video{n}"),
            by_id.join(format!("usb-Cam_{n}-video-index0")),
        )
        .unwrap();
    }

    #[test]
    fn the_camera_is_one_plugged_in_he_can_open_or_else_the_machine_s() {
        let root = stand_in("which");
        fs::create_dir_all(root.join("run/camera")).unwrap();
        fs::write(root.join("run/camera/device"), "/dev/video32\n").unwrap();
        let machine = which(&root, Some("/run/camera/device"));
        usb(&root, 1, "fixed\n", true);
        let fixed = which(&root, Some("/run/camera/device"));
        usb(&root, 2, "removable\n", false);
        let shut = which(&root, Some("/run/camera/device"));
        usb(&root, 3, "removable\n", true);
        let plugged = which(&root, Some("/run/camera/device"));
        let none = which(&root.join("nowhere"), None);
        let gone = which(&root.join("nowhere"), Some("/run/camera/device"));
        let alone = root.join("alone");
        fs::create_dir_all(alone.join("run/camera")).unwrap();
        fs::write(alone.join("run/camera/device"), "\n").unwrap();
        let empty = which(&alone, Some("/run/camera/device"));
        // A folder stands in for a camera's node: there, and not a file, so
        // never read as one.
        fs::create_dir_all(root.join("nowhere/dev/video0")).unwrap();
        let named = which(&root.join("nowhere"), Some("/dev/video0"));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            machine,
            Some(PathBuf::from("/dev/video32")),
            "the machine's camera wasn't read from the file naming it"
        );
        assert_eq!(
            fixed, machine,
            "a built-in USB camera was taken for one plugged in"
        );
        assert_eq!(shut, machine, "a camera he can't open was taken for his");
        assert_eq!(
            plugged,
            Some(root.join("dev/v4l/by-id/usb-Cam_3-video-index0")),
            "a camera plugged in wasn't taken over the machine's"
        );
        assert_eq!(none, None, "a machine with no camera named one");
        assert_eq!(
            gone, None,
            "a file naming the camera that isn't there yet was taken for it"
        );
        assert_eq!(
            empty, None,
            "an empty file naming the camera was taken for one"
        );
        assert_eq!(
            named,
            Some(PathBuf::from("/dev/video0")),
            "a device that isn't a file naming one wasn't taken as it is"
        );
    }

    #[test]
    fn only_a_loopback_is_read_and_any_other_camera_only_asked() {
        let root = stand_in("loopback");
        for (n, behind) in [(32, "virtual"), (0, "pci0000:00/0000:00:14.0/usb3")] {
            let device = root.join(format!("sys/devices/{behind}/video4linux/video{n}"));
            fs::create_dir_all(&device).unwrap();
            fs::create_dir_all(root.join("sys/class/video4linux")).unwrap();
            symlink(
                &device,
                root.join(format!("sys/class/video4linux/video{n}")),
            )
            .unwrap();
            fs::create_dir_all(root.join("dev")).unwrap();
            fs::write(root.join(format!("dev/video{n}")), "").unwrap();
        }
        let virtual_one = loopback(&root, Path::new("/dev/video32"));
        let usb_one = loopback(&root, Path::new("/dev/video0"));
        let gone = loopback(&root, Path::new("/dev/video9"));
        fs::remove_dir_all(&root).unwrap();
        assert!(virtual_one, "a loopback wasn't read");
        assert!(!usb_one, "a camera with hardware behind it was read");
        assert!(!gone, "a camera that isn't there was read");
        assert_eq!(
            through_pipewire(84).join(" "),
            "-q pipewiresrc target-object=84 \
             stream-properties=props,node.dont-fallback=(string)true ! \
             video/x-raw,format={I420,NV12,YUY2},framerate=[1/1,30/1] ! fakesink num-buffers=95",
            "a loopback wasn't read through PipeWire as Tuple asks, its frames dropped"
        );
        assert_eq!(
            asked(Path::new("/dev/video0")),
            ["--device", "/dev/video0", "--get-fmt-video"],
            "a camera other than a loopback wasn't only asked what it sends"
        );
    }

    #[test]
    fn a_loopback_is_read_as_the_video_source_pipewire_offers_it_as() {
        // As pw-dump has it: the loopback's source, a USB camera's, and a
        // node of another class on the same device.
        let dump = r#"[
            {"id": 1, "type": "PipeWire:Interface:Core"},
            {"id": 60, "info": {"props": {"media.class": "Video/Source",
                "api.v4l2.path": "/dev/video34", "object.serial": 223152}}},
            {"id": 61, "info": {"props": {"media.class": "Video/Sink",
                "api.v4l2.path": "/dev/video33", "object.serial": 90}}},
            {"id": 62, "info": {"props": {"media.class": "Video/Source",
                "api.v4l2.path": "/dev/video33", "object.serial": 84}}}
        ]"#;
        assert_eq!(
            serial(dump, Path::new("/dev/video33")),
            Ok(Some(84)),
            "the loopback wasn't found as the source PipeWire offers"
        );
        assert_eq!(
            serial(dump, Path::new("/dev/video9")),
            Ok(None),
            "a camera PipeWire doesn't offer was found"
        );
        // Neither says PipeWire lists no source, which wasn't read.
        assert_eq!(
            serial("not a graph", Path::new("/dev/video33")),
            Err(Fault::Unlisted),
            "a graph that couldn't be read was taken as one listing no source"
        );
        let unnumbered = r#"[{"id": 62, "info": {"props": {"media.class": "Video/Source",
            "api.v4l2.path": "/dev/video33"}}}]"#;
        assert_eq!(
            serial(unnumbered, Path::new("/dev/video33")),
            Err(Fault::Unlisted),
            "a source listed with no serial to read it by was taken as not listed"
        );
    }

    #[test]
    fn a_pipewire_that_couldnt_be_asked_is_read_again_and_never_told() {
        let start = 20 * MIN_MS;
        assert_eq!(
            settled(Err(Fault::Unlisted), start, 0),
            Outcome::Again(Fault::Unlisted),
            "a PipeWire that couldn't be asked with minutes to spare wasn't asked again"
        );
        assert_eq!(
            settled(Err(Fault::Unlisted), start, start - SOONEST_MS),
            Outcome::Late(Fault::Unlisted),
            "a PipeWire that couldn't be asked at the last chance was told as the camera's fault"
        );
    }

    #[test]
    fn a_camera_with_no_picture_is_told_plainly_with_its_meeting_and_how_soon() {
        let meeting = Meeting {
            title: "Joel:Steve <b>&</b>".to_string(),
            start: 10 * MIN_MS,
            end: 40 * MIN_MS,
        };
        assert_eq!(
            told(&meeting, 5 * MIN_MS - 1, true, &Fault::Silent, 0),
            (
                "Your camera gives no picture".to_string(),
                "The camera gave no picture in 2 minutes, and Joel:Steve \
                 &lt;b&gt;&amp;&lt;/b&gt; starts in 6 min. Choose another camera in the \
                 call, or join with video off."
                    .to_string()
            ),
            "a camera giving nothing wasn't told plainly, or a title's markup was kept"
        );
        let opening = told(
            &meeting,
            6 * MIN_MS,
            true,
            &Fault::Ended("exit 1".into()),
            0,
        )
        .1;
        assert!(
            opening.starts_with("The camera couldn't be opened,"),
            "a camera that failed at once was said to have waited: {opening}"
        );
        let asked = told(&meeting, 6 * MIN_MS, false, &Fault::Silent, 0).1;
        assert!(
            asked.starts_with("The camera didn't answer,"),
            "a camera only asked was said to have been read: {asked}"
        );
        let again = told(&meeting, 6 * MIN_MS, true, &Fault::Restarted, 0).1;
        assert!(
            again.starts_with("The camera gave no picture and had to start again,"),
            "a relay that started again wasn't told: {again}"
        );
        let long = Meeting {
            title: "x".repeat(200),
            ..meeting
        };
        let cut = told(&long, 6 * MIN_MS, true, &Fault::Silent, 0).1;
        assert!(
            cut.contains(&format!("{}... starts", "x".repeat(57))),
            "a long title wasn't cut short: {cut}"
        );
    }

    /// On 9 December PipeWire held the camera's device and listed no source
    /// for it; the notice said «gives no picture», which nothing had read.
    #[test]
    fn a_camera_pipewire_doesnt_offer_is_told_as_what_was_read() {
        let meeting = Meeting {
            title: "Hype Up".to_string(),
            start: 30 * MIN_MS,
            end: 90 * MIN_MS,
        };
        assert_eq!(
            told(&meeting, 11 * MIN_MS, true, &Fault::Unoffered, 0),
            (
                "PipeWire doesn't offer your camera".to_string(),
                "PipeWire lists no video source for the camera, and Hype Up starts in 19 min. \
                 A call that takes it through PipeWire finds none; its picture wasn't read. \
                 Choose another camera in the call, or join with video off."
                    .to_string()
            ),
            "a camera PipeWire didn't offer was told as giving no picture, which wasn't read"
        );
        assert_eq!(
            Fault::Unoffered.to_string(),
            "PipeWire lists no video source for it",
            "the journal said a camera PipeWire didn't offer isn't there"
        );
        let start = 100 * MIN_MS;
        assert_eq!(
            (
                settled(Err(Fault::Unoffered), start, start - LEAD_MS + 10_000),
                settled(Err(Fault::Unoffered), start, start - 20 * MIN_MS + 1),
            ),
            (
                Outcome::Again(Fault::Unoffered),
                Outcome::Tell(Fault::Unoffered)
            ),
            "a camera PipeWire didn't offer wasn't looked at again, then told at the last chance"
        );
    }

    /// The same fault was told at 09:41 and 15:41 on 9 December, and the
    /// second notice read as the first had.
    #[test]
    fn a_telling_that_isnt_the_days_first_says_so() {
        let meeting = Meeting {
            title: "Hype Up".to_string(),
            start: 30 * MIN_MS,
            end: 90 * MIN_MS,
        };
        let bodies: Vec<String> = (0..4)
            .map(|earlier| told(&meeting, 11 * MIN_MS, true, &Fault::Silent, earlier).1)
            .collect();
        let ends: Vec<&str> = bodies
            .iter()
            .map(|body| body.rsplit("video off.").next().unwrap_or_default().trim())
            .collect();
        assert_eq!(
            ends,
            [
                "",
                "It's the day's second camera warning.",
                "It's the day's third camera warning.",
                "It's camera warning 4 of the day."
            ],
            "a warning that wasn't the day's first read as the first, or as the same fault \
             come back, which no telling keeps: {bodies:?}"
        );
        assert_eq!(
            [
                journalled("/dev/video33: nothing came", "Hype Up", 0),
                journalled("/dev/video33: nothing came", "Hype Up", 1),
            ],
            [
                "/dev/video33: nothing came before Hype Up",
                "/dev/video33: nothing came before Hype Up; the day's second camera warning",
            ],
            "the journal's line read as the second warning before this one meeting"
        );
    }

    #[test]
    fn a_fault_is_told_once_the_window_has_no_minute_left_or_at_once_if_it_s_final() {
        let start = 100 * MIN_MS;
        // A check begun at the window's first run and done in 10 s, and one
        // ending where the next run, a minute's slack given, would be late.
        let early = start - LEAD_MS + 10_000;
        let last = start - 20 * MIN_MS + 1;
        assert_eq!(
            settled(Ok(()), start, early),
            Outcome::Fine,
            "frames weren't taken"
        );
        assert_eq!(
            settled(Err(Fault::Restarted), start, early),
            Outcome::Again(Fault::Restarted),
            "a relay mending itself was told with minutes left to read it again"
        );
        assert_eq!(
            settled(Err(Fault::Missing), start, early),
            Outcome::Again(Fault::Missing),
            "a camera not there yet was told with minutes left to look again"
        );
        assert_eq!(
            settled(Err(Fault::Missing), start, last),
            Outcome::Tell(Fault::Missing),
            "a camera missing for the whole window was never told"
        );
        assert_eq!(
            settled(Err(Fault::Restarted), start, last),
            Outcome::Tell(Fault::Restarted),
            "a relay restarting at the last chance was never told"
        );
        assert_eq!(
            settled(Err(Fault::Ended("v4l2-ctl ended 1".into())), start, early),
            Outcome::Again(Fault::Ended("v4l2-ctl ended 1".into())),
            "a camera that couldn't be opened, as while its relay starts, wasn't tried again"
        );
        assert_eq!(
            settled(Err(Fault::Ended("v4l2-ctl ended 1".into())), start, last),
            Outcome::Tell(Fault::Ended("v4l2-ctl ended 1".into())),
            "a camera that couldn't be opened all window was never told"
        );
        assert_eq!(
            settled(Err(Fault::Silent), start, early),
            Outcome::Tell(Fault::Silent),
            "two minutes of nothing wasn't told at once"
        );
        assert_eq!(
            settled(Err(Fault::Silent), start, start),
            Outcome::Late(Fault::Silent),
            "a meeting already begun was told as starting"
        );
        assert_eq!(
            settled(Err(Fault::Silent), start, start - UNREAD_MS + 1),
            Outcome::Late(Fault::Silent),
            "a read that ended inside the quarter hour, as across a suspend, was told"
        );
        assert_eq!(
            settled(Err(Fault::Paused), start, early),
            Outcome::Again(Fault::Paused),
            "a read cut short by a pause wasn't tried again"
        );
        assert_eq!(
            settled(Err(Fault::Paused), start, last),
            Outcome::Late(Fault::Paused),
            "a read cut short by a pause was told to Joel as a dead camera"
        );
        assert_eq!(
            settled(Err(Fault::Unsure), start, early),
            Outcome::Again(Fault::Unsure),
            "frames systemd couldn't vouch for weren't read again with minutes left"
        );
        assert_eq!(
            settled(Err(Fault::Unsure), start, last),
            Outcome::Late(Fault::Unsure),
            "frames systemd couldn't vouch for were told to Joel as a dead camera"
        );
        assert!(
            !last_chance(start, early) && last_chance(start, last),
            "a check whose next run had no minute's slack wasn't told now"
        );
    }

    #[test]
    fn frames_from_a_relay_that_started_again_are_no_picture() {
        assert_eq!(
            judged(Ok(()), Some("a"), Some("a")),
            Ok(()),
            "frames from the same relay weren't taken"
        );
        assert_eq!(
            judged(Ok(()), Some("a"), Some("b")),
            Err(Fault::Restarted),
            "frames from a relay that started again were taken for the camera's"
        );
        assert_eq!(
            judged(Ok(()), Some("a"), None),
            Err(Fault::Unsure),
            "a relay that couldn't be asked after the read was taken as unchanged"
        );
        assert_eq!(
            judged(Ok(()), None, Some("a")),
            Err(Fault::Unsure),
            "a relay that couldn't be asked before the read was taken as unchanged"
        );
        assert_eq!(
            judged(Ok(()), None, None),
            Err(Fault::Unsure),
            "a relay that couldn't be asked at all was taken as unchanged"
        );
        assert_eq!(
            judged(
                Err(Fault::Ended("v4l2-ctl ended 1".into())),
                Some("a"),
                None
            ),
            Err(Fault::Ended("v4l2-ctl ended 1".into())),
            "a camera that couldn't be opened was told as a restart nobody saw"
        );
        assert_eq!(
            judged(Ok(()), Some(""), Some("a")),
            Err(Fault::Restarted),
            "a relay that started during the read was taken as unchanged"
        );
        assert_eq!(
            judged(Ok(()), Some(""), Some("")),
            Ok(()),
            "a machine with no relay unit had its frames refused"
        );
        assert_eq!(
            judged(
                Err(Fault::Ended("v4l2-ctl ended 1".into())),
                Some("a"),
                Some("b")
            ),
            Err(Fault::Restarted),
            "a camera between its relay's runs was told as one that can't be opened"
        );
        assert_eq!(
            judged(
                Err(Fault::Ended("v4l2-ctl ended 1".into())),
                Some("a"),
                Some("a")
            ),
            Err(Fault::Ended("v4l2-ctl ended 1".into())),
            "a camera that can't be opened was told as a restart"
        );
        assert_eq!(
            judged(Err(Fault::Silent), Some("a"), Some("b")),
            Err(Fault::Silent),
            "a camera that gave nothing was told as something else"
        );
    }

    #[test]
    fn a_program_is_given_its_time_and_no_more() {
        let none: [String; 0] = [];
        assert_eq!(
            within("true", &none, Duration::from_secs(10)),
            Ok(()),
            "a program that exited 0 wasn't taken as done"
        );
        let failed = within(
            "ls",
            &["/a-camera-that-isn-t-there".to_string()],
            Duration::from_secs(10),
        );
        assert!(
            matches!(&failed, Err(Fault::Ended(how)) if how.contains("a-camera-that-isn-t-there")),
            "a program that failed wasn't said to have ended, with what it said: {failed:?}"
        );
        let started = Instant::now();
        assert_eq!(
            within("sleep", &["5".to_string()], Duration::from_millis(300)),
            Err(Fault::Silent),
            "a program past its time wasn't stopped"
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "a program past its time was waited on to its end"
        );
    }

    #[test]
    fn a_read_ends_by_its_time_to_end_by_and_is_told_as_paused_not_silent() {
        let started = Instant::now();
        let cut = SystemTime::now() + Duration::from_millis(300);
        assert_eq!(
            within_until(
                "sleep",
                &["5".to_string()],
                Duration::from_secs(10),
                Some(cut)
            ),
            Err(Fault::Paused),
            "a read cut at its time to end by was told as a silent camera, or not cut"
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "a read ran past its time to end by"
        );
    }

    #[test]
    fn systemd_s_answer_is_taken_only_when_it_comes_in_time() {
        let words = |said: &[&str]| said.iter().map(|&word| word.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            said("echo", &words(&[" run-a "]), Duration::from_secs(10)),
            Ok("run-a".to_string()),
            "an answer in time wasn't taken"
        );
        assert_eq!(
            said("true", &[], Duration::from_secs(10)),
            Ok(String::new()),
            "an empty answer, as for no such unit, was taken for a failed ask"
        );
        assert_eq!(
            said("false", &[], Duration::from_secs(10)),
            Err(Unheard::Refused),
            "a failed ask was taken for an answer, or for a slow one"
        );
        assert_eq!(
            said("no-such-program-here", &[], Duration::from_secs(10)),
            Err(Unheard::Refused),
            "a program that couldn't run was taken for a slow one"
        );
        let started = Instant::now();
        assert_eq!(
            said("sleep", &words(&["5"]), Duration::from_millis(300)),
            Err(Unheard::Cut),
            "an ask past its time was taken for an answer, or for a refusal"
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "an ask past its time was waited on to its end"
        );
    }

    #[test]
    fn systemd_is_asked_again_after_a_refusal_and_a_slow_answer_gets_the_time_left() {
        let words = |said: &[&str]| said.iter().map(|&word| word.to_owned()).collect::<Vec<_>>();
        let asked = stand_in("asked");
        let _ = fs::remove_file(&asked);
        // Refuses its first ask and answers the next, as a bus that turned
        // one call away does.
        let script = format!(
            "test -e {0} && echo run-a || {{ touch {0}; exit 1; }}",
            asked.display()
        );
        assert_eq!(
            answered(
                "bash",
                &words(&["-c", &script]),
                Duration::from_secs(10),
                Duration::from_millis(100)
            ),
            Ok("run-a".to_string()),
            "an ask refused once wasn't asked again"
        );
        // Answers after 1.5 s, past what a short fresh ask would wait.
        assert_eq!(
            answered(
                "bash",
                &words(&["-c", "sleep 1.5; echo run-b"]),
                Duration::from_secs(10),
                Duration::from_millis(100)
            ),
            Ok("run-b".to_string()),
            "a slow answer wasn't given the time left"
        );
        assert_eq!(
            answered(
                "sleep",
                &words(&["5"]),
                Duration::from_millis(500),
                Duration::from_millis(100)
            ),
            Err(Unheard::Cut),
            "an ask still running at the end of its time was taken for a refusal"
        );
        let _ = fs::remove_file(&asked);
    }

    // What the asks say when none answers, by asks that start no program:
    // a loaded machine may take longer to start one than a short budget
    // holds, and the case then read a refusal as cut.
    #[test]
    fn asks_with_no_answer_say_the_last_word_of_the_program_and_end_by_their_time() {
        let (budget, pause) = (Duration::from_millis(500), Duration::from_millis(10));
        let mut asks = 0;
        assert_eq!(
            asked_until(Duration::ZERO, pause, |_| {
                asks += 1;
                Err(Unheard::Refused)
            }),
            Err(Unheard::Cut),
            "a budget with no time in it wasn't told as cut"
        );
        assert_eq!(asks, 0, "an ask was begun with no time left for it");
        let started = Instant::now();
        let mut lefts = Vec::new();
        assert_eq!(
            asked_until(budget, pause, |left| {
                lefts.push(left);
                Err(Unheard::Refused)
            }),
            Err(Unheard::Refused),
            "an ask refused every time was taken for an answer, or for a slow one"
        );
        assert!(lefts.len() > 1, "an ask refused wasn't asked again");
        assert!(
            lefts[0] <= budget && lefts.windows(2).all(|pair| pair[1] < pair[0]),
            "an ask was given more than the time left: {lefts:?}"
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "asks went on past their time"
        );
        // Refuses its first ask, then is slow past the budget's end, as a
        // PipeWire that stopped refuses and a loaded machine starts its
        // next ask slowly.
        let mut asks = 0;
        assert_eq!(
            asked_until(budget, pause, |left| {
                asks += 1;
                if asks == 1 {
                    return Err(Unheard::Refused);
                }
                thread::sleep(left);
                Err(Unheard::Cut)
            }),
            Err(Unheard::Refused),
            "a refusal was hidden by the last ask's cut at the budget's end"
        );
        // Refuses its first ask, then is killed by load on each after, as
        // a PipeWire back from a restart on a machine out of memory is.
        let mut asks = 0;
        assert_eq!(
            asked_until(budget, pause, |_| {
                asks += 1;
                Err(if asks == 1 {
                    Unheard::Refused
                } else {
                    Unheard::Cut
                })
            }),
            Err(Unheard::Cut),
            "a program slowed by load after a refusal was said to refuse every ask"
        );
    }

    #[test]
    fn what_load_does_to_an_ask_is_slow_and_what_the_program_says_is_heard() {
        let words = |said: &[&str]| said.iter().map(|&word| word.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            said(
                "sh",
                &words(&["-c", "kill -KILL $$"]),
                Duration::from_secs(10)
            ),
            Err(Unheard::Cut),
            "a run the OOM killer's signal ended was taken for a refusal"
        );
        assert_eq!(
            said(
                "sh",
                &words(&["-c", "kill -SEGV $$"]),
                Duration::from_secs(10)
            ),
            Err(Unheard::Refused),
            "a run that crashed was taken for one slowed by load"
        );
        assert_eq!(
            within_until(
                "sh",
                &words(&["-c", "kill -KILL $$"]),
                Duration::from_secs(10),
                None
            ),
            Err(Fault::Paused),
            "a read the OOM killer ended was taken for the camera's fault"
        );
        assert!(
            matches!(
                within_until(
                    "sh",
                    &words(&["-c", "kill -SEGV $$"]),
                    Duration::from_secs(10),
                    None
                ),
                Err(Fault::Ended(_))
            ),
            "a read that crashed wasn't taken for a fault"
        );
        assert_eq!(
            said("printf", &words(&["\\377run-a"]), Duration::from_secs(10)),
            Ok("\u{fffd}run-a".to_owned()),
            "an answer that isn't UTF-8 was taken for a refusal"
        );
        for kind in [
            ErrorKind::WouldBlock,
            ErrorKind::OutOfMemory,
            ErrorKind::Interrupted,
        ] {
            assert_eq!(
                unstarted(kind),
                Unheard::Cut,
                "no room to start a run ({kind:?}) was taken for a refusal"
            );
        }
        for kind in [ErrorKind::NotFound, ErrorKind::PermissionDenied] {
            assert_eq!(
                unstarted(kind),
                Unheard::Refused,
                "a program that can't run ({kind:?}) was taken for a slow one"
            );
        }
    }

    #[test]
    fn pipewire_refusing_is_told_and_pipewire_slow_is_asked_again() {
        assert_eq!(
            listed(Ok("[]".to_owned())),
            Ok("[]".to_owned()),
            "PipeWire's graph wasn't taken"
        );
        assert_eq!(
            listed(Err(Unheard::Cut)),
            Err(Fault::Unlisted),
            "a slow PipeWire wasn't asked again"
        );
        assert!(
            matches!(listed(Err(Unheard::Refused)), Err(Fault::Ended(_))),
            "a PipeWire that refused wasn't told"
        );
    }

    #[test]
    fn an_answer_longer_than_a_pipe_holds_is_read_whole() {
        // 3000 lines of 64 characters, about 192 KiB, three times what a
        // pipe holds, as PipeWire's graph on a desk with a few devices is.
        let script = "i=0; while [ $i -lt 3000 ]; do \
             echo 0123456789012345678901234567890123456789012345678901234567890123; \
             i=$((i+1)); done";
        let answer = said(
            "sh",
            &["-c".to_owned(), script.to_owned()],
            Duration::from_secs(20),
        );
        assert_eq!(
            answer.map(|text| text.lines().count()),
            Ok(3000),
            "an answer past a pipe's size wasn't read whole"
        );
    }

    #[test]
    fn a_source_missing_while_its_relay_started_again_is_only_between_runs() {
        assert_eq!(
            judged(Err(Fault::Unoffered), Some("run-a"), Some("run-b")),
            Err(Fault::Restarted),
            "a source gone while its relay started again was told as no camera"
        );
        assert_eq!(
            judged(Err(Fault::Unoffered), Some("run-a"), Some("run-a")),
            Err(Fault::Unoffered),
            "a source missing on the same run wasn't said as missing"
        );
        assert_eq!(
            judged(Err(Fault::Unoffered), None, Some("run-a")),
            Err(Fault::Unoffered),
            "a source missing while systemd couldn't be asked wasn't said as missing"
        );
    }
}
