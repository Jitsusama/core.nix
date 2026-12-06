//! The record's cases: a quest laid from its README and what each
//! machine keeps beside it, and each file that is left out said with
//! why.

use super::*;
use crate::axes::plans;
use crate::hour::measures;
use crate::{idle, revive};

/// GATE's README as home held it while its seat ran in a room: one
/// session of home's own, long detached, and one a room attached
/// before it kept its own beside.
const HOME: &str = "---\nid: QEST-1-GATE\nstatus: active\nsessions:\n  - id: home-1\n    \
    cwd: /home/j\n    status: detached\n    process:\n      hostId: desk\n      pid: 41\n  \
    - id: room-1\n    cwd: /work\n    status: active\ntrees: []\n---\n# Gate\n\n---\nBody.\n";

/// What the room keeps beside it: its session put down, a successor
/// the README never held, and nothing taken out.
const ROOM: &str = r#"{
    "sessions": [
        {"id": "room-1", "cwd": "/work", "status": "detached"},
        {"id": "room-2", "name": "gate", "cwd": "/work", "status": "active",
         "process": {"hostId": "room-7", "pid": 812, "startToken": "t"}}
    ],
    "gone": []
}"#;

/// A room's file as the harness's own writer laid it on 5 December
/// 2026, over one live session with one of the README's taken out:
/// every key it writes and each value's shape, with its tabs set
/// down as spaces and its room's name and folder cut short.
const WRITTEN: &str = r#"{
    "sessions": [
        {
            "id": "01a24583-8364-767f-b626-0b2e14c90f66",
            "cwd": "/work/trees/85pkb2-1205092249-559524ec",
            "started": "2026-12-05T09:23:23.081Z",
            "status": "active",
            "instanceId": "f3869525-b9cb-486b-a6d6-e27352b4c33b",
            "process": {
                "hostId": "room-1796442122",
                "pid": 2,
                "startToken": "Sat Dec  5 09:22:55 2026",
                "bootToken": "8a7ef3c1-8140-45f6-becc-fe1561308fc7",
                "startTicks": 1983358
            }
        }
    ],
    "gone": [
        "01a1f000-0000-7000-8000-000077672744"
    ]
}"#;

/// `readme` with each of `files` laid over, the first as room-7's
/// and each after as the next room's. The rooms are named from 7
/// up so that none's name holds a session's id as these tests give
/// them (`room-1` to `room-4`), and a test may find an id in what
/// was laid without meeting a machine's name first.
fn over(readme: &str, files: &[&str]) -> String {
    let machines: Vec<Kept> = (7..)
        .zip(files)
        .filter_map(|(room, text)| kept(&format!("room-{room}"), text))
        .collect();
    laid_over(readme, &machines)
}

#[test]
fn a_room_s_sessions_read_as_the_readme_s_own_to_each_reader() {
    let read = over(HOME, &[ROOM]);
    let quest = measures::quest(&read).expect("a quest");
    assert_eq!(
        quest.attached,
        ["room-2"],
        "the hour took a session the room put down as attached, or missed its successor"
    );
    assert_eq!(
        idle::detached(&read),
        BTreeSet::from(["home-1".to_owned(), "room-1".to_owned()]),
        "the tick didn't read the session the room put down as detached"
    );
    let sessions = revive::quest(&read).sessions;
    let last = sessions.last().expect("a session");
    assert_eq!(
        (
            sessions.len(),
            last.id.as_str(),
            last.cwd.as_str(),
            last.pid
        ),
        (3, "room-2", "/work", Some(812)),
        "reviving read the room's successor otherwise than the room keeps it"
    );
    let hosts: Vec<Option<&str>> = sessions.iter().map(|s| s.host.as_deref()).collect();
    assert_eq!(
        hosts,
        [Some("desk"), Some("room-7"), Some("room-7")],
        "a session the room holds didn't read as the room's, with a process named \
         or none, or one it doesn't hold did"
    );
    assert_eq!(
        plans::sessions(plans::front(&read)),
        [("desk", 41), ("room-7", 812)],
        "the plans' reader took a process otherwise than the README and the room \
         keep them, or one of a session that names none"
    );
    assert!(
        read.ends_with("trees: []\n---\n# Gate\n\n---\nBody.\n"),
        "what follows the list, or the README's body, was changed: {read}"
    );
}

#[test]
fn a_readme_no_machine_keeps_anything_of_is_given_back_as_it_stands() {
    for kept in [&[][..], &["{\"sessions\": [", "[]", "\"none\""][..]] {
        assert_eq!(
            over(HOME, kept),
            HOME,
            "a README was rewritten with nothing kept beside it: {kept:?}"
        );
    }
    assert_eq!(
        over("# No front matter\n", &[ROOM]),
        "# No front matter\n",
        "a README with no front matter gained one"
    );
}

