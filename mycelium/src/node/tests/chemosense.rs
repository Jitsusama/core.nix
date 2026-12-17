//! Which of a node's quests say an ask's words, asked at its socket
//! as a client's line: a chemosense, answered of this machine's own
//! records with a passage of each, on the terms a document is sent
//! on and no others.

use super::*;

/// kestrel's quest, whose README says why a repack is stopped.
const KESTRL: &str = "QEST-20261116-KESTRL";

/// osprey's quest, which says other things.
const OSPREY: &str = "QEST-20261117-OSPREY";

/// What kestrel's README says.
const STOPPED: &str = "---\nstatus: active\n---\n# Teach Kestrel to Hover\n\nThe night repack \
                       of world is stopped since the grant ran out.\n";

/// A node named skiff sharing a store that holds each of `files`, by
/// its path from the store and its text; what keeps it running, and
/// its socket.
fn sharing(files: &[(&str, &str)]) -> (tempfile::TempDir, impl Sized + use<>, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let quests = dir.path().join("quests");
    for (path, text) in files {
        let file = quests.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("its folder");
        fs::write(file, text).expect("written");
    }
    let places = Places {
        quests,
        scratch: dir.path().join("scratch"),
        home: dir.path().to_owned(),
        state: dir.path().join("state"),
    };
    let store = Memory::default();
    let node = node_sharing(
        &store,
        "skiff",
        Vec::<Piped>::new(),
        None,
        &socket,
        Some(places),
    );
    (dir, node, socket)
}

/// What the node at `socket` answers `line`, a client's line written
/// as its text, so a node from before the ask refuses it here as it
/// would anywhere.
pub(super) async fn answers(socket: &Path, line: Value) -> Value {
    use std::io::{BufRead, Write};
    let socket = socket.to_owned();
    let asking = move || {
        let mut node = std::os::unix::net::UnixStream::connect(socket).expect("a client connects");
        node.write_all(format!("{line}\n").as_bytes())
            .expect("the client asks");
        let mut answer = String::new();
        (io::BufReader::new(&node).read_line(&mut answer)).expect("the node answers");
        serde_json::from_str(&answer).expect("its answer is a reply")
    };
    tokio::task::spawn_blocking(asking)
        .await
        .expect("the client asks")
}

/// What skiff's node at `socket` says of its own records to an ask
/// for `words`, `most` rows at the most.
async fn said(socket: &Path, words: &[&str], most: u64) -> Value {
    let reply = answers(
        socket,
        json!({"Chemosense": {"words": words, "most": most}}),
    )
    .await;
    let machines = reply["Ok"]["Chemosense"]["machines"].clone();
    assert_eq!(
        machines.as_array().map(Vec::len),
        Some(1),
        "the node answers of one machine, its own, not {reply}"
    );
    assert_eq!(
        machines[0]["machine"], "skiff",
        "under its own name: {reply}"
    );
    machines[0]["said"].clone()
}

// A cell that lacks context has no file of the quest that holds it,
// so it can't search for it. A node is asked which of its quests say a
// need's words, and names the quest and the document with the
// passage that says them, and how many quests it read and how many
// say each word, for whoever ranks the rows.
#[tokio::test]
async fn a_node_names_the_quest_whose_record_says_the_words_with_its_passage() {
    let dives = "# Ospreys Dive\n\nThey dive at night.\n";
    let (_dir, _node, socket) = sharing(&[
        (&format!("{KESTRL}/README.md"), STOPPED),
        (&format!("{OSPREY}/README.md"), dives),
    ]);

    let said = said(&socket, &["night", "repack"], 5).await;

    assert_eq!(
        said["rows"],
        json!([{
            "quest": KESTRL, "title": "Teach Kestrel to Hover", "document": "README.md",
            "passage": "--- status: active --- # Teach Kestrel to Hover The night repack of \
                        world is stopped since the grant ran out.",
        }]),
        "the one quest that says both, its passage on one line"
    );
    assert_eq!(
        (&said["quests"], &said["saying"], said.get("more")),
        (&json!(2), &json!([2, 1]), None),
        "both quests were read, two say night and one repack, and none is left out: {said}"
    );
}

