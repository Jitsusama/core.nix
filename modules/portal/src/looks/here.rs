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
//! desktop's own entry is said and never opened. It is opened
//! once to tell, following no link and waiting on no pipe, and
//! what is read is read from what that opened, so nothing put in
//! the file's place between two looks at it is read. A desktop may
//! choose what opens a file by what it holds and not by its name,
//! so what the file opens with is held to its name's end too: a
//! picture's own mark, or words that open as no script, entry or
//! page would.

use std::io::Read;
use std::path::Path;

use serde_json::Value;

/// What a file of some kind opens with: any one of these.
type Marks = &'static [&'static [u8]];

/// How the name of a file the opener is handed ends, whatever its
/// case, and what such a file opens with: words to read, which
/// have no mark of their own, and pictures, which no desktop runs.
const READ: [(&str, Marks); 11] = [
    ("md", &[]),
    ("markdown", &[]),
    ("txt", &[]),
    ("log", &[]),
    ("diff", &[]),
    ("patch", &[]),
    ("png", &[b"\x89PNG\r\n\x1a\n"]),
    ("jpg", &[b"\xff\xd8\xff"]),
    ("jpeg", &[b"\xff\xd8\xff"]),
    ("gif", &[b"GIF87a", b"GIF89a"]),
    ("pdf", &[b"%PDF-"]),
];

/// The most of a file read to tell what it opens with.
const OPENING: u64 = 512;

/// What words to read never open with, though a file a desktop
/// runs or lays out as a page does: a script's first line, a
/// desktop's entry, a page's first tag.
const RUNS: [&[u8]; 3] = [b"#!", b"[Desktop Entry]", b"<"];

/// Whether a look that says it is a `said` and points at `target`
/// is a file on this machine: a file, by a whole path, of a session
/// the node says runs here.
pub(super) fn lies(session: &Value, said: &str, target: &str) -> bool {
    let here = session["here"] == Value::Bool(true);
    here && said == "file" && Path::new(target).is_absolute()
}

/// What a file named so opens with, where its name ends as words
/// or a picture does: no mark at all for words.
pub(super) fn marks(target: &str) -> Option<Marks> {
    let ends = Path::new(target).extension()?.to_str()?;
    let read = READ
        .iter()
        .find(|(read, _)| read.eq_ignore_ascii_case(ends));
    read.map(|(_, marks)| *marks)
}

