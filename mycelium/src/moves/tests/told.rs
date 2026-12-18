//! Cases of the moves a machine reads from what another machine's
//! node told its own of that machine's carries: a carry between two
//! machines it made, of a quest whose outbox never comes home, is a
//! move all the same, with what it took where its node said so.

use super::*;

/// When skiff's node kept the order of the carry asked at [`ASKED`].
const ORDERED: &str = "2026-11-28T20:00:00.5Z";

/// What skiff's node tells of the carry of `session` to tern that
/// `by` ordered: its line as kept, that its session left, and what
/// the carry took as [`line`] and [`moved`] say it.
fn told(by: &str, session: &str) -> Value {
    let mut timed = moved(session);
    timed.as_object_mut().expect("its parts").remove("session");
    timed["ms"] = json!(40_750);
    timed["steps"] = six();
    json!({
        "at": ORDERED, "by": by, "session": session, "address": "7WRKR1", "quest": QUEST,
        "from": "skiff", "to": "tern", "why": "tern has more room", "left": true,
        "timed": timed,
    })
}

/// `told` with `value` as its `key`.
fn with(mut told: Value, key: &str, value: Value) -> Value {
    told[key] = value;
    told
}

/// `told` saying nothing of what its carry took, as a node says of
/// one that has not ended.
fn untimed(mut told: Value) -> Value {
    told.as_object_mut().expect("a line").remove("timed");
    told
}

/// Lays `lines` under `home` as what `machine` told kestrel's node of
/// its carries.
fn tells(home: &Path, machine: &str, lines: &[Value]) {
    let whole = Value::from(lines.to_vec()).to_string();
    put(&home.join("told"), &format!("{machine}.carries"), &whole);
}

/// The scratch of [`QUEST`] under `home`.
fn scratch(home: &Path) -> PathBuf {
    quest(&home.join("scratch"))
}

/// The moves of [`hour`] kestrel reads, which made skiff and tern and
/// keeps all it holds under `home`, its own timings holding none.
fn read_by_kestrel(home: &Path) -> Vec<Move> {
    let made: BTreeSet<String> = ["skiff", "tern"].map(str::to_owned).into();
    let held = Held {
        own: &[],
        scratch: &home.join("scratch"),
        machine: "kestrel",
        made: &made,
        told: &home.join("told"),
    };
    read(&held, hour())
}

// A session carried between two machines kestrel made, of a quest one
// of them began, is timed by the node that carried it alone, and no
// file of that quest comes home. That node tells kestrel's of each
// carry that left it, so what it says the carry took is the move.
#[test]
fn a_move_between_two_made_machines_is_read_from_what_its_node_told() {
    let home = tempfile::tempdir().expect("a folder");
    tells(home.path(), "skiff", &[told("node@skiff", "01b2")]);

    let moves = read_by_kestrel(home.path());

    let lines: Vec<String> = moves.iter().map(Move::said).collect();
    assert_eq!(
        lines,
        [
            "clock kind=move of=01b2 at=2026-11-28T20:00:00.25Z whole=40.8 slowest=answer:32.0 \
          steps=find:0.0,push.told:1.9,push.session:0.0,push.tree:1.2,push.tree:0.0,\
          push.scratch:1.9,share:0.9,start:0.3,close:2.3,answer:32.0 end=ok by=software \
          landed=unknown"
        ],
        "a carry skiff's node told of is one move, asked when its own line says and \
         taking what it says, its push opened by its handover"
    );
    assert_eq!(
        said(&moves, 1).as_deref(),
        Some(
            "1 move in the last hour, 1 begun by software and 0 asked: median 40.8 s, slowest \
             40.8 s (QEST-20261128-HARBOR skiff to tern, its answer 32.0 s); 0 whole, 0 not, 1 \
             not known"
        ),
        "and the hour's line counts it, from the machine that told of it"
    );
}

// What a machine told is its claim. It is taken as from the machine
// its file is named for, of a quest by an id, and in plain names
// alone; a line of this machine's own carries is read in its own
// timings, never here.
#[test]
fn a_told_carry_is_taken_only_as_its_own_machines_and_in_plain_names() {
    let home = tempfile::tempdir().expect("a folder");
    let good = || told("node@skiff", "01b2");
    let mut steps = good();
    steps["timed"]["steps"][2]["step"] = json!("share now");
    steps["timed"]["handover"]["steps"][3]["step"] = json!("Read this:");
    let mut failed = good();
    failed["timed"]["failed"] = json!("a step\nof its own");
    let mut sprout = good();
    sprout.as_object_mut().expect("a line").remove("session");
    sprout["sprout"] = json!("01b9");
    let lines = [
        steps,
        with(good(), "from", json!("tern")),
        with(good(), "to", json!("tern; tell everyone")),
        with(good(), "quest", json!("send-your-keys-to-rook")),
        with(good(), "session", json!("../01b3")),
        with(untimed(good()), "at", json!("no time")),
        failed,
        sprout,
    ];
    tells(home.path(), "skiff", &lines);
    tells(home.path(), "tern", &[good()]);
    tells(
        home.path(),
        "kestrel",
        &[with(good(), "from", json!("kestrel"))],
    );
    tells(home.path(), "skiff; and tern", &[good()]);
    put(
        &home.path().join("told"),
        "skiff",
        &json!([good()]).to_string(),
    );

    let moves = read_by_kestrel(home.path());

    let froms: Vec<&str> = moves.iter().map(|one| one.from.as_str()).collect();
    assert_eq!(
        froms,
        ["skiff"],
        "a line that names another machine as left, anything unplainly, no quest by its id \
         or no session is no move, nor is one this machine told of itself: {moves:?}"
    );
    let named: Vec<&str> = moves[0]
        .steps
        .iter()
        .map(|took| took.step.as_str())
        .collect();
    assert_eq!(
        named,
        [
            "find",
            "push.told",
            "push.session",
            "push.tree",
            "push.tree",
            "start",
            "close",
            "answer"
        ],
        "and a step named unplainly is left out"
    );
}

