//! What the node does where it can't judge a term a document is sent
//! on, or can't know what the store holds: each is read as met, and
//! said as it is, never as absence.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;
use std::time::Duration;

use super::super::{Documents, kept_home, readme_says_home, shape_of};
use super::{HOVERS, KESTRL, PLAN, asked, found, hovering, kept, minted, write};
use crate::node::hyphae::Hyphae;
use crate::wire::{Document, Kept};

/// How long a test waits on a turn before it says it never came back.
const PATIENCE: Duration = Duration::from_secs(30);

// A quest its owner marked was sent whole where the mark was written
// another way than `key: word` at a line's start: the reader of front
// matter passed its key over, and no mark read as none.
#[test]
fn a_home_mark_is_a_mark_however_its_key_is_written() {
    for front in [
        "---\n\"documents\": home\n---\n",
        "---\n'documents': home\n---\n",
        "---\n  documents: home\n---\n",
        "---\ndocuments:\n  home\n---\n",
        "---\ndocuments:\n  - home\n---\n",
        "---\ndocuments:\n\n- home\n---\n",
        "---\n{\"status\": \"active\", \"documents\": \"home\"}\n---\n",
        "---\nDOCUMENTS : Home # until it lands\n---\n",
        // Lines ended as an older writer ends them.
        "---\rdocuments: home\r---\r",
    ] {
        let (dir, documents) = kept(front, HOVERS);
        assert_eq!(
            asked(&documents, PLAN),
            Ok(Document::Kept(Kept::Home)),
            "a hypha opening {front:?} keeps its documents home"
        );
        assert!(
            kept_home(dir.path(), KESTRL),
            "and a link that asks before it answers is told so: {front:?}"
        );
    }
    for front in [
        "---\ndocuments: # none said\nstatus: active\n---\n",
        "---\n\"documents\": null\n---\n",
        "---\ndocuments: ~\n---\n",
        "---\ndocuments: \"\"\n---\n",
        "---\n{\"documents\": null, \"status\": \"active\"}\n---\n",
        "---\ndocuments:\nstatus: active\n---\n",
        // Another key that only holds the word.
        "---\ndocuments_read: 3\nits-documents: 4\n---\n",
    ] {
        let (dir, documents) = kept(front, HOVERS);
        assert_eq!(
            asked(&documents, PLAN),
            Ok(Document::Said(HOVERS.to_owned())),
            "a quest opening {front:?} says no word for its documents"
        );
        assert!(
            !kept_home(dir.path(), KESTRL),
            "and a link is told it keeps none: {front:?}"
        );
    }
}

// A word said below its key is read from the next line that isn't
// blank and from no later one, and a word on the key's own line ends
// at a note or at the next key of a front matter written on one line.
#[test]
fn a_home_mark_below_its_key_is_read_from_the_next_line_alone() {
    for front in [
        "---\ndocuments:\n  - home\nstatus: active\n---\n",
        "---\ndocuments:\n\n\n  home\nstatus: active\n---\n",
        "---\nstatus: active, documents: home\n---\n",
        "---\nxdocuments: 1, documents: home\n---\n",
        "---\ndocuments: home # for now, null\n---\n",
    ] {
        let (dir, _documents) = kept(front, HOVERS);
        assert!(
            kept_home(dir.path(), KESTRL),
            "a hypha opening {front:?} keeps its documents home"
        );
    }
    for front in [
        "---\ndocuments:\nstatus: active\nsessions:\n  - id: x\n---\n",
        "---\ndocuments: , home\n---\n",
        "---\ndocuments: \t# home\n---\n",
        "---\ndocuments: # home\n---\n",
        "---\nxdocuments: home\n---\n",
    ] {
        let (dir, _documents) = kept(front, HOVERS);
        assert!(
            !kept_home(dir.path(), KESTRL),
            "a quest opening {front:?} says no word for its documents"
        );
    }
}