// A quest that keeps its documents home is matched for nobody: were
// its id said to an ask whose words it holds, twelve words an ask
// would read its text out by yes and no. It is counted, and the
// count is the same whatever is asked.
#[tokio::test]
async fn a_quest_that_keeps_its_documents_home_is_matched_for_nobody_and_only_counted() {
    let home = format!("---\ndocuments: home\n---\n{STOPPED}");
    let (_dir, _node, socket) = sharing(&[(&format!("{KESTRL}/README.md"), &home)]);

    let held = said(&socket, &["night", "repack"], 5).await;
    let other = said(&socket, &["unsaid", "anywhere"], 5).await;

    assert_eq!(
        (
            &held["rows"],
            &held["quests"],
            &held["saying"],
            held.get("more")
        ),
        (&json!([]), &json!(0), &json!([0, 0]), None),
        "nothing of it is said to an ask whose words it holds: {held}"
    );
    assert_eq!(
        (&held["kept_home"], &other["kept_home"]),
        (&json!(1), &json!(1)),
        "and it is counted alike whatever is asked"
    );
}

// A word of joined parts is said where its parts stand one after
// another, joined or a blank apart, and without case, so «pr-42» is
// said by «PR 42»; a part alone says none of it.
#[tokio::test]
async fn a_word_of_joined_parts_is_said_joined_or_a_blank_apart_without_case() {
    let (_dir, _node, socket) = sharing(&[
        (
            &format!("{KESTRL}/README.md"),
            "# Hover\n\nPR 42 landed the hover.\n",
        ),
        (
            &format!("{OSPREY}/README.md"),
            "# Dive\n\nThe dive is pr_42 too.\n",
        ),
        (
            "QEST-20261118-TERNS1/README.md",
            "# Fish\n\nA PR of 42 lines.\n",
        ),
    ]);

    let said = said(&socket, &["pr-42"], 5).await;

    let quests: Vec<&str> = (said["rows"].as_array().into_iter().flatten())
        .filter_map(|row| row["quest"].as_str())
        .collect();
    assert_eq!(
        quests.len(),
        2,
        "two quests say it, and the third only its parts: {said}"
    );
    assert!(
        quests.contains(&KESTRL) && quests.contains(&OSPREY),
        "{quests:?}"
    );
}

// A journey's days are read, on a document's terms, and what a hypha
// names no document of is not: no scratch, no memory, no other
// attachment.
#[tokio::test]
async fn a_journeys_day_is_read_and_what_is_no_document_never() {
    let day = "attachments/journey/2026-12-16-from-skiff.md";
    let (_dir, _node, socket) = sharing(&[
        (&format!("{KESTRL}/README.md"), "# Hover\n"),
        (
            &format!("{KESTRL}/{day}"),
            "- the gust sheared the tether at dusk\n",
        ),
        (
            &format!("{KESTRL}/memory/chart.md"),
            "a ledger of thermals and updrafts\n",
        ),
        (
            &format!("{KESTRL}/attachments/notes.md"),
            "a ledger of thermals and updrafts\n",
        ),
    ]);

    let journey = said(&socket, &["gust", "tether"], 5).await;
    let scratch = said(&socket, &["thermals", "updrafts"], 5).await;

    assert_eq!(
        (
            &journey["rows"][0]["quest"],
            &journey["rows"][0]["document"]
        ),
        (&json!(KESTRL), &json!(day)),
        "the day of its journey is named: {journey}"
    );
    assert_eq!(
        scratch["rows"],
        json!([]),
        "and nothing else of the quest's folder is read"
    );
}

// A document an ask by name would keep is passed over, and counted
// alike whatever is asked: a count that moved with the words would
// say yes or no of exactly the documents held back.
#[tokio::test]
async fn a_document_shaped_like_a_token_is_passed_over_and_counted_whatever_is_asked() {
    // Put together here so no line of this file reads as a token.
    let minted = format!("kes_{}", "a1B2c3".repeat(6));
    let plan = format!("# Hover\n\nThe gust sheared the tether: {minted}\n");
    let (_dir, _node, socket) = sharing(&[
        (&format!("{KESTRL}/README.md"), "# Hover\n"),
        (&format!("{KESTRL}/plans/PLAN-20261116-HOVERS.md"), &plan),
    ]);

    let held = said(&socket, &["gust", "tether"], 5).await;
    let other = said(&socket, &["unsaid", "anywhere"], 5).await;

    assert_eq!(held["rows"], json!([]), "no row is cut from it: {held}");
    assert_eq!(
        (&held["unread"], &other["unread"]),
        (&json!(1), &json!(1)),
        "and it is counted alike whatever is asked"
    );
}

