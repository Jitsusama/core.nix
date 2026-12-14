//! One document of one quest, held to the terms it is sent on: what is
//! opened, what is kept and why, what the log says, and what an ask is
//! told where the node can't know.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{Documents, MOST_SENT, file_in, folder_in, root_at, sent, shape_of};
use crate::node::hyphae::Hyphae;
use crate::wire::{Document, Kept};

mod attached;
mod below;
mod closed;
mod open;
mod pieces;
mod readers;
mod record;

pub(super) const KESTRL: &str = "QEST-20261116-KESTRL";

pub(super) const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

pub(super) const HOVERS: &str =
    "# Hover Over the Field\n\n- [x] lift\n- [ ] the plan's own words\n";

/// Writes `text` at `relative` in `store`, making its folders.
pub(super) fn write(store: &Path, relative: &str, text: impl AsRef<[u8]>) {
    let path = store.join(relative);
    fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
    fs::write(path, text).expect("written");
}

/// The documents of the store at `store`, with an index of its own.
fn documents_of(store: &Path) -> Documents {
    let store = Some(store.to_owned());
    Documents::of(store.clone(), Arc::new(Hyphae::at(store)))
}

/// A store holding kestrel's quest, its README opening with `front`
/// and its plan saying `plan`, and that store's documents.
pub(super) fn kept(front: &str, plan: impl AsRef<[u8]>) -> (tempfile::TempDir, Documents) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let readme = format!("{front}# Teach Kestrel to Hover\n\nKestrel learns to hover.\n");
    write(dir.path(), &format!("{KESTRL}/README.md"), &readme);
    write(dir.path(), &format!("{KESTRL}/{PLAN}"), plan);
    let documents = documents_of(dir.path());
    (dir, documents)
}

/// A store holding kestrel's quest, active, with its plan.
pub(super) fn hovering() -> (tempfile::TempDir, Documents) {
    kept("---\nstatus: active\n---\n", HOVERS)
}

/// What tern is answered asking `documents` for kestrel's `name`.
pub(super) fn asked(documents: &Documents, name: &str) -> Result<Document, String> {
    documents
        .got("tern", KESTRL, name)
        .map(|hypha| hypha.document.expect("what was asked for"))
}

/// What an ask for kestrel's `name` finds in `store`, where the index
/// held `record` for it: the document, or the refusal's words.
pub(super) fn found(store: &Path, record: Option<&Value>, name: &str) -> Result<Document, String> {
    sent(store, record.cloned(), KESTRL, Some(name))
        .map(|sent| sent.answer().document.expect("what was asked for"))
        .map_err(|missing| missing.said().to_owned())
}

/// Letters and digits such as a token's body is made of, put together
/// here so that no line of this file reads as a token to whatever
/// scans what is pushed.
fn letters() -> String {
    "a1B2c3".repeat(6)
}

/// A token as a service mints one, told by nothing but its prefix.
pub(super) fn minted() -> String {
    format!("kes_{}", letters())
}

#[test]
fn a_document_its_hypha_names_is_sent_whole_with_the_quests_record() {
    let (dir, documents) = hovering();
    write(dir.path(), &format!("{KESTRL}/JOURNEY.md"), "- lifted\n");
    let got = documents.got("tern", KESTRL, PLAN).expect("its plan");
    assert_eq!(got.document, Some(Document::Said(HOVERS.to_owned())));
    assert_eq!(
        (
            &got.record["id"],
            &got.record["title"],
            &got.record["status"]
        ),
        (
            &Value::from(KESTRL),
            &Value::from("Teach Kestrel to Hover"),
            &Value::from("active")
        ),
        "the quest's record comes with it: {}",
        got.record
    );
    assert_eq!(
        asked(&documents, "JOURNEY.md"),
        Ok(Document::Said("- lifted\n".to_owned()))
    );
    let readme = asked(&documents, "README.md").expect("its README");
    assert!(
        matches!(&readme, Document::Said(text) if text.ends_with("learns to hover.\n")),
        "its README is sent whole: {readme:?}"
    );
}