// Machine security's ruling on a row of our council's: a letter that
// can't be seen above or on the line that opens a README's front
// matter made it a README with none, to an answer and the share
// alike, so a mark a person laid after in the front matter they saw
// was void. The opening is read as a person sees it: with what can't
// be seen taken off it and off the lines above it, and with a line
// ended where any reader of text ends one. A key is read so too.
#[test]
fn a_home_mark_is_read_in_the_front_matter_a_person_sees() {
    for front in [
        "\u{200b}---\ndocuments: home\n---\n",
        "\u{1}---\ndocuments: home\n---\n",
        "---\u{200d}\ndocuments: home\n---\n",
        "-\u{2060}--\ndocuments: home\n---\n",
        "\u{2060}\n \u{200e}\n---\ndocuments: home\n---\n",
        "\u{feff}\u{200b}---\ndocuments: home\n---\n",
        "\u{85}---\ndocuments: home\n---\n",
        "\u{2028}---\ndocuments: home\n---\n",
        "---\u{2028}status: active\ndocuments: home\n---\n",
        "---\u{2029}documents: home\u{2029}---\u{2029}",
        "---\u{c}documents: home\n---\n",
        "---\ndocu\u{200b}ments: home\n---\n",
        "---\ndocuments:\n\u{200b}  - home\n---\n",
        // Each kind of letter that draws as nothing, and a blank line
        // of spaces no key lays.
        "\u{61c}---\ndocuments: home\n---\n",
        "\u{3164}\n---\ndocuments: home\n---\n",
        "---\u{fe0f}\ndocuments: home\n---\n",
        "\u{e0041}---\ndocuments: home\n---\n",
        "\u{a0}\n\u{3000}\n---\ndocuments: home\n---\n",
        // Each line end only some readers keep.
        "---\u{b}documents: home\n---\n",
        "---\u{1c}documents: home\n---\n",
        "---\u{1d}documents: home\n---\n",
        "---\u{1e}documents: home\n---\n",
        "---\u{85}documents: home\n---\n",
        // A reader may keep some of those line ends and not others.
        "-\u{2028}--\ndocuments: home\n---\n",
        "\u{2028}---\nstatus: a\u{2028}---\ndocuments: home\n---\n",
        "\u{2028}-\u{c}--\ndocuments: home\n---\n",
        "\u{2028}---\n# -----\u{1c}---\u{1c}\nstatus: active\ndocuments: home\n---\n",
        // So where one is, no reading is sure of where a front matter
        // closes, and a whole line that says the mark keeps them.
        "---\u{2028}# ---\u{1c}---\u{1c}\nstatus: active\ndocuments: home\n---\n",
        "---\u{2028}status: active\u{2028}---\u{2028}documents: home\n",
    ] {
        let (dir, documents) = kept(front, HOVERS);
        assert_eq!(
            asked(&documents, PLAN),
            Ok(Document::Kept(Kept::Home)),
            "a hypha opening {front:?} keeps its documents home"
        );
        assert!(
            kept_home(dir.path(), KESTRL),
            "and a link that asks before it answers is told so: {front:?}"
        );
    }
    // What a person sees no mark in holds none.
    for front in [
        "\u{200b}---\nstatus: active\n---\n",
        "x\u{200b}---\ndocuments: home\n---\n",
        "\u{200b} ---\ndocuments: home\n---\n",
        "\u{200b}\t---\ndocuments: home\n---\n",
        "---\u{2028}status: active\u{2028}---\u{2028}# Documents\n",
        "\u{2010}\u{2010}\u{2010}\ndocuments: home\n\u{2010}\u{2010}\u{2010}\n",
    ] {
        let (dir, _documents) = kept(front, HOVERS);
        assert!(
            !kept_home(dir.path(), KESTRL),
            "a quest opening {front:?} says no word for its documents"
        );
    }
}

