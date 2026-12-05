//! Whose work a scope the sorter splits off holds, said once in the journal
//! as the scope is made: the program and cgroup of the parent it was
//! started from, as the kernel has them, and the session and quest its
//! tree's environment claims.
//!
//! A work scope is named for its process alone and goes with it, so on 4
//! December, as a switch's load read 77 with 41 nix clients running, the
//! record named their programs and pids but no session to ask. The
//! parent's whole command line is left out rather than said, since one may
//! carry a token and the journal is kept for weeks; its program and its
//! cgroup, a session's own scope or service, name the session as well.
//!
//! Every name the line carries comes from the work itself, so none can
//! forge its fields: programs and cgroups are quoted, which escapes any
//! quote or control character inside them, and the ids are said only when
//! they are ids. The ids are the tree's own claim, worded as its
//! environment's, apart from what the kernel says of its parent.

/// The variables pi sets to its session's id and its quest in what it runs.
const SESSION_ENV: &[u8] = b"PI_SESSION_ID=";
const QUEST_ENV: &[u8] = b"PI_QUEST=";

/// The longest session or quest id said as it is. Both are short ids of
/// letters, digits, dashes and underscores; anything longer or stranger,
/// or not UTF-8, is said as unsayable, so no command's environment can
/// write a long line, split it at the journal's line limit or forge the
/// line's own fields.
const ID_MOST: usize = 64;

/// The most of a cgroup said, in bytes, for the same reason. The end is
/// kept, since the leaf is what names a session's scope or service.
const CGROUP_MOST: usize = 256;

/// The value `environ`, a process's environment as the kernel keeps it,
/// gives the variable `key` (its name and `=`), or none when it gives it
/// none or an empty one.
fn value_of<'a>(environ: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    environ
        .split(|byte| *byte == 0)
        .find_map(|pair| pair.strip_prefix(key))
        .filter(|value| !value.is_empty())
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
/// made: each of its program's name and its cgroup, or none where it
/// couldn't be read.
pub struct Parent<'a> {
    pub pid: u32,
    pub comm: Option<&'a str>,
    /// Below the account's manager when it runs there.
    pub cgroup: Option<&'a str>,
}

/// The journal's line for `scope`, its tree started from `parent`, with
/// the session and quest its environment, `environ`, claims. An empty
/// environment is said as unread with one that couldn't be read, since
/// the kernel gives one that has ended but isn't yet reaped as empty.
pub fn said(scope: &Scope, parent: &Parent, environ: Option<&[u8]>) -> String {
    let name = match parent.comm {
        Some(comm) => format!("{comm:?} ({})", parent.pid),
        None => parent.pid.to_string(),
    };
    let place = match (parent.cgroup, parent.comm) {
        (Some(cgroup), _) => format!(" in {:?}", shortened(cgroup)),
        (None, None) => ", since gone".to_owned(),
        (None, Some(_)) => String::new(),
    };
    let claims = match environ.filter(|environ| !environ.is_empty()) {
        Some(environ) => format!(
            "names session {}, quest {}",
            id(value_of(environ, SESSION_ENV)),
            id(value_of(environ, QUEST_ENV))
        ),
        None => "was unread".to_owned(),
    };
    format!(
        "Gave {:?} ({}) {} in {}, from {}, started by {name}{place}; its environment {claims}.",
        scope.comm, scope.root, scope.name, scope.into, scope.unit,
    )
}

/// A session or quest id as the line says it.
fn id(value: Option<&[u8]>) -> &str {
    match value {
        None => "none",
        Some(value)
            if value.len() <= ID_MOST
                && value
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(byte)) =>
        {
            // Only ASCII passes, which is UTF-8 as it stands.
            std::str::from_utf8(value).unwrap_or("unsayable")
        }
        Some(_) => "unsayable",
    }
}

/// `cgroup` as said: whole when it fits `CGROUP_MOST` bytes, else its last
/// bytes that do, on a character's edge, after a "..." saying it was cut.
fn shortened(cgroup: &str) -> String {
    if cgroup.len() <= CGROUP_MOST {
        return cgroup.to_owned();
    }
    let mut start = cgroup.len() - CGROUP_MOST;
    while !cgroup.is_char_boundary(start) {
        start += 1;
    }
    format!("...{}", &cgroup[start..])
}

#[cfg(test)]
mod tests {
    use super::{Parent, QUEST_ENV, SESSION_ENV, Scope, said, value_of};

    const NAMED: &[u8] = b"HOME=/h\0PI_SESSION_ID=01a1f737\0PI_QUEST=QEST-1\0";

