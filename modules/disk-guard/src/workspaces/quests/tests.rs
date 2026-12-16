//! The cases of a folder of quests whose entries won't all list,
//! which no real folder gives on demand, and of a frontmatter's
//! fields, read as the pattern they were once read by read them.

use super::{Quests, among, fields, stood};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A folder's entries: a quest going, an entry that wouldn't list,
/// a quest over, and another that wouldn't.
fn entries(quests: &Path) -> impl Iterator<Item = io::Result<(OsString, PathBuf)>> {
    let quest = |id: &str| Ok((OsString::from(id), quests.join(id)));
    let lost = |why: &str| Err(io::Error::other(why.to_owned()));
    [
        quest("AAAAAA"),
        lost("lost"),
        quest("BBBBBB"),
        lost("later"),
    ]
    .into_iter()
}

// An account that read the entries that did list as every quest there
// is would say a tree the lost one lists had ended by the others. The
// guard takes the lost one for a quest that says nothing, which may be
// going and list any tree, and goes on ending what a quest over lists.
#[test]
fn an_entry_that_wont_list_ends_the_accounts_read_and_is_a_quest_unread_to_the_guard() {
    let root = tempfile::tempdir().unwrap();
    let readme = |id: &str, status: &str| {
        fs::create_dir_all(root.path().join(id)).unwrap();
        let text = format!("---\nstatus: {status}\n---\n");
        fs::write(root.path().join(id).join("README.md"), text).unwrap();
    };
    readme("AAAAAA", "active");
    readme("BBBBBB", "concluded");
    let why = format!("{}: lost", crate::quoted(root.path()));
    let account = stood(root.path(), among(entries(root.path())));
    assert_eq!(
        account.unlisted.map(|folder| (folder.at, folder.why)),
        Some((root.path().to_owned(), why.clone())),
        "the account holds the folder unlisted by the first, so what did list ends no owner"
    );
    assert_eq!(account.quests.len(), 2, "and is still given what did list");
    let found = Quests::of(root.path(), among(entries(root.path())));
    let read: Vec<(&str, bool)> = found
        .read
        .iter()
        .map(|(id, quest)| (id.as_str(), quest.over))
        .collect();
    let both = [("AAAAAA", false), ("BBBBBB", true)];
    assert_eq!(read, both, "the guard reads the quests that did list");
    let unread: Vec<&str> = found.unread.iter().map(|folder| &*folder.why).collect();
    assert_eq!(unread, [why], "and holds the folder unread by the first");
}

// A frontmatter's fields are read a line at a time, where a pattern
// read them before: run over every quest's README at each look for an
// owner that has ended, the pattern was most of what that reading
// cost. Each line here reads as that pattern read it, which the rows
// hold it to, and with them every string of up to five of the pieces
// a field is made of, so no quest stands otherwise for it.
#[test]
fn a_frontmatters_fields_read_line_by_line_as_the_pattern_they_replaced_read_them() {
    let pattern =
        regex_lite::Regex::new(r"(?m)^(status|updated|priority):[ \t]*(\S+)[ \t]*$").unwrap();
    let by_pattern = |frontmatter: &'static str| -> Vec<(&str, &str)> {
        let fields = pattern.captures_iter(frontmatter).map(|field| {
            let (_, [name, value]) = field.extract();
            (name, value)
        });
        fields.collect()
    };
    let rows: [(&str, &[(&str, &str)]); 17] = [
        ("status: active", &[("status", "active")]),
        ("status:active", &[("status", "active")]),
        ("status:\t active \t", &[("status", "active")]),
        (
            "priority: bench\nupdated: 2026-12-01",
            &[("priority", "bench"), ("updated", "2026-12-01")],
        ),
        (
            "updated: 2026-12-01T10:00:00",
            &[("updated", "2026-12-01T10:00:00")],
        ),
        (
            "status: a\nstatus: b\n",
            &[("status", "a"), ("status", "b")],
        ),
        ("status: caf\u{e9}", &[("status", "caf\u{e9}")]),
        ("status: a\u{a0}b", &[("status", "a\u{a0}b")]),
        ("status:", &[]),
        ("status: \t", &[]),
        ("status: two words", &[]),
        ("status: active\r\npriority: bench\r", &[]),
        ("status: a\u{b}b", &[]),
        (" status: active", &[]),
        ("Status: active\nstatuses: active\ntitle: active", &[]),
        ("trees:\n  - path: /t/status: active", &[]),
        ("", &[]),
    ];
    for (frontmatter, read) in rows {
        assert_eq!(
            (
                fields(frontmatter).collect::<Vec<_>>(),
                by_pattern(frontmatter)
            ),
            (read.to_vec(), read.to_vec()),
            "the fields of {frontmatter:?}, read by the line and then by the pattern"
        );
    }
    let pieces = [
        "status", ":", " ", "\t", "\r", "\u{b}", "\u{c}", "\n", "a", "\u{a0}",
    ];
    let mut made = vec![String::new()];
    for _ in 0..5 {
        let longer = |made: &String| pieces.map(|piece| format!("{made}{piece}"));
        made = made.iter().flat_map(longer).collect();
        for frontmatter in &made {
            let frontmatter: &'static str = frontmatter.clone().leak();
            assert_eq!(
                fields(frontmatter).collect::<Vec<_>>(),
                by_pattern(frontmatter),
                "the fields of {frontmatter:?}, read by the line, against the pattern's"
            );
        }
    }
}