// The same reading, of this machine's README on its disk, for the
// weighing of a worker's README against it.
#[test]
fn this_machines_readme_says_a_mark_behind_what_cant_be_seen() {
    for (readme, says) in [
        ("\u{200b}---\nid: a\ndocuments: home\n---\n", "Ok(Marked)"),
        ("\u{1}\n---\nid: a\ndocuments: home\n---\n", "Ok(Marked)"),
        ("---\u{200d}\nid: a\ndocuments: home\n", "Ok(Marked)"),
        (
            "---\nid: a\ndocuments: home\u{2028}---\u{2028}# A Quest\u{2028}",
            "Ok(Marked)",
        ),
        ("\0# A Quest\u{2028}documents: home\u{2028}", "Ok(Marked)"),
        // Left open under each reading, a line that says it under
        // either says it.
        (
            "---\nid: a\ndocuments:\u{2028}  - home\u{2028}",
            "Ok(Marked)",
        ),
        // Left open under one reading and closed with no mark under
        // the other, or opened under one alone: nothing certain.
        ("---\nid: a\u{2028}---\u{2028}x\n", "Ok(Unsure)"),
        ("---\u{c}id: a\n", "Ok(Unsure)"),
        ("\u{200b}---\nid: a\n---\n# A Quest\n", "Ok(Unmarked)"),
        ("\u{200b}---\nid: a\n", "Ok(Unsure)"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        write(dir.path(), &format!("{KESTRL}/README.md"), readme);
        let read = format!("{:?}", readme_says_home(dir.path(), KESTRL));
        assert_eq!(read, says, "a README that begins {readme:?}");
    }
}

// What kept a quest's documents home before the opening was read as
// a person sees it keeps them still: the wider reading only finds
// more front matters and more marks, and takes none away. A line
// that closes a front matter only once what can't be seen is taken
// off it closes none, and a mark below a line end only some readers
// keep is a mark on its line as it was.
#[test]
fn a_home_mark_read_before_the_opening_was_read_as_seen_is_read_still() {
    for front in [
        "---\nstatus: active\n---\u{200b}\ndocuments: home\n---\n",
        "---\nstatus: active\n---\u{2028}documents: home\n---\n",
        "---\ndocuments: \u{200b}\n---\n",
        "---\ndocuments:\u{2028}home\n---\n",
        "\u{feff}\n\t \n---\ndocuments: home\n---\n",
    ] {
        let (dir, documents) = kept(front, HOVERS);
        assert_eq!(
            asked(&documents, PLAN),
            Ok(Document::Kept(Kept::Home)),
            "a hypha opening {front:?} keeps its documents home"
        );
        assert!(
            kept_home(dir.path(), KESTRL),
            "and a link that asks before it answers is told so: {front:?}"
        );
    }
}

// What this machine's README says of the mark on its disk, to the
// weighing of a worker's README against it, read beside the reader:
// the mark wherever a line says it or it can't be known that none
// does, none where the front matter closes without it, and nothing
// certain where it holds nothing, is cut short before any mark, or is
// no text with no line that says it. A byte of nothing hides no line,
// wherever it lies, and where one is no line is trusted to open or
// close a front matter: any whole line that says the mark says it.
#[test]
fn this_machines_readme_says_the_mark_none_or_nothing_certain() {
    let on_disk = |readme: &[u8]| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        write(dir.path(), &format!("{KESTRL}/README.md"), readme);
        format!("{:?}", readme_says_home(dir.path(), KESTRL))
    };
    let marked = "---\nid: a\ndocuments: home\n---\n# A Quest\n";
    let plain = "---\nid: a\n---\n# A Quest\n";
    let long = format!("---\npad: {}\n---\n", "x".repeat(1 << 20));
    for (readme, says) in [
        (marked.as_bytes().to_vec(), "Ok(Marked)"),
        (b"---\nid: a\ndocuments: home\n".to_vec(), "Ok(Marked)"),
        (format!("{marked}a\0b\n").into_bytes(), "Ok(Marked)"),
        (format!("\0\n{marked}").into_bytes(), "Ok(Marked)"),
        (format!("\0{marked}").into_bytes(), "Ok(Marked)"),
        (
            marked.replacen("---", "---\0", 1).into_bytes(),
            "Ok(Marked)",
        ),
        (wide(marked), "Ok(Marked)"),
        ([b"\xff\xfe".to_vec(), wide(marked)].concat(), "Ok(Marked)"),
        (
            b"---\n\0---\nid: a\ndocuments: home\n---\n".to_vec(),
            "Ok(Marked)",
        ),
        (format!("\u{200b}\n{marked}\0").into_bytes(), "Ok(Marked)"),
        (b"# A Quest\ndocuments: home\n\0".to_vec(), "Ok(Marked)"),
        (
            b"---\nid: a\n---\ndocuments: home\n\0".to_vec(),
            "Ok(Marked)",
        ),
        (b"# A Quest\n\0documents: ho".to_vec(), "Ok(Unsure)"),
        (long.into_bytes(), "Ok(Marked)"),
        (plain.as_bytes().to_vec(), "Ok(Unmarked)"),
        (b"# A Quest\ndocuments: home\n".to_vec(), "Ok(Unmarked)"),
        (Vec::new(), "Ok(Unsure)"),
        (b"\n \n".to_vec(), "Ok(Unsure)"),
        (b"---\nid: a\n".to_vec(), "Ok(Unsure)"),
        (b"---\nid: a\ndocuments: ho".to_vec(), "Ok(Unsure)"),
        (format!("{plain}a\0b\n").into_bytes(), "Ok(Unsure)"),
        (format!("\0{plain}").into_bytes(), "Ok(Unsure)"),
        (wide(plain), "Ok(Unsure)"),
        (vec![0; 64], "Ok(Unsure)"),
    ] {
        let shown = String::from_utf8_lossy(&readme[..readme.len().min(48)]).into_owned();
        assert_eq!(on_disk(&readme), says, "a README that begins {shown:?}");
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let none = format!("{:?}", readme_says_home(dir.path(), KESTRL));
    assert_eq!(none, "Ok(Unmarked)", "no README holds no mark");
    // A path out of the store to a folder holding a README that does.
    write(dir.path(), "beside/README.md", marked);
    write(dir.path(), &format!("{KESTRL}/README.md"), plain);
    let no_id = format!(
        "{:?}",
        readme_says_home(&dir.path().join(KESTRL), "../beside")
    );
    assert_eq!(no_id, "Ok(Unmarked)", "nor does what is no quest's id");
}

// A worker's README is weighed against the mark this machine's README
// holds on its disk. A store that can't be read now says neither that
// the mark is there nor that it isn't, so the reading fails, and the
// worker's README isn't taken on it; a store that isn't there holds
// no README, and no mark to take off.
#[test]
fn a_store_that_cant_be_read_says_nothing_of_the_mark_on_its_disk() {
    let (dir, _documents) = kept("---\ndocuments: home\n---\n", HOVERS);
    let store = dir.path();
    assert!(
        readme_says_home(store, KESTRL).is_ok(),
        "a README in a store that reads is read"
    );
    assert!(
        readme_says_home(&store.join("no-store"), KESTRL).is_ok(),
        "a store that isn't there holds no mark, and is no error"
    );
    // A plain file where the store should be can't be read as one.
    write(store, "a-file", "no store");
    assert!(
        readme_says_home(&store.join("a-file"), KESTRL).is_err(),
        "a store that can't be read is its error"
    );
}

// A link answers a quest's record to an end that reaches the quest only
// as under another, and the record names the quest's documents. So the
// link asks whether the quest keeps them home before it asks the node
// for anything (our council's round of 5 December 2026: taking the
// word from the node's answer let a node older than the rule send the
// record). What can't be read can't be said to send them.
#[test]
fn a_quest_whose_mark_cant_be_read_keeps_its_documents_home_for_a_link() {
    let marked = "---\ndocuments: home\n---\n";
    let plain = "---\nstatus: active\n---\n# Elsewhere\n";
    let (dir, _documents) = kept(marked, HOVERS);
    let store = dir.path();
    assert!(kept_home(store, KESTRL), "a quest marked keeps them");
    let readme = store.join(KESTRL).join("README.md");
    fs::write(&readme, plain).expect("its README written again");
    assert!(
        !kept_home(store, KESTRL),
        "and one that says no word doesn't"
    );

    // A path out of the store to a folder holding a README with no mark.
    write(store, "beside/README.md", plain);
    for (store, id) in [
        (store.join(KESTRL), "../beside"),
        (store.to_owned(), "beside/../beside"),
    ] {
        assert!(kept_home(&store, id), "a path is no quest's id: {id:?}");
    }
    assert!(
        kept_home(store, "QEST-20261116-ABSENT"),
        "a quest that isn't there sends nothing"
    );
    assert!(
        kept_home(&store.join("no-store"), KESTRL),
        "nor does a store that isn't there"
    );
    // A README the node may not open says nothing it can read.
    fs::set_permissions(&readme, fs::Permissions::from_mode(0o000)).expect("closed");
    assert!(
        fs::read(&readme).is_ok() || kept_home(store, KESTRL),
        "a README that can't be opened keeps its quest's documents home"
    );
    // One written two bytes a letter hides its mark.
    fs::remove_file(&readme).expect("its README taken away");
    write(store, &format!("{KESTRL}/README.md"), wide(marked));
    assert!(kept_home(store, KESTRL), "a mark that can't be read is one");
    // A README swapped for a link to one with no mark leads nowhere.
    fs::remove_file(&readme).expect("its README taken away");
    std::os::unix::fs::symlink(store.join("beside/README.md"), &readme).expect("a link");
    assert!(
        kept_home(store, KESTRL),
        "a README that is a link is not read"
    );
    // Nor does a quest's folder swapped for a link to another.
    fs::remove_dir_all(store.join(KESTRL)).expect("the quest taken away");
    std::os::unix::fs::symlink(store.join("beside"), store.join(KESTRL)).expect("a link");
    assert!(
        kept_home(store, KESTRL),
        "a folder that is a link is not read"
    );
}

/// `text` written two bytes a letter, with no mark of its byte order.
fn wide(text: &str) -> Vec<u8> {
    text.bytes().flat_map(|byte| [byte, 0]).collect()
}

// A byte of nothing between each letter hid every shape from the walk,
// and the text read as text.
#[test]
fn text_written_two_bytes_a_letter_is_no_text_and_such_a_readme_keeps_its_quest_home() {
    let token = format!("export FORGE={}\n", minted());
    let (dir, documents) = kept("---\nstatus: active\n---\n", wide(&token));
    assert_eq!(
        asked(&documents, PLAN),
        Err("the document isn't text".to_owned()),
        "a document no shape can be told in is never sent"
    );
    let record = documents
        .got("tern", KESTRL, "README.md")
        .expect("its README")
        .record;
    write(
        dir.path(),
        &format!("{KESTRL}/README.md"),
        wide("---\ndocuments: home\n---\n# Teach Kestrel to Hover\n"),
    );
    assert_eq!(
        found(dir.path(), Some(&record), PLAN),
        Ok(Document::Kept(Kept::Home)),
        "a README whose mark can't be read keeps its quest's documents home"
    );
}

// One forge token in some hundreds holds no digit, and a token told by
// its prefix alone needs one.
#[test]
fn a_forges_token_is_told_whatever_its_letters_and_a_password_whatever_it_holds() {
    let letters = "aBcDeF".repeat(8);
    for (opens, least) in [
        ("ghp_", 36),
        ("gho_", 36),
        ("ghu_", 36),
        ("ghs_", 36),
        ("ghr_", 36),
        ("npm_", 36),
        ("hf_", 34),
        ("github_pat_", 22),
    ] {
        let token = format!("{opens}{}", &letters[..least]);
        assert_eq!(
            shape_of(&token),
            Some("a token told by how it opens"),
            "a token of letters alone, at its least: {token}"
        );
        let short = format!("{opens}{}", &letters[..least - 1]);
        assert_eq!(shape_of(&short), None, "one short of it is none: {short}");
    }
    for password in ["hun\"ter2", "hun'ter2", "hun`ter2", "hun<ter>2"] {
        let address = format!("git push https://kestrel:{password}@forge.example/nest");
        assert_eq!(
            shape_of(&address),
            Some("an address carrying a password"),
            "a password holds what its writer put there: {address}"
        );
    }
    for plain in [
        "see <https://forge.example:8080> or write to kestrel@forge.example",
        "\"https://forge.example:8080/nest\", then kestrel@forge.example",
        "pull https://registry.example:5000/nest@sha256:0a1b2c3d",
    ] {
        assert_eq!(shape_of(plain), None, "no address with a password: {plain}");
    }
}

// The index measures a document and never opens it, so its hypha names
// one this account may not open: asked for, it was said to be unnamed.
#[test]
fn a_document_its_hypha_names_that_cant_be_opened_is_never_said_to_be_unnamed() {
    if rustix::process::geteuid().is_root() {
        // Nothing is closed to root.
        return;
    }
    let (dir, documents) = hovering();
    let record = documents
        .got("tern", KESTRL, PLAN)
        .expect("its plan")
        .record;
    let unread = Err("the store of hyphae can't be read now; ask again".to_owned());
    let closed = |path: &std::path::Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its leave set");
    };
    let plan = dir.path().join(KESTRL).join(PLAN);
    closed(&plan, 0o000);
    assert_eq!(
        found(dir.path(), Some(&record), PLAN),
        unread,
        "a document closed to this account is there, and can't be read"
    );
    closed(&plan, 0o644);
    let plans = dir.path().join(KESTRL).join("plans");
    closed(&plans, 0o000);
    assert_eq!(
        found(dir.path(), Some(&record), PLAN),
        unread,
        "nor is one in a folder closed to it"
    );
    // So the folder can be taken away with the rest.
    closed(&plans, 0o755);
}

