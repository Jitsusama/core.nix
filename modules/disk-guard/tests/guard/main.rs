//! The guard's scenarios, a file for each module, one binary so they
//! build once.

#[cfg(target_os = "linux")]
mod account_kept;
#[cfg(target_os = "linux")]
mod account_kept_files;
#[cfg(target_os = "linux")]
mod account_own_disk;
#[cfg(target_os = "linux")]
mod account_short;
mod accounting;
mod activity;
mod age;
mod anchor;
mod backing;
mod band;
#[cfg(target_os = "linux")]
mod battery;
#[cfg(target_os = "linux")]
mod beats_told;
#[cfg(target_os = "linux")]
mod broker_unread;
mod budgets;
mod caches;
mod carried;
#[cfg(target_os = "linux")]
mod carried_count;
mod carried_over;
#[cfg(target_os = "linux")]
mod cli;
#[cfg(target_os = "linux")]
mod cli_marks;
#[cfg(target_os = "linux")]
mod cli_odd;
#[cfg(target_os = "linux")]
mod cli_waits;
mod clock;
#[cfg(target_os = "linux")]
mod collecting;
#[cfg(target_os = "linux")]
mod collecting_young;
mod commands;
mod config;
mod config_rests;
mod config_words;
mod coredumps;
mod counting;
#[cfg(target_os = "linux")]
mod counting_by_night;
#[cfg(target_os = "linux")]
mod counting_held;
#[cfg(target_os = "linux")]
mod counting_kinds;
#[cfg(target_os = "linux")]
mod counting_rests;
mod counting_said;
#[cfg(target_os = "linux")]
mod counting_says;
#[cfg(target_os = "linux")]
mod counting_stalls;
mod counting_times;
mod counting_unread;
#[cfg(target_os = "linux")]
mod daemon;
mod dead;
mod decide;
mod dedupe;
#[cfg(target_os = "linux")]
mod desktop;
mod discover;
mod disks;
mod entries;
mod filesystem;
mod finished;
mod footprint;
#[cfg(target_os = "linux")]
mod freezer;
#[cfg(target_os = "linux")]
mod freezer_thaw;
mod garbage;
mod garbage_delete;
mod generations;
mod git;
#[cfg(target_os = "linux")]
mod giving_way;
#[cfg(target_os = "linux")]
mod giving_way_steps;
#[cfg(target_os = "linux")]
mod giving_way_thaws;
#[cfg(target_os = "linux")]
mod giving_way_unmeasured;
#[cfg(target_os = "linux")]
mod held_step;
mod holders;
#[cfg(target_os = "linux")]
mod holders_by_night;
#[cfg(target_os = "linux")]
mod holders_cleared;
mod holders_clears;
mod holders_folds;
#[cfg(target_os = "linux")]
mod holders_owed;
#[cfg(target_os = "linux")]
mod holders_owed_kept;
mod holders_rest;
mod holders_short;
#[cfg(target_os = "linux")]
mod host;
#[cfg(target_os = "linux")]
mod host_deletes;
mod journal;
mod keeps;
mod kept_ended;
#[cfg(target_os = "linux")]
mod kept_less;
mod least;
#[cfg(target_os = "linux")]
mod least_beats;
mod least_most;
mod least_turns;
mod ledger;
#[cfg(target_os = "linux")]
mod linux;
mod locks;
mod logs;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod marks;
mod memorystatus;
#[cfg(target_os = "linux")]
mod mounted_again;
mod moving;
mod nix_builds;
#[cfg(target_os = "linux")]
mod nix_database;
#[cfg(target_os = "linux")]
mod notices;
#[cfg(target_os = "linux")]
mod notices_gave_way;
#[cfg(target_os = "linux")]
mod notices_plain;
#[cfg(target_os = "linux")]
mod opens;
mod pace;
#[cfg(target_os = "linux")]
mod pain;
mod parked;
mod parked_boot;
mod parked_short;
mod parked_wakes;
mod pass;
#[cfg(target_os = "linux")]
mod pass_keeps;
mod pass_lines;
mod pass_settles;
mod pass_skips;
mod pass_spent;
mod places;
mod plan;
mod pmset;
mod pool;
mod procargs;
#[cfg(target_os = "linux")]
mod procs;
#[cfg(target_os = "linux")]
mod producers;
mod quest_heard;
mod quest_live;
mod quest_temp;
mod quest_temp_keeps;
#[cfg(target_os = "linux")]
mod quests_gone;
#[cfg(target_os = "linux")]
mod quests_unread;
#[cfg(target_os = "linux")]
mod readers_refuse;
mod reclaim;
mod replaced;
#[cfg(target_os = "linux")]
mod replaced_survey;
#[cfg(target_os = "linux")]
mod roster_unread;
mod runs;
mod runs_unread;
mod sandbox;
mod scratch;
#[cfg(target_os = "linux")]
mod serve;
mod session_keeps;
#[cfg(target_os = "linux")]
mod session_keeps_beside;
#[cfg(target_os = "linux")]
mod session_unread;
mod shared_scratch;
mod sizes;
mod snapshots;
mod socket;
mod state;
#[cfg(target_os = "linux")]
mod status_after_pass;
#[cfg(target_os = "linux")]
mod stepping;
#[cfg(target_os = "linux")]
mod steps;
mod store_counted;
#[cfg(target_os = "linux")]
mod store_held;
mod store_holders;
mod store_kept;
mod store_owners;
mod store_roots;
#[cfg(target_os = "linux")]
mod store_unread_long;
mod survey;
mod survey_commands;
mod survey_spares;
mod survey_trees;
#[cfg(target_os = "linux")]
mod surveying;
mod sustained;
mod swap;
mod telling;
mod temp;
mod trash;
mod tree_search;
mod trees;
#[cfg(target_os = "linux")]
mod trees_spent;
mod units;
#[cfg(target_os = "linux")]
mod unmeasured;
#[cfg(target_os = "linux")]
mod unread;
mod unregistered;
#[cfg(target_os = "linux")]
mod uses_kept;
mod variants;
mod vouch;
mod waiting;
mod walked;
mod walked_away;
mod walked_bounds;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod walked_here;
mod walked_twice;
mod walked_until;
mod walked_whole;
#[cfg(target_os = "linux")]
mod watching;
#[cfg(target_os = "linux")]
mod weighed;
#[cfg(target_os = "linux")]
mod wont_run;
mod words;
mod workspaces;
mod workspaces_listed;
#[cfg(target_os = "linux")]
mod writers;
#[cfg(target_os = "linux")]
mod writers_marks;
#[cfg(target_os = "linux")]
mod writers_unread;
mod written;