#[test]
fn only_a_document_its_hypha_names_is_ever_opened() {
    let (dir, documents) = hovering();
    write(
        dir.path(),
        &format!("{KESTRL}/attachments/notes.md"),
        "a note",
    );
    write(dir.path(), &format!("{KESTRL}/sessions/rower.md"), "a log");
    write(dir.path(), &format!("{KESTRL}/memory/facts.md"), "a fact");
    write(dir.path(), &format!("{KESTRL}/scratch/tmp.md"), "a draft");
    write(dir.path(), "outside.md", "outside the quest");
    for name in [
        "attachments/notes.md",
        "sessions/rower.md",
        "memory/facts.md",
        "scratch/tmp.md",
        "../outside.md",
        "plans/../README.md",
        "plans/../../outside.md",
        "/etc/hostname",
        "plans",
        "",
    ] {
        assert_eq!(
            asked(&documents, name),
            Err("the quest's hypha names no such document".to_owned()),
            "{name} is no document its hypha names"
        );
    }
    for quest in [
        "QEST-20261116-OSPREY",
        "..",
        "",
        "QEST/../QEST-20261116-KESTRL",
    ] {
        assert_eq!(
            documents.got("tern", quest, "README.md"),
            Err("this node holds no such quest".to_owned()),
            "{quest} is no quest this node holds"
        );
    }
    let sharing_none = Documents::of(None, Arc::new(Hyphae::at(None)));
    assert_eq!(
        sharing_none.got("tern", KESTRL, "README.md"),
        Err("this node holds no such quest".to_owned()),
        "a node that shares no store holds none"
    );
}

#[test]
fn a_document_swapped_for_a_link_or_a_pipe_once_its_hypha_named_it_is_never_opened() {
    let (dir, documents) = hovering();
    let got = documents.got("tern", KESTRL, PLAN).expect("its plan");
    let record = Some(&got.record);
    let quest = dir.path().join(KESTRL);
    let plans = quest.join("plans");
    let gone = Err("the quest's hypha names no such document".to_owned());
    write(dir.path(), "elsewhere/PLAN-20261116-HOVERS.md", "elsewhere");
    // A quest in all but where it is, so a link followed to it would
    // be answered with what it holds.
    write(dir.path(), "elsewhere/README.md", "# Elsewhere\n");
    // Each swap is asked for with the record the index held before it,
    // as an ask is that lands before the next look.
    fs::remove_dir_all(&plans).expect("its plans go");
    symlink(dir.path().join("elsewhere"), &plans).expect("a link");
    assert_eq!(
        found(dir.path(), record, PLAN),
        gone,
        "a folder swapped for a link leads nowhere"
    );
    fs::remove_file(&plans).expect("the link goes");
    fs::create_dir(&plans).expect("its plans again");
    symlink(
        dir.path().join("elsewhere/PLAN-20261116-HOVERS.md"),
        quest.join(PLAN),
    )
    .expect("a link");
    assert_eq!(
        found(dir.path(), record, PLAN),
        gone,
        "a document swapped for a link leads nowhere"
    );
    fs::remove_file(quest.join(PLAN)).expect("the link goes");
    let made = std::process::Command::new("mkfifo")
        .arg(quest.join(PLAN))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo made no pipe: {made}");
    assert_eq!(
        found(dir.path(), record, PLAN),
        gone,
        "a document swapped for a pipe is no document, and is waited on by nobody"
    );
    fs::remove_dir_all(&quest).expect("the quest goes");
    symlink(dir.path().join("elsewhere"), &quest).expect("a link");
    assert_eq!(
        found(dir.path(), record, "README.md"),
        Err("this node holds no such quest".to_owned()),
        "a quest's folder swapped for a link is no quest"
    );
    // And each name is opened from the folder holding it, as what it is.
    let root = root_at(dir.path())
        .expect("the store reads")
        .expect("the store");
    assert!(
        matches!(folder_in(&root, KESTRL), Ok(None)),
        "a link to a folder is opened as no folder"
    );
    let elsewhere = folder_in(&root, "elsewhere")
        .expect("the store reads")
        .expect("a folder");
    assert!(
        matches!(file_in(&elsewhere, "PLAN-20261116-HOVERS.md"), Ok(Some(_))),
        "the file itself is opened where it is"
    );
    symlink(
        "PLAN-20261116-HOVERS.md",
        dir.path().join("elsewhere/linked.md"),
    )
    .expect("a link");
    assert!(
        matches!(file_in(&elsewhere, "linked.md"), Ok(None)),
        "a link to a file is opened as no file"
    );
}

