//! What the machine a carried session left answers the end of its
//! link with the machine that session runs on, asked to let the trees
//! its carry left go now: skiff is the machine left, tern the one
//! that asks, and a `pi-carry` the test writes stands in for the
//! harness's, saying what it was given and answering as each case
//! needs.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::starter_said::ends_link_with;
use super::*;

/// The quest HARBOR's session works on.
pub(super) const HARBOUR: &str = "QEST-20261115-HARBOR";

/// Why skiff refuses an asker that says no machine asks.
const NO_MACHINE: &str = "skiff lets a carried session's trees go only as the end of its link \
                          with the machine that session runs on asks it: ask it of the node \
                          where that session runs";

/// Why skiff refuses an asker not proved the end of its link with the
/// machine it says asks.
const NO_END: &str = "skiff lets a carried session's trees go only as the end of its link with \
                      the machine that asks, and this asker isn't proved that end: ask it of \
                      the node where that session runs";

/// Why skiff refuses an ask that names more than its bounds.
const NAMED_LONG: &str = "skiff takes no ask to settle that names no session or one past 128 \
                          bytes, or a tree by no whole path or one past 4096";

/// Why skiff refuses where its newest carry of the session isn't one
/// from skiff.
const NO_CARRY: &str = "skiff keeps no carry of that session from skiff as its newest, so it \
                        holds no trees such a carry left; ask the machine it was last carried \
                        from";

/// Why skiff refuses a session it sees running on itself.
const RUNS_HERE: &str = "skiff sees that session running on skiff, so the trees its carry left \
                         there are in use and stay";

/// Why skiff refuses a session it doesn't see running on tern.
const NOT_THERE: &str = "skiff doesn't see that session running on tern now, so it lets none \
                         of its trees go as tern asks; ask again once it does";

/// Why skiff refuses a carry kept for good as seen back.
const CAME_BACK: &str = "skiff keeps that carry's trees for good (its session came back to \
                         skiff); they stay until that session, carried back to skiff, lets \
                         them go there itself";

/// Why skiff refuses a carry kept for good by words past what its
/// refusal quotes: cut, so that its way on is said whole.
const KEPT_LONG: &str = "skiff keeps that carry's trees for good (2 of session s-harbour's \
                         trees hold work the carry lacks; …); they stay until that \
                         session, carried back to skiff, lets them go there itself";

/// Why skiff refuses beside a settling of the same carry.
const UNDER_WAY: &str = "skiff is settling that carry now, or lost a settling's answer and asks \
                         it again once its node starts afresh; ask again in a minute";

/// What a stand-in answers that lets one tree go and finds one gone.
const LETS_ONE_GO: &str = r#"echo '{"kind":"tree","path":"w/harbour","did":"let go"}'
echo '{"kind":"tree","path":"w/quay","did":"gone"}'
echo '{"kind":"settled","session":"s-harbour","let":1}'"#;

/// What `machine` answers an ask to settle said as `asked` says at
/// its socket: what it answers as JSON, or why it refused.
pub(super) async fn asked_to_settle(
    machine: &Shared<Memory>,
    asked: Value,
) -> Result<Value, String> {
    let asked =
        serde_json::from_value(json!({ "SettleAsked": asked })).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// The ask tern's node makes for HARBOR's session, of every tree its
/// carry left.
pub(super) fn of_harbour() -> Value {
    json!({"session": "s-harbour", "from": MAKER})
}

/// Puts in `dir` a `pi-carry` that writes down what it was given, a
/// line each time, in `dir`'s `given`, and then runs `answer`.
pub(super) fn stands_in(dir: &Path, answer: &str) {
    let text = dir.join("pi-carry.sh");
    let given = dir.join("given").display().to_string();
    let script = format!("#!/bin/sh\necho \"$*\" >> {given}\n{answer}\n");
    fs::write(&text, script).expect("the stand-in is written");
    // Put in place by a child process: a fork of another test's that
    // held the file open for writing would keep it from running.
    let put = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join("pi-carry"))
        .status()
        .expect("install runs");
    assert!(put.success(), "the stand-in is put in place");
}

