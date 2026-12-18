//! What the machine a carry is bound for answers the end of its link
//! with the machine that carry's session runs on, asked whether the
//! carry would land: skiff is the machine asked, tern the one that
//! asks, and a `pi-carry` the test writes stands in for the
//! harness's, keeping the fence it ran in, the temporary folder it
//! was told, what it was given and what it was handed, and
//! answering as each case needs.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::starter_said::ends_link_with;
use super::*;

/// How long a case waits on what a stand-in does before it says
/// it never did.
const WAITED: Duration = Duration::from_secs(120);

/// How every line skiff says that is no answer opens.
const CANNOT: &str = "skiff can't say whether this carry would land: ";

/// A whole head, as a tree's branch is at.
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// What a stand-in answers of a carry that would land.
const WOULD_LAND: &str = r#"echo '{"kind":"lands","refusals":[],"unjudged":0}'"#;

/// How long a stand-in is given in every case but the one of a
/// program that never answers: an hour of the node's, so ten
/// minutes, which no stalled runner turns into another outcome.
const AN_HOUR: Duration = Duration::from_secs(3600);

/// What `machine` answers an ask whether a carry would land said as
/// `asked` says at its socket: what it answers as JSON, or the line
/// it says in an answer's place.
async fn asked_whether(machine: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked =
        serde_json::from_value(json!({ "LandsAsked": asked })).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// The line skiff says in an answer's place, `why` last.
fn cannot(why: &str) -> Result<Value, String> {
    Err(format!("{CANNOT}{why}"))
}

/// What skiff answers of a carry nothing would refuse.
fn would_land() -> Value {
    json!({"WouldLand": {"refusals": []}})
}

/// A path under home of `bytes` bytes.
fn under_home(bytes: usize) -> String {
    format!("~/{}", "w".repeat(bytes - 2))
}

/// A tree a carry would bring, lying at `path`.
fn a_tree(path: &str) -> Value {
    json!({"path": path, "origin": "git@forge.example:quay/harbour.git",
           "branch": "harbour", "head": HEAD})
}

/// Forty-eight trees whose words come to `bytes` between them.
fn trees_saying(bytes: usize) -> Vec<Value> {
    let words = ["path", "origin", "branch", "head"];
    let said = |key: &&str| a_tree("")[*key].as_str().map_or(0, str::len);
    let rest: usize = words.iter().map(said).sum();
    let each = bytes / 48;
    let mut trees = vec![a_tree(&under_home(each - rest)); 47];
    trees.push(a_tree(&under_home(bytes - 47 * each - rest)));
    trees
}

/// The ask tern's node makes for HARBOR's session, of one tree.
fn of_harbour() -> Value {
    json!({"session": "s-harbour", "quest": HARBOUR,
           "trees": [a_tree("~/w/harbour")], "from": MAKER})
}

/// [`of_harbour`] with its `key` said as `value`.
fn with(key: &str, value: Value) -> Value {
    let mut asked = of_harbour();
    asked[key] = value;
    asked
}

/// [`of_harbour`] with the `key` of its one tree said as `value`.
fn with_tree(key: &str, value: Value) -> Value {
    let mut asked = of_harbour();
    asked["trees"][0][key] = value;
    asked
}

/// Has skiff ask the stand-in in `dir`, giving it `within` of the
/// node's time, of which an ask whether a carry would land has a
/// sixth.
fn asks_within(machine: &mut Shared<Memory>, dir: &Path, within: Duration) {
    machine.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "home".to_owned(),
        answers_within: within,
    })));
}

/// Puts in `dir` a `pi-carry` that writes down the fence it runs in,
/// the temporary folder it was told and what it was given, a line
/// each time, in `dir`'s `given`, keeps what it is handed on its
/// input in `dir`'s `handed`, and then runs `answer`.
fn stands_in(dir: &Path, answer: &str) {
    let (given, handed) = (dir.join("given"), dir.join("handed"));
    let script = format!(
        "#!/bin/sh\necho \"${{FENCED:-unfenced}} $TMPDIR: $*\" >> {}\ncat > {}\n{answer}\n",
        given.display(),
        handed.display()
    );
    stands_in_as(dir, &script);
}

