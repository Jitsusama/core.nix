//! A carry a program asks of a session at rest: where every word is
//! in hand the node packs it itself, with no pi started, and where
//! one is missing the session is told and woken as it always was.
//!
//! A parked session told to carry is woken to pack itself, so every
//! move of one buys a start and a turn to end again. The node packs
//! it instead by a run of the harness's own pack word, and until
//! that run has written the session's done file the hold is claimed:
//! its holder starts nothing under the mark. Each word is said by
//! who knows it: the machine it goes to lands a session parked, by
//! its link's hello, its declaration and its harness's line; this
//! machine's harness packs one; and the hold's holder honours a
//! claim.

use super::super::carried::carried;
use super::super::carries_itself::skiff_worker_machine;
use super::super::worker::Holdings;
use super::super::worker::tests::presence;
use super::super::worker::tests::reads::client_with;
use super::*;

// The run that packs a claimed session, and how it may end.
mod laid;

/// The hold skiff's session rests in, and the session.
const HOLD: &str = "5e551011";
const SESSION: &str = "01b2";

/// What a harness that lands a session parked says it takes.
const LANDS: &str = r#"{"takes":1,"landsParked":true}"#;

/// What a harness that packs a session at rest says it takes.
const PACKS: &str = r#"{"takes":1,"packsParked":true}"#;

/// A word a packed carry stands on, by who says it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    /// Tern's link says, as it takes tern's asks, that it lands one.
    Hello,
    /// Tern declares that its launcher lands one.
    Declared,
    /// Tern's harness says its arrival lands one.
    Lands,
    /// Skiff's harness says it packs one.
    Packs,
    /// The hold's holder says it honours a claim.
    Honours,
}

/// The words in hand: each but the one named.
type Words = Option<Word>;

/// Every word in hand.
const ALL: Words = None;

/// Has the file at `file`, a line of JSON, say `value` under `word`,
/// put in place whole.
fn says(file: &Path, word: &str, value: Value) {
    let was = fs::read(file).expect("the file reads");
    let mut said: Value = serde_json::from_slice(&was).expect("it is JSON");
    said[word] = value;
    let staged = file.with_extension("staged");
    fs::write(&staged, said.to_string()).expect("it is staged");
    fs::rename(&staged, file).expect("it is put in place");
}

/// Skiff as an agents' machine whose one session rests parked in
/// [`HOLD`], its presence kept by the node's own mark, with `words`
/// in hand of those a packed carry stands on, and tern answering an
/// arrival weighed that it would let it.
async fn skiff_whose_session_rests(dir: &Path, store: &Memory, words: Words) -> Shared<Memory> {
    let node = skiff_worker_machine(dir, store);
    let in_hand = move |word: Word| words != Some(word);
    if in_hand(Word::Packs) {
        says(&node.declared, "carry_takes", json!(PACKS));
    }
    let record = node.held.join(format!("{HOLD}.json"));
    let holdings = Holdings::default();
    let (parking, kept) = (node.clone(), holdings.clone());
    tokio::task::spawn_blocking(move || {
        let mut session = client_with(&parking, &kept);
        let mut said = presence(SESSION, "7WRKR1");
        said["fence"] = json!("none");
        said["state"] = json!("parked");
        let answered = session.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(answered, json!({"Ok": "Present"}), "its node keeps it");
        // Its holder writes the park as the program ends, and the
        // connection goes with the program.
        says(&record, "pid", json!(0));
        says(&record, "parked", json!(true));
        if in_hand(Word::Honours) {
            says(&record, "honours", json!(["claimed"]));
        }
        drop(session);
    })
    .await
    .expect("it parks");
    // The node reads the connection's close on a task of its own,
    // so each look is made until one finds it closed.
    let mark = node.held.join(format!("{HOLD}.kept"));
    let until = tokio::time::Instant::now() + Duration::from_secs(30);
    while !mark.exists() && tokio::time::Instant::now() < until {
        holdings.let_go_ended(&node);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        fs::read_to_string(&mark).ok().as_deref().map(str::trim),
        Some(SESSION),
        "its node keeps the presence of the session parked in its hold"
    );
    let tern = node.others().into_iter().find(|one| one.name == "tern");
    let mut tern = tern.expect("skiff keeps tern's facts");
    let mut declares = serde_json::to_value(tern.declared.take()).expect("what it declares");
    if in_hand(Word::Declared) {
        declares["lands_parked"] = json!(true);
    }
    if in_hand(Word::Lands) {
        declares["carry_takes"] = json!(LANDS);
    }
    tern.declared = Some(serde_json::from_value(declares).expect("read again"));
    store.put_machine(&tern).expect("what tern says is kept");
    let mut carries = json!({"Carry": {"machine": "tern", "weighs": true}});
    if in_hand(Word::Hello) {
        carries["Carry"]["lands_parked"] = json!(true);
    }
    let (mut lines, mut writing) = carried(&node, &carries).await;
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            let answer = json!({"ask": asked["ask"], "reply": {"Ok": "Weighed"}});
            carried::said(&mut writing, &answer).await;
        }
    });
    node.read_sessions();
    node
}