/// Skiff, asked by the end of its link with tern, keeping its carries
/// and what settling them came to in `dir`, and asking the `pi-carry`
/// there ([`stands_in`]), which runs `answer`.
pub(super) fn skiff_settling(dir: &Path, answer: &str) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut machine, dir, MAKER);
    machine.carries = dir.join("carries.jsonl");
    stands_in(dir, answer);
    machine.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "home".to_owned(),
        answers_within: Duration::from_secs(60),
    })));
    machine
}

/// Keeps in `machine`'s record a carry of `session` from `from` to
/// `to`, ordered `ago` before now.
pub(super) fn carried(
    machine: &Shared<Memory>,
    session: &str,
    (from, to): (&str, &str),
    ago: Duration,
) {
    let ago = jiff::SignedDuration::try_from(ago).expect("a span");
    let carry = json!({"at": (jiff::Timestamp::now() - ago).to_string(), "by": "person",
                       "session": session, "address": "HARBOR", "quest": HARBOUR,
                       "from": from, "to": to, "why": "it goes on", "fence": "none"});
    ordered::keep(&machine.carries, &carry).expect("the carry is kept");
}

/// Has `machine` see `session` running on `on`, idle.
pub(super) fn seen_on(machine: &Shared<Memory>, session: &str, on: &str) {
    let at = jiff::Timestamp::now().to_string();
    let presence = json!({"session": session, "addresses": ["HARBOR"], "groups": [],
                          "busy": false, "state": "idle", "quest": HARBOUR, "at": at});
    if on == machine.machine {
        machine.store.start_here(session, presence, true);
    } else {
        machine.store.start_elsewhere(session, on, presence);
    }
    machine.read_sessions();
}

/// Skiff as [`skiff_settling`] makes it, having carried HARBOR's
/// session to tern a minute ago and seeing it run there.
pub(super) fn skiff_left_by_harbour(dir: &Path, answer: &str) -> Shared<Memory> {
    let machine = skiff_settling(dir, answer);
    carried(
        &machine,
        "s-harbour",
        ("skiff", MAKER),
        Duration::from_secs(60),
    );
    seen_on(&machine, "s-harbour", MAKER);
    machine
}

/// What the stand-in in `dir` was given, a line each time it ran.
fn given(dir: &Path) -> Vec<String> {
    // One that never ran wrote nothing, which reads as no line.
    let given = fs::read_to_string(dir.join("given")).unwrap_or_default();
    given.lines().map(str::to_owned).collect()
}

/// What skiff keeps in `dir` of what settling came to, a line each,
/// without the carry and the time each names.
fn kept_of_settling(dir: &Path) -> Vec<Value> {
    // No file is no line kept.
    let kept = fs::read_to_string(dir.join("settles.jsonl")).unwrap_or_default();
    kept.lines()
        .map(|line| {
            let mut line: Value = serde_json::from_str(line).expect("a line is JSON");
            let fields = line.as_object_mut().expect("a line is an object");
            assert!(fields.remove("carry").is_some(), "it names its carry");
            assert!(fields.remove("at").is_some(), "it says when it was kept");
            line
        })
        .collect()
}

// Two sessions carried off a machine and then carried on from where
// they went were never settled where they first ran: the node there
// had started afresh and seen neither arrive, so the day's settling
// never asked, and their owners could reach no program on a machine
// they no longer ran on. The machine a session runs on now asks the
// one it left, which settles at once: no day's wait and no line of an
// arrival is asked for.
#[tokio::test]
async fn a_machine_lets_go_the_trees_a_carry_left_as_the_machine_its_session_runs_on_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_by_harbour(dir.path(), LETS_ONE_GO);
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Ok(json!({"Settled": {
            "trees": [{"path": "w/harbour", "did": "let go"}, {"path": "w/quay", "did": "gone"}],
            "let": 1,
        }})),
        "a carry a minute old, with no line kept of it, is settled as asked"
    );
    assert_eq!(
        given(dir.path()),
        [format!("settle {HARBOUR} --session s-harbour")],
        "its pi-carry is asked of the carry's quest and session, once"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        [json!({"did": "settled", "let": 1})],
        "and the line the day's settling would keep is kept, so the day's asks no more"
    );
}

