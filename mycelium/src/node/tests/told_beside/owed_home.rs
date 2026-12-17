//! What a made worker's node owes the machine that made it of a carry
//! it made to a worker beside it, past the day it tells every link
//! of: it is laid apart for the end that tells that machine, however
//! old, until that machine has heard it, and a day after; only the
//! newest so many; and no other carry is.
//!
//! Tern is the worker here, made by skiff, and osprey the worker
//! beside it. What tern owes skiff is read off the file tern's node
//! lays for its end, and what skiff heard is said by the file that
//! end keeps as it tells, with the marks tern's store keeps of its
//! link with skiff.

use super::*;

/// The most carries a worker's node owes the machine that made it at
/// once.
const MOST: usize = 64;

/// How long a link stands past a telling, in milliseconds, before
/// what was told over it reads as heard.
const HEARD_AFTER: i64 = 3 * 60 * 1000;

/// Tern's node and where it keeps what it shares, all under `dir`.
/// Skiff made it where `made`, by the record a made machine keeps,
/// and no machine did where not.
fn terns_node(dir: &Path, made: bool) -> (Shared<Memory>, Places) {
    let shares = shares_in(&dir.join("terns"));
    fs::create_dir_all(&shares.state).expect("its state");
    if made {
        fs::write(shares.state.join("made-by"), "skiff").expect("its maker kept");
    }
    let given = Given {
        state: shares.state.clone(),
        sharing: Some(shares.clone()),
        carries: dir.join("terns").join("carries.jsonl"),
        ..bare(dir.join("terns-steer"), None)
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let hello = (membership.hello(), dir.join("terns-node"));
    let (node, _) = Shared::of(Memory::default(), hello, given, to_dial);
    (node, shares)
}

/// The record of carries of `tern`'s node.
fn record(tern: &Shared<Memory>) -> PathBuf {
    tern.carries.clone()
}

/// Keeps in `tern`'s record a carry of `session`, on [`QUEST`],
/// ordered `minutes` ago from `from` to `to`, and answers its id.
fn ordered(tern: &Shared<Memory>, session: &str, (from, to): (&str, &str), minutes: i64) -> String {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let line = json!({
        "at": at.to_string(), "by": "WCJQSG", "session": session, "address": "QN3P7B",
        "quest": QUEST, "from": from, "to": to, "why": "it needs the camera",
    });
    let mut kept = fs::read_to_string(record(tern)).unwrap_or_default();
    kept.push_str(&line.to_string());
    kept.push('\n');
    fs::write(record(tern), kept).expect("the carry is kept");
    format!("{session}:{at}")
}

/// Has `session` leave tern a minute after its carry, ordered
/// `minutes` ago, as its done file in the quest's handover says.
fn leaves(tern: &Shared<Memory>, shares: &Places, session: &str, minutes: i64) {
    let handover = through::handover(&shares.scratch, QUEST, &tern.hostname);
    fs::create_dir_all(&handover).expect("the handover");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes - 1);
    let done = json!({"session": session, "at": at.to_string()});
    fs::write(
        handover.join(format!("{session}.done.json")),
        done.to_string(),
    )
    .expect("it left");
}

/// A carry of `session` from tern to osprey, ordered `minutes` ago,
/// whose session left: its id.
fn carried_beside(tern: &Shared<Memory>, shares: &Places, session: &str, minutes: i64) -> String {
    leaves(tern, shares, session, minutes);
    ordered(tern, session, ("tern", "osprey"), minutes)
}

/// Each line `file` holds that reads, in order; none where it isn't
/// there.
fn lines_in(file: &Path) -> Vec<Value> {
    let held = fs::read_to_string(file).unwrap_or_default();
    held.lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// What tern's node owes skiff at a look now: the lines it lays for
/// the end that tells skiff, in their order.
fn owed(tern: &Shared<Memory>, shares: &Places) -> Vec<Value> {
    tern.tell_carries();
    lines_in(&shares.state.join("carries-owed-home.jsonl"))
}

/// The sessions of `lines`, in their order.
fn sessions(lines: &[Value]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line["session"].as_str().unwrap_or_default())
        .collect()
}

/// What tern's node tells every link of its carries, as its store
/// keeps it under its name.
fn told_every_link(tern: &Shared<Memory>) -> Vec<Value> {
    tern.store.told_carries().remove("tern").unwrap_or_default()
}

/// Keeps, as tern's end does when it tells skiff, that it told of the
/// carry `id` at `at` over the link let in at `link`, both in
/// milliseconds.
fn told_skiff(shares: &Places, id: &str, (link, at): (i64, i64)) {
    let kept = json!({"told": id, "link": link, "at": at});
    fs::write(
        shares.state.join("carries-told-home.jsonl"),
        format!("{kept}\n"),
    )
    .expect("what its end told is kept");
}

