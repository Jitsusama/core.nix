//! A carry a program asks with how long its order stands: its
//! session is told until when, the node waits out a refusal of it
//! and tells the session no second carry meanwhile, and the program
//! takes the order back in a word of its own, which tells the
//! session and ends the wait, though not for a session that says it
//! took the order up, and not where its session wasn't told.

use std::os::unix::fs::PermissionsExt;

use super::super::carries_itself::PlayedSession;
use super::*;
use crate::carry::Hands;
use crate::carry::through::{Stands, Through};
use crate::share::exchange::Places;

/// The carry of skiff's session to tern that [`UNIT`] on kestrel
/// asks for [`WHY`], said with `more` beside its words: how long its
/// order stands, or that it is taken back.
fn asks_with(why: &str, more: &Value) -> Request {
    let mut said =
        json!({"quest": QUEST, "to": "tern", "from": "kestrel", "unit": UNIT, "why": why});
    for (word, value) in more.as_object().expect("words beside the ask's own") {
        said[word.as_str()] = value.clone();
    }
    serde_json::from_value(json!({"CarryAsked": said})).expect("a node of this build reads it")
}

/// Skiff, all it keeps being in `dir`, with its session told a carry
/// to tern whose order stands twenty minutes, and its end of the
/// link that carry was asked over. It is stopped, and the case
/// failed, where its node doesn't carry the session on.
async fn told_an_order(dir: &Path) -> (PlayedSession, Shared<Memory>) {
    let store = Memory::default();
    let machine = skiff_given_a_session(dir, &store).await;
    let end = as_its_links_end(dir, &machine);
    let told = answered(&end, Ok(asks_with(WHY, &json!({"stands": 1200})))).await;
    if !matches!(told, Answer::Ok(Response::Carried(_))) {
        stops(&machine);
        panic!("its node carries the session on: {told:?}");
    }
    (machine, end)
}

/// Where skiff's session writes that it left or refused, under the
/// name skiff's node goes by, all skiff keeps being in `dir`.
fn its_handover(dir: &Path) -> PathBuf {
    handover_under(dir, "skiff")
}

/// The handover of [`QUEST`] that the machine `named` leaves, made,
/// all it keeps being in `dir`.
fn handover_under(dir: &Path, named: &str) -> PathBuf {
    let handover = through::handover(&dir.join("places").join("scratch"), QUEST, named);
    fs::create_dir_all(&handover).expect("its handover");
    handover
}

/// Writes `said` as the file `named` in `handover`, as the harness
/// writes one: whole, beside its name, and renamed into place.
fn writes(handover: &Path, named: &str, said: &Value) {
    let written = handover.join(format!("{named}.new"));
    fs::write(&written, said.to_string()).expect("written beside its name");
    fs::rename(&written, handover.join(named)).expect("put in place");
}

/// Skiff's session refuses its carry in `handover`, as its harness
/// writes it.
fn refuses(handover: &Path) {
    refuses_as(handover, "01b2");
}

/// The session `id` refuses its carry in `handover`, as its harness
/// writes it.
fn refuses_as(handover: &Path, id: &str) {
    let at = jiff::Timestamp::now().to_string();
    let refusal = json!({"session": id, "why": "it holds a lease", "at": at});
    writes(handover, &format!("{id}.refused.json"), &refusal);
}

/// The session `id` of the quest as skiff's node lists it, saying in
/// its presence that the carry to tern ordered of it stands as
/// `state` says.
fn listed(id: &str, state: &str) -> Session {
    let carry = json!({"to": "tern", "at": "2026-12-17T07:00:00.000Z", "state": state,
                       "since": "2026-12-17T07:05:00.000Z"});
    let said = json!({
        "id": id, "address": id.to_uppercase(), "machine": "skiff", "groups": [],
        "state": "busy", "quest": QUEST, "at": "2026-12-17T07:05:00Z",
        "presence": {"carry": carry},
    });
    serde_json::from_value(said).expect("a session")
}