// One tree named is let go alone, and says nothing of the carry's
// other trees, so no line is kept of it; what pi-carry says of its
// hypha's temporary folder, the one in its scratch and one that lies
// apart, is answered beside the trees in pi-carry's own words.
#[tokio::test]
async fn an_ask_that_names_one_tree_has_it_let_go_alone_and_keeps_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answer = r#"echo '{"kind":"tree","path":"w/harbour","did":"let go"}'
echo '{"kind":"scratch","path":"/scratch/harbour/tmp","did":"let go","bytes":4096}'
echo '{"kind":"temp","path":"/temps/harbour","did":"listed","bytes":512}'
echo '{"kind":"scratch","path":"/scratch/harbour","did":"stays","why":"only its tmp goes"}'
echo '{"kind":"settled","session":"s-harbour","let":1}'"#;
    let machine = skiff_left_by_harbour(dir.path(), answer);
    let one = json!({"session": "s-harbour", "tree": "/trees/w/harbour", "from": MAKER});
    assert_eq!(
        asked_to_settle(&machine, one).await,
        Ok(json!({"Settled": {
            "trees": [{"path": "w/harbour", "did": "let go"}],
            "scratch": [
                {"path": "/scratch/harbour/tmp", "did": "let go", "bytes": 4096},
                {"path": "/temps/harbour", "did": "listed", "bytes": 512},
                {"path": "/scratch/harbour", "did": "stays", "why": "only its tmp goes"},
            ],
            "let": 1,
        }})),
        "the tree and each temporary folder its pi-carry spoke of, one that lies apart too"
    );
    assert_eq!(
        given(dir.path()),
        [format!(
            "settle {HARBOUR} --session s-harbour --tree /trees/w/harbour"
        )],
        "its pi-carry is asked of that tree alone"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        Vec::<Value>::new(),
        "and no line is kept, since the carry's other trees weren't judged"
    );
}