/// The lines of the node's own in tern's record that name the carry
/// `id`: what it keeps beside a carry's line.
fn kept_beside(tern: &Shared<Memory>, id: &str) -> Vec<Value> {
    let own = |line: &Value| {
        let named = |said: &Value| said.as_str() == Some(id);
        line.get("session").is_none() && line.as_object().is_some_and(|own| own.values().any(named))
    };
    lines_in(&record(tern)).into_iter().filter(own).collect()
}

// A laptop shut for a weekend is silent past a day, and a worker told
// the machine that made it only the carries of its last day: so every
// session one worker carried to another meanwhile wrote where it
// landed, and none of it came home.
#[tokio::test]
async fn a_carry_beside_its_maker_never_heard_is_owed_it_past_its_day_and_gives_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), true);
    carried_beside(&tern, &terns, "s1", 30 * 60);
    let owed = owed(&tern, &terns);
    let [carry] = &owed[..] else {
        panic!("tern owes skiff the carry it made to osprey 30 hours ago: {owed:?}");
    };
    assert_eq!(
        (
            &carry["session"],
            &carry["from"],
            &carry["to"],
            &carry["left"]
        ),
        (&json!("s1"), &json!("tern"), &json!("osprey"), &json!(true)),
        "as it tells any carry of its own that left: {carry}"
    );
    assert_eq!(
        told_every_link(&tern),
        Vec::<Value>::new(),
        "and tells every link of its last day's alone, as before"
    );
    // Skiff's end keeps what tern's end tells it under tern's name,
    // and skiff's node gives by it at its minute.
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    tells(&store, "tern", &owed);
    a_minute_until(&skiff, || {
        shares.given_a_session_for_a_carry("osprey", QUEST)
    })
    .await;
}

// The term the lead set: what a worker tells its maker of a carry is
// kept until that maker has heard it, and a clock may end the telling
// only of a carry the maker heard.
#[tokio::test]
async fn a_carry_owed_its_maker_is_owed_until_a_link_stood_past_its_telling_and_a_day_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), true);
    let id = carried_beside(&tern, &terns, "s1", 6 * 24 * 60);
    assert_eq!(
        sessions(&owed(&tern, &terns)),
        ["s1"],
        "owed six days on, no link having told skiff of it"
    );
    let now = jiff::Timestamp::now().as_millisecond();
    let (link, told) = (now - 10 * 60 * 1000, now - 9 * 60 * 1000);
    let marks = |let_in: i64, until: i64| {
        (tern.store.mark_admitted("skiff", let_in)).expect("its link is let in");
        (tern.store.mark_linked("skiff", until)).expect("its link is marked");
    };
    // Told over a link that has stood a minute past the telling.
    marks(link, told + 60 * 1000);
    told_skiff(&terns, &id, (link, told));
    assert_eq!(
        sessions(&owed(&tern, &terns)),
        ["s1"],
        "owed while the link it was told over has yet to stand past the telling"
    );
    // Told over an earlier link than the one that stands.
    marks(link + 1, told + HEARD_AFTER);
    assert_eq!(
        sessions(&owed(&tern, &terns)),
        ["s1"],
        "and while only a link let in since has stood, which told nothing of it"
    );
    assert_eq!(
        kept_beside(&tern, &id),
        Vec::<Value>::new(),
        "so nothing is kept of skiff having heard it"
    );
    // The link it was told over has stood past the telling.
    marks(link, told + HEARD_AFTER);
    assert_eq!(
        sessions(&owed(&tern, &terns)),
        ["s1"],
        "heard, it is owed for a day after, as a carry heard at once is told for one"
    );
    let beside = kept_beside(&tern, &id);
    let [heard] = &beside[..] else {
        panic!("the node keeps one line beside the carry's, that skiff heard it: {beside:?}");
    };
    // A node started again over the same record, its link's marks
    // gone, reads it as heard still; and a day after it was heard,
    // which the line says, it is owed no longer.
    marks(link + 2, 0);
    assert_eq!(
        sessions(&owed(&tern, &terns)),
        ["s1"],
        "what was heard stands heard, whatever link stands since"
    );
    assert_eq!(
        kept_beside(&tern, &id),
        beside,
        "and no second line is kept of it"
    );
    let mut aged = heard.clone();
    let day = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(25);
    aged["said"] = json!(day.to_string());
    let kept = fs::read_to_string(record(&tern)).expect("the record reads");
    let kept = kept.replace(&heard.to_string(), &aged.to_string());
    fs::write(record(&tern), kept).expect("the record is kept");
    assert_eq!(
        owed(&tern, &terns),
        Vec::<Value>::new(),
        "a day after skiff heard it, the clock ends its telling"
    );
}