/// Has `machine` see `session` running on `on`, idle, and hear it
/// say there that it extends `hypha`.
fn seen_working(machine: &Shared<Memory>, session: &str, on: &str, hypha: &str) {
    let at = jiff::Timestamp::now().to_string();
    let presence = json!({"session": session, "addresses": ["HARBOR"], "groups": [],
                          "busy": false, "state": "idle", "quest": hypha, "at": at});
    if on == machine.machine {
        machine.store.start_here(session, presence, true);
    } else {
        machine.store.start_elsewhere(session, on, presence);
    }
    machine.read_sessions();
}

/// Skiff, an agents' machine whose sessions run as an account of
/// their own, asked by the end of its link with tern, keeping its
/// scratch in `dir`, seeing HARBOR's session run on tern and asking
/// the `pi-carry` in `dir` ([`stands_in`]), which runs `answer`.
fn skiff_asked(dir: &Path, answer: &str) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut machine, dir, MAKER);
    stands_in(dir, answer);
    asks_within(&mut machine, dir, AN_HOUR);
    machine.scratch = Some(dir.join("scratch"));
    seen_on(&machine, "s-harbour", MAKER);
    machine
}

/// What the stand-in in `dir` was given, a line each time it ran,
/// with the folder `dir` said as `DIR`.
fn given_in(dir: &Path) -> Vec<String> {
    let within = dir.display().to_string();
    let said = given(dir).into_iter();
    said.map(|line| line.replace(&within, "DIR")).collect()
}

/// What the stand-in is given for HARBOR's session, run in `fence`.
fn given_for_harbour(fence: &str) -> String {
    format!("{fence} DIR/scratch/{HARBOUR}/tmp: lands {HARBOUR} --session s-harbour")
}

/// What the stand-in in `dir` was handed on its input when it last
/// ran, as JSON.
fn handed(dir: &Path) -> Value {
    let handed = fs::read_to_string(dir.join("handed")).expect("the stand-in kept its input");
    serde_json::from_str(&handed).expect("it was handed JSON")
}

// A session carried to a machine whose tree of the same branch held
// commits the carried one lacked was refused there after it had quit
// where it ran, and for minutes ran on neither. The machine a carry
// is bound for says, before the session quits, whether it would
// land: its own `pi-carry` reads its own trees and changes nothing.
#[tokio::test]
async fn a_machine_says_a_carry_would_land_as_its_pi_carry_says_of_its_own_trees() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked(dir.path(), WOULD_LAND);
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(would_land()),
        "a carry its pi-carry would refuse nothing of would land"
    );
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence")],
        "its pi-carry ran once, through the agent fence's launcher as an arrival here \
         would, told the hypha's scratch as its temporary folder, and asked of the carry's \
         hypha and session"
    );
    assert_eq!(
        handed(dir.path()),
        json!({"from": MAKER, "fence": "fence", "trees": [a_tree("~/w/harbour")]}),
        "and handed the machine that asks, the fence it ran in and each tree"
    );
    let temporary = dir.path().join("scratch").join(HARBOUR).join("tmp");
    let left = fs::read_dir(&temporary).expect("the hypha's temporary folder is left made");
    assert_eq!(left.count(), 0, "and holds nothing");
}

#[tokio::test]
async fn a_machine_says_each_thing_that_would_refuse_a_carry_in_its_pi_carrys_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refuses = r#"echo '{"kind":"lands","refusals":["skiff ~/w/harbour: its branch here has commits the carried one lacks; push or drop them there"],"unjudged":0}'
exit 1"#;
    let machine = skiff_asked(dir.path(), refuses);
    let mut tree = a_tree("~/w/harbour");
    tree["uncommitted"] = json!(true);
    tree["own"] = json!(true);
    let mut asked = with("trees", json!([tree]));
    asked["fence"] = json!("strict");
    assert_eq!(
        asked_whether(&machine, asked).await,
        Ok(json!({"WouldLand": {"refusals": [
            "skiff ~/w/harbour: its branch here has commits the carried one lacks; push or \
             drop them there"
        ]}})),
        "each refusal as its pi-carry said it"
    );
    assert_eq!(
        handed(dir.path()),
        json!({"from": MAKER, "fence": "strict", "trees": [tree]}),
        "handed the fence the session would run in and what each tree says of itself"
    );
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("strict")],
        "and run in that fence"
    );
}