// The four things a machine honours the ask by, each refusing alone
// where every other holds: the asker proved the end of its link with
// the machine that asks; its newest carry of the session one from
// itself; the session not back; and the session seen by this node
// on the machine that asks. A refusal runs no pi-carry.
#[tokio::test]
async fn each_thing_a_machine_honours_an_ask_to_settle_by_refuses_it_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_by_harbour(dir.path(), LETS_ONE_GO);

    // Who asks: a client that names no machine, a machine whose link
    // this asker isn't the end of, and a fenced process.
    assert_eq!(
        asked_to_settle(&machine, json!({"session": "s-harbour"})).await,
        Err(NO_MACHINE.to_owned())
    );
    let besides = json!({"session": "s-harbour", "from": BESIDE});
    assert_eq!(
        asked_to_settle(&machine, besides).await,
        Err(NO_END.to_owned())
    );
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(NO_END.to_owned())
    );
    (machine.client, machine.client_started) = (end, began);

    // Which carry: a session this machine keeps no carry of, and one
    // whose newest carry here is from another machine.
    seen_on(&machine, "s-wren", MAKER);
    let of_wren = json!({"session": "s-wren", "from": MAKER});
    assert_eq!(
        asked_to_settle(&machine, of_wren.clone()).await,
        Err(NO_CARRY.to_owned()),
        "no carry of it is kept here"
    );
    carried(
        &machine,
        "s-wren",
        ("skiff", "kestrel"),
        Duration::from_secs(7200),
    );
    carried(
        &machine,
        "s-wren",
        ("kestrel", MAKER),
        Duration::from_secs(60),
    );
    assert_eq!(
        asked_to_settle(&machine, of_wren).await,
        Err(NO_CARRY.to_owned()),
        "its newest carry kept here is one from kestrel"
    );

    // Where it runs: nowhere this node sees, on a third machine, and
    // here.
    machine.store.give_up_presences(&["s-harbour"]);
    machine.read_sessions();
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(NOT_THERE.to_owned()),
        "seen nowhere"
    );
    machine.store.give_up_presences(&[]);
    seen_on(&machine, "s-harbour", BESIDE);
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(NOT_THERE.to_owned()),
        "seen on a machine that isn't the one that asks"
    );
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(RUNS_HERE.to_owned())
    );

    // Back: a carry kept for good as seen back stays so, though its
    // session is seen on the machine that asks again.
    seen_on(&machine, "s-harbour", MAKER);
    let line = json!({"carry": carry_of(&machine, "s-harbour"), "did": "kept",
                      "why": "its session came back to skiff",
                      "at": jiff::Timestamp::now().to_string()});
    fs::write(dir.path().join("settles.jsonl"), format!("{line}\n")).expect("its line is kept");
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(CAME_BACK.to_owned())
    );
    let line = json!({"carry": carry_of(&machine, "s-harbour"), "did": "kept",
                      "why": "2 of session s-harbour's trees hold work the carry lacks; \
                              carry it again or record it, then settle.",
                      "at": jiff::Timestamp::now().to_string()});
    fs::write(dir.path().join("settles.jsonl"), format!("{line}\n")).expect("its line is kept");
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(KEPT_LONG.to_owned()),
        "a why past its bound is cut, never the way on"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and no refusal ran its pi-carry"
    );

    fs::remove_file(dir.path().join("settles.jsonl")).expect("its line is taken away");
    assert!(
        asked_to_settle(&machine, of_harbour()).await.is_ok(),
        "with each of them holding, the ask is honoured"
    );
}

/// The id `machine` keeps its newest carry of `session` by.
fn carry_of(machine: &Shared<Memory>, session: &str) -> String {
    let carries = kept::read(&machine.carries, jiff::Timestamp::MIN).expect("its carries read");
    let carry = carries
        .iter()
        .find(|carry| carry.said("session") == session);
    carry.expect("a carry of it is kept").id.clone()
}

// An ask names a session and a tree, and the node hands both to a
// program: neither is taken past its bound, nor a tree that is no
// whole path, which a program reads from a folder of its own.
#[tokio::test]
async fn an_ask_to_settle_that_names_more_than_its_bounds_is_refused_unrun() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_by_harbour(dir.path(), LETS_ONE_GO);
    let long = "s".repeat(129);
    let tree = format!("/{}", "t".repeat(4096));
    for asked in [
        json!({"session": long, "from": MAKER}),
        json!({"session": "", "from": MAKER}),
        json!({"session": "s-harbour", "tree": "w/harbour", "from": MAKER}),
        json!({"session": "s-harbour", "tree": "--force", "from": MAKER}),
        json!({"session": "s-harbour", "tree": tree, "from": MAKER}),
    ] {
        assert_eq!(
            asked_to_settle(&machine, asked).await,
            Err(NAMED_LONG.to_owned())
        );
    }
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "none of them ran its pi-carry"
    );
    let most = json!({"session": "s-harbour", "from": MAKER,
                      "tree": format!("/{}", "t".repeat(4095))});
    assert!(
        asked_to_settle(&machine, most).await.is_ok(),
        "a tree of 4096 bytes is taken"
    );
}

