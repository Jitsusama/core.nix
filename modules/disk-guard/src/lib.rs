//! Keeps a disk from filling without breaking a build.

/// Says a line on standard error and goes on whatever comes of it, as
/// `eprintln!` doesn't: that panics when the write fails. On a Mac the
/// guard's standard error is a file on the disk it watches, so a write
/// fails just when that disk is full, when the guard must keep going.
macro_rules! say {
    ($($line:tt)*) => {
        $crate::tell(&mut ::std::io::stderr(), format_args!($($line)*))
    };
}

/// Writes `line` to `to` as `say!` does, letting a failed write go: a
/// line nobody could be told costs the guard nothing more.
pub fn tell(to: &mut (impl std::io::Write + ?Sized), line: std::fmt::Arguments<'_>) {
    let _ = writeln!(to, "{line}");
}

/// A path as a line says one that another process named: quoted, with
/// what isn't printable escaped, so a name holding a line break stays on
/// its line rather than writing one that reads as the guard's own.
pub fn quoted(path: &std::path::Path) -> String {
    format!("\"{}\"", path.to_string_lossy().escape_debug())
}

/// Whether a line can say `path` as it is: one that is UTF-8 and
/// of which `quoted` would escape nothing but a quote or a
/// backslash, so a name another process chose can't break the line
/// it is said on, nor turn it about. Held to what `quoted` escapes
/// and not to control characters alone: a line separator and a
/// mark that turns the text's direction are neither. It errs to
/// quoting: a space that isn't the plain one and a joiner between
/// two letters or two pictures are escaped as well, each looking
/// on a line like what it isn't, or like nothing.
pub fn sayable(path: &std::path::Path) -> bool {
    path.to_str().is_some_and(|name| {
        let plain = name.replace(['\'', '"', '\\'], "");
        plain.escape_debug().eq(plain.chars())
    })
}

/// A path as a line says one the guard asks a disk of: as it is
/// where a line can say it so, as every folder its settings name
/// is said, and quoted where it can't, since a folder another
/// process named is asked of its disk too.
pub fn said(path: &std::path::Path) -> String {
    if sayable(path) {
        path.display().to_string()
    } else {
        quoted(path)
    }
}

/// What marks a line on the error stream as a warning for systemd's
/// journal, so `journalctl -p warning` finds it. A Mac's log file would
/// show it as written, so there it's left off.
pub const WARNING_LEVEL: &str = if cfg!(target_os = "linux") { "<4>" } else { "" };

pub mod accounting;
pub mod activity;
pub mod age;
pub mod anchor;
pub mod backing;
pub mod band;
pub mod budgets;
pub mod caches;
pub mod calls;
pub mod carried;
pub mod clears;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod cli;
pub mod clock;
pub mod collected;
pub mod commands;
pub mod config;
pub mod coredumps;
pub mod counting;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod daemon;
pub mod dead;
pub mod decide;
pub mod dedupe;
#[cfg(target_os = "linux")]
pub mod desktop;
#[cfg(target_os = "macos")]
#[path = "notifier.rs"]
pub mod desktop;
#[cfg(target_os = "linux")]
pub mod dial;
pub mod discover;
pub mod disk_reads;
pub mod disks;
pub mod filesystem;
pub mod finished;
pub mod footprint;
pub mod freeze;
#[cfg(target_os = "linux")]
pub mod freezer;
pub mod garbage;
pub mod generations;
pub mod git;
pub mod giving_way;
pub mod held;
pub mod holders;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod host;
pub mod hours;
pub mod journal;
pub mod keeps;
pub mod least;
pub mod ledger;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod locks;
pub mod logs;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod marks;
pub mod memorystatus;
pub mod moments;
pub mod moving;
pub mod nix_builds;
pub mod nix_database;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod notices;
#[cfg(target_os = "linux")]
pub mod opens;
#[cfg(target_os = "macos")]
#[path = "unwatched.rs"]
pub mod opens;
pub mod pace;
pub mod pain;
pub mod parks;
pub mod pass;
pub mod places;
pub mod plan;
pub mod pmset;
pub mod pool;
pub mod proc_files;
pub mod procargs;
pub mod reclaim;
pub mod replaced;
pub mod runs;
pub mod scratch;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod serve;
pub mod shared;
pub mod sizes;
pub mod snapshots;
pub mod store_holders;
pub mod store_kept;
pub mod store_roots;
pub mod subvolume;
/// What the machine says about itself, through whichever platform this is.
#[cfg(target_os = "linux")]
pub use linux as sys;
#[cfg(target_os = "macos")]
pub use macos as sys;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod socket;
pub mod state;
pub mod stepping;
pub mod survey;
pub mod surveyed;
pub mod swap;
pub mod temp;
pub mod trash;
pub mod tree_search;
pub mod trees;
pub mod units;
pub mod unregistered;
pub mod uses_kept;
pub mod vouch;
pub mod walked;
pub mod words;
pub mod workspaces;
pub mod writers;
pub mod written;

#[cfg(test)]
mod tests {
    use super::{said, sayable};
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    // A folder another process named is said in the guard's own
    // lines as the guard asks its disk. Said as it is, one holding
    // a line break wrote a line that read as the guard's own, one
    // holding a line separator read as two, and one holding a mark
    // that turns the text about read with the guard's words moved.
    #[test]
    fn a_path_is_said_as_it_is_only_where_a_line_can_say_it_so() {
        let odd = Path::new(OsStr::from_bytes(b"/data/caf\xe9"));
        let names = [
            ("/data/Joel's \"files\" \\ here", None),
            ("/data/cafe\u{301}", None),
            ("/data/写真 一", None),
            ("/data/写真\u{3000}一", Some(r#""/data/写真\u{3000}一""#)),
            ("/data/a\u{a0}b", Some(r#""/data/a\u{a0}b""#)),
            ("/data/a\u{200d}b", Some(r#""/data/a\u{200d}b""#)),
            ("/data/one\ntwo", Some(r#""/data/one\ntwo""#)),
            ("/data/it's\ntwo", Some(r#""/data/it\'s\ntwo""#)),
            ("/data/one\u{7f}two", Some(r#""/data/one\u{7f}two""#)),
            ("/data/one\u{2028}two", Some(r#""/data/one\u{2028}two""#)),
            ("/data/one\u{202e}two", Some(r#""/data/one\u{202e}two""#)),
        ];
        let read = names.map(|(name, _)| (sayable(Path::new(name)), said(Path::new(name))));
        let meant =
            names.map(|(name, quoted)| (quoted.is_none(), quoted.unwrap_or(name).to_owned()));
        assert_eq!(
            (read, sayable(odd), said(odd)),
            (meant, false, "\"/data/caf\u{fffd}\"".to_owned()),
            "a name of quotes, a backslash, an accent set on its letter or letters \
             of another script about a plain space wasn't said as it is; or one \
             holding a wide space, a space that doesn't break, a joiner, a line \
             break, a quote beside a line break, a delete, a line separator or a \
             mark that turns the text about was; or one that isn't UTF-8 was"
        );
    }
}
