//! The cases of his answers kept past a start of the daemon: what is
//! sealed and read back, what the manager is handed and in what
//! order, and what an ask read from the file is given back.

use std::fs::{self, File};
use std::io::Write;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::tests::{AT, NOON, answered_unheard, asks, served};
use super::super::{FILE, Gave, Heard, Kept};
use super::{SEALS, Store, named, opened, sealed};
use crate::by_page;

/// An empty folder of the case `name`'s own.
fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("agents-owed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the case");
    folder
}

/// A memory file holding `bytes` and bearing only `seals`.
fn part_sealed(bytes: &[u8], seals: libc::c_int) -> OwnedFd {
    // SAFETY: the name is a literal ended by its NUL, and the
    // descriptor made is this call's alone.
    let mut file = File::from(unsafe {
        OwnedFd::from_raw_fd(libc::memfd_create(
            c"agents-case".as_ptr(),
            libc::MFD_ALLOW_SEALING,
        ))
    });
    file.write_all(bytes).expect("the memory file written");
    // SAFETY: F_ADD_SEALS takes the seals as a number and no pointer.
    let _ = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_ADD_SEALS, seals) };
    OwnedFd::from(file)
}

/// The next message waiting at `from`, its words and the descriptor
/// sent beside them; no words where none waits.
fn received(from: &UnixDatagram) -> (String, Option<OwnedFd>) {
    let mut text = [0_u8; 256];
    let mut said = libc::iovec {
        iov_base: text.as_mut_ptr().cast(),
        iov_len: text.len(),
    };
    let mut room = [0_u64; 4];
    // SAFETY: a message header of all zeroes is one that names nothing.
    let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
    message.msg_iov = &raw mut said;
    message.msg_iovlen = 1;
    message.msg_control = room.as_mut_ptr().cast();
    message.msg_controllen = size_of_val(&room);
    // SAFETY: the message points at `text` and `room`, which both
    // outlive the call, and `from` is an open socket.
    let read = unsafe {
        libc::recvmsg(
            from.as_raw_fd(),
            &raw mut message,
            libc::MSG_CMSG_CLOEXEC | libc::MSG_DONTWAIT,
        )
    };
    let Ok(read) = usize::try_from(read) else {
        return (String::new(), None);
    };
    // SAFETY: the kernel laid any control message within `room`, and a
    // descriptor it sent beside the words is this process's to own.
    let file = unsafe {
        let header = libc::CMSG_FIRSTHDR(&raw const message);
        (!header.is_null() && (*header).cmsg_type == libc::SCM_RIGHTS)
            .then(|| OwnedFd::from_raw_fd(libc::CMSG_DATA(header).cast::<RawFd>().read_unaligned()))
    };
    (String::from_utf8_lossy(&text[..read]).into_owned(), file)
}