// On a store that folds case an id spelt another way opens the quest's
// folder and is in no index: the log wrote each spelling an asker tried.
#[test]
fn a_quest_the_index_doesnt_hold_is_logged_by_no_spelling_of_its_askers() {
    let (dir, _) = hovering();
    let elsewhere = tempfile::tempdir().expect("a temporary folder");
    // An index of another store, which holds none of this one's.
    let index = Arc::new(Hyphae::at(Some(elsewhere.path().to_owned())));
    let documents = Documents::of(Some(dir.path().to_owned()), index);
    assert_eq!(
        documents.got("tern", KESTRL, PLAN),
        Err("this node's store holds that hypha and its index doesn't; ask again".to_owned())
    );
    assert_eq!(
        crate::lines::said(),
        ["mycelium: tern asked for a document of a hypha its index doesn't hold"],
        "the id is its asker's spelling until the index holds it"
    );
}

// The four askers whose reads were under way waited on a store that
// stopped answering for as long as it did; only the wait for a turn
// was bounded.
#[test]
fn an_ask_whose_read_doesnt_end_is_told_to_ask_again_and_its_turn_is_held_until_it_does() {
    // One thread to read on, so a read can be held from starting as a
    // store that stopped answering holds one from ending.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .max_blocking_threads(1)
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let (_dir, mut documents) = hovering();
        documents.patience = Duration::from_millis(50);
        let documents = Arc::new(documents);
        let every = documents.reading.available_permits();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let stalled = tokio::task::spawn_blocking(move || {
            // Ends once the test lets go of its end.
            let _ = held.recv();
        });
        let plan = Some(PLAN.to_owned());
        let ask = Arc::clone(&documents).asked("tern".to_owned(), KESTRL.to_owned(), plan);
        let slow = tokio::time::timeout(PATIENCE, ask)
            .await
            .expect("an ask is answered while its read is held");
        assert_eq!(
            slow,
            Err("the store of hyphae is slow to answer; ask again".to_owned()),
            "an ask whose read doesn't end is answered, and waits on no store for good"
        );
        assert_eq!(
            documents.reading.available_permits(),
            every - 1,
            "its turn goes with its read, which hasn't ended"
        );
        assert_eq!(
            crate::lines::said(),
            [
                "mycelium: tern asked for a document the store of hyphae was slow to give, and was \
                 told to ask again"
            ],
            "and the log says who was told so, naming nothing it asked for"
        );
        // A record asked alone waits no longer on such a store, and
        // the log says a record was asked for.
        let ask = Arc::clone(&documents).asked("tern".to_owned(), KESTRL.to_owned(), None);
        let slow = tokio::time::timeout(PATIENCE, ask)
            .await
            .expect("an ask is answered while its read is held");
        assert_eq!(
            slow,
            Err("the store of hyphae is slow to answer; ask again".to_owned())
        );
        assert_eq!(
            crate::lines::said().last().map(String::as_str),
            Some(
                "mycelium: tern asked for a hypha's record the store of hyphae was slow to give, \
                 and was told to ask again"
            ),
            "a record is said as a record"
        );
        drop(release);
        stalled.await.expect("the held thread ends");
        let every = u32::try_from(every).expect("a few");
        let turns = tokio::time::timeout(PATIENCE, documents.reading.acquire_many(every))
            .await
            .expect("the read ended and gave its turn back")
            .expect("the turns");
        drop(turns);
    });
}
