//! Whose work a scope the sorter splits off holds, said once in the journal
//! as the scope is made: the program and cgroup of the parent it was
//! started from, as the kernel reports them, and the session and quest its
//! tree's environment claims.
//!
//! A work scope is named for its process alone and goes with it, so on 4
//! December, as a switch's load read 77 with 41 nix clients running, the
//! record named their programs and pids but no session to ask. The
//! parent's whole command line is left out rather than said, since one may
//! carry a token and the journal is kept for weeks; its program and its
//! cgroup, a session's own scope or service, name the session as well.
//!
//! Every name the line carries comes from the work itself, and a parent
//! can set its own program's name, so none is taken on trust. Programs
//! and cgroups are quoted with everything but printable ASCII escaped, so
//! no quote, control character or lookalike inside one can forge a field
//! or split the line, even to the eye. The ids are said only when they
//! are ids, and their absence in words no id can be, worded as the
//! environment's claim, apart from what the kernel reports of the parent.

/// The variables pi sets to its session's id and its quest in what it runs.
const SESSION_ENV: &[u8] = b"PI_SESSION_ID=";
const QUEST_ENV: &[u8] = b"PI_QUEST=";

/// The longest session or quest id said as it is. Both are short ids of
/// letters, digits, dashes and underscores; anything longer or stranger,
/// or not UTF-8, is said in words with a space, which no id holds, so no
/// command's environment can write a long line, split it at the journal's
/// line limit, forge the line's own fields or pass for having none.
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

/// A program's name as `/proc/<pid>/comm` gives it, which the kernel keeps
/// as bytes: any that aren't UTF-8 are replaced, since the process is
/// there whatever its name, and the line ending the kernel adds is dropped.
pub fn program(comm: &[u8]) -> String {
    let comm = comm.strip_suffix(b"\n").unwrap_or(comm);
    String::from_utf8_lossy(comm).into_owned()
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
    /// Below the account's manager, and none outside it.
    pub cgroup: Option<&'a str>,
}

/// The journal's line for `scope`, its tree started from `parent`, with
/// the session and quest its environment, `environ`, claims, or none when
/// it couldn't be read. An empty environment is said apart: the kernel
/// gives one for a process that has ended but isn't yet reaped, and a
/// tree can be started with none.
pub fn said(scope: &Scope, parent: &Parent, environ: Option<&[u8]>) -> String {
    let name = match parent.comm {
        Some(comm) => format!("{} ({})", quoted(comm), parent.pid),
        None => parent.pid.to_string(),
    };
    let place = match (parent.cgroup, parent.comm) {
        (Some(cgroup), _) => format!(" in {}", quoted(&shortened(cgroup))),
        (None, None) => ", since gone".to_owned(),
        (None, Some(_)) => ", outside the account or its cgroup unread".to_owned(),
    };
    let claims = match environ {
        None => "was unread".to_owned(),
        Some([]) => "was empty".to_owned(),
        Some(environ) => format!(
            "names {}, {}",
            claim("session", value_of(environ, SESSION_ENV)),
            claim("quest", value_of(environ, QUEST_ENV))
        ),
    };
    format!(
        "Gave {} ({}) {} in {}, from {}, started by {name}{place}; its environment {claims}.",
        quoted(scope.comm),
        scope.root,
        scope.name,
        scope.into,
        scope.unit,
    )
}

/// `name` in quotes, with everything but printable ASCII escaped.
pub(crate) fn quoted(name: &str) -> String {
    format!("\"{}\"", name.escape_default())
}

/// What the environment claims of one id, `kind` naming which.
fn claim(kind: &str, value: Option<&[u8]>) -> String {
    match value {
        None => format!("no {kind}"),
        Some(value)
            if value.len() <= ID_MOST
                && value
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(byte)) =>
        {
            // Only ASCII passes, which is UTF-8 as it stands.
            format!("{kind} {}", String::from_utf8_lossy(value))
        }
        Some(_) => format!("a {kind} too long or strange to say"),
    }
}

