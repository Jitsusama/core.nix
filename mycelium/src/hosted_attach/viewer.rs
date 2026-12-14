//! What a viewer that wraps `mycelium attach` says of itself. Such a
//! viewer runs the attach on a terminal of its own and draws some of the
//! session itself, as its status line, and the attach is all the host
//! hears of it. So it names its features in a variable, and the attach
//! says them to the host after the ones it judges of its own terminal.
//! The names are the host's to understand: here they are held to a shape
//! and passed on, and a name grants nothing, saying only what its viewer
//! draws or does. A session held here is joined through its holder, which
//! takes no features of a host's: that join names its viewer's own to the
//! holder instead, where the holder's record says it reads them
//! ([`crate::hold::attach::join_here`]).

use std::ffi::OsStr;
use std::io;

use super::{DIRECT, FEATURES};

/// The variable a viewer that wraps an attach names its features in, a
/// comma between one name and the next. Unset, or set to nothing, it
/// says none.
pub const VARIABLE: &str = "MYCELIUM_VIEWER_FEATURES";

/// The most names a viewer says.
pub const NAMES_MOST: usize = 8;

/// The most bytes one name has.
pub const NAME_LONGEST: usize = 32;

/// What an attach ends on where its viewer's list breaks its shape,
/// whichever way it does: the whole shape, and the variable it is read
/// from, so whoever wrote the viewer mends the list in one reading.
pub const REFUSED: &str = "MYCELIUM_VIEWER_FEATURES is no list of a viewer's features: it takes \
                           8 names at most with a comma between, none said twice, each 1 to \
                           32 ASCII lowercase letters, digits and dashes, and none of edit, \
                           suspend and direct, which attach says for itself";

/// The features a viewer named in `said`, what [`VARIABLE`] holds: its
/// names as given, in the order given, or none where it is unset or
/// empty.
///
/// # Errors
///
/// When the list breaks its shape ([`REFUSED`]): it is refused whole, so
/// no name of a list its viewer got wrong is ever said to a host.
pub fn named(said: Option<&OsStr>) -> io::Result<Vec<String>> {
    let Some(said) = said.filter(|said| !said.is_empty()) else {
        return Ok(Vec::new());
    };
    let refused = || io::Error::new(io::ErrorKind::InvalidInput, REFUSED);
    let list = said.to_str().ok_or_else(refused)?;
    // One name past the most is enough to see a list is too long, so
    // no more of a long one is kept than that.
    let names: Vec<&str> = list.split(',').take(NAMES_MOST + 1).collect();
    // A name said twice would reach a host as two of one feature, left
    // to it to read as one or as an error. A list holds so few names
    // that each is read against those before it.
    let twice = || (1..names.len()).any(|at| names[..at].contains(&names[at]));
    if names.len() > NAMES_MOST || !names.iter().all(|name| shaped(name)) || twice() {
        return Err(refused());
    }
    Ok(names.into_iter().map(str::to_owned).collect())
}

/// Whether `name` is one a viewer may say: 1 to [`NAME_LONGEST`] ASCII
/// lowercase letters, digits and dashes, and none of [`FEATURES`]. Those
/// three attach judges of the terminal it was given, which a viewer
/// can't know better: a list may add to them and never decide them.
fn shaped(name: &str) -> bool {
    (1..=NAME_LONGEST).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !FEATURES.contains(&name)
}

/// What an attach from a terminal that can do `own` says it can do, as
/// the two lists a join asks by: the first as it asks the host, with
/// [`DIRECT`] only where `direct` allows it, and the second as it asks
/// to be passed on, by the host or by a child the host named, which
/// never says [`DIRECT`]. Each ends with the names this process's
/// viewer said of itself ([`VARIABLE`]).
///
/// # Errors
///
/// When what the viewer said breaks its shape, as [`named`] refuses it,
/// before anything is asked of a host.
pub(super) fn features(own: &[&str], direct: bool) -> io::Result<(Vec<String>, Vec<String>)> {
    let said = named(std::env::var_os(VARIABLE).as_deref())?;
    Ok((saying(own, direct, &said), saying(own, false, &said)))
}

