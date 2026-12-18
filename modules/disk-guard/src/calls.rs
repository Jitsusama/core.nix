//! Whether a call is on, as each account's calls-heard (modules/calls)
//! keeps it in the account's runtime folder: `on` or `off` in a file
//! written again every two seconds. The guard reads the file each step
//! rather than ask PipeWire, which would cost a process a look and have
//! root's guard become each account to ask.

use std::collections::BTreeMap;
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
/// listened two seconds, and the guard looks every five, a writers'
/// hold keeping it from easing (`stepping.rs`): an `off` that
/// ended a call at once let a pass go in the middle of one.
pub const OFF_SETTLES: f64 = 15.0;

/// The longest one call holds anything. Past it that account's call
/// counts no more until it has ended once, so a file that says `on` for
/// good, a stuck follower's or any account's own doing on a machine whose
/// guard reads them all, slows the guard's tidying for hours and never
/// for good. Each account's call is timed apart, so one stuck file ends
/// no hold another account's call asks for.
pub const LONGEST: f64 = 4.0 * 3600.0;

/// What the accounts' files say between them: each that says anything,
/// in order of name, and whether it says a call is on. One that isn't
/// there, isn't fresh, or isn't this guard's to read says nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard(pub Vec<(PathBuf, bool)>);

/// The calls the guard knows of, from one look at the files to the next,
/// each by the file that said it is on, on the monotonic clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Call(BTreeMap<PathBuf, Said>);

/// One account's call.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Said {
    /// When its file last said the call is on.
    on: f64,
    /// Since when its file has said none is, at every look since.
    off: Option<f64>,
    /// When the call began.
    began: f64,
}

impl Call {
    /// Takes what the files say at `now`. A call begins when a file says
    /// so. It goes on through [`UNSURE`] of that file saying nothing,
    /// whatever another account's says, since that one knows nothing of
    /// this call; and it ends once the file has said none is on at every
    /// look for [`OFF_SETTLES`]. A look at which it says nothing starts
    /// that count again: a follower started twice says `off` twice, with
    /// nothing between, inside one call.
    pub fn look(&mut self, heard: &Heard, now: f64) {
        for (file, _) in heard.0.iter().filter(|(_, on)| *on) {
            let said = self.0.entry(file.clone()).or_insert(Said {
                on: now,
                off: None,
                began: now,
            });
            (said.on, said.off) = (now, None);
        }
        self.0.retain(|file, said| {
            match heard.0.iter().find(|(heard, _)| heard == file) {
                Some((_, true)) => {}
                Some((_, false)) => {
                    let since = *said.off.get_or_insert(now);
                    if now - since >= OFF_SETTLES {
                        return false;
                    }
                }
                None => said.off = None,
            }
            (0.0..UNSURE).contains(&(now - said.on))
        });
    }

    /// The file whose call holds the guard off at `now`, the first by
    /// name, or where none does, one that has said a call is on for
    /// longer than a call holds anything.
    #[must_use]
    pub fn file(&self, now: f64) -> Option<&Path> {
        let holding = self.0.iter().find(|(_, said)| said.holds(now));
        holding
            .or_else(|| self.0.iter().next())
            .map(|(file, _)| file.as_path())
    }

    /// Whether a call is on at `now` and holds the guard off: one that
    /// has gone on past [`LONGEST`] holds nothing more until it ends.
    #[must_use]
    pub fn holds(&self, now: f64) -> bool {
        self.0.values().any(|said| said.holds(now))
    }
}

impl Said {
    fn holds(&self, now: f64) -> bool {
        now - self.began <= LONGEST
    }
}

