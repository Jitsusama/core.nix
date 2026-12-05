//! Whose work a scope the sorter splits off holds, said once in the journal
//! as the scope is made: the session and quest its tree's environment
//! names, and the program and cgroup of the parent it was started from.
//!
//! A work scope is named for its process alone and goes with it, so on 4
//! December, as a switch's load read 77 with 41 nix clients running, the
//! record named their programs and pids but no session to ask. The
//! parent's whole command line is left out rather than said, since one may
//! carry a token and the journal is kept for weeks; its program and its
//! cgroup, a session's own scope or service, name the session as well.

use crate::quests;

/// The variable pi sets to its session's id in what it runs.
const SESSION_ENV: &[u8] = b"PI_SESSION_ID=";

/// The longest session or quest id said as it is. Both are short ids of
/// letters, digits and dashes; anything longer or stranger is said as
/// unsayable, so no command's environment can write a long line, split it
/// at the journal's line limit or forge the line's own fields.
const ID_MOST: usize = 64;

/// The longest cgroup said, in bytes, for the same reason.
const CGROUP_MOST: usize = 256;

/// The session `environ` names, a process's environment as the kernel
/// keeps it, or none when it names none.
pub fn session_in(environ: &[u8]) -> Option<&str> {
    environ
        .split(|byte| *byte == 0)
        .find_map(|pair| pair.strip_prefix(SESSION_ENV))
        .and_then(|session| std::str::from_utf8(session).ok())
        .filter(|session| !session.is_empty())
}

/// A scope made for a tree of work.
pub struct Scope<'a> {
    /// The tree's first process: its program's name and pid.
    pub comm: &'a str,
    pub root: u32,
    /// The scope's name, and the slice it was made in.
    pub name: &'a str,
    pub into: &'a str,
    /// The unit whose cgroup the tree was taken from.
    pub unit: &'a str,
}

/// The process a tree was started from, as it stood when its scope was
/// made.
pub struct Parent<'a> {
    pub pid: u32,
    /// Its program's name, or none once it has gone.
    pub comm: Option<&'a str>,
    /// Its cgroup, below the account's manager when it runs there.
    pub cgroup: Option<&'a str>,
}

/// The journal's line for `scope`, its tree started from `parent`, with
/// the session and quest its environment, `environ`, names: none when it
/// names neither, unread when it couldn't be read.
pub fn said(scope: &Scope, parent: &Parent, environ: Option<&[u8]>) -> String {
    let started = match (parent.comm, parent.cgroup) {
        (Some(comm), Some(cgroup)) => format!(
            "{} ({}) in {}",
            comm.escape_debug(),
            parent.pid,
            shortened(cgroup).escape_debug()
        ),
        (Some(comm), None) => format!("{} ({})", comm.escape_debug(), parent.pid),
        (None, _) => format!("{}, since gone", parent.pid),
    };
    let (session, quest) = environ.map_or(("unread", "unread"), |environ| {
        (id(session_in(environ)), id(quests::quest_in(environ)))
    });
    format!(
        "Gave {} ({}) {} in {}, from {}, started by {started}, session {session}, quest {quest}.",
        scope.comm.escape_debug(),
        scope.root,
        scope.name,
        scope.into,
        scope.unit,
    )
}

/// A session or quest id as the line says it.
fn id(value: Option<&str>) -> &str {
    match value {
        None => "none",
        Some(value)
            if value.len() <= ID_MOST
                && value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) =>
        {
            value
        }
        Some(_) => "unsayable",
    }
}

/// `cgroup` cut to at most `CGROUP_MOST` bytes, on a character's edge.
fn shortened(cgroup: &str) -> &str {
    let mut end = cgroup.len().min(CGROUP_MOST);
    while !cgroup.is_char_boundary(end) {
        end -= 1;
    }
    &cgroup[..end]
}

#[cfg(test)]
mod tests {
    use super::{Parent, Scope, said, session_in};

    const NAMED: &[u8] = b"HOME=/h\0PI_SESSION_ID=01a1f737\0PI_QUEST=QEST-1\0";