// Two settlings of one carry at once could each judge a tree the
// other lets go, so an ask beside one under way is refused, to be
// asked again, and is honoured once the first has ended.
#[tokio::test]
async fn an_ask_beside_a_settling_of_the_same_carry_is_refused_to_be_asked_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ends = dir.path().join("ends");
    // It waits no longer than its folder stands: a case that fails
    // takes the folder away, and its runtime ends only once every
    // pi-carry it ran has.
    let waits = format!(
        "while [ -d {} ] && [ ! -e {} ]; do sleep 0.05; done\n{LETS_ONE_GO}",
        dir.path().display(),
        ends.display()
    );
    let machine = skiff_left_by_harbour(dir.path(), &waits);
    let first = tokio::spawn({
        let machine = machine.clone();
        async move { asked_to_settle(&machine, of_harbour()).await }
    });
    let ran = || !given(dir.path()).is_empty();
    eventually("the first settling's pi-carry never ran", ran).await;
    // Bounded, and the first let end before it is judged: an ask
    // that ran beside the first would wait on the file as it does.
    let beside = tokio::time::timeout(
        Duration::from_secs(60),
        asked_to_settle(&machine, of_harbour()),
    )
    .await;
    fs::write(&ends, "").expect("the first is let end");
    assert_eq!(
        beside,
        Ok(Err(UNDER_WAY.to_owned())),
        "beside the first, under way, it is refused and runs nothing"
    );
    assert!(
        first.await.expect("the first ask ends").is_ok(),
        "the first is answered what it let go"
    );
    assert!(
        asked_to_settle(&machine, of_harbour()).await.is_ok(),
        "and an ask after it is honoured"
    );
    assert_eq!(
        given(dir.path()).len(),
        2,
        "its pi-carry ran for each of the two"
    );
}

// An ask settles whatever line stands, since its session wants the
// trees gone now: one pi-carry kept trees by, inside the day the
// day's settling waits, is asked again at once and its line kept
// anew. A line that says the carry settled stands for good, so an
// ask after it is answered what pi-carry finds and keeps none over it.
#[tokio::test]
async fn an_ask_settles_whatever_line_stands_and_keeps_none_over_a_carry_settled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_by_harbour(dir.path(), LETS_ONE_GO);
    let carry = carry_of(&machine, "s-harbour");
    let held = json!({"carry": carry, "did": "kept", "why": "a shell stands in one",
                      "again": true, "at": jiff::Timestamp::now().to_string()});
    fs::write(dir.path().join("settles.jsonl"), format!("{held}\n")).expect("its line is kept");
    assert!(
        asked_to_settle(&machine, of_harbour()).await.is_ok(),
        "trees pi-carry kept a moment ago are asked for again as their session asks"
    );
    assert_eq!(
        kept_of_settling(dir.path()).last(),
        Some(&json!({"did": "settled", "let": 1})),
        "and what that came to is kept as the carry's line"
    );

    let gone = r#"echo '{"kind":"tree","path":"w/harbour","did":"gone"}'
echo '{"kind":"settled","session":"s-harbour","let":0}'"#;
    stands_in(dir.path(), gone);
    let before = kept_of_settling(dir.path());
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Ok(json!({"Settled": {"trees": [{"path": "w/harbour", "did": "gone"}], "let": 0}})),
        "a carry settled is asked of again and answered what is found"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        before,
        "and no line is kept over the one that says it settled"
    );
}

// Trees pi-carry keeps are answered each with why, and the carry's
// line is kept as the day's settling keeps one, to be asked again a
// day on. Where it keeps every tree and names none, its own why is
// the refusal.
#[tokio::test]
async fn trees_pi_carry_keeps_are_answered_with_why_and_kept_to_be_asked_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let keeps = r#"echo '{"kind":"tree","path":"w/harbour","did":"kept","why":"it holds work"}'
echo '{"kind":"tree","path":"w/quay","did":"stays"}'
echo '{"kind":"failed","why":"1 of its trees hold work the carry lacks"}'
exit 1"#;
    let machine = skiff_left_by_harbour(dir.path(), keeps);
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Ok(json!({"Settled": {
            "trees": [
                {"path": "w/harbour", "did": "kept", "why": "it holds work"},
                {"path": "w/quay", "did": "stays"},
            ],
            "let": 0,
        }})),
        "each tree as pi-carry judged it, none let go"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        [
            json!({"did": "kept", "why": "1 of its trees hold work the carry lacks",
                "again": true})
        ],
        "kept as the day's settling keeps trees pi-carry held"
    );

    let names_none = r#"echo '{"kind":"failed","why":"No done file names session s-harbour."}'