// The program runs in the fence the asking node says the session
// runs in, and never in a looser one than this machine runs
// sessions in: one said strict is asked strict, and one said to run
// in no fence, on a machine whose sessions run as an account of
// their own, in the agent fence. A machine with no way to run it so
// says that, and runs nothing.
#[tokio::test]
async fn a_pi_carry_is_asked_in_the_fence_the_session_would_run_in_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked(dir.path(), WOULD_LAND);
    for said in [json!("strict"), Value::Null, json!("fence")] {
        let mut asked = of_harbour();
        if !said.is_null() {
            asked["fence"] = said.clone();
        }
        assert_eq!(
            asked_whether(&machine, asked).await,
            Ok(would_land()),
            "a carry of a session said to run in {said}"
        );
    }
    assert_eq!(
        given_in(dir.path()),
        ["strict", "fence", "fence"].map(given_for_harbour),
        "each ran in the fence said, raised to the agent fence"
    );
    let scratch = machine.scratch.take();
    let unkept = asked_whether(&machine, of_harbour()).await;
    let unkept = unkept.expect_err("a machine that keeps no scratch runs nothing in a fence");
    assert!(
        unkept.starts_with(&format!(
            "{CANNOT}it has no scratch of that hypha to run pi-carry in: "
        )),
        "{unkept}"
    );
    machine.scratch = scratch;
    declares_launcher(&dir.path().join("node.sock"), None);
    let unfenced = asked_whether(&machine, of_harbour()).await;
    let unfenced = unfenced.expect_err("a machine that declares no launcher runs nothing");
    assert!(
        unfenced.starts_with(&format!(
            "{CANNOT}it has no way to run pi-carry in that session's fence: "
        )),
        "{unfenced}"
    );
    assert_eq!(
        given_in(dir.path()).len(),
        3,
        "and neither ran its pi-carry"
    );
}

// The things a machine answers the ask by, each refusing alone
// where every other holds: an asker that says which machine asks,
// proved the end of this node's link with that machine, a session
// this node sees running there, and a hypha that is the one this
// node hears that session say it extends there, so a program runs
// here for no hypha but the one the carry would bring. A line said
// in an answer's place runs no pi-carry and makes no folder.
#[tokio::test]
async fn each_thing_a_machine_answers_whether_a_carry_would_land_by_refuses_it_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked(dir.path(), WOULD_LAND);
    let mut unnamed = of_harbour();
    unnamed.as_object_mut().expect("an object").remove("from");
    assert_eq!(
        asked_whether(&machine, unnamed).await,
        cannot("it answers only the end of its link with the machine the session runs on"),
        "a client that says no machine asks"
    );
    let unproved = "this asker isn't proved the end of its link with the machine that asks";
    assert_eq!(
        asked_whether(&machine, with("from", json!(BESIDE))).await,
        cannot(unproved),
        "a machine this asker's link doesn't reach"
    );
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        cannot(unproved),
        "a process that is no end of a link"
    );
    (machine.client, machine.client_started) = (end, began);
    assert_eq!(
        asked_whether(&machine, with("session", json!("s-wren"))).await,
        cannot("it doesn't see that session running on tern now"),
        "a session this node doesn't see on the machine that asks"
    );
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        cannot("it doesn't see that session running on tern now"),
        "a session this node sees running on itself"
    );
    seen_on(&machine, "s-harbour", MAKER);
    let another = "it doesn't hear that session on tern say it extends the hypha named";
    assert_eq!(
        asked_whether(&machine, with("quest", json!("QEST-20261115-WHARF1"))).await,
        cannot(another),
        "a hypha other than the one this node hears the session say"
    );
    let at = jiff::Timestamp::now().to_string();
    let on_none = json!({"session": "s-quay", "addresses": ["QUAY01"], "groups": [],
                         "busy": false, "state": "idle", "at": at});
    machine.store.start_elsewhere("s-quay", MAKER, on_none);
    machine.read_sessions();
    assert_eq!(
        asked_whether(&machine, with("session", json!("s-quay"))).await,
        cannot(another),
        "a session this node hears say no hypha"
    );
    assert_eq!(
        given_in(dir.path()),
        Vec::<String>::new(),
        "and no pi-carry ran for any of them"
    );
    assert!(
        !dir.path().join("scratch").exists(),
        "nor was a folder made in its scratch"
    );
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(would_land()),
        "with each of them holding, the ask is answered"
    );
}