#[test]
fn a_quest_the_store_holds_is_never_said_to_be_gone_where_the_node_cant_know() {
    let (dir, documents) = hovering();
    let got = documents.got("tern", KESTRL, PLAN).expect("its plan");
    // A look under way, or a quest past the most the index holds: the
    // store holds it and the index has no record of it.
    assert_eq!(
        found(dir.path(), None, PLAN),
        Err("this node's store holds that quest and its index doesn't; ask again".to_owned()),
        "a quest the index doesn't hold yet isn't said to be gone"
    );
    assert_eq!(
        found(&dir.path().join("nowhere"), None, PLAN),
        Err("this node holds no such quest".to_owned()),
        "a store that isn't there holds none, which is a word on what it holds"
    );
    // A name that isn't there is absent, and one that can't be looked
    // for is no word that its document is gone.
    let named = |name: &str| {
        let mut record = got.record.clone();
        record["documents"] = serde_json::json!([{"name": name, "size": 1}]);
        record
    };
    let long = format!("plans/{}.md", "a".repeat(300));
    assert_eq!(
        found(dir.path(), Some(&named(&long)), &long),
        Err("the quest's hypha names no such document".to_owned()),
        "a name too long to be a file's is absent"
    );
    let unasked = "plans/a\u{0}b.md";
    assert_eq!(
        found(dir.path(), Some(&named(unasked)), unasked),
        Err("the quest store can't be read now; ask again".to_owned()),
        "a failure that isn't absence is said as one"
    );
    // The store is there and is no folder, so nothing says what it holds.
    let store = dir.path().join("a-file");
    fs::write(&store, "no folder").expect("a file");
    let index = Arc::new(Hyphae::at(Some(dir.path().to_owned())));
    let unread = Documents::of(Some(store), index);
    assert_eq!(
        unread.got("tern", KESTRL, PLAN),
        Err("the quest store can't be read now; ask again".to_owned()),
        "a store that can't be read isn't said to hold no such quest"
    );
    let said = crate::lines::said();
    assert!(
        said.last().is_some_and(|line| line.starts_with(
            "mycelium: tern asked for a document while the quest store can't be read: "
        )),
        "and the log says why: {said:?}"
    );
}

#[test]
fn a_document_holding_something_shaped_like_a_token_is_kept() {
    let token = minted();
    let (dir, documents) = kept("", format!("# Push\n\nPush with {token} for now.\n"));
    assert_eq!(asked(&documents, PLAN), Ok(Document::Kept(Kept::Token)));
    // One named for what it holds is kept whatever it says.
    write(
        dir.path(),
        &format!("{KESTRL}/research/the-tokens.md"),
        "# Nothing Here\n",
    );
    write(
        dir.path(),
        &format!("{KESTRL}/research/RSCH-20261116-FIELDS.md"),
        "# Fields\n\nMain is at 77e9b7aec0541c5d4e2f8a9b6c3d7e1f0a2b4c6d.\n",
    );
    let documents = documents_of(dir.path());
    assert_eq!(
        asked(&documents, "research/the-tokens.md"),
        Ok(Document::Kept(Kept::Token)),
        "a document named for its tokens is kept"
    );
    assert!(
        matches!(
            asked(&documents, "research/RSCH-20261116-FIELDS.md"),
            Ok(Document::Said(_))
        ),
        "a document naming a commit is sent"
    );
}