exit 1"#;
    stands_in(dir.path(), names_none);
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err("skiff's pi-carry let nothing go: No done file names session s-harbour.".to_owned()),
        "its own why, where it names no tree"
    );
}

// A pi-carry from before this ask reads `--tree` as put wrongly and
// lets nothing go, as it does a tree the carry's done file doesn't
// name: the asker is told so with its code and, after the way on,
// what it said, whole where that names the trees the carry left; no
// line is kept, and the carry isn't left as one being settled. One that
// doesn't run, and one that ends saying nothing, are each said so;
// the one that ended saying nothing of the whole carry is kept as
// the day's settling keeps it, so the day's asks it again.
#[tokio::test]
async fn a_pi_carry_that_settles_nothing_is_said_so_and_its_carry_is_asked_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refuses = r#"echo '{"kind":"failed","why":"Unknown option --tree."}'
exit 64"#;
    let machine = skiff_left_by_harbour(dir.path(), refuses);
    let one = json!({"session": "s-harbour", "tree": "/trees/w/harbour", "from": MAKER});
    let wrongly = "skiff's pi-carry refused the ask as put, exiting 64, so nothing was let go; \
                   name a tree the carry left, or ask once it is a build that holds this ask. \
                   It said: Unknown option --tree.";
    for _ in 0..2 {
        assert_eq!(
            asked_to_settle(&machine, one.clone()).await,
            Err(wrongly.to_owned()),
            "each time it is asked, so the carry isn't left as one being settled"
        );
    }
    assert_eq!(given(dir.path()).len(), 2, "its pi-carry ran both times");
    assert_eq!(
        kept_of_settling(dir.path()),
        Vec::<Value>::new(),
        "and an ask of one tree keeps no line"
    );

    let left_none = "This machine's record of session 0f8e4a1c-6b7d-4c2e-9a3f-5d1b2c3e4f60's \
                     carry names no tree at /trees/w/harbour, so none is let go; name one of \
                     those it left: ~/trees/w/quay, ~/trees/w/mole and 2 more.";
    let names_none = format!(
        "cat <<'SAID'\n{}\nSAID\nexit 64",
        json!({"kind": "failed", "why": left_none})
    );
    stands_in(dir.path(), &names_none);
    assert_eq!(
        asked_to_settle(&machine, one).await,
        Err(format!(
            "skiff's pi-carry refused the ask as put, exiting 64, so nothing was let go; name \
             a tree the carry left, or ask once it is a build that holds this ask. It said: \
             {left_none}"
        )),
        "what it said of a tree the carry left none at is said whole, the trees to name too"
    );
    stands_in(dir.path(), "exit 64");
    let unsaid = asked_to_settle(&machine, of_harbour())
        .await
        .expect_err("a pi-carry that refuses the ask settles nothing");
    assert!(
        unsaid.ends_with("or ask once it is a build that holds this ask. It said not why."),
        "{unsaid}"
    );

    stands_in(dir.path(), "exit 0");
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err(
            "skiff's pi-carry ended with 0 and said nothing it settled, so nothing is known \
             let go; ask again"
                .to_owned()
        )
    );
    fs::remove_file(dir.path().join("pi-carry")).expect("its pi-carry is taken away");
    let unrun = asked_to_settle(&machine, of_harbour())
        .await
        .expect_err("a pi-carry that isn't there settles nothing");
    assert!(
        unrun.starts_with("skiff's pi-carry didn't run (")
            && unrun.ends_with("), so nothing was let go; ask again once it does"),
        "{unrun}"
    );
    let said_nothing = json!({"did": "kept", "again": true,
                              "why": "pi-carry settle ended saying nothing it settled"});
    assert_eq!(
        kept_of_settling(dir.path()),
        [said_nothing],
        "the one that ended saying nothing of the whole carry is kept as the day's \
         settling keeps it, to be asked again, and the one that never ran keeps none"
    );
}

