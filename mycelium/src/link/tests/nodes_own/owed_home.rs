//! What a made machine's end tells the machine that made it of the
//! carries its node owes that machine past their day, which the node
//! lays apart from what it tells every link: they are told beside
//! the day's, the end keeps for its node which it told and when, and
//! no other end is told any of them.

use super::*;

/// The file, in what skiff keeps under `dir`, that skiff's node lays
/// the carries it owes the machine that made it in.
fn owed_in(dir: &std::path::Path) -> PathBuf {
    places_in(dir).state.join("carries-owed-home.jsonl")
}

/// Lays `owed` as the carries skiff's node owes the machine that
/// made it, a line each, as that node lays them.
fn owes(dir: &std::path::Path, owed: &[Value]) {
    let lines = owed.iter().fold(String::new(), |lines, carry| {
        lines + &carry.to_string() + "\n"
    });
    std::fs::create_dir_all(places_in(dir).state).expect("its state");
    std::fs::write(owed_in(dir), lines).expect("what it owes is laid");
}

/// A carry skiff's node made three days before the day of
/// [`left_for`]'s: its session `session` left for osprey.
fn left_days_ago(session: &str) -> Value {
    let mut carry = left_for("skiff", "osprey", session);
    carry["at"] = json!("2026-11-13T08:05:00Z");
    carry
}

// A machine told the one that made it only what its node tells
// every link, the carries of its last day: one that left it while
// that machine was out of reach for longer was told to nobody.
#[tokio::test(start_paused = true)]
async fn a_made_machine_tells_the_machine_that_made_it_of_the_carries_its_node_owes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let own = left_for("skiff", "tern", "s1");
    let mut ordered = left_for("skiff", "tern", "s2");
    ordered["left"] = json!(false);
    skiff
        .put_told_carries("skiff", &[own.clone(), ordered.clone()])
        .expect("the carries are kept");
    let owed = left_days_ago("s9");
    owes(dir.path(), std::slice::from_ref(&owed));
    let (reading, _kestrel, _link) =
        says_it_made_skiff(&skiff, dir.path(), ("kestrel", "walgit")).await;
    let mut lines = BufReader::new(reading).lines();
    let tells = |frame: &Frame| matches!(frame, Frame::Carries { .. });
    let heard = heard_until(&mut lines, tells).await;
    let told = [own.clone(), ordered.clone(), owed.clone()];
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if *carries == told),
        "kestrel, which made skiff, hears of the day's and, after them, of the one owed \
         it: {heard:?}"
    );
    // What the end keeps for its node: each carry it told as left,
    // when, and the mark of the link it told it over.
    let kept = places_in(dir.path()).state.join("carries-told-home.jsonl");
    let link = skiff.admitted_at("kestrel").expect("the link is let in");
    let kept: Vec<Value> = std::fs::read_to_string(kept)
        .expect("the end keeps what it told")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line"))
        .collect();
    let ids: Vec<(&Value, &Value)> = kept
        .iter()
        .map(|line| (&line["told"], &line["link"]))
        .collect();
    assert_eq!(
        ids,
        [
            (&json!("s1:2026-11-16T08:05:00Z"), &json!(link)),
            (&json!("s9:2026-11-13T08:05:00Z"), &json!(link)),
        ],
        "each carry it told as left, by its id, under the mark its link was let in at"
    );
    let first: Vec<&Value> = kept.iter().map(|line| &line["at"]).collect();
    assert!(
        first
            .iter()
            .all(|at| at.as_i64().is_some_and(|at| at >= link)),
        "and when, no earlier than the link: {kept:?}"
    );
    // Another is owed: it is told at the link's next keep, since a
    // file tells a link nothing as it changes, and what was told
    // before keeps the time it was first told at.
    let next = left_days_ago("s8");
    owes(dir.path(), &[next.clone(), owed.clone()]);
    tokio::time::advance(KEEP_EVERY).await;
    let heard = heard_until(&mut lines, tells).await;
    let told = [own, ordered, next, owed];
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if *carries == told),
        "at its link's next keep kestrel hears of the one owed since: {heard:?}"
    );
    let again = places_in(dir.path()).state.join("carries-told-home.jsonl");
    let again: Vec<Value> = std::fs::read_to_string(again)
        .expect("the end keeps what it told")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line"))
        .collect();
    let when = |lines: &[Value], id: &str| {
        let named = lines.iter().find(|line| line["told"] == id);
        named.map(|line| line["at"].clone())
    };
    for id in ["s1:2026-11-16T08:05:00Z", "s9:2026-11-13T08:05:00Z"] {
        assert_eq!(
            when(&again, id),
            when(&kept, id),
            "{id} is kept as told when it first was, over this link"
        );
    }
    assert!(
        when(&again, "s8:2026-11-13T08:05:00Z").is_some(),
        "and the one told since beside them: {again:?}"
    );
}

// What a machine owes the one that made it is told to that machine
// alone: an end no key proved made it is any machine beside it, and
// hears what every link is told and no more.
#[tokio::test(start_paused = true)]
async fn an_end_no_key_proved_made_a_machine_hears_of_no_carry_owed_the_one_that_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let own = left_for("skiff", "tern", "s1");
    skiff
        .put_told_carries("skiff", std::slice::from_ref(&own))
        .expect("the carries are kept");
    owes(dir.path(), &[left_days_ago("s9")]);
    let (reading, _kestrel, _link) =
        says_it_made_skiff_let_in(&skiff, dir.path(), ("kestrel", "walgit"), false).await;
    let tells = |frame: &Frame| matches!(frame, Frame::Carries { .. });
    let heard = heard_until(&mut BufReader::new(reading).lines(), tells).await;
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if *carries == [own]),
        "an end no key proved hears of the day's alone: {heard:?}"
    );
    assert!(
        !places_in(dir.path())
            .state
            .join("carries-told-home.jsonl")
            .exists(),
        "and nothing is kept as told the machine that made skiff"
    );
}