/// Each steer in the inbox of skiff's session, all `dir` holds of
/// them, in the order their files' names put them: the order a
/// session reads them in.
fn told_in_order(dir: &Path) -> Vec<Value> {
    let inbox = fs::read_dir(dir.join("steer").join("7WRKR1")).expect("its inbox");
    let mut files: Vec<PathBuf> = inbox.map(|one| one.expect("a file").path()).collect();
    files.sort();
    files
        .iter()
        .map(|file| serde_json::from_slice(&fs::read(file).expect("read")).expect("a steer"))
        .collect()
}

/// The line skiff keeps of a carry that failed, once it keeps one,
/// all it keeps being in `dir`.
async fn failed(dir: &Path) -> Value {
    let carries = dir.join("carries.jsonl");
    let ended = tokio::time::timeout(PATIENCE, async {
        loop {
            let kept = fs::read_to_string(&carries).unwrap_or_default();
            let mut lines = kept
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok());
            if let Some(line) = lines.find(|line: &Value| line.get("failed").is_some()) {
                break line;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    ended.await.expect("the carry it carries on ends in time")
}

// A session that refused a program's carry spent the order, and the
// program that empties a machine asked it again each minute until it
// gave up. Told until when the order stands, the session keeps it
// and goes once nothing holds it. The time is the node's own word:
// in the steer, in the line kept and in the answer, the same in
// each, written as the session's harness reads one.
#[tokio::test]
async fn a_programs_carry_that_says_how_long_its_order_stands_tells_its_session_until_when() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let before = jiff::Timestamp::now();
    let told = answered(&end, Ok(asks_with(WHY, &json!({"stands": 1200})))).await;
    let after = jiff::Timestamp::now();
    stops(&machine);
    let Answer::Ok(Response::Carried(carried)) = &told else {
        panic!("its node answers that it carries the session on: {told:?}");
    };
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("its session is told once: {steers:?}");
    };
    let until = steer["standsUntil"].as_str().unwrap_or_default();
    let shaped = until.len() == "2026-12-17T07:42:00.000Z".len()
        && until.as_bytes().get(10) == Some(&b'T')
        && until.as_bytes().get(19) == Some(&b'.')
        && until.ends_with('Z');
    assert!(
        shaped,
        "the order says until when it stands, to the millisecond and in UTC: {steer}"
    );
    let at: jiff::Timestamp = until.parse().expect("a time");
    let stands = jiff::SignedDuration::from_secs(1200);
    let slack = jiff::SignedDuration::from_millis(1);
    assert!(
        before + stands - slack <= at && at <= after + stands + slack,
        "twenty minutes from its telling, as asked: {until}, told between {before} and {after}"
    );
    assert_eq!(
        (&steer["act"], &steer["to"], &steer["by"]),
        (
            &json!("ordered-carry"),
            &json!("tern"),
            &json!("node@skiff")
        ),
        "in the order itself, which its node gave: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let line: Value = serde_json::from_str(kept.lines().next().expect("its line")).expect("JSON");
    assert_eq!(
        (&line["standsUntil"], &carried["standsUntil"]),
        (&json!(until), &json!(until)),
        "and the line kept and the answer say the same time: {line}, {carried}"
    );
}

// The session holds an order to an hour at the most, whatever time
// it names, and one that stands no second stands no longer than one
// that says nothing. So the node refuses both before its session is
// told, naming itself first and ending on the ask that works.
#[tokio::test]
async fn an_order_that_stands_no_second_or_more_than_an_hour_is_refused_with_no_session_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    for (stands, why) in [
        (
            0,
            "skiff lets an order stand a second at least, and 0 is fewer: ask with `--stands \
             1` or more",
        ),
        (
            3601,
            "skiff lets an order stand an hour at most, and 3601 seconds is more: ask with \
             `--stands 3600` or fewer",
        ),
    ] {
        let told = answered(&end, Ok(asks_with(WHY, &json!({"stands": stands})))).await;
        stops(&machine);
        assert_eq!(refused(&told), why, "{stands} seconds is refused: {told:?}");
        assert!(untold(dir.path()), "and its session is told nothing");
    }
}

// The node failed a carry at the first refusal it read, so an order
// its session kept had nothing waiting to carry it on, and an ask
// made again told the session a second carry beside the first. While
// the order stands the refusal is waited out and the carry counts as
// on its way. The program takes the order back where the machine
// stays after all: the session is told in a word of its own, put
// after the order, and the refusal then ends the carry.
#[tokio::test]
async fn a_refused_order_that_stands_is_waited_out_until_the_program_takes_it_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, end) = told_an_order(dir.path()).await;
    refuses(&its_handover(dir.path()));
    let again = answered(&end, Ok(asks_with(WHY, &json!({"stands": 1200})))).await;
    let held = refused(&again).to_owned();
    let lines = fs::read_to_string(dir.path().join("carries.jsonl")).unwrap_or_default();
    if !held.contains("7WRKR1 was told a carry to tern at ") || lines.lines().count() != 1 {
        stops(&machine);
        panic!(
            "asked again while its refused order stands, the session is told no other and \
             the carry is still carried on: {again:?}, kept {lines}"
        );
    }
    let back = answered(&end, Ok(asks_with("", &json!({"withdrawn": true})))).await;
    let Answer::Ok(Response::Carried(taken)) = &back else {
        stops(&machine);
        panic!("the order is taken back: {back:?}");
    };
    assert_eq!(
        (&taken["step"], &taken["machine"], &taken["sessions"]),
        (&json!("withdrawn"), &json!("tern"), &json!(["7WRKR1"])),
        "answered as taken back, naming the session told: {taken}"
    );
    let steers = told_in_order(dir.path());
    let [order, withdrawal] = steers.as_slice() else {
        stops(&machine);
        panic!("its session is told the order, and then that it is taken back: {steers:?}");
    };
    assert_eq!(
        order["act"],
        json!("ordered-carry"),
        "the order first: {order}"
    );
    assert_eq!(
        withdrawal,
        &json!({"act": "ordered-carry-withdrawn", "to": "tern",
                "by": "node@skiff", "from": "node@skiff"}),
        "then its taking back, naming the machine and who ordered it as the order did"
    );
    let counted = crate::lines::said_holding(
        "is taken back: 7WRKR1 told; 1 order of it stood here, and a refusal of one ends \
         its carry two minutes on, where its session doesn't say the order is in hand",
    );
    assert!(
        !counted.is_empty(),
        "and its log counts the one order that stood as one"
    );
    let line = failed(dir.path()).await;
    stops(&machine);
    assert!(
        line["why"]
            .as_str()
            .is_some_and(|why| why.contains("7WRKR1 refused its carry: it holds a lease")),
        "and the carry ends as its session refused it, waited out no longer: {line}"
    );
}