    const GONE: Parent = Parent {
        pid: 9,
        comm: None,
        cgroup: None,
    };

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
    fn a_variable_is_read_only_from_a_pair_it_starts() {
        assert_eq!(value_of(NAMED, SESSION_ENV), Some(b"01a1f737".as_slice()));
        assert_eq!(value_of(NAMED, QUEST_ENV), Some(b"QEST-1".as_slice()));
        assert_eq!(value_of(b"PI_SESSION_ID=\0HOME=/h\0", SESSION_ENV), None);
        assert_eq!(value_of(b"OLD_PI_SESSION_ID=x\0", SESSION_ENV), None);
        assert_eq!(value_of(b"HOME=PI_SESSION_ID=x\0", SESSION_ENV), None);
        assert_eq!(value_of(b"", SESSION_ENV), None);
    }

    #[test]
    fn the_line_names_the_parent_its_cgroup_and_what_the_environment_claims() {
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
            "Gave \"nix-store\" (1107948) work-1107948-42.scope in jobs-work-qest1.slice, from \
             jobs.service, started by \"pi\" (1104223) in \
             \"/agents.slice/mycelium-pi-3638098c.scope\"; its environment names session \
             01a1f737, quest QEST-1."
        );
    }

    #[test]
    fn a_parent_gone_outside_or_unnamed_is_said_by_what_was_read() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let named = Some(b"HOME=/h\0".as_slice());
        assert_eq!(
            said(&made, &GONE, named),
            "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by 9, since \
             gone; its environment names session none, quest none."
        );
        let outside = Parent {
            pid: 1,
            comm: Some("systemd"),
            cgroup: None,
        };
        assert_eq!(
            said(&made, &outside, named),
            "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by \
             \"systemd\" (1); its environment names session none, quest none."
        );
        let unnamed = Parent {
            pid: 2,
            comm: None,
            cgroup: Some("/agents.slice/a.scope"),
        };
        assert_eq!(
            said(&made, &unnamed, named),
            "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by 2 in \
             \"/agents.slice/a.scope\"; its environment names session none, quest none."
        );
    }

    #[test]
    fn a_name_cannot_forge_a_field_or_break_the_line() {
        let made = scope(
            "a\"; its environment names session x",
            3,
            "work-3-1.scope",
            "j.slice",
        );
        let parent = Parent {
            pid: 2,
            comm: Some("p\ni"),
            cgroup: Some("/x\", session y"),
        };
        assert_eq!(
            said(&made, &parent, Some(b"HOME=/h\0".as_slice())),
            "Gave \"a\\\"; its environment names session x\" (3) work-3-1.scope in j.slice, from \
             jobs.service, started by \"p\\ni\" (2) in \"/x\\\", session y\"; its environment \
             names session none, quest none."
        );
    }

    #[test]
    fn an_environment_unread_or_empty_is_said_apart_from_one_naming_none() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let unread = "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by \
                      9, since gone; its environment was unread.";
        assert_eq!(said(&made, &GONE, None), unread);
        assert_eq!(said(&made, &GONE, Some(b"".as_slice())), unread);
    }

    #[test]
    fn an_id_too_long_not_utf8_or_holding_more_than_an_id_is_not_said() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let claims = |environ: &[u8]| {
            said(&made, &GONE, Some(environ))
                .split_once("its environment ")
                .map(|(_, claims)| claims.to_owned())
        };
        let long = format!(
            "PI_SESSION_ID={}\0PI_QUEST=Q, session forged\0",
            "a".repeat(65)
        );
        assert_eq!(
            claims(long.as_bytes()).as_deref(),
            Some("names session unsayable, quest unsayable.")
        );
        assert_eq!(
            claims(b"PI_SESSION_ID=a\xffb\0PI_QUEST=Q.1\0".as_slice()).as_deref(),
            Some("names session unsayable, quest unsayable.")
        );
        let longest = format!("PI_SESSION_ID={}\0PI_QUEST=QEST_1-a\0", "a".repeat(64));
        assert_eq!(
            claims(longest.as_bytes()),
            Some(format!("names session {}, quest QEST_1-a.", "a".repeat(64)))
        );
    }

    #[test]
    fn a_long_cgroup_keeps_its_leaf_and_says_it_was_cut() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let cgroup = format!("/{}/mycelium-pi-1.scope", "é".repeat(200));
        let parent = Parent {
            pid: 9,
            comm: Some("pi"),
            cgroup: Some(&cgroup),
        };
        let line = said(&made, &parent, None);
        let shown = line
            .split_once(" in \"")
            .and_then(|(_, rest)| rest.split_once("\"; its"))
            .map(|(cgroup, _)| cgroup);
        // The leaf and the slash before it take 20 bytes, leaving 236 for
        // the é, two bytes each, so 118 of them fit.
        assert_eq!(
            shown,
            Some(format!("...{}/mycelium-pi-1.scope", "é".repeat(118)).as_str())
        );
    }
}