/// A config whose passes never rest, so a scenario never waits out a
/// commit, and whose measure of what holds the disks begins at any hour,
/// so none waits for the night of whoever runs it. That is a Mac's
/// measure, where the modules set no hours, and not Linux's, which
/// waits for the night: a case of a measure begun "at once" here says
/// so of a guard with no hours. How a pass rests is `pace.rs`'s to
/// show, on a clock of its own, and which hour a measure waits for is
/// `holders_by_night.rs`'s, on hours it sets itself.
#[cfg(target_os = "linux")]
fn unpaced(mut config: disk_guard::config::Config) -> disk_guard::config::Config {
    config.pacing.rest = disk_guard::units::Span(std::time::Duration::ZERO);
    config.holders.hours = None;
    config
}

/// What a guard's process says on its standard error as the case at
/// `case`, its module named, runs again there with `saying` set to
/// `far`.
fn said_in(case: &str, saying: &str, far: &str) -> String {
    use std::process::{Command, Stdio};
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--test-threads=1", case])
        .env(saying, far)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (told, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(ran.status.success(), "{told}\n{said}");
    assert!(told.contains("1 passed"), "the case didn't run: {told}");
    said.into_owned()
}

/// What `read` answers in a process that may open one file more and
/// no other, as a guard all but out of them: its limit is lowered to
/// the lowest descriptor free and put back after. A case that asks
/// runs again as a process of its own (`said_in`), so it starves no
/// other case's thread.
#[cfg(target_os = "linux")]
fn left_one_descriptor<T>(read: impl FnOnce() -> T) -> T {
    use std::os::fd::AsRawFd;
    let lowest = std::fs::File::open("/dev/null").unwrap().as_raw_fd();
    let mut kept = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: the call reads this process's own limit into a struct
    // that lives across it.
    let asked = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut kept) };
    assert_eq!(asked, 0, "the limit");
    let limited = |limit: libc::rlimit| {
        // SAFETY: the call sets this process's own limit from a struct
        // that lives across it.
        unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit) }
    };
    let short = libc::rlimit {
        rlim_cur: libc::rlim_t::try_from(lowest).unwrap() + 1,
        ..kept
    };
    assert_eq!(limited(short), 0, "lowered");
    // One and no second: with none a folder's listing fails, which
    // most readers answer as they answer a file they can't open.
    let open = || std::fs::File::open("/dev/null");
    let left = (open(), open());
    assert!(left.0.is_ok() && left.1.is_err(), "left one: {left:?}");
    drop(left);
    let read = read();
    assert_eq!(limited(kept), 0, "raised");
    read
}