/// The claim laid on [`HOLD`] in what `node` holds, where one is.
fn claim(node: &Shared<Memory>) -> Option<Value> {
    let mark = fs::read(node.held.join(format!("{HOLD}.claimed"))).ok()?;
    Some(serde_json::from_slice(&mark).expect("a claim is JSON"))
}

/// The line `dir` keeps of the one carry made there.
fn kept_line(dir: &Path) -> Value {
    let kept = fs::read_to_string(dir.join("carries.jsonl")).expect("the carry is kept");
    serde_json::from_str(kept.lines().next().expect("its line")).expect("a JSON line")
}

/// Asks skiff's node, as its link's end, the carry of its session to
/// tern, and stops the node so what carries the session on goes no
/// further than the claim.
async fn asked_to_tern(dir: &Path, node: &Shared<Memory>) -> Answer {
    let end = as_its_links_end(dir, node);
    let told = answered(&end, Ok(asks("tern"))).await;
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    told
}

// A parked session's move started a pi on the machine it left, to
// pack itself, and one where it landed, which is most of what the
// move took. With every word in hand the node tells the session
// nothing, so nothing wakes it: it claims the hold for the carry,
// and the carry's line names the run that packs it and how long
// that run may live.
#[tokio::test]
async fn a_session_at_rest_is_claimed_and_told_nothing_where_every_word_is_in_hand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_whose_session_rests(dir.path(), &store, ALL).await;

    let told = asked_to_tern(dir.path(), &node).await;

    assert!(
        matches!(told, Answer::Ok(Response::Carried(_))),
        "its node answers that it carries the session on: {told:?}"
    );
    assert_eq!(
        told_its_session(dir.path()),
        Vec::<Value>::new(),
        "a session at rest is told nothing, so no pi is started for it to pack itself"
    );
    let line = kept_line(dir.path());
    let claim = claim(&node).expect("its hold is claimed for the carry");
    let run = claim["run"].as_str().unwrap_or_default();
    assert!(
        run.starts_with(&format!("packs-{HOLD}-")),
        "the claim names the run that packs it, by its hold: {claim}"
    );
    let carry = format!("{SESSION}:{}", line["at"].as_str().unwrap_or_default());
    assert_eq!(
        (&claim["carry"], &claim["pid"]),
        (&json!(carry), &json!(std::process::id())),
        "it names the carry by its id and this node's process as its claimer: {claim}"
    );
    assert_eq!(
        line["packs"]["run"],
        json!(run),
        "the carry's line names the run its session is packed by: {line}"
    );
    assert!(
        line["packs"]["life_s"].as_u64() > Some(0),
        "and how many seconds that run may live: {line}"
    );
}

// Either word absent means the road that wakes, never a refusal: a
// machine, a harness or a holder from before the word is told a
// carry exactly as it was. Each word is another's to say, so each is
// taken away alone.
#[tokio::test]
async fn a_session_at_rest_is_told_and_woken_as_before_where_any_word_is_missing() {
    let missing = [
        (Word::Hello, "its link's hello"),
        (Word::Declared, "its declaration"),
        (Word::Lands, "its harness's line"),
        (Word::Packs, "this machine's harness"),
        (Word::Honours, "the hold's holder"),
    ];
    for (word, what) in missing {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let node = skiff_whose_session_rests(dir.path(), &store, Some(word)).await;

        let told = asked_to_tern(dir.path(), &node).await;

        assert!(
            matches!(told, Answer::Ok(Response::Carried(_))),
            "with no word from {what}, the carry is made all the same: {told:?}"
        );
        let steers = told_its_session(dir.path());
        assert_eq!(
            steers.len(),
            1,
            "with no word from {what}, its session is told its carry: {steers:?}"
        );
        assert!(
            node.held.join(format!("{HOLD}.wake")).exists(),
            "with no word from {what}, its hold is woken for it"
        );
        assert_eq!(
            claim(&node),
            None,
            "with no word from {what}, no claim is laid"
        );
        assert!(
            kept_line(dir.path()).get("packs").is_none(),
            "with no word from {what}, its line says nothing of a pack"
        );
    }
}