/// What skiff says of an ask that names more than its bounds.
fn past_bounds() -> Result<Value, String> {
    cannot(
        "the ask names no session or hypha, or one past 128 bytes, more than 64 trees, a \
         tree past its bounds, or trees past 196608 bytes between them",
    )
}

// The asker chooses each word and the node hands a program what it
// is handed, so each word is held to a bound said where it is read:
// one at its bound is asked of pi-carry.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_at_each_of_its_bounds_is_asked_of_pi_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked(dir.path(), WOULD_LAND);
    let (long, named_long) = ("s".repeat(128), "Q".repeat(128));
    seen_on(&machine, &long, MAKER);
    seen_working(&machine, "s-quay", MAKER, &named_long);
    let mut of_long = with("quest", json!(named_long));
    of_long["session"] = json!("s-quay");
    let at = [
        ("a session of 128 bytes", with("session", json!(long))),
        ("a hypha of 128 bytes", of_long),
        ("no tree", with("trees", json!([]))),
        (
            "64 trees",
            with("trees", json!(vec![a_tree("~/w/harbour"); 64])),
        ),
        (
            "trees of 196608 bytes between them",
            with("trees", json!(trees_saying(196_608))),
        ),
        (
            "a path of 4096 bytes",
            with_tree("path", json!(under_home(4096))),
        ),
        (
            "an origin of 2048 bytes",
            with_tree("origin", json!("o".repeat(2048))),
        ),
        (
            "a branch of 255 bytes",
            with_tree("branch", json!("b".repeat(255))),
        ),
        ("a head of 64 hex", with_tree("head", json!("a".repeat(64)))),
    ];
    for (which, asked) in at {
        assert_eq!(
            asked_whether(&machine, asked).await,
            Ok(would_land()),
            "{which} is within its bound"
        );
    }
    let ran = given_in(dir.path()).len();
    assert_eq!(ran, 9, "each ask within its bounds ran its pi-carry once");
}