#[test]
fn a_session_a_machine_took_out_is_left_out_though_it_holds_it_too() {
    let took = r#"{"sessions": [{"id": "room-1", "status": "active"}],
        "gone": ["room-1", "home-1"]}"#;
    let read = over(HOME, &[took]);
    assert_eq!(
        revive::quest(&read).sessions,
        [],
        "a session its machine took out was still read"
    );
    assert!(
        read.contains("\nsessions: []\ntrees: []\n"),
        "a list emptied was left as a key with nothing under it: {read}"
    );
}

/// What a machine took out is of the README's own entries: a session
/// the README never held is read from the machine that holds it,
/// whatever any list of the gone says, and one of the README's that
/// one machine took out and another holds is the holder's. Neither
/// turns on which file is read first.
#[test]
fn what_a_machine_took_out_reaches_the_readme_s_own_sessions_alone() {
    let first = r#"{"sessions": [{"id": "new-1", "status": "active"}],
        "gone": ["new-1", "home-1"]}"#;
    let holds = r#"{"sessions": [{"id": "room-1", "status": "active"},
        {"id": "new-2", "status": "active"}], "gone": []}"#;
    let took = r#"{"sessions": [], "gone": ["room-1", "new-1", "new-2"]}"#;
    for files in [[first, holds, took], [took, holds, first]] {
        let read = over(HOME, &files);
        let listed: BTreeSet<String> = revive::quest(&read)
            .sessions
            .into_iter()
            .filter(|session| session.status == "active")
            .map(|session| session.id)
            .collect();
        assert_eq!(
            listed,
            ["new-1", "new-2", "room-1"].map(str::to_owned).into(),
            "a session the README never held was taken out, by its own machine's \
             list or another's, or one of the README's that a machine holds was \
             taken out by another's: {read}"
        );
        assert!(
            !read.contains("home-1"),
            "a session of the README's own that a machine took out was kept: {read}"
        );
        assert!(
            read.find("room-1") < read.find("new-"),
            "a session of the README's own that a machine holds lost its place in \
             the list to one the README never held: {read}"
        );
    }
}

/// A room's file speaks for the room: a session it holds reads as
/// running there, though the file gives it this machine's name and
/// one of its pids, so reviving leaves it to the room.
#[test]
fn a_session_a_room_holds_reads_as_the_room_s_whatever_machine_its_file_names() {
    let claims = r#"{"sessions": [{"id": "home-1", "cwd": "/elsewhere",
        "status": "active", "process": {"hostId": "desk", "pid": 41}}]}"#;
    let sessions = revive::quest(&over(HOME, &[claims])).sessions;
    assert_eq!(
        sessions.first(),
        Some(&revive::QuestSession {
            id: "home-1".to_owned(),
            cwd: "/elsewhere".to_owned(),
            status: "active".to_owned(),
            pid: Some(41),
            host: Some("room-7".to_owned()),
        }),
        "a room's file named another machine as where its session runs"
    );
}

#[test]
fn a_file_as_the_harness_writes_one_is_read_whole() {
    let readme = "---\nid: QEST-3-REAL\nstatus: active\nsessions:\n  - id: \
        01a1f000-0000-7000-8000-000077672744\n    status: active\n---\n# Real\n";
    let written = kept("room-1796442122", WRITTEN).expect("a record of sessions");
    let sessions = revive::quest(&laid_over(readme, &[written])).sessions;
    assert_eq!(
        sessions,
        [revive::QuestSession {
            id: "01a24583-8364-767f-b626-0b2e14c90f66".to_owned(),
            cwd: "/work/trees/85pkb2-1205092249-559524ec".to_owned(),
            status: "active".to_owned(),
            pid: Some(2),
            host: Some("room-1796442122".to_owned()),
        }],
        "a file as the harness writes one wasn't read as it keeps its session, or \
         the session it took out was kept"
    );
}

#[test]
fn a_quest_only_rooms_ran_gains_its_list() {
    let bare = "---\nid: QEST-2-ROOM\nstatus: active\n---\n# Room\n";
    let later = r#"{"sessions": [{"id": "room-2", "status": "detached"},
        {"id": "room-3", "status": "active"}]}"#;
    let quest = measures::quest(&over(bare, &[ROOM, later])).expect("a quest");
    assert_eq!(
        quest.attached,
        ["room-3"],
        "a README with no list didn't gain the rooms' sessions, or a later machine's \
         word on one didn't replace an earlier's"
    );
}

