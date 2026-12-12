//! The name the program was started by. It is installed under two,
//! `portal` and `ostiole`, the one program (Joel, 2026-12-12, of
//! the second: "Ostiole makes sense."), and he never reads a name
//! he didn't type: its help, a refusal that spells a line to type
//! and the search for what is installed in its place all say the
//! one this run was started by. Started by any other name, as a
//! build run from where it was made is, it is `portal`.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::OnceLock;

/// The names it is installed under, the first the one it has where
/// it was started by neither.
pub const NAMES: [&str; 2] = ["portal", "ostiole"];

/// Which of [`NAMES`] `program` is, as a run's own first word says
/// it: the file's name alone, whatever folder it was found in.
fn named(program: Option<&OsStr>) -> &'static str {
    let file = program.and_then(|program| Path::new(program).file_name());
    let other = file.is_some_and(|file| file == NAMES[1]);
    NAMES[usize::from(other)]
}

#[cfg(test)]
thread_local! {
    /// The name a case has this thread read in the run's place.
    static AS: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// What `does` gives with the program started by `name`, as far as
/// this thread reads: a case's way to what the other name says.
#[cfg(test)]
pub(crate) fn started_by<T>(name: &'static str, does: impl FnOnce() -> T) -> T {
    AS.set(Some(name));
    let did = does();
    AS.set(None);
    did
}

/// The name this run was started by, one of [`NAMES`].
#[must_use]
pub fn called() -> &'static str {
    static CALLED: OnceLock<&str> = OnceLock::new();
    #[cfg(test)]
    if let Some(name) = AS.get() {
        return name;
    }
    CALLED.get_or_init(|| named(std::env::args_os().next().as_deref()))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::{NAMES, called, named, started_by};

    #[test]
    fn it_is_called_by_the_file_it_was_started_as_and_portal_by_any_other() {
        let by = |program: &str| named(Some(OsStr::new(program)));
        assert_eq!(
            NAMES,
            ["portal", "ostiole"],
            "the names it is installed under"
        );
        assert_eq!(by("ostiole"), "ostiole", "its own name alone");
        assert_eq!(
            by("/run/current-system/sw/bin/ostiole"),
            "ostiole",
            "by a path"
        );
        assert_eq!(by("portal"), "portal", "its first name");
        assert_eq!(
            by("/nix/store/0a1b-portal-0.1.0/bin/portal"),
            "portal",
            "by a path"
        );
        // A name that only holds the other, or a folder's, is none.
        for other in [
            "ostiole-record",
            "an-ostiole",
            "/opt/ostiole/bin/sh",
            "Ostiole",
            "",
        ] {
            assert_eq!(by(other), "portal", "{other:?} was taken as the other");
        }
        assert_eq!(named(None), "portal", "a run with no first word");
    }

    #[test]
    fn a_case_reads_the_other_name_on_its_own_thread_and_only_while_it_asks() {
        assert_eq!(called(), "portal", "a build run from where it was made");
        let (within, other) = started_by("ostiole", || {
            let other = std::thread::spawn(called).join().expect("it reads");
            (called(), other)
        });
        assert_eq!(within, "ostiole", "the name the case asked for");
        assert_eq!(other, "portal", "another thread read the case's name");
        assert_eq!(called(), "portal", "the name stood past the case");
    }
}