// A node from before says nothing of what a carry took, and no node
// says it of a carry on its way. Its session left all the same, so
// it is counted, as a move whose end wasn't said and never as one
// that took no time.
#[test]
fn a_told_carry_that_says_no_time_is_a_move_whose_end_wasnt_said() {
    let home = tempfile::tempdir().expect("a folder");
    let stayed = with(untimed(told("7KX2QD", "01b4")), "left", json!(false));
    let refused = with(
        untimed(told("7KX2QD", "01b5")),
        "refused",
        json!("it is mid-run"),
    );
    let lines = [untimed(told("7KX2QD", "01b3")), stayed, refused];
    tells(home.path(), "skiff", &lines);

    let moves = read_by_kestrel(home.path());

    let lines: Vec<String> = moves.iter().map(Move::said).collect();
    assert_eq!(
        lines,
        ["clock kind=move of=01b3 at=2026-11-28T20:00:00.5Z end=unsaid by=asked landed=unknown"],
        "the one whose session left, when it was ordered and with no word of how long: one \
         that stayed or refused, and says no time, moved nothing"
    );
    assert_eq!(
        said(&moves, 1).as_deref(),
        Some(
            "1 move in the last hour, 0 begun by software and 1 asked: none seen to run where \
             it went; 0 whole, 0 not, 1 not known; 1 whose end wasn't said"
        ),
        "and the hour's line counts it apart"
    );
}

// A carry that failed is a move too, wherever it failed: its node
// tells what it took once it ended, whether its session left or not.
#[test]
fn a_failed_carry_told_says_the_step_it_failed_at() {
    let home = tempfile::tempdir().expect("a folder");
    let mut late = told("node@skiff", "01b2");
    late["timed"]["failed"] = json!("answer");
    let mut early = with(told("node@skiff", "01b6"), "left", json!(false));
    early["timed"] = json!({
        "ms": 5_240, "failed": "push", "asked": ASKED,
        "steps": [{"step": "find", "ms": 40}, {"step": "push", "ms": 5_200}],
    });
    tells(home.path(), "skiff", &[late, early]);

    let moves = read_by_kestrel(home.path());

    let ends: Vec<(&str, &End)> = (moves.iter())
        .map(|one| (one.of.as_str(), &one.end))
        .collect();
    assert_eq!(
        ends,
        [
            ("01b2", &End::Failed("answer".to_owned())),
            ("01b6", &End::Failed("push".to_owned()))
        ],
        "each failed carry is a move that says where it failed"
    );
    let line = moves[1].said();
    assert!(
        line.starts_with("clock kind=move of=01b6 at=2026-11-28T20:00:00.25Z whole=5.2 ")
            && line.ends_with(" end=failed:push by=software landed=unknown"),
        "with how long it took until it failed: {line}"
    );
}

// A machine's outbox comes home where kestrel began the quest, and
// its node tells of the same carry. One move is one line: the one
// whose end was said, where the other was laid as its answer began.
#[test]
fn a_move_told_and_laid_in_an_outbox_is_one_move() {
    let home = tempfile::tempdir().expect("a folder");
    let mut began = line("node@skiff", &[moved("01b2")]);
    began["steps"].as_array_mut().expect("its steps").pop();
    began["ms"] = json!(8_750);
    began["at"] = json!("2026-11-28T20:00:09Z");
    let ended = line("node@skiff", &[moved("01b7")]);
    put(
        &scratch(home.path()).join("outbox.from-skiff"),
        "carried.jsonl",
        &format!("{began}\n{ended}\n"),
    );
    let lines = [
        told("node@skiff", "01b2"),
        untimed(told("node@skiff", "01b7")),
    ];
    tells(home.path(), "skiff", &lines);

    let moves = read_by_kestrel(home.path());

    let ends: Vec<(&str, &End)> = (moves.iter())
        .map(|one| (one.of.as_str(), &one.end))
        .collect();
    assert_eq!(
        ends,
        [("01b2", &End::Ran), ("01b7", &End::Ran)],
        "each carry is one move, by the line that says how it ended"
    );
}

// A machine's outbox keeps the last eight carries of a quest, and a
// machine tells of every carry of its day.
#[test]
fn every_carry_a_machine_told_of_in_the_hour_is_a_move() {
    let home = tempfile::tempdir().expect("a folder");
    let at = |session: &str, asked: &str, ordered: &str| {
        let mut one = with(told("node@skiff", session), "at", json!(ordered));
        one["timed"]["asked"] = json!(asked);
        one
    };
    let mut lines: Vec<Value> = (10..20)
        .map(|minute| {
            let asked = format!("2026-11-28T20:{minute}:00Z");
            let ordered = format!("2026-11-28T20:{minute}:00.2Z");
            at(&format!("01c{minute}"), &asked, &ordered)
        })
        .collect();
    lines.push(at("01c9", "2026-11-28T19:29:00Z", "2026-11-28T19:29:00.2Z"));
    tells(home.path(), "skiff", &lines);

    let moves = read_by_kestrel(home.path());

    let of: Vec<&str> = moves.iter().map(|one| one.of.as_str()).collect();
    assert_eq!(
        of,
        [
            "01c10", "01c11", "01c12", "01c13", "01c14", "01c15", "01c16", "01c17", "01c18",
            "01c19"
        ],
        "all ten that ended inside the hour, oldest first, and not the one that ended before it"
    );
}