// And one past any bound is refused whole and runs nothing.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_past_any_of_its_bounds_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked(dir.path(), WOULD_LAND);
    let past = [
        ("no session", with("session", json!(""))),
        (
            "a session of 129 bytes",
            with("session", json!("s".repeat(129))),
        ),
        (
            "a session that reads as an option",
            with("session", json!("--dropped")),
        ),
        ("no quest", with("quest", json!(""))),
        (
            "a quest of 129 bytes",
            with("quest", json!("Q".repeat(129))),
        ),
        (
            "a quest that reads as an option",
            with("quest", json!("-q")),
        ),
        ("a quest with a space", with("quest", json!("QEST 1"))),
        (
            "65 trees",
            with("trees", json!(vec![a_tree("~/w/harbour"); 65])),
        ),
        (
            "trees of 196609 bytes between them",
            with("trees", json!(trees_saying(196_609))),
        ),
        (
            "a path of 4097 bytes",
            with_tree("path", json!(under_home(4097))),
        ),
        (
            "a path outside home",
            with_tree("path", json!("/etc/harbour")),
        ),
        (
            "a path that climbs",
            with_tree("path", json!("~/w/../../etc")),
        ),
        ("a path that is home itself", with_tree("path", json!("~/"))),
        ("no origin", with_tree("origin", json!(""))),
        (
            "an origin of 2049 bytes",
            with_tree("origin", json!("o".repeat(2049))),
        ),
        (
            "an origin that reads as an option",
            with_tree("origin", json!("--upload-pack=sh")),
        ),
        ("no branch", with_tree("branch", json!(""))),
        (
            "a branch of 256 bytes",
            with_tree("branch", json!("b".repeat(256))),
        ),
        (
            "a branch that reads as an option",
            with_tree("branch", json!("-f")),
        ),
        (
            "a branch with a line's end",
            with_tree("branch", json!("har\nbour")),
        ),
        ("a head of 39 hex", with_tree("head", json!("a".repeat(39)))),
        ("a head of 65 hex", with_tree("head", json!("a".repeat(65)))),
        (
            "a head that is no hex",
            with_tree("head", json!("g".repeat(40))),
        ),
    ];
    for (which, asked) in past {
        assert_eq!(
            asked_whether(&machine, asked).await,
            past_bounds(),
            "{which} is refused whole"
        );
    }
    assert_eq!(
        given_in(dir.path()),
        Vec::<String>::new(),
        "and no ask past a bound ran its pi-carry"
    );
}

// What is handed is at most what pi-carry reads, said whole: an ask
// within every bound whose words say more once written as JSON is
// handed to no program.
#[tokio::test]
async fn an_ask_that_says_more_than_pi_carry_reads_is_handed_to_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked(dir.path(), WOULD_LAND);
    let quoted = format!("~/{}", "\"".repeat(4000));
    let asked = with("trees", json!(vec![a_tree(&quoted); 40]));
    assert_eq!(
        asked_whether(&machine, asked).await,
        cannot("what it would bring is past 262144 bytes said whole, and pi-carry reads no more"),
        "40 trees within their bounds that say 320,000 bytes of JSON"
    );
    assert_eq!(
        given_in(dir.path()),
        Vec::<String>::new(),
        "and no pi-carry ran"
    );
}

/// Has the stand-in in `dir` run `answer` from now on.
fn answers(dir: &Path, answer: &str) {
    stands_in(dir, answer);
}

/// A stand-in's answer that says `refusals`, counts no tree it
/// could tell nothing of, and ends with `code`.
fn saying(refusals: &[String], code: i32) -> String {
    counting(refusals, 0, code)
}

/// A stand-in's answer that says `refusals`, counts `unjudged` trees
/// it could tell nothing of, and ends with `code`.
fn counting(refusals: &[String], unjudged: u64, code: i32) -> String {
    let line = json!({"kind": "lands", "refusals": refusals, "unjudged": unjudged});
    format!("echo '{line}'\nexit {code}")
}

// A pi-carry that could tell nothing of a tree counts it, and ends
// as its refusals say: 0 with none, whatever it counts. A count is
// no yes for the trees counted, so the machine says it beside its
// refusals, and only an empty list that counts none is a carry that
// would land. A line that says no count is from a pi-carry that
// counted none, and can't be read as one that left none unjudged.
#[tokio::test]
async fn a_machine_says_how_many_trees_its_pi_carry_could_tell_nothing_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked(dir.path(), &counting(&[], 2, 0));
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(json!({"WouldLand": {"refusals": [], "unjudged": 2}})),
        "no refusal and two trees unjudged is said as that, and is no yes"
    );
    let one = ["skiff ~/w/harbour: it holds work; commit it there".to_owned()];
    answers(dir.path(), &counting(&one, 64, 1));
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(json!({"WouldLand": {"refusals": one, "unjudged": 64}})),
        "a refusal beside as many trees unjudged as an ask may name"
    );
    let unread = cannot("pi-carry on skiff gave no answer its node can read");
    let uncounted = [
        (
            "a line that says no count",
            r#"echo '{"kind":"lands","refusals":[]}'"#.to_owned(),
        ),
        (
            "a count that is no number",
            r#"echo '{"kind":"lands","refusals":[],"unjudged":"none"}'"#.to_owned(),
        ),
        (
            "a count of more trees than an ask may name",
            counting(&[], 65, 0),
        ),
        (
            "a count said with an end of 1 and no refusal",
            counting(&[], 2, 1),
        ),
    ];
    for (which, answer) in uncounted {
        answers(dir.path(), &answer);
        assert_eq!(
            asked_whether(&machine, of_harbour()).await,
            unread,
            "{which} is no answer"
        );
    }
}