// A node may be run to settle no carries, with no `pi-carry` named
// to it: it has nothing to run, and says so rather than answering
// that nothing was let go.
#[tokio::test]
async fn a_node_run_to_settle_no_carries_lets_none_go_as_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_by_harbour(dir.path(), LETS_ONE_GO);
    machine.settles = None;
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Err("skiff's node settles no carries, so it lets none go as asked".to_owned())
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and its pi-carry isn't run"
    );
}

// What `pi-carry` says of a tree or a temporary folder in no word at
// all, or in one past 64 bytes, this build doesn't read. Such a line
// is left out of the answer, which is of what was read alone, and
// the log says how many were, as one line reads and as several do.
#[tokio::test]
async fn lines_this_build_doesnt_read_are_left_out_and_the_log_says_how_many() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let one = format!(
        "echo '{{\"kind\":\"tree\",\"path\":\"w/harbour\",\"did\":\"let go\"}}'\n\
         echo '{{\"kind\":\"tree\",\"path\":\"w/quay\",\"did\":\"{}\"}}'\n\
         echo '{{\"kind\":\"settled\",\"session\":\"s-harbour\",\"let\":1}}'",
        "b".repeat(65)
    );
    let machine = skiff_left_by_harbour(dir.path(), &one);
    let read = json!({"Settled": {
        "trees": [{"path": "w/harbour", "did": "let go"}],
        "let": 1,
    }});
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Ok(read.clone()),
        "the tree said in a word past 64 bytes is left out"
    );
    let unread = "in words this build doesn't read";
    assert_eq!(
        crate::lines::said_holding(unread),
        [
            "1 line pi-carry said of HARBOR's trees and scratch is in words this build doesn't \
          read, and is left out of what its session is answered"
        ],
        "one line is said as one"
    );

    let two = format!("{one}\necho '{{\"kind\":\"scratch\",\"path\":\"s/harbour\",\"did\":7}}'");
    stands_in(dir.path(), &two);
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Ok(read),
        "nor is a scratch folder said so"
    );
    assert_eq!(
        crate::lines::said_holding(unread)
            .last()
            .map(String::as_str),
        Some(
            "2 lines pi-carry said of HARBOR's trees and scratch are in words this build \
             doesn't read, and are left out of what its session is answered"
        ),
        "and two as two"
    );
}

// A `pi-carry` newer than the node may say of a tree or a temporary
// folder a word this build doesn't know. The tree is settled by the
// time the word is read, so its line is answered in that word as it
// was said, and the log counts no line unread.
#[tokio::test]
async fn a_word_of_a_later_pi_carry_is_answered_as_it_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let later = r#"echo '{"kind":"tree","path":"w/harbour","did":"let go"}'
echo '{"kind":"tree","path":"w/quay","did":"burnt"}'
echo '{"kind":"temp","path":"/temps/harbour","did":"emptied","bytes":512}'
echo '{"kind":"settled","session":"s-harbour","let":1}'"#;
    let machine = skiff_left_by_harbour(dir.path(), later);
    assert_eq!(
        asked_to_settle(&machine, of_harbour()).await,
        Ok(json!({"Settled": {
            "trees": [{"path": "w/harbour", "did": "let go"}, {"path": "w/quay", "did": "burnt"}],
            "scratch": [{"path": "/temps/harbour", "did": "emptied", "bytes": 512}],
            "let": 1,
        }})),
        "a tree and a folder said in a word from later are answered in that word"
    );
    let unread = crate::lines::said_holding("in words this build doesn't read");
    assert!(
        unread.is_empty(),
        "and no line is counted as unread: {unread:?}"
    );
}