/// `cgroup` as said: whole when it fits `CGROUP_MOST` bytes, else its last
/// bytes that do, on a character's edge, after a "..." saying it was cut.
pub fn shortened(cgroup: &str) -> String {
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
    use super::{
        CGROUP_MOST, Parent, QUEST_ENV, SESSION_ENV, Scope, program, said, shortened, value_of,
    };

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
    fn a_programs_name_not_utf8_is_kept_with_its_stray_bytes_replaced() {
        assert_eq!(program(b"nix-store\n"), "nix-store");
        assert_eq!(program(b"a\xffb\n"), "a\u{fffd}b");
        assert_eq!(program(b"sh \n"), "sh ");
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
             gone; its environment names no session, no quest."
        );
        let outside = Parent {
            pid: 1,
            comm: Some("systemd"),
            cgroup: None,
        };
        assert_eq!(
            said(&made, &outside, named),
            "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by \
             \"systemd\" (1), outside the account or its cgroup unread; its environment names \
             no session, no quest."
        );
        let unnamed = Parent {
            pid: 2,
            comm: None,
            cgroup: Some("/agents.slice/a.scope"),
        };
        assert_eq!(
            said(&made, &unnamed, named),
            "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by 2 in \
             \"/agents.slice/a.scope\"; its environment names no session, no quest."
        );
    }

    #[test]
    fn a_name_cannot_forge_a_field_or_break_the_line() {
        // Each name carries a quote, a lookalike, a backslash and a
        // control character, so none can go back to a weaker escape.
        let made = scope(
            "a\"; its environment names session x\\\u{201c}\t",
            3,
            "work-3-1.scope",
            "j.slice",
        );
        let parent = Parent {
            pid: 2,
            comm: Some("p\\\ni\u{201d}\""),
            cgroup: Some("/x\u{7}\\\", session y\u{201d}"),
        };
        assert_eq!(
            said(&made, &parent, Some(b"HOME=/h\0".as_slice())),
            "Gave \"a\\\"; its environment names session x\\\\\\u{201c}\\t\" (3) work-3-1.scope \
             in j.slice, from jobs.service, started by \"p\\\\\\ni\\u{201d}\\\"\" (2) in \
             \"/x\\u{7}\\\\\\\", session y\\u{201d}\"; its environment names no session, no quest."
        );
    }

    #[test]
    fn a_long_cgroup_is_cut_before_it_is_escaped() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let cgroup = format!("/{}/mycelium-pi-12.scope", "\u{e9}".repeat(200));
        let parent = Parent {
            pid: 9,
            comm: Some("pi"),
            cgroup: Some(&cgroup),
        };
        assert_eq!(
            said(&made, &parent, None),
            format!(
                "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by \"pi\" \
                 (9) in \"...{}/mycelium-pi-12.scope\"; its environment was unread.",
                "\\u{e9}".repeat(117)
            )
        );
    }

    #[test]
    fn an_environment_unread_or_empty_is_said_as_such() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let gone = "Gave \"sh\" (10) work-10-1.scope in j.slice, from jobs.service, started by 9, \
                    since gone; its environment";
        assert_eq!(said(&made, &GONE, None), format!("{gone} was unread."));
        assert_eq!(
            said(&made, &GONE, Some(b"".as_slice())),
            format!("{gone} was empty.")
        );
    }

    #[test]
    fn an_id_too_long_strange_or_naming_itself_none_cannot_pass_for_another() {
        let made = scope("sh", 10, "work-10-1.scope", "j.slice");
        let claims = |environ: &[u8]| {
            said(&made, &GONE, Some(environ))
                .split_once("its environment ")
                .map(|(_, claims)| claims.to_owned())
        };
        let strange = "names a session too long or strange to say, a quest too long or strange \
                       to say.";
        let long = format!(
            "PI_SESSION_ID={}\0PI_QUEST=Q, session forged\0",
            "a".repeat(65)
        );
        assert_eq!(claims(long.as_bytes()).as_deref(), Some(strange));
        assert_eq!(
            claims(b"PI_SESSION_ID=a\xffb\0PI_QUEST=Q.1\0".as_slice()).as_deref(),
            Some(strange)
        );
        let longest = format!("PI_SESSION_ID={}\0PI_QUEST=QEST_1-a\0", "a".repeat(64));
        assert_eq!(
            claims(longest.as_bytes()),
            Some(format!("names session {}, quest QEST_1-a.", "a".repeat(64)))
        );
        // An id of the word none is said as that id, never as no id.
        assert_eq!(
            claims(b"PI_SESSION_ID=none\0".as_slice()).as_deref(),
            Some("names session none, no quest.")
        );
    }

    #[test]
    fn a_cgroup_at_the_most_is_kept_whole_and_one_byte_over_is_cut() {
        let most = format!("/{}", "a".repeat(CGROUP_MOST - 1));
        assert_eq!(shortened(&most), most);
        let over = format!("/{}", "a".repeat(CGROUP_MOST));
        assert_eq!(shortened(&over), format!("...{}", "a".repeat(CGROUP_MOST)));
    }

    #[test]
    fn a_long_cgroup_cut_inside_a_character_keeps_its_leaf_from_the_next_one() {
        // The slash, 200 é of two bytes each and the leaf's 21 bytes come to
        // 422, so the cut falls at byte 166, inside an é, and moves on to 167:
        // 117 é and the leaf are kept.
        let cgroup = format!("/{}/mycelium-pi-12.scope", "é".repeat(200));
        assert!(
            !cgroup.is_char_boundary(cgroup.len() - CGROUP_MOST),
            "the case must cut inside a character to test the move past it"
        );
        assert_eq!(
            shortened(&cgroup),
            format!("...{}/mycelium-pi-12.scope", "é".repeat(117))
        );
    }
}