#[test]
fn each_shape_of_token_is_told_and_what_a_plan_names_isnt() {
    let letters = letters();
    let begin = "-----BEGIN";
    for (shape, held) in [
        ("a token minted with a prefix", minted()),
        (
            "a token told by how it opens",
            format!("github_pat_{}_{letters}", &letters[..22]),
        ),
        ("a token told by how it opens", format!("ghp_{letters}")),
        (
            "a token minted with a prefix",
            format!("shpat_{}", "0a1b2c3d".repeat(4)),
        ),
        ("a private key", format!("{begin} OPENSSH PRIVATE KEY-----")),
        ("a private key", format!("{begin} PRIVATE KEY-----")),
        (
            "a private key",
            format!("{begin} PGP PRIVATE KEY BLOCK-----"),
        ),
        ("a token told by how it opens", format!("key: sk-{letters}")),
        (
            "a token told by how it opens",
            format!("sk-ant-api03-{letters}"),
        ),
        (
            "a token told by how it opens",
            format!("sk_live_{}", &letters[..24]),
        ),
        (
            "a token told by how it opens",
            format!("xoxb-{}", &letters[..12]),
        ),
        (
            "a token told by how it opens",
            format!("AKIA{}", "Q7".repeat(8)),
        ),
        (
            "a token told by how it opens",
            format!("ASIA{}", "Q7".repeat(8)),
        ),
        ("a token told by how it opens", format!("AIza{letters}")),
        (
            "a token told by how it opens",
            format!("glpat-{}", &letters[..20]),
        ),
        (
            "a token told by how it opens",
            format!("pypi-{}", &letters[..20]),
        ),
        (
            "a token told by how it opens",
            format!("AGE-SECRET-KEY-1{}", "Q7".repeat(10)),
        ),
        (
            "a signed web token",
            format!("eyJ{letters}.eyJ{letters}.{letters}"),
        ),
        (
            "what a request's header carries",
            format!("Authorization: Bearer {letters}"),
        ),
        (
            "what a request's header carries",
            format!("Authorization: Basic {letters}=="),
        ),
        (
            "an address carrying a password",
            format!("https://rower:{}@forge.example/kestrel.git", &letters[..8]),
        ),
        (
            "an address carrying a password",
            format!("redis://:{}@cache.example:6379/0", &letters[..8]),
        ),
        (
            "an address carrying a password",
            format!("https://{}@forge.example/kestrel.git", &letters[..24]),
        ),
    ] {
        assert_eq!(shape_of(&held), Some(shape), "a token's shape: {held}");
        assert_eq!(
            shape_of(&format!("# Notes\n\nIt was `{held}`, once.\n")),
            Some(shape),
            "a token's shape among words: {held}"
        );
    }
    for plain in [
        "Main is at 77e9b7aec0541c5d4e2f8a9b6c3d7e1f0a2b4c6d now.",
        "sha256 15406bc57a11594cf2c5aa1f92dd0fa46e7589c41cb8dad49d6599780001082a",
        "/nix/store/r48jpk6iz81nlhm70rdfkibj8gphfjmj-kestrel-1.5.2/bin/kestrel",
        "a_node_lists_and_gets_the_quests_its_store_holds_and_tells_a_watch_of_one_made",
        "ssh://rower@tern.example:22/kestrel.git and https://tern.example/a:b@c",
        "the task-list asks for a bearer of good news, eyJ or not",
        "a basic understanding-of-the-whole-protocol-v2 is enough to risk-it",
        "-----BEGIN CERTIFICATE-----",
        "-----BEGIN PGP PUBLIC KEY BLOCK-----",
        "QEST-20261116-KESTRL plans/PLAN-20261116-HOVERS.md",
    ] {
        assert_eq!(shape_of(plain), None, "no token's shape: {plain}");
    }
}

#[test]
fn each_shape_is_told_from_its_least_length_and_not_one_short() {
    // What each opens with, the letters that follow it, and the least
    // of them that make it a token.
    let digits = "a1B2c3".repeat(8);
    let capitals = "Q7".repeat(20);
    for (opens, body, least) in [
        ("ghp_", &digits, 30),
        ("sk-", &digits, 20),
        ("sk_live_", &digits, 16),
        ("sk_test_", &digits, 16),
        ("rk_live_", &digits, 16),
        ("rk_test_", &digits, 16),
        ("xoxp-", &digits, 10),
        ("AKIA", &capitals, 16),
        ("ASIA", &capitals, 16),
        ("AIza", &digits, 35),
        ("ya29.", &digits, 20),
        ("glpat-", &digits, 20),
        ("pypi-", &digits, 20),
        ("AGE-SECRET-KEY-1", &capitals, 20),
        ("Bearer ", &digits, 20),
        ("basic ", &digits, 20),
        ("https://", &digits, 20),
    ] {
        let ends = if opens == "https://" {
            "@tern.example"
        } else {
            ""
        };
        let token = format!("{opens}{}{ends}", &body[..least]);
        assert!(shape_of(&token).is_some(), "a token at its least: {token}");
        let short = format!("{opens}{}{ends}", &body[..least - 1]);
        assert_eq!(shape_of(&short), None, "one short of it is none: {short}");
        // None is told from the middle of a word.
        let within = format!("re{token}");
        assert_eq!(
            shape_of(&within).is_some(),
            ["ghp_", "https://"].contains(&opens),
            "only a prefix's token and an address are told within a word: {within}"
        );
    }
    // A prefix's token holds both letters and digits, where the prefix
    // is no forge's own; a header's holds a digit; a signed token has
    // two parts.
    let letters = "aBcDeF".repeat(6);
    for plain in [
        format!("rev_{letters}"),
        format!("rev_{}", "123456".repeat(6)),
        format!("Bearer {letters}"),
        format!("eyJ{letters}.{letters}"),
        format!("eyJ{letters} eyJ{letters}"),
        format!("eyJ{}.eyJ{}", &letters[..6], &letters[..6]),
    ] {
        assert_eq!(shape_of(&plain), None, "no token's shape: {plain}");
    }
}