// A session that takes up the order it refused leaves the refusal it
// wrote first beside its done file. Read as a refusal, a carry that
// went would be failed with its session gone. The done file written
// since is its later word, whenever the refusal is read.
#[tokio::test]
async fn a_session_that_went_on_an_order_it_refused_first_is_not_failed_as_refusing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, end) = told_an_order(dir.path()).await;
    let handover = its_handover(dir.path());
    refuses(&handover);
    let left = json!({"session": "01b2", "at": jiff::Timestamp::now().to_string()});
    writes(&handover, "01b2.done.json", &left);
    // Taken back, so the refusal is read at once: one of a session
    // that then left counts for nothing.
    let back = answered(&end, Ok(asks_with("", &json!({"withdrawn": true})))).await;
    if !matches!(back, Answer::Ok(Response::Carried(_))) {
        stops(&machine);
        panic!("the order is taken back: {back:?}");
    }
    let line = failed(dir.path()).await;
    stops(&machine);
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        !why.contains("refused its carry"),
        "its carry goes past the refusal it wrote first: {line}"
    );
}

// A session takes its kept order up at a look of its own, and one
// that can't watch its inbox reads a taking back up to a minute
// after it was put. Taken up, the order carries the session though
// it was taken back, so a refusal read as final at the taking back
// failed a carry whose session then left with nothing carrying it
// on. Hands wait a taking back's refusal out a while, and after it
// for as long as the session says in its presence that the order is
// in hand.
#[test]
fn a_refusal_of_an_order_taken_back_ends_no_carry_of_a_session_that_says_it_took_it_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(60);
    // Hands no node made read under the name the system gives.
    let system = rustix::system::uname();
    let handover = handover_under(dir.path(), &system.nodename().to_string_lossy());
    refuses_as(&handover, "01b2");
    refuses_as(&handover, "01c3");
    let under = dir.path().join("places");
    let places = Places {
        quests: under.join("quests"),
        scratch: under.join("scratch"),
        home: under.join("home"),
        state: under.join("state"),
    };
    let sessions = vec![listed("01b2", "refused"), listed("01c3", "waiting")];
    let stands = Arc::new(Stands::until(
        jiff::Timestamp::now() + jiff::SignedDuration::from_mins(20),
    ));
    let mut hands = Through::new(dir.path().join("work.sock"), places, QUEST, PATIENCE)
        .asking(Box::new(move |request| match request {
            Request::Sessions => Ok(Response::Sessions(sessions.clone())),
            other => Err(format!("its node is asked {other:?}")),
        }))
        .since(began)
        .standing(Some(Arc::clone(&stands)));
    assert_eq!(
        hands.refused().expect("its handover is read"),
        [],
        "while the order stands no refusal of it ends the carry"
    );
    let before = jiff::Timestamp::now();
    stands.take_back();
    assert!(
        stands.waits(before),
        "as it is taken back its refusal is waited out a while yet, for a session that \
         takes it up before it reads so"
    );
    let patience = std::time::Instant::now() + PATIENCE;
    let ended = loop {
        let ended = hands.refused().expect("its handover is read");
        if !ended.is_empty() || std::time::Instant::now() > patience {
            break ended;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let of: Vec<&str> = ended.iter().map(|one| one.session.as_str()).collect();
    assert_eq!(
        of,
        ["01b2"],
        "then the refusal of the session at rest ends its carry, and that of the one that \
         says it took the order up is waited out: {ended:?}"
    );
}

// The order was taken back in this node's book before its session
// was told, so where the session's inbox refused the word the
// program was answered to ask again, and meanwhile the order stood
// for the session alone: it left on it with nothing carrying it on.
// The session is told first, and an order whose session wasn't told
// stands here as it did.
#[tokio::test]
async fn an_order_whose_session_wasnt_told_it_is_taken_back_stands_as_it_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, end) = told_an_order(dir.path()).await;
    refuses(&its_handover(dir.path()));
    let inbox = dir.path().join("steer").join("7WRKR1");
    let closed = fs::set_permissions(&inbox, fs::Permissions::from_mode(0o500));
    let back = answered(&end, Ok(asks_with("", &json!({"withdrawn": true})))).await;
    let opened = fs::set_permissions(&inbox, fs::Permissions::from_mode(0o700));
    let again = answered(&end, Ok(asks_with(WHY, &json!({"stands": 1200})))).await;
    stops(&machine);
    assert!(
        closed.is_ok() && opened.is_ok(),
        "its inbox is closed to a new steer for the taking back alone: {closed:?}, {opened:?}"
    );
    assert!(
        refused(&back)
            .starts_with("skiff didn't tell 7WRKR1 that its carry to tern is taken back: "),
        "the taking back is refused, naming the session that wasn't told: {back:?}"
    );
    assert!(
        refused(&again).contains("7WRKR1 was told a carry to tern at "),
        "and its order stands as it did, so asked again the session is told no other: \
         {again:?}"
    );
}
