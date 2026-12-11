//! A look at a file on the machine the portal runs on. A session
//! that runs here points at its file by a path, and that path names
//! the same file for the portal, so it is opened where Joel is by
//! the desktop's own opener, as the launcher opens one (its
//! `openLook` hands a look's own target to `xdg-open`). A session
//! at home says its looks in its presence alone, and the first
//! three read there were each a file: listed, and opened by nothing (Joel,
//! 2026-12-11: "we really need to make the look list work cleanly
//! across any node that triggers them").
//!
//! Whether the session runs here is the node's word (`here` of its
//! record), never the session's. The path is a word from outside
//! all the same, so only a file of words or a picture is handed to
//! the opener, told by how its name ends, and only one that is a
//! plain file at that path, no link: a script, a program or a
//! desktop's own entry is said and never opened.

use std::fs;
use std::path::Path;

use serde_json::Value;

/// How the name of a file the opener is handed ends, whatever its
/// case: words to read and pictures, which no desktop runs.
const READ: [&str; 12] = [
    "md", "markdown", "txt", "log", "diff", "patch", "png", "jpg", "jpeg", "gif", "webp", "pdf",
];

/// Whether a look that says it is a `said` and points at `target`
/// is a file on this machine: a file, by a whole path, of a session
/// the node says runs here.
pub(super) fn lies(session: &Value, said: &str, target: &str) -> bool {
    let here = session["here"] == Value::Bool(true);
    here && said == "file" && Path::new(target).is_absolute()
}

/// Whether a path names a file of words or a picture, by how its
/// name ends.
pub(super) fn reads(target: &str) -> bool {
    let ends = Path::new(target).extension().and_then(|ends| ends.to_str());
    ends.is_some_and(|ends| READ.iter().any(|read| read.eq_ignore_ascii_case(ends)))
}

/// Whether a plain file stands at a path now: not a link, a folder
/// or nothing.
pub(super) fn stands(target: &str) -> bool {
    fs::symlink_metadata(target).is_ok_and(|found| found.is_file())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::{Kind, Look, among, called, opens, said};
    use super::*;
    use crate::last::State;

    /// The one look of a session, read as at noon on the eighth of
    /// December 2026 with no cell held for it.
    fn pointed_at(session: Value) -> Look {
        among(&[session], 1_796_731_200, |_| None).remove(0)
    }

    #[test]
    fn a_file_lies_here_only_by_a_whole_path_of_a_session_the_node_says_runs_here() {
        let here = json!({"key": "session:s1", "here": true});
        assert!(lies(&here, "file", "/work/plan.md"), "a file here");
        assert!(!lies(&here, "file", "work/plan.md"), "no whole path");
        assert!(!lies(&here, "file", ""), "no path at all");
        assert!(!lies(&here, "page", "/work/plan.md"), "a page");
        assert!(!lies(&here, "terminal", "/work/plan.md"), "a terminal");
        for elsewhere in [
            json!({"key": "session:s1", "here": false}),
            json!({"key": "session:s1"}),
            json!({"key": "session:s1", "here": "true"}),
            json!({"key": "session:s1", "presence": {"here": true}}),
        ] {
            assert!(!lies(&elsewhere, "file", "/work/plan.md"), "{elsewhere}");
        }
    }

    #[test]
    fn only_words_and_pictures_are_read_by_how_a_file_s_name_ends() {
        for read in [
            "/work/plan.md",
            "/work/PLAN.MD",
            "/w/a.b/shot.png",
            "/w/it.pdf",
        ] {
            assert!(reads(read), "{read} isn't read");
        }
        for run in [
            "/work/plan",
            "/work/run.sh",
            "/work/plan.md.sh",
            "/work/portal.desktop",
            "/work/page.html",
            "/work/.md",
            "/work.md/plan",
        ] {
            assert!(!reads(run), "{run} is read");
        }
    }

    #[test]
    fn a_file_of_a_session_here_opens_where_it_stands_and_is_words_or_a_picture() {
        let state = State::of("looks-open-here");
        let folder = state.0.join("work");
        fs::create_dir_all(&folder).expect("a folder is made");
        let path = |name: &str| {
            let file = folder.join(name);
            file.to_str().expect("a path in letters").to_owned()
        };
        let (plan, script, gone) = (path("plan.md"), path("run.sh"), path("gone.md"));
        for written in [&plan, &script] {
            fs::write(written, "# Plan\n").expect("a file is written");
        }
        let at = "2026-12-08T11:00:00Z";
        let stood = |here: Value, target: &str| {
            let look = json!({"id": "L1", "title": "The plan", "kind": "file",
                "target": target, "at": at, "state": "waiting", "asks": true});
            let mut session = json!({"key": "session:s1", "presence": {"looks": [look]}});
            session["here"] = here;
            pointed_at(session)
        };
        // A session the node says runs here names the file itself:
        // it is handed over by its path, and answered nothing.
        let here = stood(json!(true), &plan);
        assert_eq!((here.kind, &here.answer), (Kind::Here, &None));
        assert_eq!(opens(&here), Some(plan.as_str()));
        assert_eq!(here.kind.word(), "file on this machine");
        assert_eq!(called(&here), "plan.md");
        // One that runs elsewhere, or that the node says nothing
        // of, names a file of another machine: nothing opens.
        for elsewhere in [json!(false), Value::Null] {
            let there = stood(elsewhere, &plan);
            assert_eq!(there.kind, Kind::There);
            assert_eq!(opens(&there), None, "a file elsewhere opens");
        }
        // A file that isn't words or a picture, or that no longer
        // stands, is said by its path and never handed over.
        for kept in [&script, &gone] {
            let look = stood(json!(true), kept);
            assert_eq!(look.kind, Kind::Here);
            assert_eq!(opens(&look), None, "{kept} opens");
            assert_eq!(&said(&look), kept);
        }
        // A want of a look says the same of a file it carries no
        // words of, and one whose words it carries stays its words.
        let wanted = |look: Value| {
            let mut session = json!({"key": "session:s1",
                "wants": {"since": at, "ask": {"look": look}}});
            session["here"] = json!(true);
            pointed_at(session).kind
        };
        let bare = json!({"title": "The plan", "kind": "file", "target": plan});
        assert_eq!(wanted(bare), Kind::Here);
        let worded = json!({"title": "The plan", "kind": "file", "target": plan,
            "text": "# Plan\n"});
        assert_eq!(wanted(worded), Kind::File);
        let page = json!({"title": "The plan", "kind": "page", "target": plan});
        assert_eq!(wanted(page), Kind::There);
    }

    #[test]
    fn only_a_plain_file_stands_at_a_path() {
        let state = State::of("looks-here");
        let folder = state.0.join("looks");
        fs::create_dir_all(&folder).expect("a folder is made");
        let plan = folder.join("plan.md");
        fs::write(&plan, "# Plan\n").expect("a file is written");
        let link = folder.join("link.md");
        std::os::unix::fs::symlink(&plan, &link).expect("a link is laid");
        let path = |file: &Path| file.to_str().expect("a path in letters").to_owned();
        assert!(stands(&path(&plan)), "a plain file doesn't stand");
        assert!(!stands(&path(&link)), "a link stands");
        assert!(!stands(&path(&folder)), "a folder stands");
        assert!(!stands(&path(&folder.join("none.md"))), "nothing stands");
    }
}