/// `own` and then `said`, each in its order, without [`DIRECT`] unless
/// `direct`.
fn saying(own: &[&str], direct: bool, said: &[String]) -> Vec<String> {
    own.iter()
        .filter(|feature| direct || **feature != DIRECT)
        .map(|feature| (*feature).to_owned())
        .chain(said.iter().cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStrExt as _;

    use super::super::{Left, again_once_direct, gone_once_broken, starting};
    use super::*;

    /// The names `list` says, or none where it is refused.
    fn names(list: &str) -> Option<Vec<String>> {
        named(Some(OsStr::new(list))).ok()
    }

    #[test]
    fn a_viewer_that_says_nothing_adds_nothing() {
        assert_eq!(
            named(None).ok(),
            Some(Vec::new()),
            "an unset variable says no feature"
        );
        assert_eq!(
            names(""),
            Some(Vec::new()),
            "nor does one set to nothing, which is no list to refuse"
        );
    }

    #[test]
    fn a_viewers_names_go_as_given_in_the_order_given() {
        assert_eq!(
            names("status"),
            Some(vec!["status".to_owned()]),
            "one name is a list"
        );
        assert_eq!(
            names("wide-2,status,0,-"),
            Some(["wide-2", "status", "0", "-"].map(str::to_owned).to_vec()),
            "letters, digits and dashes, kept in the order they were said, not sorted"
        );
    }

    #[test]
    fn an_empty_name_refuses_the_whole_list() {
        for list in [",", ",status", "status,", "status,,wide"] {
            assert_eq!(
                names(list),
                None,
                "{list:?} holds a name of no letters, and is not read as the names around it"
            );
        }
    }

    #[test]
    fn a_name_of_other_letters_refuses_the_whole_list() {
        for list in [
            "status, wide",
            " status",
            "status,Wide",
            "STATUS",
            "status_line",
            "status.line",
            "status,wid\u{e9}",
            "status\n",
            "status\t",
        ] {
            assert_eq!(
                names(list),
                None,
                "{list:?} holds what is no ASCII lowercase letter, digit or dash"
            );
        }
    }

    #[test]
    fn a_list_that_is_no_utf_8_is_refused_whole() {
        let list = OsStr::from_bytes(b"status,\xff");
        assert!(
            named(Some(list)).is_err(),
            "the name before the byte that is no character's is not passed on alone"
        );
    }

    #[test]
    fn a_ninth_name_refuses_the_whole_list() {
        let eight = "a,b,c,d,e,f,g,h";
        assert_eq!(
            names(eight).map(|names| names.len()),
            Some(NAMES_MOST),
            "eight names are the most a list holds"
        );
        assert_eq!(
            names(&format!("{eight},i")),
            None,
            "a ninth refuses them all, the first eight not passed on without it"
        );
        assert_eq!(names(&"a,".repeat(4096)), None, "as does a list far longer");
    }

    #[test]
    fn a_name_of_33_bytes_refuses_the_whole_list() {
        let longest = "x".repeat(NAME_LONGEST);
        assert_eq!(
            names(&format!("status,{longest}")),
            Some(vec!["status".to_owned(), longest.clone()]),
            "a name of 32 bytes is the longest a list holds"
        );
        assert_eq!(
            names(&format!("status,{longest}x")),
            None,
            "one a byte longer refuses the list, the name before it not passed on alone"
        );
    }

    #[test]
    fn a_name_said_twice_refuses_the_whole_list() {
        for list in ["status,status", "status,wide,status", "a,b,c,d,e,f,g,a"] {
            assert_eq!(
                names(list),
                None,
                "{list:?} says a name twice, and a host is not told one feature as two"
            );
        }
        assert_eq!(
            names("status,status-2,statu").map(|names| names.len()),
            Some(3),
            "names that only open alike are each their own"
        );
        assert!(
            REFUSED.contains("none said twice"),
            "and the refusal says so: {REFUSED}"
        );
    }

    #[test]
    fn what_attach_judges_for_itself_is_never_a_viewers_to_say() {
        for own in FEATURES {
            assert_eq!(
                names(own),
                None,
                "{own} is attach's to judge of its terminal, so a list of it alone is refused"
            );
            assert_eq!(
                names(&format!("status,{own}")),
                None,
                "and so is a list naming {own} among others, none of them passed on"
            );
            assert_eq!(
                names(&format!("{own},status")),
                None,
                "wherever in the list {own} is named"
            );
        }
    }

    #[test]
    fn a_refusal_says_the_shape_and_names_the_variable() {
        let refused = named(Some(OsStr::new("Status"))).expect_err("a list out of shape");
        assert_eq!(
            refused.kind(),
            io::ErrorKind::InvalidInput,
            "what was given is at fault, not a host"
        );
        assert_eq!(
            refused.to_string(),
            REFUSED,
            "one sentence, whichever way the list broke"
        );
        assert!(
            REFUSED.starts_with(VARIABLE),
            "it names the variable the list is read from: {REFUSED}"
        );
        assert!(
            REFUSED.contains(&format!("{NAMES_MOST} names at most")),
            "and the most names a list holds: {REFUSED}"
        );
        assert!(
            REFUSED.contains(&format!("1 to {NAME_LONGEST} ASCII lowercase")),
            "and how long a name is, of which letters: {REFUSED}"
        );
        for own in FEATURES {
            assert!(
                REFUSED.contains(own),
                "and {own}, which a list can't name: {REFUSED}"
            );
        }
    }

    #[test]
    fn a_viewers_names_follow_attachs_own_however_it_joins() {
        let said = ["status".to_owned(), "wide-2".to_owned()];
        assert_eq!(
            saying(&FEATURES, true, &said),
            ["edit", "suspend", "direct", "status", "wide-2"],
            "asking the host first, attach's own three and then the viewer's"
        );
        assert_eq!(
            saying(&FEATURES, false, &said),
            ["edit", "suspend", "status", "wide-2"],
            "asking to be passed on, all but direct, the viewer's still said"
        );
        assert_eq!(
            saying(&[], true, &said),
            ["status", "wide-2"],
            "from no terminal attach judges it can do none, and the viewer's are said alone"
        );
        assert_eq!(
            saying(&FEATURES, true, &[]),
            FEATURES,
            "and a viewer that says none leaves attach's own as they were"
        );
    }

    #[test]
    fn a_refusal_is_no_host_to_wait_for_or_to_join_again() {
        let refused = || named(Some(OsStr::new("direct"))).map(|_| Left::Gone);
        assert!(
            !starting(&refused().expect_err("a list out of shape")),
            "a refusal is no host starting, so no join waits or tries again on it"
        );
        assert!(
            gone_once_broken(refused()).is_err(),
            "nor a host that went, which a window would wait for"
        );
        assert!(
            again_once_direct(true, refused()).is_err(),
            "nor a child that went, which is joined again through its host"
        );
    }
}