/// What each account whose runtime folder lies under `runtimes` says of
/// a call as of `now`. An account's folder this guard can't read says
/// nothing, as another's is to an account's guard.
#[must_use]
pub fn heard(runtimes: &Path, now: SystemTime) -> Heard {
    let Ok(entries) = std::fs::read_dir(runtimes) else {
        return Heard::default();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join(FILE))
        .collect();
    files.sort();
    Heard(
        files
            .into_iter()
            .filter_map(|file| {
                let on = said(&file, now)?;
                Some((file, on))
            })
            .collect(),
    )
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

    fn other() -> PathBuf {
        PathBuf::from("/run/user/1001/calls-heard")
    }

    fn on() -> Heard {
        Heard(vec![(file(), true)])
    }

    fn off() -> Heard {
        Heard(vec![(file(), false)])
    }

    fn nothing() -> Heard {
        Heard::default()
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
        call.look(&nothing(), 100.0);
        assert!(!call.holds(100.0), "silence began a call");
        call.look(&off(), 100.0);
        assert!(!call.holds(100.0), "a file saying none is on began a call");
        call.look(&on(), 100.0);
        call.look(&nothing(), 159.0);
        assert!(
            call.holds(159.0) && call.file(159.0) == Some(file().as_path()),
            "a call ended the moment its account said nothing"
        );
        call.look(&nothing(), 160.0);
        assert!(
            !call.holds(160.0) && call.file(160.0).is_none(),
            "a call went on past a minute of nothing said"
        );
    }

    #[test]
    fn a_call_ends_only_once_its_account_has_said_so_for_fifteen_seconds() {
        // calls-heard started again mid-call says `off` for its first two
        // seconds, which one look in three of a guard's may read.
        let (on, off) = (on(), off());
        let restarted = [on.clone(), off.clone(), on.clone(), on.clone()];
        assert_eq!(
            held_through(&restarted),
            [true; 4],
            "one `off` between two `on` ended a call"
        );
        let stale_then_off = [on.clone(), nothing(), nothing(), off.clone()];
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
    fn a_follower_started_twice_in_a_call_ends_none_by_its_two_offs() {
        // Each start says `off` for two seconds and nothing before it, so
        // two starts fifteen seconds apart say `off` twice and never for
        // fifteen seconds.
        let looks = [on(), off(), nothing(), nothing(), nothing(), off(), on()];
        assert_eq!(
            held_through(&looks),
            [true; 7],
            "two `off` looks with nothing said between them ended a call"
        );
    }

    #[test]
    fn another_account_saying_none_is_on_ends_no_call_of_this_one() {
        // A machine's guard reads every account's file: one account's
        // follower stopped mid-call, and another's says `off` as ever.
        let other = Heard(vec![(other(), false)]);
        let looks = [on(), other.clone(), other.clone(), other.clone(), other];
        assert_eq!(
            held_through(&looks),
            [true; 5],
            "another account's `off` ended a call inside its minute of silence"
        );
    }

    #[test]
    fn a_call_on_past_four_hours_holds_nothing_more_until_it_has_ended() {
        let on = on();
        let mut call = Call::default();
        call.look(&on, 0.0);
        call.look(&on, LONGEST);
        assert!(call.holds(LONGEST), "a call of four hours held nothing");
        call.look(&on, LONGEST + 5.0);
        assert!(
            !call.holds(LONGEST + 5.0) && call.file(LONGEST + 5.0).is_some(),
            "a file saying `on` past four hours still held the guard"
        );
        // Over, by a minute of silence, and on again: a call of its own.
        call.look(&nothing(), LONGEST + 70.0);
        call.look(&on, LONGEST + 75.0);
        assert!(
            call.holds(LONGEST + 75.0),
            "a call begun after the long one ended held nothing"
        );
    }

    #[test]
    fn one_account_s_file_stuck_at_on_ends_no_hold_for_another_s_call() {
        // A machine's guard reads every account's file. One stuck at `on`
        // since the morning once ended the hold for every call after it,
        // whichever of the two comes first by name.
        for (stuck, real) in [(other(), file()), (file(), other())] {
            let says = |real_on: Option<bool>| {
                let mut said = vec![(stuck.clone(), true)];
                said.extend(real_on.map(|on| (real.clone(), on)));
                said.sort();
                Heard(said)
            };
            let mut call = Call::default();
            let mut now = 0.0;
            while now <= LONGEST + 1800.0 {
                call.look(&says(None), now);
                now += 5.0;
            }
            assert!(!call.holds(now), "the stuck file still held the guard");
            call.look(&says(Some(true)), now);
            assert!(
                call.holds(now) && call.file(now) == Some(real.as_path()),
                "a call begun beside a file stuck at `on` held nothing: {call:?}"
            );
            // And it ends by its own account, the stuck one saying `on` yet.
            for _ in 0..4 {
                now += 5.0;
                call.look(&says(Some(false)), now);
            }
            assert!(
                !call.holds(now) && call.file(now) == Some(stuck.as_path()),
                "a call its account ended went on beside the stuck file: {call:?}"
            );
        }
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
        heard(runtimes, now).0.first().map(|(_, on)| *on)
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
            Heard::default(),
            "a folder that isn't there said something"
        );
    }

    #[test]
    fn every_account_s_file_is_heard_and_not_the_first_alone() {
        // A machine's guard looks in every account's runtime folder.
        let now = SystemTime::now();
        let runtimes = written("off\n", now, Duration::ZERO, false);
        let folder = runtimes.path().join("1001");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("calls-heard"), "on\n").unwrap();
        // One with no file, and one whose file says nothing, between.
        fs::create_dir(runtimes.path().join("0")).unwrap();
        fs::create_dir(runtimes.path().join("1000-x")).unwrap();
        fs::write(runtimes.path().join("1000-x/calls-heard"), "maybe\n").unwrap();
        let file = |account: &str| runtimes.path().join(account).join("calls-heard");
        assert_eq!(
            heard(runtimes.path(), now),
            Heard(vec![(file("1000"), false), (file("1001"), true)]),
            "two accounts' files weren't both heard, each as it says, in their order"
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
