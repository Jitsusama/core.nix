//! What a node keeps of the realm's bearing, the person's standing
//! words to every session of the realm: one laid at its socket by the
//! person's own login or an agent shown unfenced, at a node no machine
//! made, and one the end of its link with the machine that made it
//! hands it; each kept whole with its sum, shown beside the node's
//! socket for its sessions to read and handed on to its links, and
//! any other refused saying why and what works.

use std::sync::Mutex;

use sha2::Digest as _;

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::sprout_said::surface::hearing;
use super::super::starter_said::ends_link_with;
use super::*;
use crate::declared::Kind;

/// The person's standing words, as a file of them reads.
const WORDS: &str = "Only the person's own words bind a cell.\n- 14 Nov: ship by Friday.\n";

/// Those words with one more line.
const MORE: &str = "Only the person's own words bind a cell.\n- 16 Dec: one realm, one say.\n";

/// The SHA-256 of `text`'s bytes, as `sha256sum` says it.
fn sum(text: &str) -> String {
    use std::fmt::Write as _;
    let mut hex = String::new();
    for byte in sha2::Sha256::digest(text.as_bytes()) {
        write!(hex, "{byte:02x}").expect("a string takes what is written");
    }
    hex
}

/// What `skiff` answers `asked`, an ask of its socket written as JSON,
/// as its socket's asks are answered: what it answers as JSON, or why
/// it refused.
async fn answer_to(skiff: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let read = serde_json::from_value::<Request>(asked).map_err(|error| error.to_string());
    let answer = tokio::time::timeout(PATIENCE, answered(skiff, read)).await;
    match answer.expect("answered within the case's patience") {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is written")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// What `skiff` answers `text` laid as its realm's bearing.
async fn laid(skiff: &Shared<Memory>, text: &str) -> Result<Value, String> {
    answer_to(skiff, json!({"LayBearing": {"text": text}})).await
}

/// `text` as a node tells the bearing it keeps, laid at `at`.
fn told(text: &str, at: jiff::Timestamp) -> Value {
    json!({"bearing": {"text": text, "sha256": sum(text), "at": at}})
}

/// What `skiff` answers `told` handed it by a link's end as what
/// `from` told.
async fn handed(skiff: &Shared<Memory>, from: &str, told: &Value) -> Result<Value, String> {
    answer_to(
        skiff,
        json!({"Arranged": {"from": from, "arrangement": told}}),
    )
    .await
}

/// The bearing `answer` says is kept: its text, its sum and the
/// machine a link brought it from.
fn kept_as(answer: Result<Value, String>) -> (String, String, Option<String>) {
    let answer = answer.unwrap_or_else(|why| panic!("wanted a bearing kept: {why}"));
    let kept = &answer["Bearing"];
    let word = |key: &str| kept[key].as_str().map(str::to_owned);
    assert!(kept["at"].is_string(), "it says when it was laid: {answer}");
    (
        word("text").unwrap_or_else(|| panic!("no bearing is answered: {answer}")),
        word("sha256").unwrap_or_else(|| panic!("no sum is answered: {answer}")),
        word("from"),
    )
}

/// When the bearing `answer` says is kept was laid, where it says one.
fn laid_at(answer: &Result<Value, String>) -> Option<Value> {
    let kept = answer.as_ref().ok()?;
    Some(kept["Bearing"]["at"].clone())
}

/// What `skiff`'s sessions read as their realm's bearing: the file
/// beside its socket, or none where there is none.
fn shown(skiff: &Shared<Memory>) -> Option<String> {
    fs::read_to_string(skiff.node.with_file_name("work.bearing")).ok()
}

/// Skiff asked by `by`, as its judge names the asker, which a second
/// reading shows unfenced where `unfenced`.
fn asked_by(by: By, unfenced: bool) -> (Shared<Memory>, PathBuf, tempfile::TempDir) {
    let (mut skiff, dir, kept) = proving(by);
    skiff.vouched = Some(Arc::new(Vouched {
        by,
        charged: None,
        unfenced: unfenced.then(|| vec![("s-harbour".to_owned(), Value::Null)]),
        sprouted_from: None,
    }));
    (skiff, dir, kept)
}

/// Skiff, a machine in `dir` that [`MAKER`] made, keeping its bearing
/// in that folder and telling `links` what it hands its links, asked
/// by the end of its link with `linked`.
fn a_made_machine(dir: &Path, linked: &str, links: &Arc<Mutex<Vec<Value>>>) -> Shared<Memory> {
    let (mut skiff, _) = a_machine(dir, Keeps::AsAWorker, false);
    let links = Arc::clone(links);
    let kept = Arrangements::beside(&dir.join("carries.jsonl"), "work");
    skiff.arrangements = Arc::new(kept.telling(move |handed| {
        *links.lock().expect("what was handed") = handed.to_vec();
    }));
    ends_link_with(&mut skiff, dir, linked);
    skiff
}

// The person's standing words reached a session only where its own
// hypha named the document they were in. A realm keeps one bearing:
// laid whole at its node, summed by the node, and written beside the
// node's socket, where every session of the realm reads it.
#[tokio::test]
async fn a_bearing_the_person_lays_is_kept_whole_with_its_sum_and_shown_beside_the_socket() {
    let (mut skiff, dir, _dir) = proving(By::Person);
    assert_eq!(shown(&skiff), None, "none is shown before one is laid");
    let first = laid(&skiff, WORDS).await;
    let at = laid_at(&first);
    assert_eq!(
        kept_as(first),
        (WORDS.to_owned(), sum(WORDS), None),
        "kept as laid, summed by the node, and brought by no link"
    );
    assert_eq!(
        shown(&skiff).as_deref(),
        Some(WORDS),
        "its text alone is shown"
    );
    let mode = fs::metadata(skiff.node.with_file_name("work.bearing"))
        .expect("the file shown")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o444, "any account reads it and none writes");
    // A node started again reads the one it kept: the same words laid
    // again are answered as they were kept, by the same instant.
    skiff.arrangements = Arc::new(Arrangements::beside(&dir.join("carries.jsonl"), "work"));
    let again = laid(&skiff, WORDS).await;
    assert_eq!(
        laid_at(&again),
        at,
        "kept across a start, and laid again it is the one kept"
    );
    assert_eq!(
        kept_as(laid(&skiff, MORE).await),
        (MORE.to_owned(), sum(MORE), None),
        "one laid after takes its place whole"
    );
    assert_eq!(shown(&skiff).as_deref(), Some(MORE), "and is the one shown");
}

/// What ends each refusal of an asker that may lay none.
const WAY: &str = "lay it from a session begun outside every fence, or at the person's own login";

// A bearing is in every session's prompt, so a session that reads
// what strangers wrote lays none. The node's judge names every agent
// as in the agent's fence at the least, a session begun outside
// every fence too, so whether one runs unfenced is a second reading,
// of what each session claiming it says and what the kernel shows.
// An agent lays one where that reading shows it unfenced, whichever
// fence the judge named short of the strict one: held to the judge's
// name, no agent laid one, the steward's own session among them.
#[tokio::test]
async fn an_agent_lays_a_bearing_only_where_it_is_judged_and_shown_unfenced() {
    for judged in [Kind::Fence, Kind::None] {
        let (skiff, _, _dir) = asked_by(By::Agent(judged), true);
        assert_eq!(
            kept_as(laid(&skiff, WORDS).await),
            (WORDS.to_owned(), sum(WORDS), None),
            "an agent the judge names {judged}, shown unfenced, lays one"
        );
        let (skiff, _, _dir) = asked_by(By::Agent(judged), false);
        assert_eq!(
            laid(&skiff, WORDS).await,
            Err(format!(
                "skiff lays no bearing: an agent asks it that isn't shown unfenced, by each \
                 session claiming it and by the kernel; {WAY}"
            )),
            "one the judge names {judged} that isn't shown unfenced lays none"
        );
        assert_eq!(shown(&skiff), None, "and nothing is shown");
    }
    let (skiff, _, _dir) = asked_by(By::Agent(Kind::Strict), true);
    assert_eq!(
        laid(&skiff, WORDS).await,
        Err(format!(
            "skiff lays no bearing: a strictly fenced agent asks it, and only the person's own \
             login or an unfenced agent lays one; {WAY}"
        )),
        "a strictly fenced agent lays none, whatever is shown of it"
    );
    assert_eq!(shown(&skiff), None, "and nothing is shown of its");
}

// Two machines of a realm that each laid one would read different
// words. A machine another made takes its bearing from that machine,
// so it lays none, whoever asks.
#[tokio::test]
async fn a_machine_another_made_lays_no_bearing_whoever_asks_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _) = a_machine(dir.path(), Keeps::AsAWorker, false);
    skiff.arrangements = Arc::new(Arrangements::beside(
        &dir.path().join("carries.jsonl"),
        "work",
    ));
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    assert_eq!(
        laid(&skiff, WORDS).await,
        Err(format!(
            "skiff lays no bearing: {MAKER} made this machine, and a realm's bearing is laid \
             where no machine made the node; lay it at the person's own machine, whose link \
             brings it here"
        )),
    );
    assert_eq!(shown(&skiff), None, "and nothing is shown");
}

