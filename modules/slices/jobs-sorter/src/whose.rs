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

/// The variable pi sets to its session's id in what it runs.
const SESSION_ENV: &[u8] = b"PI_SESSION_ID=";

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
/// the session and quest its environment names.
pub fn said(scope: &Scope, parent: &Parent, session: Option<&str>, quest: Option<&str>) -> String {
    let started = match (parent.comm, parent.cgroup) {
        (Some(comm), Some(cgroup)) => {
            format!("{} ({}) in {cgroup}", comm.escape_debug(), parent.pid)
        }
        (Some(comm), None) => format!("{} ({})", comm.escape_debug(), parent.pid),
        (None, _) => format!("{}, since gone", parent.pid),
    };
    let named =
        |value: Option<&str>| value.map_or("none".into(), |value| value.escape_debug().to_string());
    format!(
        "Gave {} ({}) {} in {}, from {}, started by {started}, session {}, quest {}.",
        scope.comm.escape_debug(),
        scope.root,
        scope.name,
        scope.into,
        scope.unit,
        named(session),
        named(quest),
    )
}

#[cfg(test)]
mod tests {
    use super::{Parent, Scope, said, session_in};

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
        let environ = b"HOME=/h\0PI_SESSION_ID=01a1f737\0PI_QUEST=QEST-1\0";
        assert_eq!(session_in(environ), Some("01a1f737"));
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
            said(&made, &parent, Some("01a1f737"), Some("QEST-1")),
            "Gave nix-store (1107948) work-1107948-42.scope in jobs-work-qest1.slice, from \
             jobs.service, started by pi (1104223) in /agents.slice/mycelium-pi-3638098c.scope, \
             session 01a1f737, quest QEST-1."
        );
    }

    #[test]
    fn a_parent_gone_or_outside_and_no_session_are_said_as_such() {
        let made = scope("sh", 10, "work-10-1.scope", "jobs-work.slice");
        let gone = Parent {
            pid: 9,
            comm: None,
            cgroup: None,
        };
        assert_eq!(
            said(&made, &gone, None, None),
            "Gave sh (10) work-10-1.scope in jobs-work.slice, from jobs.service, started by 9, \
             since gone, session none, quest none."
        );
        let outside = Parent {
            pid: 1,
            comm: Some("systemd"),
            cgroup: None,
        };
        assert_eq!(
            said(&made, &outside, None, None),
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
            said(&made, &parent, Some("s\ns"), None),
            "Gave a\\nb (3) work-3-1.scope in j.slice, from jobs.service, started by p\\ni (2), \
             session s\\ns, quest none."
        );
    }
}