// The count: a maker that never comes back would otherwise be owed
// every carry a worker ever made beside it, each looked at every
// minute.
#[tokio::test]
async fn only_the_newest_carries_beside_are_owed_the_machine_that_made_a_worker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), true);
    for n in 0..=MOST {
        let minutes = 30 * 60 + i64::try_from(n).expect("a small count");
        carried_beside(&tern, &terns, &format!("s{n}"), minutes);
    }
    let owed = owed(&tern, &terns);
    let newest: Vec<String> = (0..MOST).map(|n| format!("s{n}")).collect();
    assert_eq!(
        sessions(&owed),
        newest,
        "the newest {MOST} are owed, newest first, and the one before them is not"
    );
}

/// Has `session` refuse its carry from tern, ordered `minutes` ago,
/// a minute after it, as the harness writes a refusal: whole, beside
/// its name, and renamed into place.
fn refuses(tern: &Shared<Memory>, shares: &Places, session: &str, minutes: i64) {
    let handover = through::handover(&shares.scratch, QUEST, &tern.hostname);
    fs::create_dir_all(&handover).expect("the handover");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes - 1);
    let refusal = json!({"session": session, "why": "it holds a lease", "at": at.to_string()});
    let written = handover.join(format!("{session}.refused.json.new"));
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join(format!("{session}.refused.json"))).expect("put in place");
}

// What a worker's node owes the machine that made it is a carry by
// which that machine's node would give: none it heard of as its own,
// none another machine tells of, and none whose session stayed.
#[tokio::test]
async fn only_a_carry_that_left_for_a_machine_beside_is_owed_the_machine_that_made_a_worker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), true);
    let old = 30 * 60;
    // Home, to the machine that made it.
    leaves(&tern, &terns, "home", old);
    ordered(&tern, "home", ("tern", "skiff"), old);
    // One this node asked of osprey's, which is osprey's to tell of.
    leaves(&tern, &terns, "anothers", old);
    ordered(&tern, "anothers", ("osprey", "kestrel"), old);
    // Only ordered: its session never left.
    ordered(&tern, "stayed", ("tern", "osprey"), old);
    // Its session refused, whatever its done file says.
    leaves(&tern, &terns, "refused", old);
    refuses(&tern, &terns, "refused", old);
    ordered(&tern, "refused", ("tern", "osprey"), old);
    assert_eq!(
        owed(&tern, &terns),
        Vec::<Value>::new(),
        "a carry home, another machine's, one only ordered and one refused are owed nothing"
    );
}

// A carry the machine that made a worker heard of within its day
// ages out at the day, as every carry does.
#[tokio::test]
async fn a_carry_beside_its_maker_heard_within_its_day_ages_out_at_the_day() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), true);
    let id = carried_beside(&tern, &terns, "s1", 30 * 60);
    let said = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(29);
    let heard = json!({"heard": id, "said": said.to_string()});
    let mut kept = fs::read_to_string(record(&tern)).expect("the record reads");
    kept.push_str(&heard.to_string());
    kept.push('\n');
    fs::write(record(&tern), kept).expect("the record is kept");
    assert_eq!(
        owed(&tern, &terns),
        Vec::<Value>::new(),
        "heard an hour after it was ordered, it is owed nothing once its day ends"
    );
    assert_eq!(
        told_every_link(&tern),
        Vec::<Value>::new(),
        "and no link is told of it"
    );
}

// A machine nothing made has no machine to owe a carry: it tells its
// links of its last day's and keeps nothing more.
#[tokio::test]
async fn a_machine_nothing_made_owes_no_machine_a_carry_past_its_day() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), false);
    carried_beside(&tern, &terns, "s1", 30 * 60);
    assert_eq!(
        owed(&tern, &terns),
        Vec::<Value>::new(),
        "no machine made tern, so its carry to osprey is owed to none"
    );
    assert!(
        !terns.state.join("carries-owed-home.jsonl").exists(),
        "and it lays nothing for an end to tell"
    );
}

// A carry of the last day is told every link, the machine that made a
// worker among them, so it is owed that machine apart from them only
// once its day ends.
#[tokio::test]
async fn a_carry_beside_within_its_day_is_told_every_link_and_owed_apart_to_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, terns) = terns_node(dir.path(), true);
    carried_beside(&tern, &terns, "s1", 60);
    assert_eq!(
        owed(&tern, &terns),
        Vec::<Value>::new(),
        "an hour old, it is laid apart for no end"
    );
    let told = told_every_link(&tern);
    let [carry] = &told[..] else {
        panic!("tern tells every link of the carry it made an hour ago: {told:?}");
    };
    assert_eq!(
        (&carry["session"], &carry["to"], &carry["left"]),
        (&json!("s1"), &json!("osprey"), &json!(true)),
        "as one that left for osprey: {carry}"
    );
}