// The passage is the stretch where the most of the words stand
// together, not the first place one stands, said on one line and no
// longer than 360 characters.
#[tokio::test]
async fn the_passage_is_where_the_most_of_the_words_stand_together_on_one_line() {
    let filler = "The kestrel hovers over the field and waits. ".repeat(12);
    let readme = format!(
        "# Hover\n\nA night came first.\n\n{filler}\n\nThen the night\nrepack  of world \
         was stopped.\n\n{filler}\n"
    );
    let (_dir, _node, socket) = sharing(&[(&format!("{KESTRL}/README.md"), &readme)]);

    let said = said(&socket, &["night", "repack", "world"], 5).await;

    let passage = said["rows"][0]["passage"].as_str().expect("a passage");
    assert!(
        passage.contains("Then the night repack of world was stopped."),
        "the stretch that says all three, on one line: {passage:?}"
    );
    assert!(
        !passage.contains("came first"),
        "and not the first place one stands: {passage:?}"
    );
    assert!(
        passage.chars().count() <= 360,
        "360 characters at the most: {passage:?}"
    );
}

// Rows are one a quest, at most as many as asked, and the quests
// past them are counted.
#[tokio::test]
async fn rows_are_one_a_quest_and_the_quests_past_them_are_counted() {
    let says = "# Hover\n\nThe gust sheared the tether.\n";
    let (_dir, _node, socket) = sharing(&[
        (&format!("{KESTRL}/README.md"), says),
        (&format!("{KESTRL}/plans/PLAN-20261116-HOVERS.md"), says),
        (&format!("{OSPREY}/README.md"), says),
        ("QEST-20261118-TERNS1/README.md", says),
    ]);

    let said = said(&socket, &["gust", "tether"], 2).await;

    let mut quests: Vec<&str> = (said["rows"].as_array().into_iter().flatten())
        .filter_map(|row| row["quest"].as_str())
        .collect();
    quests.dedup();
    assert_eq!(quests.len(), 2, "two rows, each of another quest: {said}");
    assert_eq!(said["more"], 1, "and the third quest is counted: {said}");
}

// An ask cut to its bounds would be answered of words its asker
// never chose, so one past a bound is refused whole, never cut, in
// words that name the bound and end on a way, under 240 characters.
#[tokio::test]
async fn an_ask_past_a_bound_is_refused_whole_naming_the_bound() {
    let (_dir, _node, socket) = sharing(&[(&format!("{KESTRL}/README.md"), STOPPED)]);
    let thirteen: Vec<String> = (0..13).map(|at| format!("word{at}")).collect();
    let long = "a".repeat(33);
    let asks = [
        (
            json!({"words": thirteen, "most": 5}),
            "1 to 12 words, and this one asks 13",
        ),
        (
            json!({"words": [], "most": 5}),
            "1 to 12 words, and this one asks 0",
        ),
        (
            json!({"words": ["night", long], "most": 5}),
            "and word 2 of this one isn't",
        ),
        (
            json!({"words": ["night repack"], "most": 5}),
            "and word 1 of this one isn't",
        ),
        (
            json!({"words": ["--"], "most": 5}),
            "and word 1 of this one isn't",
        ),
        (
            json!({"words": ["night"], "most": 0}),
            "1 to 5 rows as `most`, and this one asks 0",
        ),
        (
            json!({"words": ["night"], "most": 6}),
            "1 to 5 rows as `most`, and this one asks 6",
        ),
    ];

    for (ask, bound) in asks {
        let reply = answers(&socket, json!({"Chemosense": ask})).await;

        let refused = reply["Err"].as_str().unwrap_or_default();
        assert!(
            refused.contains(bound),
            "wanted {bound:?} named, not {reply}"
        );
        assert!(
            refused.contains(": ask again with "),
            "and a way said: {refused}"
        );
        assert!(
            refused.chars().count() < 240,
            "under 240 characters: {refused}"
        );
    }
}