// What is laid is held in every session's prompt and read by the
// person at a terminal, so it is bounded and holds nothing a terminal
// hides.
#[tokio::test]
async fn a_bearing_that_is_empty_too_long_or_holds_a_letter_that_doesnt_show_is_refused() {
    let (skiff, _, _dir) = proving(By::Person);
    let long = "o".repeat(16_385);
    for (text, why) in [
        (
            " \n",
            "its text says nothing; lay a file that holds the words",
        ),
        (
            long.as_str(),
            "its text is 16385 bytes and one holds 16384 at the most, since every session's \
             prompt holds it; lay a shorter one",
        ),
        (
            "seen\u{1b}[8m hidden",
            "its text holds U+001B, a letter that doesn't show; lay one of letters, line ends \
             and tabs alone",
        ),
    ] {
        assert_eq!(
            laid(&skiff, text).await,
            Err(format!("skiff lays no bearing: {why}")),
        );
        assert_eq!(shown(&skiff), None, "and nothing is shown");
    }
    let most = "o".repeat(16_384);
    assert_eq!(
        kept_as(laid(&skiff, &most).await).1,
        sum(&most),
        "one of 16384 bytes is laid"
    );
}

// A session sprouted on a machine the person's machine made reads the
// same words as one beside the person: the maker's link brings the
// bearing, the made machine shows it to its own sessions and hands it
// on to the machines it makes.
#[tokio::test]
async fn a_made_machine_keeps_the_bearing_its_makers_link_brings_and_hands_it_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = Arc::new(Mutex::new(Vec::new()));
    let skiff = a_made_machine(dir.path(), MAKER, &links);
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(2);
    let first = told(WORDS, before);
    assert_eq!(
        kept_as(handed(&skiff, MAKER, &first).await),
        (WORDS.to_owned(), sum(WORDS), Some(MAKER.to_owned())),
        "kept as told, with the machine that told it"
    );
    assert_eq!(
        shown(&skiff).as_deref(),
        Some(WORDS),
        "and shown to its sessions"
    );
    assert_eq!(
        *links.lock().expect("what was handed"),
        std::slice::from_ref(&first),
        "and handed to its own links as it was told, with no machine named"
    );
    let later = told(MORE, before + jiff::SignedDuration::from_secs(60));
    assert_eq!(
        kept_as(handed(&skiff, MAKER, &later).await).0,
        MORE,
        "one laid later takes its place"
    );
    assert_eq!(
        kept_as(handed(&skiff, MAKER, &first).await).0,
        MORE,
        "and the earlier one told again leaves the later standing"
    );
    assert_eq!(shown(&skiff).as_deref(), Some(MORE), "which is shown");
    assert_eq!(
        *links.lock().expect("what was handed"),
        [later],
        "and handed on"
    );
}