    fn scope<'a>(comm: &'a str, root: u32, name: &'a str, into: &'a str) -> Scope<'a> {
        Scope {
            comm,
            root,
            name,
            into,
            unit: "jobs.service",
        }
    }

    #[test]
    fn a_session_is_read_from_the_environment_and_only_when_it_names_one() {
        assert_eq!(session_in(NAMED), Some("01a1f737"));
        assert_eq!(session_in(b"PI_SESSION_ID=\0HOME=/h\0"), None);
        assert_eq!(session_in(b"HOME=/h\0"), None);
        assert_eq!(session_in(b""), None);
    }

    #[test]
    fn the_line_names_the_parent_its_cgroup_the_session_and_the_quest() {
        let parent = Parent {
            pid: 1_104_223,
            comm: Some("pi"),
            cgroup: Some("/agents.slice/mycelium-pi-3638098c.scope"),
        };
        let made = scope(
            "nix-store",
            1_107_948,
            "work-1107948-42.scope",
            "jobs-work-qest1.slice",
        );
        assert_eq!(
            said(&made, &parent, Some(NAMED)),
            "Gave nix-store (1107948) work-1107948-42.scope in jobs-work-qest1.slice, from \
             jobs.service, started by pi (1104223) in /agents.slice/mycelium-pi-3638098c.scope, \
             session 01a1f737, quest QEST-1."
        );
    }

    #[test]
    fn a_parent_gone_or_outside_and_an_environment_naming_none_are_said_as_such() {
        let made = scope("sh", 10, "work-10-1.scope", "jobs-work.slice");
        let gone = Parent {
            pid: 9,
            comm: None,
            cgroup: None,
        };
        assert_eq!(
            said(&made, &gone, Some(b"HOME=/h\0".as_slice())),
            "Gave sh (10) work-10-1.scope in jobs-work.slice, from jobs.service, started by 9, \
             since gone, session none, quest none."
        );
        let outside = Parent {
            pid: 1,
            comm: Some("systemd"),
            cgroup: None,
        };
        assert_eq!(
            said(&made, &outside, Some(b"".as_slice())),
            "Gave sh (10) work-10-1.scope in jobs-work.slice, from jobs.service, started by \
             systemd (1), session none, quest none."
        );
    }

    #[test]
    fn a_name_with_a_control_character_is_escaped_rather_than_breaking_the_line() {
        let made = scope("a\nb", 3, "work-3-1.scope", "j.slice");
        let parent = Parent {
            pid: 2,
            comm: Some("p\ni"),
            cgroup: None,
        };
        assert_eq!(
            said(&made, &parent, Some(b"".as_slice())),
            "Gave a\\nb (3) work-3-1.scope in j.slice, from jobs.service, started by p\\ni (2), \
             session none, quest none."
        );
    }

    #[test]
    fn an_environment_that_couldnt_be_read_is_said_apart_from_one_naming_none() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let parent = Parent {
            pid: 9,
            comm: None,
            cgroup: None,
        };
        assert_eq!(
            said(&made, &parent, None),
            "Gave sh (10) work-10-1.scope in j.slice, from jobs.service, started by 9, since \
             gone, session unread, quest unread."
        );
    }

    #[test]
    fn an_id_too_long_or_holding_more_than_an_id_holds_is_not_said() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let parent = Parent {
            pid: 9,
            comm: None,
            cgroup: None,
        };
        let long = format!(
            "PI_SESSION_ID={}\0PI_QUEST=Q, session forged\0",
            "a".repeat(65)
        );
        assert_eq!(
            said(&made, &parent, Some(long.as_bytes())),
            "Gave sh (10) work-10-1.scope in j.slice, from jobs.service, started by 9, since \
             gone, session unsayable, quest unsayable."
        );
        let longest = format!("PI_SESSION_ID={}\0", "a".repeat(64));
        assert_eq!(
            said(&made, &parent, Some(longest.as_bytes()))
                .matches(&"a".repeat(64))
                .count(),
            1,
            "a 64-letter session id is said whole"
        );
    }

    #[test]
    fn a_long_cgroup_is_cut_and_its_control_characters_escaped() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let cgroup = format!("/a\n{}", "é".repeat(200));
        let parent = Parent {
            pid: 9,
            comm: Some("pi"),
            cgroup: Some(&cgroup),
        };
        let line = said(&made, &parent, Some(b"".as_slice()));
        let shown = line
            .split_once(" in /")
            .and_then(|(_, rest)| rest.split_once(", session"))
            .map(|(cgroup, _)| cgroup);
        // Three bytes before the first é, and 126 of its two-byte letters
        // fit in 256 bytes; the 127th would cross the edge.
        assert_eq!(shown, Some(format!("a\\n{}", "é".repeat(126)).as_str()));
    }
}
