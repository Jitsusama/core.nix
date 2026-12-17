//! A park's marker judged by the boot it names, where it names one, and
//! by its file's time where it names none. The boot's time is the wall
//! clock less the time since boot, so a clock stepped forward by more
//! than a park's age dates the boot after the marker: a guard that
//! judged by time alone then read as nobody's what a session the harness
//! still held parked was working on.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, held_tree, tick_at, touch};
use crate::discover::{dir, file};
#[cfg(target_os = "linux")]
use crate::parked::{cut_for, marker, parking};
use crate::parked::{going, set};
use crate::survey::{DAY, now, real, written_ago};
use disk_guard::clock::Awake;
#[cfg(target_os = "linux")]
use disk_guard::clock::Tick;
use disk_guard::parks::{Parks, Token};
#[cfg(target_os = "linux")]
use std::fs;
use std::path::Path;

/// What the markers in `parked` say to a guard that asks for no token:
/// each is judged by its time, as every marker was before one named its
/// boot.
pub(crate) fn read(parked: &Path, quests: &Path, clock: (f64, f64), awake: &Awake) -> Parks {
    disk_guard::parks::read(parked, quests, clock, &Token::Unasked, awake)
}

// A marker that names its boot is this boot's by the token alone, on
// either side of when the clock says the boot began; one that names
// none, or names it in no words, or can't be read, is judged by its
// time as before. With this boot's token unread each that names one
// holds, counted as telling less, and where none is asked for, as on a
// Mac, each is judged by its time whatever it names. One written since
// this boot that names another is let go and counted. A marker that
// names its boot is read for its quest as any is, and the week ends
// one whether this boot's token reads or not.
#[test]
fn a_marker_that_names_its_boot_is_judged_by_the_token_whatever_its_time() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    let said = [
        (
            "s-this",
            r#"{"boot":"boot-a","quest":"QEST-20200101-HELDAA"}"#,
        ),
        ("s-other", r#"{"boot":"boot-b"}"#),
        ("s-none", r#"{"session":"s-none"}"#),
        ("s-blank", r#"{"boot":""}"#),
        ("s-seven", r#"{"boot":7}"#),
        ("s-torn", r#"{"boot":"boot-a""#),
    ];
    going(&quests, "QEST-20200101-HELDAA");
    for (name, said) in said {
        let path = parked.join(format!("{name}.json"));
        file(&path, said);
        written_ago(&path, 3600.0);
    }
    let at = now();
    let whole = |booted: f64, token: &Token| {
        disk_guard::parks::read(&parked, &quests, (booted, at), token, &Awake::default())
    };
    let read = |booted: f64, token: &Token| whole(booted, token).sessions;
    // A boot the clock dates a day before the markers, and one it dates
    // a day after them, as a clock stepped forward dates it.
    let (before, after) = (at - DAY, at + DAY);
    let this = Token::Read("boot-a".to_owned());
    let unnamed = ["s-none", "s-blank", "s-seven", "s-torn"];
    let with = |named: &[&str], unnamed: &[&str]| set(&[named, unnamed].concat());
    assert_eq!(
        (read(after, &this), read(before, &this)),
        (with(&["s-this"], &[]), with(&["s-this"], &unnamed)),
        "a marker that names a boot wasn't judged by this boot's token alone"
    );
    assert_eq!(
        (read(after, &Token::Unread), read(before, &Token::Unread)),
        (
            with(&["s-this", "s-other"], &[]),
            with(&["s-this", "s-other"], &unnamed)
        ),
        "with this boot's token unread, a marker that names a boot didn't hold"
    );
    assert_eq!(
        (read(after, &Token::Unasked), read(before, &Token::Unasked)),
        (set(&[]), with(&["s-this", "s-other"], &unnamed)),
        "where no token is asked for, a marker wasn't judged by its time"
    );
    let other = parked.join("s-other.json");
    let (stepped, since) = (whole(after, &this), whole(before, &this));
    assert_eq!(
        (stepped.quests, stepped.untold),
        (set(&["QEST-20200101-HELDAA"]), vec![]),
        "a marker that names this boot held no quest, or one of another boot dated before \
         this one was counted"
    );
    assert!(
        since.untold.contains(&other),
        "a marker written since this boot that names another wasn't counted: {:?}",
        since.untold
    );
    let unjudged = whole(after, &Token::Unread).untold;
    assert_eq!(
        unjudged,
        [other, parked.join("s-this.json")],
        "with this boot's token unread, the markers held unjudged weren't the ones counted"
    );
    written_ago(&parked.join("s-this.json"), 8.0 * DAY);
    assert_eq!(
        (
            read(at - 9.0 * DAY, &this),
            read(at - 9.0 * DAY, &Token::Unread)
        ),
        (with(&[], &unnamed), with(&["s-other"], &unnamed)),
        "a marker that names a boot held past its week"
    );
}

/// Set where the case below runs again as a process of its own, which
/// may run out of open files without starving the suite's.
#[cfg(target_os = "linux")]
const STARVED: &str = "DISK_GUARD_TEST_PARKED_OUT_OF_OPEN_FILES";

// A marker that a fault of the moment keeps from being opened says
// nothing of itself, so it holds and is counted, as the harness's
// reading of its boot leaves one untold: whatever boot it names, and
// whether this boot's token is read, unread or, as on a Mac, not
// asked for. Judged by its time, as one that names no boot is, a
// clock stepped forward let go a park of this boot for as long as the
// fault lasted. Its week still ends one, by its file's time. The case
// runs again in a process that leaves itself one open file more,
// which the folder's listing takes, so each marker's own open fails
// as it does for a guard out of them.
#[cfg(target_os = "linux")]
#[test]
fn a_marker_no_file_could_be_opened_for_holds_and_is_counted() {
    use std::os::fd::AsRawFd;
    if std::env::var_os(STARVED).is_none() {
        let case = "parked_boot::a_marker_no_file_could_be_opened_for_holds_and_is_counted";
        crate::said_in(case, STARVED, "1");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (quests, parked) = (dir(&home.join("quests")), dir(&home.join("parked")));
    let named = [("s-this", "boot-a", 3600.0), ("s-other", "boot-b", 3600.0)];
    for (name, boot, ago) in [named[0], named[1], ("s-old", "boot-a", 8.0 * DAY)] {
        let path = parked.join(format!("{name}.json"));
        file(&path, &format!(r#"{{"boot":"{boot}"}}"#));
        written_ago(&path, ago);
    }
    // A boot the clock dates a day after the markers, as one stepped
    // forward dates it.
    let at = now();
    let tokens = [
        Token::Read("boot-a".to_owned()),
        Token::Unread,
        Token::Unasked,
    ];
    let read = |token: &Token| {
        let clock = (at + DAY, at);
        let found = disk_guard::parks::read(&parked, &quests, clock, token, &Awake::default());
        (found.sessions, found.untold)
    };
    let whole = tokens.each_ref().map(read);
    let lowest = std::fs::File::open("/dev/null").unwrap().as_raw_fd();
    let mut kept = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: each call reads or sets this process's own limit through
    // a struct that lives across it.
    let starved = unsafe {
        assert_eq!(
            libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut kept),
            0,
            "the limit"
        );
        let short = libc::rlimit {
            rlim_cur: libc::rlim_t::try_from(lowest).unwrap() + 1,
            ..kept
        };
        assert_eq!(
            libc::setrlimit(libc::RLIMIT_NOFILE, &raw const short),
            0,
            "lowered"
        );
        let starved = tokens.each_ref().map(read);
        assert_eq!(
            libc::setrlimit(libc::RLIMIT_NOFILE, &raw const kept),
            0,
            "raised"
        );
        starved
    };
    let (this, other) = (parked.join("s-this.json"), parked.join("s-other.json"));
    let both = (set(&["s-this", "s-other"]), vec![other, this]);
    assert_eq!(
        whole,
        [(set(&["s-this"]), vec![]), both.clone(), (set(&[]), vec![])],
        "read whole under a boot the clock stepped past, with this boot's token read, \
         unread and unasked: the markers weren't held by the token, held unjudged, \
         and let go by their time"
    );
    assert_eq!(
        starved,
        [both.clone(), both.clone(), both],
        "markers no file could be opened for, dated before a boot the clock stepped \
         past, weren't each held and counted whatever the token; or one past its week \
         was; or the case's process had a file to open one with"
    );
}

// This boot's token is the kernel's line for it, trimmed, read no
// further than a token is long; a line that isn't there, is empty or
// isn't words is no token read. The kernel's own reads as one.
#[cfg(target_os = "linux")]
#[test]
fn this_boots_token_is_the_kernels_line_for_it_or_unread() {
    let home = tempfile::tempdir().unwrap();
    let processes = real(home.path());
    let line = processes.join("sys/kernel/random/boot_id");
    assert_eq!(Token::of(&processes), Token::Unread, "with no line");
    file(&line, "3f6a9d02-51c4-4e0b-9a77-0c1d2e3f4a5b\n");
    let token = Token::Read("3f6a9d02-51c4-4e0b-9a77-0c1d2e3f4a5b".to_owned());
    assert_eq!(Token::of(&processes), token, "with a line");
    assert_eq!(
        (Token::said(" boot-a\n"), Token::said("\n")),
        (Token::Read("boot-a".to_owned()), Token::Unread),
        "a tick's word for its boot"
    );
    for (what, said) in [
        ("an empty line", b" \n".to_vec()),
        ("a line too long", [b'a'; 257].to_vec()),
        ("a line in no words", b"\xff\n".to_vec()),
    ] {
        fs::write(&line, said).unwrap();
        assert_eq!(Token::of(&processes), Token::Unread, "with {what}");
    }
    let own = Token::of(Path::new("/proc"));
    assert!(
        matches!(&own, Token::Read(token) if token.len() == 36),
        "the kernel's own line for this boot read as {own:?}"
    );
}

// What would wake a parked session goes with the machine, so a marker
// from before this boot holds no tree, and one written a minute into it
// does. The guard's clock is an hour past the boot, so both are within
// their week however long the machine has been up, and only the boot
// tells them apart. One that names its boot is told by the name, which
// the guard's steps hold against their tick's word for this boot: this
// boot's holds its tree though dated before the boot, and another's
// holds none though dated since.
#[cfg(target_os = "linux")]
#[test]
fn a_guard_tells_a_markers_boot_by_its_name_and_by_its_time_where_it_names_none() {
    let boot = disk_guard::sys::boot(Path::new("/proc/stat")).unwrap();
    let hour_in = |monotonic: f64| Tick {
        wall: boot.wall + 3600.0 + (monotonic - 3600.0),
        ..tick_at(monotonic)
    };
    let rows = [
        (60, None, true),
        (-60, None, false),
        (-60, Some("test"), true),
        (60, Some("another"), false),
    ];
    for (written, named, held) in rows {
        let home = Home::new();
        let built = held_tree(&home, 400);
        let mut guard = home.guard(parking(&home));
        guard.step(&hour_in(3600.0), &CALM).unwrap();
        cut_for(&home, "s-parked");
        let parked = marker(
            &home.root.join("parked"),
            "s-parked",
            "QEST-20200101-ABSENT",
        );
        if let Some(named) = named {
            let said = format!(r#"{{"boot":"{named}","quest":"QEST-20200101-ABSENT"}}"#);
            file(&parked, &said);
        }
        touch(&parked, crate::whole_seconds(boot.wall) + written);
        fs::remove_dir_all(home.root.join("proc/400")).unwrap();
        guard.step(&hour_in(3661.0), &CALM).unwrap();
        assert_eq!(
            built.exists(),
            held,
            "a marker written {written} seconds after this boot, naming {named:?} for its \
             boot, held its session's tree wrongly"
        );
    }
}
