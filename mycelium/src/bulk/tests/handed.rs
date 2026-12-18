//! The one file an act handed its asker, at the landing end: taken
//! only where a session of the hypha wrote that it awaits it, in no
//! more bytes than it said, through no link, and taken away like a
//! part where nothing wrote to it for a day. And its words on a
//! stream: the shape of its line, and its refusals.

use std::fs;
use std::os::unix::fs::symlink;
use std::time::{Duration, SystemTime};

use super::super::LEFT_FOR;
use super::super::lines::{Answered, Landed, Part, names_a_part, sum_of};
use super::super::refusals::{self, MOST, short};
use super::super::unsent;
use super::{QUEST, SESSION, Tern, bytes, refused, stream};

/// The name the cases' file is handed by.
const NAME: &str = "0a1b2c3d.bundle";

/// What sets a link in a machine's scratch, for a case.
type Linked<'a> = Box<dyn Fn(&Tern) + 'a>;

/// `held` as the one file an act on the sending machine handed for
/// the cases' quest, by the name `name`.
fn handed(name: &str, held: &[u8]) -> Part {
    Part {
        quest: QUEST.to_owned(),
        session: name.to_owned(),
        file: format!("{name}.handed"),
        bytes: held.len() as u64,
        sha256: sum_of(held),
        sum: held.len() as u64,
    }
}

impl Tern {
    /// The folder a session of the cases' quest writes what it
    /// awaits from `from` in.
    pub(super) fn awaited(&self, from: &str) -> std::path::PathBuf {
        self.scratch.join(QUEST).join("awaited").join(from)
    }

    /// Has a session of the cases' quest write that it awaits the
    /// file `name` from `from`, in `said`.
    pub(super) fn awaits(&self, from: &str, name: &str, said: &str) {
        let folder = self.awaited(from);
        fs::create_dir_all(&folder).expect("the folder of what is awaited");
        fs::write(folder.join(name), said).expect("what is awaited is written");
    }
}

#[tokio::test]
async fn a_file_an_act_handed_lands_where_a_session_wrote_that_it_awaits_it() {
    let tern = Tern::new();
    let held = bytes(90_000);
    let part = handed(NAME, &held);
    tern.awaits("kestrel", NAME, "90000\n");

    let landed = stream(&tern, "kestrel.example", async |mut end| {
        end.whole(&part, &held, 40_000).await
    })
    .await;

    assert_eq!(
        landed,
        Answered::Landed(Landed {
            file: format!("{NAME}.handed"),
            bytes: 90_000,
            sha256: sum_of(&held),
        }),
        "a file a session awaits isn't answered as landed, with the sum hashed from the disk"
    );
    assert_eq!(
        fs::read(tern.bulk("kestrel").join(format!("{NAME}.handed"))).ok(),
        Some(held),
        "it lies otherwise than whole under the scratch of its hypha, by the machine it left"
    );
    assert!(
        tern.awaited("kestrel").join(NAME).exists(),
        "what a session wrote that it awaits is the session's to take away"
    );
}

// What stands in a done file's place is one line a session of the
// hypha wrote before it asked: no file is laid that none awaits from
// that machine, and none longer than was said.
#[tokio::test]
async fn a_handed_file_is_refused_where_no_session_awaits_it_from_that_machine_or_so_long() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = handed(NAME, &held);
    let asked = || stream(&tern, "kestrel", async |mut end| end.part(&part).await);
    let unawaited = refusals::not_awaited("tern", "kestrel", &part.file);

    assert_eq!(
        refused(asked().await),
        unawaited,
        "a file no session awaits is taken"
    );

    tern.awaits("osprey", NAME, "1000\n");
    assert_eq!(
        refused(asked().await),
        unawaited,
        "a file awaited from osprey is taken from kestrel"
    );

    for said in [
        "",
        "many\n",
        "1000 bytes\n",
        "-1\n",
        "1e3\n",
        "1000\n1000\n",
    ] {
        tern.awaits("kestrel", NAME, said);
        assert_eq!(
            refused(asked().await),
            unawaited,
            "a file awaited in {said:?}, which is no number of bytes, is taken"
        );
    }

    tern.awaits("kestrel", NAME, "999\n");
    assert_eq!(
        refused(asked().await),
        refusals::past_awaited("tern", &part.file, 1000, 999),
        "a file of more bytes than are awaited is taken"
    );
    assert!(
        !tern.bulk("kestrel").exists(),
        "a folder was made for a file that was refused"
    );

    tern.awaits("kestrel", NAME, "1000");
    assert_eq!(
        asked().await,
        Answered::Staged(0),
        "a file of as many bytes as are awaited, said with no newline, isn't begun"
    );
}