#[test]
fn a_document_built_against_the_shapes_is_judged_in_one_walk() {
    // Each opens a shape again and again and never ends one, so a judge
    // that walked on from every opening would walk the text its own
    // length of times over: some ten thousand million steps.
    let most = usize::try_from(MOST_SENT).expect("a length");
    let token = minted();
    for opening in [
        "eyJ-", "eyJ", "://", "://a:", "a_", "bearer ", "basic ", ":",
    ] {
        let mut built = opening.repeat(most / opening.len());
        built.truncate(most - token.len() - 1);
        assert_eq!(shape_of(&built), None, "{opening} alone is no token");
        built.push(' ');
        built.push_str(&token);
        let began = Instant::now();
        assert_eq!(
            shape_of(&built),
            Some("a token minted with a prefix"),
            "a token after {opening} over and over is still told"
        );
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "{opening} over and over is judged in one walk: {:?}",
            began.elapsed()
        );
    }
}

#[test]
fn a_document_past_the_most_sent_is_kept_and_never_cut() {
    let most = usize::try_from(MOST_SENT).expect("a length");
    let (dir, documents) = kept("", "a".repeat(most));
    assert_eq!(
        asked(&documents, PLAN),
        Ok(Document::Said("a".repeat(most))),
        "one of the most sent is sent whole"
    );
    drop(dir);
    let (dir, documents) = kept("", "a".repeat(most + 1));
    assert_eq!(asked(&documents, PLAN), Ok(Document::Kept(Kept::Long)));
    drop(dir);
    // One too long is said to be long, whatever else it holds: it is
    // read no further than the most sent.
    let (_dir, documents) = kept("", format!("{} {}", minted(), "a".repeat(most)));
    assert_eq!(asked(&documents, PLAN), Ok(Document::Kept(Kept::Long)));
}

#[test]
fn a_document_that_isnt_text_is_refused_and_never_sent_as_if_it_were() {
    let (_dir, documents) = kept("", [b'#', b' ', 0xff, 0xfe, b'\n']);
    assert_eq!(
        asked(&documents, PLAN),
        Err("the document isn't text".to_owned())
    );
    assert_eq!(
        crate::lines::said(),
        [format!(
            "mycelium: tern asked for {KESTRL}'s {PLAN}, which isn't text"
        )]
    );
}