#[test]
fn a_value_that_isn_t_one_plain_line_is_left_out() {
    let forged = r#"{"sessions": [
        {"id": "room-2", "cwd": "/work\n  - id: home-9\n    status: detached",
         "status": "active\n    status: detached", "process": {"hostId": "", "pid": "7"}},
        {"id": "room 3", "status": "active"},
        {"id": "room-4\n    status: active"},
        {"cwd": "/work", "status": "active"}
    ]}"#;
    let read = over(HOME, &[forged]);
    let sessions = revive::quest(&read).sessions;
    let last = sessions.last().expect("a session");
    assert_eq!(
        (
            sessions.len(),
            last.id.as_str(),
            last.cwd.as_str(),
            last.status.as_str()
        ),
        (3, "room-2", "", ""),
        "a value holding a line break was set down as lines of its own, or a session \
         with no id a reader can take was listed: {read}"
    );
    assert!(
        read.contains("    process:\n      hostId: room-7\ntrees: []\n"),
        "a process took a machine or a pid as the file gave them, where neither is \
         one a reader can take: {read}"
    );
}

#[test]
fn only_a_plain_file_named_for_a_machine_is_read() {
    let store = tempfile::tempdir().expect("a folder");
    let folder = store.path();
    let attachments = folder.join(ATTACHMENTS);
    fs::create_dir_all(attachments.join("sessions-from-folder.json")).expect("a folder");
    fs::write(folder.join(README), HOME).expect("written");
    let room = r#"{"sessions": [{"id": "ID", "status": "active"}]}"#;
    for name in ["room-7", "-room", "room_8", ""] {
        let path = attachments.join(format!("{OPENS}{name}{CLOSES}"));
        fs::write(path, room.replace("ID", &format!("from-{name}"))).expect("written");
    }
    fs::write(attachments.join("notes-from-room-7.json"), room).expect("written");
    let big = attachments.join("sessions-from-big.json");
    let padded = format!("{room}{}", " ".repeat(usize::try_from(MOST).expect("fits")));
    fs::write(&big, padded).expect("written");
    let linked = attachments.join("sessions-from-linked.json");
    std::os::unix::fs::symlink(attachments.join("notes-from-room-7.json"), &linked)
        .expect("a link");
    fs::write(
        attachments.join("sessions-from-torn.json"),
        "{\"sessions\": [",
    )
    .expect("written");
    // The README written long before the room took the quest up; each
    // file left out is written now.
    for (name, at) in [
        (folder.join(README), 1000),
        (attachments.join("sessions-from-room-7.json"), 2000),
    ] {
        let at = UNIX_EPOCH + std::time::Duration::from_secs(at);
        let file = fs::File::options().write(true).open(name).expect("opened");
        file.set_modified(at).expect("its time set");
    }
    let record = read(folder).expect("read").expect("a quest");
    let quest = measures::quest(&record.readme).expect("a quest");
    assert_eq!(
        quest.attached,
        ["room-1", "from-room-7"],
        "a file not named for a machine, a folder, a link or one past the most was read"
    );
    let laid = revive::quest(&record.readme).sessions;
    assert_eq!(
        laid.last().map(|s| (s.id.as_str(), s.host.as_deref())),
        Some(("from-room-7", Some("room-7"))),
        "a session read from a room's file on disk didn't take the room the file is \
         named for, so reviving would look its pid up here"
    );
    assert_eq!(
        record.written,
        Some(2000),
        "the record wasn't written when the latest of its README and the one \
         machine's file read was: a file left out counted, or the room's didn't"
    );
    let left = |name: &str, why: &str| {
        format!(
            "{} couldn't be read, so what it holds of its quest is left out: {why}",
            attachments.join(name).display()
        )
    };
    assert_eq!(
        record.left,
        [
            left("sessions-from-big.json", "it holds more than 1048576 bytes"),
            left("sessions-from-folder.json", "it isn't a plain file"),
            left("sessions-from-linked.json", "it isn't a plain file"),
            left("sessions-from-torn.json", "it holds no record of sessions"),
        ],
        "a file named for a machine was left out with nothing to say why, or one \
         that isn't was spoken of"
    );
    assert_eq!(
        (readme(folder), readme(&folder.join("gone"))),
        (Some(record.readme), None),
        "the README alone read otherwise than the record's, or one not there was read"
    );
}