/// Asserts a float is exactly the one expected, as `assert_eq!` would, for
/// a value worked out without rounding or carried through unchanged.
#[track_caller]
#[expect(
    clippy::float_cmp,
    reason = "each float compared is whole seconds, a share a float holds, or carried unchanged"
)]
fn assert_exactly(actual: f64, expected: f64) {
    assert!(actual == expected, "{actual} is not exactly {expected}");
}

/// Whole wall seconds from a float of them, rounded towards zero, as a
/// file's times are set.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's wall times fit an i64 many times over, and their fraction isn't wanted"
)]
fn whole_seconds(seconds: f64) -> i64 {
    seconds as i64
}

/// The wall time `seconds` to its whole second, which a file's time set
/// by a case and a tick given by it then agree on exactly.
fn whole(seconds: f64) -> f64 {
    seconds.floor()
}

/// The lowest byte of `n`, the rest dropped, as noise is drawn a byte at a
/// time from a wider generator.
fn low_byte(n: u64) -> u8 {
    n.to_le_bytes()[0]
}

/// A path that isn't UTF-8, as a folder unpacked from an old archive is
/// named in another encoding.
fn odd(bytes: &[u8]) -> std::path::PathBuf {
    use std::os::unix::ffi::OsStrExt;
    std::path::PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

/// What the `date` on the path answers `asked` with, a case's second
/// opinion of a local time from outside the guard, or what it said of
/// words it doesn't take: GNU's and a Mac's own ask the same question
/// in different ones, and a Mac's build has either on its path.
fn date(asked: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("date")
        .args(asked)
        .output()
        .expect("date runs");
    let said = String::from_utf8(out.stdout).expect("date says text");
    let said = said.trim();
    if out.status.success() && !said.is_empty() {
        return Ok(said.to_owned());
    }
    Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
}

/// What `date` answers in GNU's words, or else in a Mac's: where it
/// takes neither, the case ends on what it said of each.
fn date_either(gnu: &[&str], mac: &[&str]) -> String {
    date(gnu)
        .or_else(|first| date(mac).map_err(|second| format!("{first}; {second}")))
        .unwrap_or_else(|said| panic!("date takes GNU's words or a Mac's: {said}"))
}

/// The local time `seconds` after the epoch, written in `format` by
/// `date`, asked in GNU's words and then in a Mac's.
fn date_at(seconds: u64, format: &str) -> String {
    let (at, shown) = (seconds.to_string(), format!("+{format}"));
    date_either(&["-d", &format!("@{at}"), &shown], &["-r", &at, &shown])
}

/// Seconds since the epoch of the local time `stamp`, a day or a day
/// with its time, as `date` reads it, asked in GNU's words and then in
/// a Mac's. A day alone is its midnight, said whole: a Mac's `date`
/// fills what it isn't given from the time it runs at.
fn local(stamp: &str) -> f64 {
    let whole = if stamp.contains('T') {
        stamp.to_owned()
    } else {
        format!("{stamp}T00:00:00")
    };
    let mac = ["-j", "-f", "%Y-%m-%dT%H:%M:%S", whole.as_str(), "+%s"];
    date_either(&["-d", &whole, "+%s"], &mac)
        .parse()
        .expect("date says seconds")
}