#[test]
fn a_quest_marked_to_keep_its_documents_home_is_answered_by_its_record_alone() {
    for front in [
        "---\nstatus: active\ndocuments: home\n---\n",
        "---\ndocuments: \"home\" # until it lands\n---\n",
        // As the index reads front matter: after a mark of byte order,
        // after blank lines.
        "\u{feff}---\ndocuments: home\n---\n",
        "\n  \n---\ndocuments: home\n---\n",
        "\u{feff}\n---\r\ndocuments: home\r\n---\r\n",
        // A mark misspelt is a mark still.
        "---\nDocuments: Home\n---\n",
        "---\ndocuments: hmoe\n---\n",
        "---\ndocuments : anywhere\n---\n",
        // Its front matter never closes, so what it says can't be known.
        "---\nstatus: active\n",
    ] {
        let (_dir, documents) = kept(front, HOVERS);
        for name in [PLAN, "README.md", "plans/PLAN-20261116-NOSUCH.md"] {
            let got = documents.got("tern", KESTRL, name).expect("its record");
            assert_eq!(
                (&got.record["id"], &got.document),
                (&Value::from(KESTRL), &Some(Document::Kept(Kept::Home))),
                "{name} of a quest opening {front:?} stays home"
            );
        }
    }
    for front in [
        "---\nstatus: active\n---\n",
        "---\ndocuments:\n---\n",
        "---\ndocuments: null\nstatus: active\n---\n",
        "",
        "documents: home\n\n",
    ] {
        let (_dir, documents) = kept(front, HOVERS);
        assert_eq!(
            asked(&documents, PLAN),
            Ok(Document::Said(HOVERS.to_owned())),
            "a quest opening {front:?} says no word for its documents"
        );
    }
    // A README caught with nothing in it says nothing either way.
    let (dir, documents) = hovering();
    assert!(asked(&documents, PLAN).is_ok(), "sent while it says so");
    let record = documents
        .got("tern", KESTRL, PLAN)
        .expect("its plan")
        .record;
    write(dir.path(), &format!("{KESTRL}/README.md"), "");
    assert_eq!(
        found(dir.path(), Some(&record), PLAN),
        Ok(Document::Kept(Kept::Home)),
        "an empty README keeps its quest's documents home"
    );
}

#[test]
fn the_log_says_who_asked_for_which_and_never_what_it_held_or_what_an_asker_made_up() {
    let (dir, documents) = hovering();
    write(
        dir.path(),
        &format!("{KESTRL}/research/RSCH-20261116-PUSHES.md"),
        minted(),
    );
    write(
        dir.path(),
        &format!("{KESTRL}/research/RSCH-20261116-LENGTH.md"),
        "a".repeat(usize::try_from(MOST_SENT).expect("a length") + 1),
    );
    write(
        dir.path(),
        "QEST-20261116-TERNS1/README.md",
        "---\ndocuments: home\n---\n# Fish\n",
    );
    let tern = "the node of tern";
    let made_up = "attachments/\u{1b}[2Jnotes.md";
    let _ = documents.got(tern, KESTRL, PLAN);
    let _ = documents.got(tern, KESTRL, "research/RSCH-20261116-PUSHES.md");
    let _ = documents.got(tern, KESTRL, "research/RSCH-20261116-LENGTH.md");
    let _ = documents.got(tern, KESTRL, made_up);
    let _ = documents.got(tern, "QEST-20261116-TERNS1", made_up);
    let _ = documents.got(tern, "QEST-20261116-MADEUP", PLAN);
    let _ = documents.got(tern, "../\u{1b}[2J", PLAN);
    // The same asked again within the minute is said the once.
    let _ = documents.got(tern, KESTRL, PLAN);
    let _ = documents.got(tern, "QEST-20261116-ABSENT", PLAN);
    let said = crate::lines::said();
    assert_eq!(
        said,
        [
            format!("mycelium: {tern} asked for {KESTRL}'s {PLAN}, which was sent"),
            format!(
                "mycelium: {tern} asked for {KESTRL}'s research/RSCH-20261116-PUSHES.md, kept since it holds something shaped like a token: a token minted with a prefix"
            ),
            format!(
                "mycelium: {tern} asked for {KESTRL}'s research/RSCH-20261116-LENGTH.md, kept since it is past 262144 bytes"
            ),
            format!("mycelium: {tern} asked for a document {KESTRL} doesn't name"),
            format!(
                "mycelium: {tern} asked for a document of QEST-20261116-TERNS1, which keeps its documents home"
            ),
            format!("mycelium: {tern} asked for a quest this node doesn't hold"),
        ],
        "each ask is one line of who and which, said once a minute"
    );
    let said = said.join("\n");
    assert!(
        !said.contains("the plan's own words")
            && !said.contains(&minted())
            && !said.contains("MADEUP")
            && !said.contains("notes.md"),
        "no line says what a document held or what its asker made up: {said}"
    );
}