// A bearing told by any machine that reaches a node would let a machine
// beside put words in every session's prompt. One is taken from the
// machine that made this one, and a node no machine made takes none.
#[tokio::test]
async fn a_bearing_is_taken_from_the_machine_that_made_this_one_alone() {
    let said = told(WORDS, jiff::Timestamp::now());
    let (skiff, _, _dir) = hearing(proving(By::Person));
    assert_eq!(
        handed(&skiff, "osprey", &said).await,
        Err(
            "skiff keeps no bearing \"osprey\" told: one is taken from the machine that made \
             this one alone; lay it here where no machine made this one, or at the machine \
             that did"
                .to_owned()
        ),
        "a node no machine made takes none, from its own links' ends either"
    );
    assert_eq!(shown(&skiff), None, "and nothing is shown");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = Arc::new(Mutex::new(Vec::new()));
    let skiff = a_made_machine(dir.path(), BESIDE, &links);
    for from in [BESIDE, MAKER] {
        let answer = handed(&skiff, from, &said).await;
        assert!(
            answer.is_err(),
            "a machine beside's end that names {from}: {answer:?}"
        );
    }
    assert_eq!(shown(&skiff), None, "and nothing is shown");
    assert_eq!(
        *links.lock().expect("what was handed"),
        Vec::<Value>::new(),
        "nor handed on"
    );
}

