//! The folders the portal's line finds what it reads in: the one a
//! variable names, and the runtime folder the node's socket is under,
//! found as mycelium finds it.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

/// The folder a variable names: none where it is set to nothing, which
/// would otherwise put the node's socket under the folder portal was
/// typed in.
#[must_use]
pub fn named(variable: Option<OsString>) -> Option<PathBuf> {
    variable
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

/// The runtime folder, as mycelium finds it (its PROTOCOL.md, The
/// Socket): the one the agents are told, else the login's, else the
/// account's cache folder where `cache` finds one.
pub fn runtime(
    folder: impl Fn(&str) -> Option<PathBuf>,
    cache: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    folder("AGENTS_RUNTIME_DIR")
        .or_else(|| folder("XDG_RUNTIME_DIR"))
        .or_else(cache)
}

/// The account's cache folder as a Mac names it, which is the runtime
/// folder there where no variable names one; none anywhere else, where
/// `getconf` knows no such name.
#[must_use]
pub fn cache_folder(mut getconf: Command) -> Option<PathBuf> {
    // No answer is no folder: the failure then says nothing names one.
    let said = getconf
        .arg("DARWIN_USER_CACHE_DIR")
        .output()
        .ok()
        .filter(|said| said.status.success())?;
    // A folder that isn't text names nothing a socket could be under.
    let folder = String::from_utf8(said.stdout).ok()?;
    Some(folder.trim())
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variable_set_to_nothing_names_no_folder() {
        assert_eq!(named(Some(OsString::new())), None);
        assert_eq!(named(None), None);
        assert_eq!(
            named(Some(OsString::from("/run/user/1000"))),
            Some(PathBuf::from("/run/user/1000"))
        );
    }

    #[test]
    fn the_runtime_folder_is_the_agents_then_the_login_s_then_the_cache_folder() {
        let named = |set: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                let found = set.iter().find(|(named, _)| *named == name);
                found.map(|(_, folder)| PathBuf::from(folder))
            }
        };
        let cache = || Some(PathBuf::from("/cache"));
        let both = [
            ("XDG_RUNTIME_DIR", "/login"),
            ("AGENTS_RUNTIME_DIR", "/agents"),
        ];
        let both: &'static [(&str, &str)] = Box::leak(Box::new(both));
        assert_eq!(runtime(named(both), cache), Some(PathBuf::from("/agents")));
        assert_eq!(
            runtime(named(&both[..1]), cache),
            Some(PathBuf::from("/login"))
        );
        assert_eq!(runtime(named(&[]), cache), Some(PathBuf::from("/cache")));
        assert_eq!(runtime(named(&[]), || None), None);
    }

    #[test]
    fn the_cache_folder_is_what_getconf_says_of_a_mac_s_and_none_where_it_says_none() {
        // A shell stands in for getconf, and answers only to the name
        // it is asked, which it reads as its own.
        let stand_in = |script: &str| {
            let mut shell = Command::new("sh");
            shell.args(["-c", script]);
            shell
        };
        let says = "[ \"$0\" = DARWIN_USER_CACHE_DIR ] && echo /var/folders/xy/C/";
        assert_eq!(
            cache_folder(stand_in(says)),
            Some(PathBuf::from("/var/folders/xy/C/"))
        );
        assert_eq!(
            cache_folder(stand_in("echo unknown name >&2; exit 1")),
            None
        );
        assert_eq!(cache_folder(stand_in("true")), None);
        assert_eq!(cache_folder(Command::new("no-such-program-as-this")), None);
    }
}
