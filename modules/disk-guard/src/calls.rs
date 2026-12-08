//! Whether a call is on, as each account's calls-heard (modules/calls)
//! keeps it in the account's runtime folder: `on` or `off` in a file
//! written again every two seconds. The guard reads the file each step
//! rather than ask PipeWire, which would cost a process a look and have
//! root's guard become each account to ask.

use std::fs::File;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The file calls-heard keeps in an account's runtime folder.
const FILE: &str = "calls-heard";

/// How old the file may be and still say what it says: calls-heard writes
/// it every two seconds, so one older than five of those has stopped.
const STALE: Duration = Duration::from_secs(10);

/// The most of a file that is read, which says `on` or `off` and no more.
const MOST_READ: u64 = 16;

/// How long a call last heard on is taken to go on while no account's
/// file says anything: calls-heard starts again whenever PipeWire does,
/// and a pass begun in that gap would run beside the call. No longer, or a
/// follower that stopped mid-call would hold the disks for good.
pub const UNSURE: f64 = 60.0;

/// How long the account that said a call is on must say none is, at
/// every look, before the call is over. calls-heard started again
/// mid-call, as it is whenever PipeWire is, says `off` until it has
/// listened two seconds, and the guard looks every five: an `off` that
/// ended a call at once let a pass go in the middle of one.
pub const OFF_SETTLES: f64 = 15.0;

/// The longest one call holds anything. Past it the call counts no more
/// until it has ended once, so a file that says `on` for good, a stuck
/// follower's or any account's own doing on a machine whose guard reads
/// them all, slows the guard's tidying for hours and never for good.
pub const LONGEST: f64 = 4.0 * 3600.0;

/// What the accounts' files say between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// A call is on, as this file says.
    On(PathBuf),
    /// No call is on, as these files say, every one that says anything.
    Off(Vec<PathBuf>),
    /// No file says anything: none is there, none is fresh, or none is
    /// this guard's to read.
    Nothing,
}

/// The call the guard knows of, from one look at the files to the next,
/// on the monotonic clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Call {
    /// The file that last said a call is on, and when.
    on: Option<(PathBuf, f64)>,
    /// Since when that file has said none is, at every look that heard
    /// it say anything.
    off: Option<f64>,
    /// When the call began.
    began: Option<f64>,
}

impl Call {
    /// Takes what the files say at `now`. A call begins when one says so.
    /// It goes on through [`UNSURE`] of that file saying nothing, whatever
    /// another account's says, since that one knows nothing of this call;
    /// and it ends once the file has said none is on for [`OFF_SETTLES`].
    pub fn look(&mut self, heard: &Heard, now: f64) {
        let said_on = self.on.as_ref().map(|(file, _)| file);
        match heard {
            Heard::On(file) => {
                self.on = Some((file.clone(), now));
                self.off = None;
                self.began.get_or_insert(now);
            }
            Heard::Off(files) if said_on.is_some_and(|file| files.contains(file)) => {
                let since = *self.off.get_or_insert(now);
                if now - since >= OFF_SETTLES {
                    *self = Call::default();
                }
            }
            Heard::Off(_) | Heard::Nothing => {}
        }
        let unsure = |(_, at): &(PathBuf, f64)| (0.0..UNSURE).contains(&(now - at));
        if !self.on.as_ref().is_some_and(unsure) {
            *self = Call::default();
        }
    }

    /// The file that says, or last said, the call is on, while one is.
    #[must_use]
    pub fn file(&self) -> Option<&Path> {
        self.on.as_ref().map(|(file, _)| file.as_path())
    }

    /// Whether a call is on at `now` and holds the guard off: one that
    /// has gone on past [`LONGEST`] holds nothing more until it ends.
    #[must_use]
    pub fn holds(&self, now: f64) -> bool {
        self.began.is_some_and(|began| now - began <= LONGEST)
    }
}

/// What the accounts whose runtime folders lie under `runtimes` say of a
/// call as of `now`, the first by name that says one is on. An account's
/// folder this guard can't read says nothing, as another's is to an
/// account's guard.
#[must_use]
pub fn heard(runtimes: &Path, now: SystemTime) -> Heard {
    let Ok(entries) = std::fs::read_dir(runtimes) else {
        return Heard::Nothing;
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join(FILE))
        .collect();
    files.sort();
    let mut off = Vec::new();
    for file in files {
        match said(&file, now) {
            Some(true) => return Heard::On(file),
            Some(false) => off.push(file),
            None => {}
        }
    }
    if off.is_empty() {
        Heard::Nothing
    } else {
        Heard::Off(off)
    }
}