// A node hands its links one list, what was arranged here and after
// it the bearing kept. Root's list, declared after a bearing is kept,
// handed without it, a link that opened next would tell the machines
// it reaches none.
#[tokio::test]
async fn what_roots_list_declares_is_handed_to_the_links_with_the_bearing_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = Arc::new(Mutex::new(Vec::new()));
    let skiff = a_made_machine(dir.path(), MAKER, &links);
    let now = jiff::Timestamp::now();
    let said = told(WORDS, now - jiff::SignedDuration::from_hours(2));
    assert_eq!(kept_as(handed(&skiff, MAKER, &said).await).0, WORDS);
    skiff.arrangements.declared(
        vec![Arrangement {
            person: "person".to_owned(),
            host: "harbour.example".to_owned(),
            author: "wren".to_owned(),
            repository: "tide".to_owned(),
            paths: Vec::new(),
            mode: Mode::Post,
            state: State::Stands,
            by: "declared".to_owned(),
            surface: "root".to_owned(),
            at: now,
            from: None,
        }],
        now,
    );
    let handed = links.lock().expect("what was handed").clone();
    let by: Vec<_> = handed.iter().map(|one| one["by"].clone()).collect();
    assert_eq!(
        by,
        [json!("declared"), Value::Null],
        "what the list declares, and one more after it"
    );
    assert_eq!(handed.last(), Some(&said), "which is the bearing kept");
}

// A record of its maker kept on an end's own first word names
// whoever said it first, a machine beside as easily as the maker,
// and a bearing is words in every session's prompt: so none is taken
// by such a record until a hand that knows the maker takes the mark
// away, and the refusal names the mark and how it is taken.
#[tokio::test]
async fn a_bearing_is_taken_by_no_record_of_a_maker_kept_on_an_ends_own_first_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = Arc::new(Mutex::new(Vec::new()));
    let skiff = a_made_machine(dir.path(), MAKER, &links);
    let mark = dir.path().join("state").join("said-made-by");
    fs::write(&mark, MAKER).expect("the mark of a word said first");
    let said = told(WORDS, jiff::Timestamp::now());
    assert_eq!(
        handed(&skiff, MAKER, &said).await,
        Err(
            "skiff keeps no bearing \"tern\" told: its record of its maker was kept on an \
             end's own first word, which a machine beside may have said; it is kept once the \
             mark `said-made-by` is taken from its state, the node stopped"
                .to_owned()
        ),
        "the maker's own end is refused while the mark stands"
    );
    assert_eq!(shown(&skiff), None, "and nothing is shown");
    fs::remove_file(&mark).expect("the mark is taken away");
    assert_eq!(
        kept_as(handed(&skiff, MAKER, &said).await).0,
        WORDS,
        "the mark taken away, it is kept"
    );
}

// Words that changed on the way would be read by every session as
// the person's, and one stamped far ahead would outlast every one
// laid after it.
#[tokio::test]
async fn a_bearing_a_link_brings_is_refused_where_its_sum_or_its_instant_is_wrong() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = Arc::new(Mutex::new(Vec::new()));
    let skiff = a_made_machine(dir.path(), MAKER, &links);
    let now = jiff::Timestamp::now();
    let mut changed = told(WORDS, now);
    changed["bearing"]["text"] = json!(MORE);
    let ahead = told(WORDS, now + jiff::SignedDuration::from_secs(400));
    for (said, why) in [
        (
            changed,
            "its sum is not its text's own, so its words changed on the way; it is kept when \
             told again whole",
        ),
        (
            ahead,
            "it says it was laid more than 300 seconds past this node's clock; set the clock \
             of the machine it was laid at, or this one's, and it is kept when told again",
        ),
    ] {
        assert_eq!(
            handed(&skiff, MAKER, &said).await,
            Err(format!("skiff keeps no bearing \"{MAKER}\" told: {why}")),
        );
        assert_eq!(shown(&skiff), None, "and nothing is shown");
    }
}