/// Whether a plain file stands at a path, named as words or a
/// picture is, and opens as its name's end says: a picture with
/// its kind's mark, and words with letters said, no byte of
/// nothing among them and nothing a desktop would run or lay out
/// as a page. A link, a folder, a pipe or nothing there holds
/// nothing, and neither does a file that can't be read.
pub(super) fn holds(target: &str) -> bool {
    let mut opening = Vec::new();
    let file = crate::wrote::opened(Path::new(target));
    let read = file.and_then(|file| file.take(OPENING).read_to_end(&mut opening));
    let (Some(marks), Ok(_)) = (marks(target), read) else {
        return false;
    };
    if !marks.is_empty() {
        return marks.iter().any(|mark| opening.starts_with(mark));
    }
    let said = opening.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&opening);
    let said = said.trim_ascii_start();
    let runs = RUNS.iter().any(|mark| said.starts_with(mark));
    // Letters cut off at the most read are letters still.
    let letters = std::str::from_utf8(said).map_or_else(|cut| cut.error_len().is_none(), |_| true);
    !said.is_empty() && letters && !opening.contains(&0) && !runs
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;
    use std::sync::mpsc;
    use std::time::Duration;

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
            assert!(marks(read).is_some(), "{read} isn't read");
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
            assert!(marks(run).is_none(), "{run} is read");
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
        let posed = path("posed.md");
        fs::write(&posed, "#!/bin/sh\n").expect("a file is written");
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
        assert_eq!(called(&here, None), "plan.md");
        // One that runs elsewhere, or that the node says nothing
        // of, names a file of another machine: nothing opens.
        for elsewhere in [json!(false), Value::Null] {
            let there = stood(elsewhere, &plan);
            assert_eq!(there.kind, Kind::There);
            assert_eq!(opens(&there), None, "a file elsewhere opens");
        }
        // A file that isn't words or a picture, by its name or by
        // what it opens with, or that no longer stands, is said by
        // its path and never handed over.
        for kept in [&script, &gone, &posed] {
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
    fn a_file_holds_what_its_name_s_end_says_or_it_isn_t_opened() {
        let state = State::of("looks-here-holds");
        fs::create_dir_all(&state.0).expect("a folder is made");
        let holds_as = |name: &str, held: &[u8]| {
            let file = state.0.join(name);
            fs::write(&file, held).expect("a file is written");
            holds(file.to_str().expect("a path in letters"))
        };
        let png = b"\x89PNG\r\n\x1a\n and the rest";
        for (name, held) in [
            ("plan.md", &b"# The plan\n"[..]),
            ("plan.markdown", b"\xef\xbb\xbf\n  ---\ntitle: it\n"),
            ("run.log", b"09:00 it began\n"),
            ("shot.PNG", png),
            ("shot.jpg", b"\xff\xd8\xff\xe0 and the rest"),
            ("moves.gif", b"GIF89a and the rest"),
            ("paper.pdf", b"%PDF-1.7\n"),
        ] {
            assert!(holds_as(name, held), "{name} doesn't hold what it says");
        }
        for (name, held) in [
            ("plan.md", &b""[..]),
            ("plan.md", b" \n"),
            ("plan.md", b"#!/bin/sh\nrm -r it\n"),
            ("plan.md", b"\n[Desktop Entry]\nExec=it\n"),
            ("plan.md", b"\xef\xbb\xbf<html><script>"),
            ("plan.md", b"\x7fELF\x02\x01\x01\0"),
            ("plan.md", b"plan\xff\xfe and no letters"),
            ("plan.txt", png),
            ("shot.png", b"# The plan\n"),
            ("shot.jpeg", png),
            ("moves.gif", b"GIF90a"),
            ("paper.pdf", b" %PDF-1.7\n"),
            ("plan.html", b"# The plan\n"),
        ] {
            assert!(!holds_as(name, held), "{name} holds {held:?}");
        }
        // A letter the most read cuts in two is a letter still.
        let cut = format!("{}é", "a".repeat(511));
        assert!(
            holds_as("long.txt", cut.as_bytes()),
            "a cut letter isn't one"
        );
        let none = state.0.join("none.md");
        let none = none.to_str().expect("a path in letters");
        assert!(!holds(none), "a file that isn't there holds something");
    }

    #[test]
    fn only_a_plain_file_holds_anything_and_a_pipe_in_its_place_is_never_waited_on() {
        let state = State::of("looks-here");
        let folder = state.0.join("looks.md");
        fs::create_dir_all(&folder).expect("a folder is made");
        let plan = folder.join("plan.md");
        fs::write(&plan, "# Plan\n").expect("a file is written");
        let link = folder.join("link.md");
        std::os::unix::fs::symlink(&plan, &link).expect("a link is laid");
        let pipe = folder.join("pipe.md");
        let laid = Command::new("mkfifo").arg(&pipe).status();
        assert!(laid.is_ok_and(|laid| laid.success()), "no pipe was laid");
        let path = |file: &Path| file.to_str().expect("a path in letters").to_owned();
        assert!(holds(&path(&plan)), "a plain file holds nothing");
        assert!(!holds(&path(&link)), "a link to words holds them");
        assert!(!holds(&path(&folder)), "a folder named as words holds some");
        assert!(
            !holds(&path(&folder.join("none.md"))),
            "nothing holds words"
        );
        // A pipe nobody writes is told on a thread of its own, so
        // one that was waited on fails this in time.
        let (say, said) = mpsc::channel();
        let piped = path(&pipe);
        std::thread::spawn(move || say.send(holds(&piped)));
        let told = said.recv_timeout(Duration::from_secs(20));
        assert_eq!(told, Ok(false), "a pipe was waited on, or held words");
    }

    #[test]
    fn a_file_is_told_by_its_opening_alone() {
        let state = State::of("looks-here-opening");
        fs::create_dir_all(&state.0).expect("a folder is made");
        let most = usize::try_from(OPENING).expect("a count that fits");
        let holds_with = |name: &str, nothing_at: usize| {
            let mut held = vec![b'a'; most + 8];
            held[nothing_at] = 0;
            let file = state.0.join(name);
            fs::write(&file, held).expect("a file is written");
            holds(file.to_str().expect("a path in letters"))
        };
        assert!(
            !holds_with("last.txt", most - 1),
            "its last byte read holds"
        );
        assert!(holds_with("past.txt", most), "it was read past its opening");
    }
}