// Only a list that holds a refusal is a refusal. Whatever else a
// pi-carry does is said as no answer, so its asker carries on as it
// would have with no ask: one from before the ask, one that ends as
// no answer does, a signal's end among them, one that isn't there,
// one that says no line of an answer, one whose end disagrees with
// its list, and one that says more than an answer holds.
#[tokio::test]
async fn what_a_pi_carry_says_that_is_no_answer_is_never_read_as_a_refusal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked(dir.path(), "exit 64");
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        cannot("pi-carry on skiff is from before this ask"),
        "a pi-carry that knows no such word ends 64"
    );
    answers(dir.path(), "exit 3");
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        cannot("pi-carry on skiff ended 3, which is no answer"),
        "an end that is neither an answer's nor that of one from before"
    );
    answers(dir.path(), "kill -9 $$");
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        cannot("pi-carry on skiff ended 137, which is no answer"),
        "an end by a signal, said as 128 and the signal's number"
    );
    asks_within(&mut machine, &dir.path().join("none"), AN_HOUR);
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        cannot("pi-carry on skiff ended 127, which is no answer"),
        "a pi-carry that isn't there, as the shell that looked for it ends"
    );
    asks_within(&mut machine, dir.path(), AN_HOUR);
    let unread = cannot("pi-carry on skiff gave no answer its node can read");
    let one = ["skiff ~/w/harbour: it holds work; commit it there".to_owned()];
    let misread = [
        ("no line", "exit 0".to_owned()),
        (
            "a line of another kind",
            r#"echo '{"kind":"settled"}'"#.to_owned(),
        ),
        ("a refusal said with an end of 0", saying(&one, 0)),
        ("no refusal said with an end of 1", saying(&[], 1)),
        ("a refusal of no bytes", saying(&[String::new()], 1)),
        ("a refusal of 240 bytes", saying(&["r".repeat(240)], 1)),
        ("65 refusals", saying(&vec![one[0].clone(); 65], 1)),
    ];
    for (which, answer) in misread {
        answers(dir.path(), &answer);
        assert_eq!(
            asked_whether(&machine, of_harbour()).await,
            unread,
            "{which} is no answer"
        );
    }
    let most = vec!["r".repeat(239); 64];
    answers(dir.path(), &saying(&most, 1));
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(json!({"WouldLand": {"refusals": most}})),
        "64 refusals of 239 bytes each are an answer"
    );
    let beside = format!("echo 'reading trees'\necho 'a note' >&2\n{WOULD_LAND}");
    answers(dir.path(), &beside);
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(would_land()),
        "a line that is no JSON before the answer, and one said beside, cost it nothing"
    );
}

/// The process the stand-in in `dir` wrote the id of in `dir`'s
/// `wrote`, once it has.
fn started(dir: &Path, wrote: &str) -> Option<rustix::process::Pid> {
    // One that hasn't started wrote none, or not all of it yet.
    let pid = fs::read_to_string(dir.join(wrote)).unwrap_or_default();
    let pid = pid.strip_suffix('\n')?.parse().ok()?;
    rustix::process::Pid::from_raw(pid)
}