// A hypha's scratch is its sessions' to write, and a session may be
// a fenced command: a link set where what is awaited lies would have
// the landing end read another file as the session's word.
#[tokio::test]
async fn a_handed_file_awaited_through_a_link_is_refused_as_one_nobody_awaits() {
    let held = bytes(1000);
    let part = handed(NAME, &held);
    let elsewhere = tempfile::tempdir().expect("a folder of somebody else's");
    fs::create_dir_all(elsewhere.path().join("kestrel")).expect("a folder there");
    fs::write(elsewhere.path().join("kestrel").join(NAME), "1000\n").expect("a word");
    fs::write(elsewhere.path().join(NAME), "1000\n").expect("a word");
    let quest = |tern: &Tern| tern.scratch.join(QUEST);
    let links: [(&str, Linked<'_>); 3] = [
        (
            "the folder of all it awaits",
            Box::new(|tern| {
                symlink(elsewhere.path(), quest(tern).join("awaited")).expect("a link");
            }),
        ),
        (
            "the folder of what it awaits from kestrel",
            Box::new(|tern| {
                fs::create_dir_all(quest(tern).join("awaited")).expect("a folder");
                symlink(elsewhere.path().join("kestrel"), tern.awaited("kestrel")).expect("a link");
            }),
        ),
        (
            "the file that says it",
            Box::new(|tern| {
                fs::create_dir_all(tern.awaited("kestrel")).expect("a folder");
                symlink(
                    elsewhere.path().join(NAME),
                    tern.awaited("kestrel").join(NAME),
                )
                .expect("a link");
            }),
        ),
    ];
    for (which, linked) in links {
        let tern = Tern::new();
        linked(&tern);

        let answered = stream(&tern, "kestrel", async |mut end| end.part(&part).await).await;

        assert_eq!(
            refused(answered),
            refusals::not_awaited("tern", "kestrel", &part.file),
            "a file awaited through a link at {which} is taken"
        );
    }
}

// A session's part is still taken only as a done file names it: what
// a session awaits stands in for no done file.
#[tokio::test]
async fn a_sessions_part_is_not_taken_for_being_awaited() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = Part {
        session: SESSION.to_owned(),
        file: format!("{SESSION}.scratch.1.tar"),
        ..handed(NAME, &held)
    };
    assert!(
        !part.handed(),
        "a session's part reads as a file an act handed"
    );
    tern.awaits("kestrel", SESSION, "1000\n");
    tern.awaits("kestrel", &part.file, "1000\n");

    let answered = stream(&tern, "kestrel", async |mut end| end.part(&part).await).await;

    assert_eq!(
        refused(answered),
        refusals::no_done_file("tern", "kestrel", &part.file),
        "a session's part no done file names is taken where a session awaits it"
    );
}

#[test]
fn a_handed_files_line_names_it_by_its_session_and_says_it_is_all_there_is() {
    let held = bytes(10);
    let part = handed(NAME, &held);
    assert!(
        part.shaped() && part.handed(),
        "a file handed by a plain name, all the parts there are, is shaped as none"
    );
    let unshaped = [
        (
            "its file is another name's",
            Part {
                file: "another.bundle.handed".to_owned(),
                ..part.clone()
            },
        ),
        (
            "more parts are said than it",
            Part {
                sum: part.sum + 1,
                ..part.clone()
            },
        ),
        (
            "its name climbs out of its folder",
            handed("../0a1b2c3d.bundle", &held),
        ),
        ("its name is nothing", handed("", &held)),
        ("its name is 65 bytes", handed(&"n".repeat(65), &held)),
    ];
    for (why, one) in unshaped {
        assert!(!one.shaped(), "a handed file is shaped where {why}");
    }
    let a_sessions = Part {
        session: SESSION.to_owned(),
        file: format!("{SESSION}.scratch.1.tar"),
        ..part
    };
    assert!(
        a_sessions.shaped() && !a_sessions.handed(),
        "a session's part reads as a handed file, or as no part"
    );
}

#[tokio::test]
async fn a_handed_file_nothing_wrote_to_for_a_day_is_taken_away_as_a_stream_opens() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = handed(NAME, &held);
    tern.awaits("kestrel", NAME, "1000\n");
    let folder = tern.bulk("kestrel");
    fs::create_dir_all(&folder).expect("its folder is made");
    let old = SystemTime::now() - LEFT_FOR - Duration::from_secs(60);
    let lies = |name: &str, written: SystemTime| {
        let path = folder.join(name);
        fs::write(&path, b"left").expect("it is laid");
        let file = fs::File::options().write(true).open(&path);
        (file.expect("it is opened").set_modified(written)).expect("its time is set");
        path
    };
    let laid_long_ago = lies("ffff0000.bundle.handed", old);
    let staged_long_ago = lies("eeee0000.bundle.handed.partial", old);
    let laid_today = lies("dddd0000.bundle.handed", SystemTime::now());
    // A scratch is its sessions' to write: what one laid there under
    // a name no handed file bears is its own, however old.
    let a_sessions_own = [
        lies("ffff0000.bundle", old),
        lies(".handed", old),
        lies("ffff0000.bundle.handed.bak", old),
    ];
    assert!(
        ["0a.handed", "0a.handed.partial", "0a.scratch.1.tar"].map(names_a_part) == [true; 3]
            && ["0a.bundle", ".handed", "0a.handed.bak"].map(names_a_part) == [false; 3],
        "a part's name is told from a session's own file otherwise"
    );

    let answered = stream(&tern, "kestrel", async |mut end| end.part(&part).await).await;

    assert_eq!(answered, Answered::Staged(0), "the stream goes on");
    assert!(
        !laid_long_ago.exists() && !staged_long_ago.exists(),
        "a handed file a day unwritten stays"
    );
    assert!(laid_today.exists(), "one written within the day is gone");
    for kept in a_sessions_own {
        assert!(kept.exists(), "{} is no part, and is gone", kept.display());
    }
}

#[test]
fn a_handed_files_refusals_stay_under_the_bound_and_open_with_their_machine() {
    // Longer than any name a machine or a file bears.
    let here = format!("tern-{}", "n".repeat(250));
    let from = format!("kestrel-{}", "l".repeat(250));
    let file = format!("{}.handed", "0a1b2c3d".repeat(40));
    let all = u64::MAX;
    let said = [
        refusals::not_awaited(&here, &from, &file),
        refusals::past_awaited(&here, &file, all, all),
        unsent::handed_in_hand(&here, &file, &from),
    ];

    for words in said {
        assert!(words.chars().count() < MOST, "past the bound: {words}");
        assert!(
            words.starts_with(&short(&here, 36)) && !words.contains('\n'),
            "it opens with another than its machine, or runs past a line: {words}"
        );
    }
}