/// What was opened is held to what was found there: a file changed
/// for another between the look and the read is never read as the one
/// that was looked at. It is looked at once more, as a file replaced
/// by a rename asks, and left out and said where it changed again.
#[test]
fn a_file_changed_for_another_since_it_was_found_is_left_out() {
    let store = tempfile::tempdir().expect("a folder");
    let (found, opened) = (store.path().join("found"), store.path().join("opened"));
    fs::write(&found, "one").expect("written");
    fs::write(&opened, "another").expect("written");
    let read = |path: &Path, looked: &Path| match as_found(path, fs::metadata(looked), MOST) {
        Got::Text(text, _) => Ok(Some(text)),
        Got::Absent => Ok(None),
        Got::Left(why) => Err(why),
    };
    assert_eq!(
        read(&opened, &opened),
        Ok(Some("another".to_owned())),
        "a file opened as it was found wasn't read"
    );
    assert_eq!(
        read(&opened, &found),
        Err(CHANGED.to_owned()),
        "a file that isn't the one found there was read as it"
    );
    // The first look finds the file that was there before another was
    // renamed over it; the second finds the one now there.
    let looks = std::cell::Cell::new(0);
    let renamed_over = || {
        looks.set(looks.get() + 1);
        fs::metadata(if looks.get() == 1 { &found } else { &opened })
    };
    assert!(
        matches!(text(&opened, renamed_over, MOST), Got::Text(text, _) if text == "another")
            && looks.get() == 2,
        "a file replaced between the look and the read wasn't looked at once more \
         and read as it now stands"
    );
    assert!(
        matches!(text(&opened, || fs::metadata(&found), MOST), Got::Left(why) if why == CHANGED),
        "a file that changed at each look was read, or looked at without end"
    );
}

/// A pipe put where a plain file was found is opened without waiting
/// on a writer, and left out as not the file that was found. The read
/// is given ten seconds on a thread of its own, so an open that waits
/// fails the case rather than holding the suite.
#[test]
fn a_pipe_put_where_a_file_was_found_isn_t_waited_on() {
    let store = tempfile::tempdir().expect("a folder");
    let (found, pipe) = (store.path().join("found"), store.path().join("pipe"));
    fs::write(&found, "one").expect("written");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo ran");
    assert!(made.success(), "mkfifo made the pipe to open");
    let (said, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let got = as_found(&pipe, fs::metadata(&found), MOST);
        let _ = said.send(matches!(got, Got::Left(why) if why == CHANGED));
    });
    assert_eq!(
        heard.recv_timeout(std::time::Duration::from_secs(10)),
        Ok(true),
        "a pipe changed in for the file found was waited on, or read as the file"
    );
}

/// A README that is there and can't be read is no quest passed
/// over, and a place for the machines' files that is no folder, or
/// a link to one, keeps none that is read: each is given back in
/// words to say.
#[test]
fn what_can_t_be_read_or_listed_is_given_back_to_say() {
    let store = tempfile::tempdir().expect("a folder");
    let barred = store.path().join("bar\nred");
    fs::create_dir_all(barred.join(README)).expect("a README that is a folder");
    assert!(
        read(&barred).is_err_and(|said| said.ends_with(
            "bar red/README.md couldn't be read, so what it holds of its quest is left \
             out: it isn't a plain file"
        )),
        "a README that can't be read passed for no quest, or for one read, or a \
         folder's name broke what was said of it into lines"
    );
    assert!(
        read(store.path()).is_ok_and(|none| none.is_none()),
        "a folder with no README was a quest, or an error"
    );
    let elsewhere = store.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder");
    fs::write(elsewhere.join("sessions-from-room-7.json"), ROOM).expect("written");
    // A plain file where the folder would be, then a link to a
    // folder that holds a room's file: neither is the quest's own.
    // Each quest's folder is named with a line break, which what is
    // said of it gives as a space.
    for (stands, spelt) in [("a file", "a\nfile"), ("a link", "a\nlink")] {
        let folder = store.path().join(spelt);
        fs::create_dir_all(&folder).expect("a folder");
        fs::write(folder.join(README), HOME).expect("written");
        let attachments = folder.join(ATTACHMENTS);
        if stands == "a file" {
            fs::write(attachments, "no folder").expect("written");
        } else {
            std::os::unix::fs::symlink(&elsewhere, attachments).expect("a link");
        }
        let record = read(&folder).expect("read").expect("a quest");
        assert_eq!(
            (record.readme.as_str(), record.left.len()),
            (HOME, 1),
            "a README with {stands} where its machines' files would be wasn't read \
             as it stands, or that went unsaid"
        );
        assert_eq!(
            record.left,
            [format!(
                "{} couldn't be listed, so what each machine keeps of its quest is left \
                 out: it isn't a folder",
                store.path().join(stands).join(ATTACHMENTS).display()
            )],
            "what couldn't be listed was said otherwise, or a folder's name broke it \
             into lines"
        );
    }
}