/// Only a memory file bearing every seal is read back, whole: one
/// that may still be grown, and a file with a path, each say nothing,
/// and what was sealed takes no further write.
#[test]
fn only_a_memory_file_sealed_against_every_change_is_read_back() {
    let plain = scratch("sealed").join("plain");
    fs::write(&plain, br#"{"v":1}"#).expect("a plain file for the case");
    let no = Err("it is no memory file sealed against every change".to_owned());
    let made = sealed(br#"{"v":1}"#).map_err(|why| why.to_string());
    let written = sealed(b"{}")
        .map(File::from)
        .map(|mut file| file.write_all(b"x").is_ok())
        .map_err(|why| why.to_string());
    let growable = part_sealed(b"{}", SEALS & !libc::F_SEAL_GROW);
    let pathed = File::open(&plain)
        .map(OwnedFd::from)
        .expect("the plain file opened");
    assert_eq!(
        (
            made.and_then(opened),
            opened(growable),
            opened(pathed),
            written
        ),
        (Ok(json!({"v": 1})), no.clone(), no, Ok(false)),
        "what is read back, as (of a memory file sealed whole, of one that may still be \
         grown, of a file with a path, whether what was sealed took a write after)"
    );
}

/// The manager is handed his answers only where they moved: what it
/// held is taken back first, then they are stored sealed and stamped;
/// handed the same again nothing is sent, and with none left only the
/// taking back is.
#[test]
fn his_answers_go_to_the_manager_sealed_once_what_it_held_is_taken_back() {
    let socket = scratch("stored").join("notify");
    let manager = UnixDatagram::bind(&socket).expect("a manager's socket for the case");
    let answers = json!([{"address": "SKIFF", "answer": {"value": "yes"}}]);
    let said = json!({"v": 1, "answers": answers});
    let none = json!({"v": 1, "answers": []});
    let mut store = Store::default();
    let went: Vec<Option<String>> = [(&said, 7), (&said, 8), (&none, 9)]
        .into_iter()
        .map(|(said, stamp)| store.keep_at(socket.as_os_str(), said, stamp))
        .map(|went| went.err().map(|why| why.to_string()))
        .collect();
    let mut heard = Vec::new();
    loop {
        let (text, file) = received(&manager);
        if text.is_empty() {
            break;
        }
        heard.push((text, file.map(opened)));
    }
    let taken_back = ("FDSTOREREMOVE=1\nFDNAME=answers".to_owned(), None);
    let stored = json!({"v": 1, "stamp": 7, "answers": answers});
    assert_eq!(
        (went, heard),
        (
            vec![None, None, None],
            vec![
                taken_back.clone(),
                ("FDSTORE=1\nFDNAME=answers".to_owned(), Some(Ok(stored))),
                taken_back
            ]
        ),
        "his answers handed the manager, then the same again, then none, as (why each \
         wasn't handed, each message it got with what the descriptor beside it holds)"
    );
}

/// The manager holds one store by one name, his answers', so the
/// store of a keep apart hands it nothing: not its answers, and not
/// the taking back that goes first, which would lose every answer of
/// his the manager held.
#[test]
fn a_keep_aparts_store_hands_the_manager_nothing() {
    let socket = scratch("stored-apart").join("notify");
    let manager = UnixDatagram::bind(&socket).expect("a manager's socket for the case");
    let answers = json!([{"address": "SKIFF", "answer": {"value": "yes"}}]);
    let said = json!({"v": 1, "answers": answers});
    let mut store = Store::apart();
    let went = store.keep_at(socket.as_os_str(), &said, 7);
    assert_eq!(
        (went.err().map(|why| why.to_string()), received(&manager).0),
        (None, String::new()),
        "as (why it wasn't handed, what the manager got)"
    );
}

/// What he answered of an answer that reached nobody (ungiven.rs) is
/// in no file either, and goes to the manager in the one sealed file
/// with his answers owed, though none is owed: handed the same again
/// nothing is sent, and it is taken back once he cleared the record.
#[test]
fn what_he_answered_that_reached_nobody_goes_to_the_manager_with_his_answers() {
    let socket = scratch("stored-ungiven").join("notify");
    let manager = UnixDatagram::bind(&socket).expect("a manager's socket for the case");
    let ungiven = json!([{"key": "answer-ungiven:agents:SKIFF:w:1", "words": "the blue key"}]);
    let said = json!({"v": 1, "answers": [], "ungiven": ungiven});
    let none = json!({"v": 1, "answers": [], "ungiven": []});
    let mut store = Store::default();
    for (said, stamp) in [(&said, 7), (&said, 8), (&none, 9)] {
        let went = store.keep_at(socket.as_os_str(), said, stamp);
        assert!(went.is_ok(), "the manager wasn't handed it: {went:?}");
    }
    let mut heard = Vec::new();
    loop {
        let (text, file) = received(&manager);
        if text.is_empty() {
            break;
        }
        heard.push((text, file.map(opened)));
    }
    let taken_back = ("FDSTOREREMOVE=1\nFDNAME=answers".to_owned(), None);
    let stored = json!({"v": 1, "stamp": 7, "answers": [], "ungiven": ungiven});
    assert_eq!(
        heard,
        vec![
            taken_back.clone(),
            ("FDSTORE=1\nFDNAME=answers".to_owned(), Some(Ok(stored))),
            taken_back
        ],
        "what he answered that reached nobody, handed the manager, then the same again, \
         then none: each message it got with what the descriptor beside it holds"
    );
}

/// The descriptors handed back as his answers are those the manager
/// names so among as many as it says it hands, counted from the
/// first, and none where it hands them to another process.
#[test]
fn the_descriptors_handed_back_are_those_named_for_his_answers() {
    let names = "agents.socket:answers:answers";
    assert_eq!(
        (
            named("12", "3", names, 12),
            named("12", "2", names, 12),
            named("13", "3", names, 12),
            named("12", "1", "agents.socket", 12)
        ),
        (vec![4, 5], vec![4], vec![], vec![]),
        "the descriptors read as his answers, as (of three handed, of two handed, of \
         three handed another process, of the socket alone)"
    );
}

/// An answer he gave an unheard session is its answer still past a
/// start of the daemon: the ask stays off his list, no line says a
/// loss, and the answer is handed as its session says the ask again.
/// With nothing handed back, as past a log-out, the ask stands again
/// and one line says the loss.
#[test]
fn an_answer_he_gave_an_unheard_session_outlasts_a_start_of_the_daemon() {
    let mut kept = answered_unheard("aa");
    let said = kept.answers_said();
    let path = scratch("outlasts").join(FILE);
    kept.write(&path).expect("the asks written");
    let asked = [asks("SKIFF", AT, "aa")];
    let after = |answers: Option<&Value>| {
        let (mut read, lines) = Kept::read_with(&path, answers);
        let shown = read.standing(Vec::new()).len();
        let _ = served(&mut read, &asked, Heard::Unheard, NOON + 5);
        (lines.len(), shown, read.to_give(NOON + 5).len())
    };
    assert_eq!(
        (after(Some(&said)), after(None)),
        ((0, 0, 1), (1, 1, 0)),
        "a daemon started again, handed his answer back and handed nothing, each as \
         (the journal's lines, how many asks stand on his list, how many answers are \
         handed once its session says the ask again)"
    );
}

/// An ask whose sum moved with the daemon's own summing says the sum
/// it had beside the one it has (`sumWas`, wants/summed.rs). An answer
/// is kept past a start under the sum its ask was kept with, so the
/// ask said again under its other sum gets it still: no line says a
/// loss, the answer is handed and the ask stays off his list. One that
/// says it had another sum is worded anew: its answer is let go and
/// said, and the ask stands.
#[test]
fn an_answer_kept_past_a_start_goes_to_its_ask_said_under_its_other_sum() {
    let mut kept = answered_unheard("aa");
    let said = kept.answers_said();
    let path = scratch("other-sum").join(FILE);
    kept.write(&path).expect("the asks written");
    let after = |was: &str| {
        let mut made = asks("SKIFF", AT, "bb");
        made["sumWas"] = json!(was);
        let (mut read, started) = Kept::read_with(&path, Some(&said));
        let lines = read.heard(&[made.clone()], |_| Heard::Unheard, NOON + 5);
        (
            started.len(),
            lines.len(),
            read.to_give(NOON + 5).len(),
            read.standing(vec![made]).len(),
        )
    };
    assert_eq!(
        (after("aa"), after("cc")),
        ((0, 0, 1, 0), (0, 1, 0, 1)),
        "a daemon started again and handed his answer back, its ask then said under \
         another sum that says it had the one kept, and that says it had another, each \
         as (the start's lines, the lines said of an answer let go, how many answers \
         are handed, how many asks stand on his list)"
    );
}

/// An answer handed back is given only to the ask it answered: one
/// kept for another session, want, sum or raising, or for a thing
/// beside a first, is dropped and said, and its ask stands again as
/// one whose answer was lost.
#[test]
fn an_answer_kept_for_another_asking_is_dropped_and_said() {
    let mut kept = answered_unheard("aa");
    let said = kept.answers_said();
    let path = scratch("another").join(FILE);
    kept.write(&path).expect("the asks written");
    let after = |part: &str, value: Value| {
        let mut said = said.clone();
        if let Some(one) = said["answers"].get_mut(0) {
            one[part] = value;
        }
        let (read, lines) = Kept::read_with(&path, Some(&said));
        let dropped = |line: &&String| line.contains("match no ask kept as it was asked");
        (
            lines.iter().filter(dropped).count(),
            lines.len(),
            read.standing(Vec::new()).len(),
        )
    };
    assert_eq!(
        vec![
            after("taken", json!(false)),
            after("address", json!("SLOOP")),
            after("id", json!("question@2026-12-15T12:00:01.000Z")),
            after("sum", json!("zz")),
            after("raised", json!(2)),
            after("beside", json!(true)),
        ],
        vec![
            (0, 0, 0),
            (1, 2, 1),
            (1, 2, 1),
            (1, 2, 1),
            (1, 2, 1),
            (1, 2, 1)
        ],
        "a daemon started again, handed his answer as it was kept and then as kept for \
         another session, want, sum, raising and for a thing beside, each as (the lines \
         saying one was dropped, the journal's lines, how many asks stand on his list)"
    );
}

/// An answer in his words pressed on a page is kept with the page
/// beside it (`by_page.rs`), and past a start of the daemon it is handed
/// its session as a page's still: handed as his own line it would say
/// more than was pressed. One pressed elsewhere names no surface
/// after the start, as before it.
#[test]
fn a_pages_answer_kept_past_a_start_is_handed_as_a_pages_still() {
    let handed = |surface: Option<&str>| {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let words = json!({"want": format!("question@{AT}"), "other": "the blue key"});
        let answer = by_page::kept_as(words, surface);
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his words pressed on {surface:?} weren't kept"
        );
        let said = kept.answers_said();
        let path = scratch(surface.unwrap_or("no-surface")).join(FILE);
        kept.write(&path).expect("the asks written");
        let (mut read, _) = Kept::read_with(&path, Some(&said));
        let _ = served(&mut read, &asked, Heard::Unheard, NOON + 5);
        let given = read.to_give(NOON + 5);
        given.iter().map(|give| give.surface).collect::<Vec<_>>()
    };
    assert_eq!(
        (handed(Some("page")), handed(None)),
        (vec![Some("page")], vec![None]),
        "his words kept past a start of the daemon, pressed on a page and pressed \
         elsewhere, each as the surface every answer handed then names"
    );
}

/// An answer the node took before the start is taken still past it:
/// the ask is shown no more while its session says that raising, as
/// before the start. With nothing handed back it stands again.
#[test]
fn an_answer_the_node_took_is_taken_still_past_a_start() {
    let mut kept = answered_unheard("aa");
    let asked = [asks("SKIFF", AT, "aa")];
    let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
    let handed = kept.to_give(NOON + 3).len();
    let _ = kept.given("SKIFF", &Gave::Took);
    let before = kept.standing(asked.to_vec()).len();
    let said = kept.answers_said();
    let path = scratch("took").join(FILE);
    kept.write(&path).expect("the asks written");
    let after = |answers: Option<&Value>| {
        let (mut read, lines) = Kept::read_with(&path, answers);
        let _ = served(&mut read, &asked, Heard::Unheard, NOON + 4);
        let stand = read.standing(asked.to_vec()).len();
        (lines.len(), stand, read.to_give(NOON + 4).len())
    };
    assert_eq!(
        (handed, before, after(Some(&said)), after(None)),
        (1, 0, (0, 0, 0), (0, 1, 0)),
        "an answer the node took, as (how many were handed it, how many asks stand on \
         his list before the start, then a daemon started again handed it back and \
         handed nothing, each as the journal's lines, how many asks stand and how \
         many answers it would hand a session once more)"
    );
}