#[test]
fn a_reason_to_keep_a_document_that_a_reader_doesnt_know_is_read_as_kept() {
    // As a later node may answer an earlier asker.
    let later = serde_json::json!({"Kept": "Sealed"});
    let read = serde_json::from_value::<Document>(later);
    assert!(
        matches!(read, Ok(Document::Kept(_))),
        "a reason not known is still kept: {read:?}"
    );
    let known = serde_json::json!({"Kept": "Home"});
    assert_eq!(
        serde_json::from_value::<Document>(known).ok(),
        Some(Document::Kept(Kept::Home)),
        "and one known is read as itself"
    );
    // The ask and its answer, as PROTOCOL.md writes them.
    let asked = r#"{"Hypha":{"quest":"QEST-20261116-KESTRL","document":"README.md"}}"#;
    let read = serde_json::from_str::<crate::wire::Request>(asked).expect("the ask");
    assert_eq!(
        serde_json::to_string(&read).expect("written again"),
        asked,
        "the ask is written as it is read"
    );
    let sent = crate::wire::Hypha {
        record: serde_json::json!({"id": KESTRL}),
        document: Some(Document::Said("- lifted\n".to_owned())),
    };
    let answer: crate::wire::Reply = Ok(crate::wire::Response::Hypha(Box::new(sent)));
    assert_eq!(
        serde_json::to_string(&answer).expect("the answer"),
        r#"{"Ok":{"Hypha":{"record":{"id":"QEST-20261116-KESTRL"},"document":{"Said":"- lifted\n"}}}}"#,
        "and so is its answer"
    );
    // And those of a record asked for alone, which name no document.
    let asked = r#"{"Hypha":{"quest":"QEST-20261116-KESTRL"}}"#;
    let read = serde_json::from_str::<crate::wire::Request>(asked).expect("the ask");
    assert_eq!(
        serde_json::to_string(&read).expect("written again"),
        asked,
        "an ask that names no document is written as it is read"
    );
    // A document said as null, or under a key the socket doesn't know,
    // names none either, as every key left out of an ask reads.
    for said in [
        r#"{"Hypha":{"quest":"QEST-20261116-KESTRL","document":null}}"#,
        r#"{"Hypha":{"quest":"QEST-20261116-KESTRL","Document":"README.md"}}"#,
    ] {
        let read = serde_json::from_str::<crate::wire::Request>(said).expect("the ask");
        assert_eq!(
            serde_json::to_string(&read).expect("written again"),
            asked,
            "{said} names no document"
        );
    }
    let answer = r#"{"Ok":{"Hypha":{"record":{"id":"QEST-20261116-KESTRL"}}}}"#;
    let read = serde_json::from_str::<crate::wire::Reply>(answer).expect("the answer");
    assert_eq!(
        serde_json::to_string(&read).expect("written again"),
        answer,
        "and so is its answer"
    );
}

#[tokio::test]
async fn a_document_is_read_in_its_turn_and_an_ask_that_finds_none_is_told_to_ask_again() {
    let (_dir, documents) = hovering();
    let mut documents = Arc::new(documents);
    // The first ask makes the index's first look on a thread begun for
    // it, so it is given the patience a node gives, not the test's.
    let plan = Some(PLAN.to_owned());
    let first = Arc::clone(&documents).asked("tern".to_owned(), KESTRL.to_owned(), plan);
    let sent = first.await.expect("its plan");
    assert_eq!(sent.document, Some(Document::Said(HOVERS.to_owned())));
    let patient = documents.patience;
    let alone = Arc::get_mut(&mut documents).expect("the read let go of them");
    alone.patience = Duration::from_millis(50);
    let ask = |asker: &str| {
        let plan = Some(PLAN.to_owned());
        Arc::clone(&documents).asked(asker.to_owned(), KESTRL.to_owned(), plan)
    };
    // A store that stopped answering holds every turn it was given.
    let turns = Arc::clone(&documents.reading);
    let held = turns
        .acquire_many(u32::try_from(turns.available_permits()).expect("a few"))
        .await
        .expect("the turns");
    assert_eq!(
        ask("osprey").await,
        Err("this node is reading as many documents as it reads at once; ask again".to_owned()),
        "an ask that finds no turn is answered, and waits on nobody for good"
    );
    drop(held);
    // A read that must end is given the patience a node gives.
    let alone = Arc::get_mut(&mut documents).expect("the asks let go of them");
    alone.patience = patient;
    let plan = Some(PLAN.to_owned());
    let again = Arc::clone(&documents).asked("osprey".to_owned(), KESTRL.to_owned(), plan);
    let sent = again.await.expect("its plan, once a turn is free");
    assert_eq!(sent.document, Some(Document::Said(HOVERS.to_owned())));
}