// The ask changes nothing where it is asked, so a program that
// takes longer than it may is ended and said so: a sixth of the
// node's time for a settling, ten seconds of its minute. The
// node's clock stands still here until the stand-in, which never
// answers, has started, and is then moved those ten seconds on, so
// no slow machine changes what the case shows: the ask is answered
// as no answer, and the program is gone with what it started, a
// child of its own that outlives any end of the program alone.
#[tokio::test]
async fn a_pi_carry_that_gives_no_answer_in_its_time_is_ended_and_said_as_no_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked(dir.path(), WOULD_LAND);
    let (pid, child) = (dir.path().join("pid"), dir.path().join("child"));
    // Its child's id is written before its own, which the case waits on.
    let slow = format!(
        "sleep 3600 &\necho $! > {}\necho $$ > {}\nwait",
        child.display(),
        pid.display()
    );
    stands_in(dir.path(), &slow);
    asks_within(&mut machine, dir.path(), Duration::from_secs(60));
    tokio::time::pause();
    let asking = asked_whether(&machine, of_harbour());
    let passing = async {
        let ends = std::time::Instant::now() + WAITED;
        loop {
            if let Some(pid) = started(dir.path(), "pid") {
                tokio::time::advance(Duration::from_secs(10)).await;
                return pid;
            }
            assert!(
                std::time::Instant::now() < ends,
                "the stand-in started within two minutes"
            );
            // Its own turn given up, never its clock: a clock that
            // stands still moves on by itself once nothing else is
            // left to do.
            std::thread::sleep(Duration::from_millis(5));
            tokio::task::yield_now().await;
        }
    };
    let (answer, pid) = tokio::join!(asking, passing);
    tokio::time::resume();
    assert_eq!(
        answer,
        cannot("pi-carry on skiff gave no answer in 10 seconds and was ended"),
        "a program that never answers is waited on for its time and no longer"
    );
    let child = started(dir.path(), "child").expect("the stand-in wrote its child's id first");
    let going = async {
        for of in [pid, child] {
            while rustix::process::test_kill_process(of).is_ok() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    };
    (tokio::time::timeout(WAITED, going).await)
        .expect("the program that was ended is gone, and the child it started");
    assert_eq!(
        given_in(dir.path()).len(),
        1,
        "and it was asked once, never again"
    );
}

/// Waits until the stand-in in `dir` has run `times`, as its
/// `given` says.
async fn until_given(dir: &Path, times: usize) {
    let ends = std::time::Instant::now() + WAITED;
    while given_in(dir).len() < times {
        assert!(
            std::time::Instant::now() < ends,
            "the stand-in ran {times} times within two minutes"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// The machine that asks chooses how often, and each ask runs a
// program: one runs at once for a machine, and a second ask of the
// same machine meanwhile is said so and runs nothing.
#[tokio::test]
async fn a_machine_answers_one_ask_of_a_machine_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gate = dir.path().join("gate");
    let made = std::process::Command::new("mkfifo").arg(&gate).status();
    assert!(made.expect("mkfifo runs").success(), "a gate is made");
    // It answers once something opens its gate to write.
    let waits = format!("cat {} > /dev/null\n{WOULD_LAND}", gate.display());
    let machine = skiff_asked(dir.path(), &waits);
    let first = asked_whether(&machine, of_harbour());
    let second = async {
        until_given(dir.path(), 1).await;
        let second = asked_whether(&machine, of_harbour()).await;
        let ran = given_in(dir.path()).len();
        let opened = fs::OpenOptions::new().write(true).open(&gate);
        drop(opened.expect("the gate opens once the stand-in reads it"));
        (second, ran)
    };
    let (first, (second, ran)) = tokio::join!(first, second);
    assert_eq!(
        second,
        cannot("skiff is answering another such ask of tern now, and answers one at once"),
        "a second ask of the same machine while the first runs"
    );
    assert_eq!(ran, 1, "which ran no pi-carry");
    assert_eq!(
        first,
        Ok(would_land()),
        "and the first is answered as it was"
    );
    answers(dir.path(), WOULD_LAND);
    assert_eq!(
        asked_whether(&machine, of_harbour()).await,
        Ok(would_land()),
        "one asked once the first has ended is answered"
    );
}