/// Whether `file` says a call is on, or nothing where it isn't a plain
/// file written within [`STALE`] of `now` that says `on` or `off`. A link
/// isn't followed, as the folder is the account's to fill and root's
/// guard reads it too, and nothing that isn't a file is waited on.
fn said(file: &Path, now: SystemTime) -> Option<bool> {
    let mut open = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(file)
        .ok()?;
    let meta = open.metadata().ok()?;
    let written = meta.modified().ok()?;
    // Either way, so a clock set back by less doesn't silence a call.
    let age = now
        .duration_since(written)
        .unwrap_or_else(|ahead| ahead.duration());
    if !meta.is_file() || age > STALE {
        return None;
    }
    let mut text = String::new();
    open.by_ref()
        .take(MOST_READ)
        .read_to_string(&mut text)
        .ok()?;
    match text.trim() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Call, Heard, LONGEST, heard, said};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    fn file() -> PathBuf {
        PathBuf::from("/run/user/1000/calls-heard")
    }

    /// Whether a call holds after each of `looks`, a look every five
    /// seconds from none known.
    fn held_through(looks: &[Heard]) -> Vec<bool> {
        let mut call = Call::default();
        let mut now = 100.0;
        looks
            .iter()
            .map(|look| {
                call.look(look, now);
                now += 5.0;
                call.holds(now - 5.0)
            })
            .collect()
    }

    #[test]
    fn a_call_goes_on_a_minute_through_silence_and_begins_with_none() {
        let mut call = Call::default();
        call.look(&Heard::Nothing, 100.0);
        assert!(!call.holds(100.0), "silence began a call");
        call.look(&Heard::On(file()), 100.0);
        call.look(&Heard::Nothing, 159.0);
        assert!(
            call.holds(159.0) && call.file() == Some(file().as_path()),
            "a call ended the moment its account said nothing"
        );
        call.look(&Heard::Nothing, 160.0);
        assert!(
            !call.holds(160.0) && call.file().is_none(),
            "a call went on past a minute of nothing said"
        );
    }

    #[test]
    fn a_call_ends_only_once_its_account_has_said_so_for_fifteen_seconds() {
        // calls-heard started again mid-call says `off` for its first two
        // seconds, which one look in three of a guard's may read.
        let (on, off) = (Heard::On(file()), Heard::Off(vec![file()]));
        let restarted = [on.clone(), off.clone(), on.clone(), on.clone()];
        assert_eq!(
            held_through(&restarted),
            [true; 4],
            "one `off` between two `on` ended a call"
        );
        let stale_then_off = [on.clone(), Heard::Nothing, Heard::Nothing, off.clone()];
        assert_eq!(
            held_through(&stale_then_off),
            [true; 4],
            "the first `off` after a silence ended a call"
        );
        let ended = [on, off.clone(), off.clone(), off.clone(), off];
        assert_eq!(
            held_through(&ended),
            [true, true, true, true, false],
            "a call ended other than fifteen seconds after its account first said so"
        );
    }

    #[test]
    fn another_account_saying_none_is_on_ends_no_call_of_this_one() {
        // A machine's guard reads every account's file: one account's
        // follower stopped mid-call, and another's says `off` as ever.
        let other = Heard::Off(vec![PathBuf::from("/run/user/1001/calls-heard")]);
        let looks = [
            Heard::On(file()),
            other.clone(),
            other.clone(),
            other.clone(),
            other,
        ];
        assert_eq!(
            held_through(&looks),
            [true; 5],
            "another account's `off` ended a call inside its minute of silence"
        );
    }

    #[test]
    fn a_call_on_past_four_hours_holds_nothing_more_until_it_has_ended() {
        let on = Heard::On(file());
        let mut call = Call::default();
        call.look(&on, 0.0);
        call.look(&on, LONGEST);
        assert!(call.holds(LONGEST), "a call of four hours held nothing");
        call.look(&on, LONGEST + 5.0);
        assert!(
            !call.holds(LONGEST + 5.0) && call.file().is_some(),
            "a file saying `on` past four hours still held the guard"
        );
        // Over, by a minute of silence, and on again: a call of its own.
        call.look(&Heard::Nothing, LONGEST + 70.0);
        call.look(&on, LONGEST + 75.0);
        assert!(
            call.holds(LONGEST + 75.0),
            "a call begun after the long one ended held nothing"
        );
    }

    /// A runtime folder `1000` holding a calls-heard that says `says`,
    /// written `ago` before `now`, or after it where `ahead`.
    fn written(says: &str, now: SystemTime, ago: Duration, ahead: bool) -> tempfile::TempDir {
        let runtimes = tempfile::tempdir().unwrap();
        let folder = runtimes.path().join("1000");
        fs::create_dir(&folder).unwrap();
        let file = folder.join("calls-heard");
        fs::write(&file, says).unwrap();
        let at = if ahead { now + ago } else { now - ago };
        let open = fs::File::options().write(true).open(&file).unwrap();
        open.set_modified(at).unwrap();
        runtimes
    }

    fn says(runtimes: &Path, now: SystemTime) -> Option<bool> {
        match heard(runtimes, now) {
            Heard::On(_) => Some(true),
            Heard::Off(_) => Some(false),
            Heard::Nothing => None,
        }
    }

    #[test]
    fn a_file_says_on_or_off_within_ten_seconds_of_its_writing_either_way() {
        let now = SystemTime::now();
        let secs = Duration::from_secs;
        let cases = [
            ("on\n", secs(0), false, Some(true)),
            ("off\n", secs(0), false, Some(false)),
            ("on\n", secs(10), false, Some(true)),
            ("on\n", secs(11), false, None),
            // A clock set back a little leaves the file dated ahead.
            ("on\n", secs(10), true, Some(true)),
            ("on\n", secs(11), true, None),
            ("maybe\n", secs(0), false, None),
            ("", secs(0), false, None),
            ("on and on and on and on\n", secs(0), false, None),
        ];
        for (text, ago, ahead, expected) in cases {
            let runtimes = written(text, now, ago, ahead);
            assert_eq!(
                says(runtimes.path(), now),
                expected,
                "{text:?} written {ago:?} {} said otherwise",
                if ahead { "ahead" } else { "ago" }
            );
        }
        assert_eq!(
            heard(Path::new("/nonexistent/run/user"), now),
            Heard::Nothing,
            "a folder that isn't there said something"
        );
    }

    #[test]
    fn nothing_but_a_plain_file_says_anything() {
        let now = SystemTime::now();
        let runtimes = tempfile::tempdir().unwrap();
        let folder = runtimes.path().join("1000");
        fs::create_dir(&folder).unwrap();
        let file = folder.join("calls-heard");
        // A folder in its place.
        fs::create_dir(&file).unwrap();
        assert_eq!(said(&file, now), None, "a folder said something");
        fs::remove_dir(&file).unwrap();
        // A link to a file that says a call is on.
        let elsewhere = runtimes.path().join("elsewhere");
        fs::write(&elsewhere, "on\n").unwrap();
        std::os::unix::fs::symlink(&elsewhere, &file).unwrap();
        assert_eq!(said(&file, now), None, "a link was followed");
        assert_eq!(
            said(&elsewhere, now),
            Some(true),
            "the file it names is silent"
        );
    }

    /// A FIFO in the file's place neither holds the guard's step, which
    /// would stop a machine's guard for any account that made one, nor
    /// says anything, with a writer's bytes waiting in it or with none.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_fifo_in_the_file_s_place_is_never_waited_on() {
        use rustix::fs::{CWD, Mode, OFlags};
        use std::io::Write;
        let now = SystemTime::now();
        let runtimes = tempfile::tempdir().unwrap();
        let fifo = runtimes.path().join("calls-heard");
        rustix::fs::mkfifoat(CWD, &fifo, Mode::RUSR | Mode::WUSR).unwrap();
        // With no writer an open that waited would never come back.
        assert_eq!(
            said(&fifo, now),
            None,
            "a FIFO nobody writes said something"
        );
        let reader =
            rustix::fs::open(&fifo, OFlags::RDONLY | OFlags::NONBLOCK, Mode::empty()).unwrap();
        let writer =
            rustix::fs::open(&fifo, OFlags::WRONLY | OFlags::NONBLOCK, Mode::empty()).unwrap();
        let mut writer = fs::File::from(writer);
        writer.write_all(b"on\n").unwrap();
        assert_eq!(said(&fifo, now), None, "a FIFO's bytes said a call is on");
        drop((reader, writer));
    }
}