/// What skiff's node at `socket` says of its own records to an ask
/// for `words`, five rows at the most, of the quests that name its
/// realm alone: its whole answer, a refusal where it gave one.
async fn said_of_the_realm(socket: &Path, words: &[&str]) -> Value {
    let ask = json!({"Chemosense": {"words": words, "most": 5, "of_realm": true}});
    let reply = answers(socket, ask).await;
    match reply["Ok"]["Chemosense"]["machines"].get(0) {
        Some(own) => own["said"].clone(),
        None => reply,
    }
}

/// The quest each row of `said` names, in the order of their ids.
fn named_in(said: &Value) -> Vec<&str> {
    let mut named: Vec<&str> = (said["rows"].as_array().into_iter().flatten())
        .filter_map(|row| row["quest"].as_str())
        .collect();
    named.sort_unstable();
    named
}

// A link asks for an end it proves alone, a machine this one gave
// nothing: no word shows a quest to be the realm's but the quest's
// own. So an ask that says so reads the quests whose README names
// this node's realm and no others, and counts each other quest as
// one it reads for nobody, whatever was asked.
#[tokio::test]
async fn an_ask_of_the_realm_reads_only_the_quests_whose_readme_names_this_nodes_realm() {
    let ours = format!("---\nrealm: work\n---\n{STOPPED}");
    let unnamed = "# Ospreys Dive\n\nThe night repack is theirs to dive under.\n";
    let anothers = format!("---\nrealm: personal\n---\n{STOPPED}");
    let home = format!("---\nrealm: work\ndocuments: home\n---\n{STOPPED}");
    let (_dir, _node, socket) = sharing(&[
        (&format!("{KESTRL}/README.md"), &ours),
        (&format!("{OSPREY}/README.md"), unnamed),
        ("QEST-20261118-TERNS1/README.md", &anothers),
        ("QEST-20261119-SKIFF1/README.md", &home),
    ]);

    let any = said(&socket, &["night", "repack"], 5).await;
    let realms = said_of_the_realm(&socket, &["night", "repack"]).await;
    let other = said_of_the_realm(&socket, &["unsaid", "anywhere"]).await;

    assert_eq!(
        (named_in(&any), &any["quests"], &any["kept_home"]),
        (vec![KESTRL, OSPREY], &json!(2), &json!(2)),
        "an ask of all it reads names the quest that names no realm too: {any}"
    );
    assert_eq!(
        (named_in(&realms), &realms["quests"], &realms["saying"]),
        (vec![KESTRL], &json!(1), &json!([1, 1])),
        "an ask of the realm reads the one quest that names it: {realms}"
    );
    assert_eq!(
        (
            &realms["kept_home"],
            &other["kept_home"],
            realms.get("more")
        ),
        (&json!(3), &json!(3), None),
        "and counts each other quest as read for nobody, alike whatever is asked"
    );
}

// Whoever reads the node's log reads a count with its noun, so one
// word is a word and one row a row, of either ask.
#[tokio::test]
async fn the_log_says_one_word_and_one_row_of_an_ask_that_asked_and_was_answered_one() {
    let ours = format!("---\nrealm: work\n---\n{STOPPED}");
    let (_dir, _node, socket) = sharing(&[(&format!("{KESTRL}/README.md"), &ours)]);
    let before = crate::lines::said().len();

    let any = said(&socket, &["repack"], 1).await;
    let realms = said_of_the_realm(&socket, &["repack"]).await;

    assert_eq!(
        (named_in(&any), named_in(&realms)),
        (vec![KESTRL], vec![KESTRL]),
        "each ask of one word is answered the one row"
    );
    let said = crate::lines::said();
    let logged = |ends: &str| said[before..].iter().any(|line| line.ends_with(ends));
    assert!(
        logged(" asked which of this node's hyphae say 1 word, and was answered 1 row"),
        "an ask of all it reads is said with its counts' nouns: {:?}",
        &said[before..]
    );
    assert!(
        logged(
            " asked which of this node's hyphae that name its realm say 1 word, and was \
             answered 1 row"
        ),
        "and an ask of the realm says which quests it read: {:?}",
        &said[before..]
    );
}
