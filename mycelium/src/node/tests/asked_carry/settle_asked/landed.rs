//! What the machine a carried session left answers the end of its
//! link with the machine that session landed on, asked to take the
//! scratch its carry left on the arrival that machine hands: skiff
//! is the machine left, tern the one that asks, and the `pi-carry`
//! the test writes says besides in which fence and folder it ran
//! and what it was fed.

use super::*;

/// The arrival tern hands of HARBOR's session.
fn arrival() -> Value {
    json!({"whole": true, "session": "s-harbour", "files": 12, "from": "skiff"})
}

/// The ask tern's node makes of the scratch HARBOR's session left.
fn of_harbours_scratch() -> Value {
    json!({"session": "s-harbour", "arrival": arrival(), "from": MAKER})
}

/// Why skiff refuses an asker not proved the end of its link with the
/// machine it says asks.
const NO_END: &str = "skiff takes the scratch a carry left only as the end of its link with \
                      the machine that asks, and this asker isn't proved that end";

/// Why skiff refuses an ask that says more than its bounds.
const SAID_LONG: &str = "skiff takes no ask to take a scratch that names no session or one \
                         past 128 bytes, or hands an arrival past 262144 bytes";

/// Why skiff refuses an arrival that doesn't say it was laid whole.
const NOT_WHOLE: &str = "skiff takes no scratch on an arrival that doesn't say it was laid \
                         whole; it is asked again once that session's arrival file says so";

/// Why skiff refuses a session its own record says left for another
/// machine than the one that asks.
pub(super) const LEFT_FOR_ANOTHER: &str = "skiff's own record says that session left for another machine \
                                than tern, so it takes none of its scratch as tern asks";

/// Why skiff refuses a session it sees running on itself.
pub(super) const RUNS_HERE: &str = "skiff sees that session running on skiff, so the scratch its carry \
                         left there is in use and stays";

/// Why skiff refuses a session it doesn't see running on tern.
const NOT_THERE: &str = "skiff doesn't see that session running on tern now, so it takes none \
                         of its scratch as tern asks; it is asked again";

/// How skiff's refusal opens where its `pi-carry` couldn't be run as
/// its sessions' account.
const UNRUN: &str = "skiff couldn't run its pi-carry as its sessions' account, so nothing of \
                     that scratch was taken; it is asked again. It said: ";

/// What a stand-in answers that takes one entry and keeps another.
pub(super) const TAKES_ONE: &str = r#"echo '{"kind":"scratch","path":"runs","did":"let go","bytes":4096}'
echo '{"kind":"scratch","path":"handover","did":"stays","why":"the next carry reads it"}'"#;

/// What skiff answers of the scratch [`TAKES_ONE`] speaks of.
pub(super) fn one_taken() -> Value {
    json!({"Settled": {
        "trees": [],
        "scratch_left": [
            {"path": "runs", "did": "let go", "bytes": 4096},
            {"path": "handover", "did": "stays", "why": "the next carry reads it"},
        ],
        "let": 0,
    }})
}

/// What `machine` answers an ask to take a scratch said as `asked`
/// says at its socket: what it answers as JSON, or why it refused.
pub(super) async fn asked_to_take(machine: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked =
        serde_json::from_value(json!({ "SettleLanded": asked })).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// What a stand-in in `dir` runs that writes down the fence and the
/// folder it runs in, a line each time, in `dir`'s `ran`, keeps what
/// it is fed in `dir`'s `fed`, and then runs `answer`.
fn fed_then(dir: &Path, answer: &str) -> String {
    let dir = dir.display();
    format!("echo \"${{FENCED:-unfenced}} in $PWD\" >> {dir}/ran\ncat > {dir}/fed\n{answer}")
}

/// Has `machine` declare, beside its strict fence, the words a run
/// in no fence goes through, their stand-in saying so.
fn runs_in_no_fence(machine: &Shared<Memory>) {
    let mut said = crate::declared::read(&machine.declared).expect("it declares");
    let fences = said.fence.as_mut().expect("it declares fences");
    let strict = fences.get(&crate::declared::Kind::Strict).cloned();
    let strict = strict.expect("a strict fence");
    let runs = strict.runs.iter();
    let none = crate::declared::Doors {
        runs: runs
            .map(|word| word.replace("FENCED=strict", "FENCED=none"))
            .collect(),
        ..strict
    };
    fences.insert(crate::declared::Kind::None, none);
    fs::write(
        &machine.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
}

/// Skiff, having carried HARBOR's session to tern a minute ago and
/// seeing it run there, declaring how a run in no fence goes, its
/// `pi-carry` in `dir` running `answer` once it kept what it was fed.
pub(super) fn skiff_left_its_scratch(dir: &Path, answer: &str) -> Shared<Memory> {
    let machine = skiff_left_by_harbour(dir, &fed_then(dir, answer));
    runs_in_no_fence(&machine);
    machine
}

/// What the stand-in in `dir` said of where it ran, a line each time.
pub(super) fn ran(dir: &Path) -> Vec<String> {
    // One that never ran wrote nothing, which reads as no line.
    let ran = fs::read_to_string(dir.join("ran")).unwrap_or_default();
    ran.lines().map(str::to_owned).collect()
}

// A carry's scratch stays on the machine its session left until its
// hypha ends, unless that machine is told what it sent was laid
// where the session landed, and a scratch may hold tens of
// gigabytes. So the
// landing's node hands the session's arrival, and the machine left
// runs `pi-carry settle --landed` for the carry its own record
// keeps, as a session there runs in no fence and outside every
// scratch, fed the arrival and which machine asks. Its hypha need be
// shared with no machine: skiff shares none here.
#[tokio::test]
async fn a_machine_takes_the_scratch_a_carry_left_as_the_machine_it_landed_on_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), TAKES_ONE);
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "each entry of the scratch its pi-carry spoke of, as it said it"
    );
    assert_eq!(
        given(dir.path()),
        [format!("settle {HARBOUR} --session s-harbour --landed")],
        "its pi-carry is asked once, of the hypha and session its own record of the carry says"
    );
    assert_eq!(
        ran(dir.path()),
        ["none in /"],
        "through the words it declares for a run in no fence, and at the root"
    );
    let fed = fs::read(dir.path().join("fed")).expect("what it was fed is kept");
    assert_eq!(
        serde_json::from_slice::<Value>(&fed).expect("it is fed JSON"),
        json!({"on": MAKER, "arrival": arrival()}),
        "fed the arrival as it was handed, and the machine that asks"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        Vec::<Value>::new(),
        "no line of a settling is kept, since no tree was touched"
    );
    assert_eq!(
        crate::lines::said_holding("carry left here be taken"),
        [
            "tern's node asks that the scratch HARBOR's carry left here be taken: its session \
          landed there"
        ],
        "and the log says the ask it honoured, and nothing of the arrival"
    );
}

/// What a stand-in answers that takes one entry and says last what
/// its machine's record keeps of the session: whole on tern.
const RECORDS: &str = r#"echo '{"kind":"scratch","path":"runs","did":"let go","bytes":4096}'
echo '{"kind":"record","session":"s-harbour","to":"tern","whole":true,"lacks":[]}'"#;

// A machine whose sessions were all carried off may be stopped only
// where each is said whole elsewhere, and a taking that ends on a
// record line says so of its carry as a settling does: the node
// keeps that line. One that says no record says nothing of the
// carry, so it keeps none: a line with no word would stand as the
// carry's newest and unsay what an earlier run said of it.
#[tokio::test]
async fn a_taking_keeps_what_it_says_of_its_carry_and_no_line_where_it_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), TAKES_ONE);
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "a taking that says no record of the session answers its rows"
    );
    assert!(
        !dir.path().join("carried-whole.jsonl").exists(),
        "and keeps no line of its carry, whole or not"
    );
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "so the carry, which no run said whole, is counted as it was"
    );
    stands_in(dir.path(), &fed_then(dir.path(), RECORDS));
    let row = json!({"path": "runs", "did": "let go", "bytes": 4096});
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(json!({"Settled": {"trees": [], "scratch_left": [row], "let": 0}})),
        "a taking that ends on a record line answers its row, and no row of the record"
    );
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "and the carry it said whole on tern is counted no more"
    );
    stands_in(dir.path(), &fed_then(dir.path(), TAKES_ONE));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "a later taking that says no record answers its rows"
    );
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "and leaves the carry said whole, keeping no line over the one that says so"
    );
}

/// Asks `machine` what is said amiss, each refused before any carry
/// is read: a session past its bound, an arrival past its own, and
/// an arrival that doesn't say it was laid whole.
async fn refuses_what_is_said_amiss(machine: &Shared<Memory>) {
    let mut long = of_harbours_scratch();
    long["session"] = json!("s".repeat(129));
    assert_eq!(
        asked_to_take(machine, long).await,
        Err(SAID_LONG.to_owned()),
        "a session of 129 bytes"
    );
    let mut heavy = of_harbours_scratch();
    heavy["arrival"]["pad"] = json!("p".repeat(256 * 1024));
    assert_eq!(
        asked_to_take(machine, heavy).await,
        Err(SAID_LONG.to_owned()),
        "an arrival past 256 KiB as it is written"
    );
    for (whole, which) in [
        (json!(false), "not whole"),
        (json!("true"), "a word"),
        (Value::Null, "nothing"),
    ] {
        let mut part = of_harbours_scratch();
        part["arrival"]["whole"] = whole;
        assert_eq!(
            asked_to_take(machine, part).await,
            Err(NOT_WHOLE.to_owned()),
            "an arrival that says {which} of being laid whole"
        );
    }
}

// The scratch is its hypha's and not the carried session's, so
// another session of that hypha seen running on the machine left
// may stand in it: nothing is taken while one does, whatever the
// arrival says, and no pi-carry runs.
#[tokio::test]
async fn a_machine_takes_no_scratch_while_another_session_of_its_hypha_runs_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), TAKES_ONE);
    seen_on(&machine, "s-later", "skiff");
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(
            "skiff sees another session of the same hypha running on skiff, so the scratch \
             that carry left there is in use and stays; it is asked again"
                .to_owned()
        ),
        "another session of the hypha runs on skiff"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and the refusal ran no pi-carry"
    );
    machine.store.give_up_presences(&["s-later"]);
    machine.read_sessions();
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "once no other session of the hypha runs there, the scratch is taken"
    );
}

// The things the machine left honours the ask by, each its own
// reading and each refusing alone where every other holds: the asker
// proved the end of its link with the machine that asks; the ask
// within its bounds; its arrival saying it was laid whole; its
// newest carry of the session one from here; that carry's own line
// saying the session left for the machine that asks; and where it
// sees the session run. A refusal runs no pi-carry.
#[tokio::test]
async fn each_thing_a_machine_honours_an_ask_to_take_a_scratch_by_refuses_it_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_its_scratch(dir.path(), TAKES_ONE);

    // Who asks: a machine whose link this asker isn't the end of,
    // and a fenced process.
    let mut besides = of_harbours_scratch();
    besides["from"] = json!(BESIDE);
    assert_eq!(
        asked_to_take(&machine, besides).await,
        Err(NO_END.to_owned()),
        "asked as a machine this asker ends no link with"
    );
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(NO_END.to_owned()),
        "asked by a fenced process"
    );
    (machine.client, machine.client_started) = (end, began);

    refuses_what_is_said_amiss(&machine).await;

    // Which carry: none of that session from here, and one its own
    // line says left for another machine than the one that asks.
    let mut of_wren = of_harbours_scratch();
    of_wren["session"] = json!("s-wren");
    assert_eq!(
        asked_to_take(&machine, of_wren.clone()).await,
        Err(NO_CARRY.to_owned()),
        "no carry of it is kept"
    );
    carried(
        &machine,
        "s-wren",
        ("skiff", BESIDE),
        Duration::from_secs(60),
    );
    seen_on(&machine, "s-wren", MAKER);
    assert_eq!(
        asked_to_take(&machine, of_wren).await,
        Err(LEFT_FOR_ANOTHER.to_owned()),
        "its carry left for the machine beside, though it is seen on tern"
    );

    // Where it runs: nowhere this node sees, on a third machine, and
    // here.
    machine.store.give_up_presences(&["s-harbour"]);
    machine.read_sessions();
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(NOT_THERE.to_owned()),
        "seen nowhere"
    );
    machine.store.give_up_presences(&[]);
    seen_on(&machine, "s-harbour", BESIDE);
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(NOT_THERE.to_owned()),
        "seen on a machine that isn't the one that asks"
    );
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(RUNS_HERE.to_owned()),
        "seen here"
    );

    // Back: a carry kept for good as seen back keeps its scratch.
    seen_on(&machine, "s-harbour", MAKER);
    let line = json!({"carry": carry_of(&machine, "s-harbour"), "did": "kept",
                      "why": "its session came back to skiff",
                      "at": jiff::Timestamp::now().to_string()});
    fs::write(dir.path().join("settles.jsonl"), format!("{line}\n")).expect("its line is kept");
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(CAME_BACK.to_owned()),
        "a carry kept for good"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and no refusal ran its pi-carry"
    );

    fs::remove_file(dir.path().join("settles.jsonl")).expect("its line is taken away");
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "with each of them holding, the ask is honoured"
    );
}

// The run is a session's account's to make, never the node's: where
// sessions run as an account of their own, a machine that declares
// no words for a run in no fence runs nothing and takes nothing, and
// its answer says so. The carry isn't held past the refusal: once
// the machine declares them, the same ask is honoured.
#[tokio::test]
async fn a_machine_that_declares_no_run_in_no_fence_takes_nothing_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_by_harbour(dir.path(), &fed_then(dir.path(), TAKES_ONE));
    let why = asked_to_take(&machine, of_harbours_scratch())
        .await
        .expect_err("no launcher runs it");
    assert!(
        why.starts_with(UNRUN),
        "it says nothing was taken and why: {why}"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "its pi-carry never ran, as the node's account or any other"
    );
    runs_in_no_fence(&machine);
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "the carry was let go with the refusal, so the ask is honoured once a launcher is \
         declared"
    );
}

// Where sessions run as the node's own account, a process of that
// account nothing marks could take a claim no link holds and so
// name any machine: no asker there is proved a link's end, so such
// a machine takes no scratch as asked, whatever it declares, and
// its pi-carry is never run.
#[tokio::test]
async fn a_machine_whose_sessions_run_as_its_nodes_account_takes_no_scratch_as_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_its_scratch(dir.path(), &fed_then(dir.path(), TAKES_ONE));
    machine.starts_apart = false;
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(NO_END.to_owned()),
        "no asker there is proved the end of a link"
    );
    assert_eq!(ran(dir.path()), [""; 0], "and its pi-carry never ran");
}

// The landing's node asks again as its link returns, and the first
// run may still be taking: no two runs of one carry go at once, so
// the second ask is refused while the first runs, and honoured once
// it has ended.
#[tokio::test]
async fn a_second_ask_beside_a_run_that_takes_a_scratch_is_refused_until_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ends = dir.path().join("ends");
    // It waits no longer than its folder stands: a case that fails
    // takes the folder away, and its runtime ends only once every
    // pi-carry it ran has.
    let waits = format!(
        "while [ -d {} ] && [ ! -e {} ]; do sleep 0.05; done\n{TAKES_ONE}",
        dir.path().display(),
        ends.display()
    );
    let machine = skiff_left_its_scratch(dir.path(), &waits);
    let first = {
        let machine = machine.clone();
        tokio::spawn(async move { asked_to_take(&machine, of_harbours_scratch()).await })
    };
    let fed = || dir.path().join("fed").exists();
    eventually("the first ask's pi-carry never ran", fed).await;
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(UNDER_WAY.to_owned()),
        "a second ask beside it"
    );
    fs::write(&ends, "").expect("the first is let end");
    assert_eq!(
        first.await.expect("the first ask ends"),
        Ok(one_taken()),
        "the first is answered what its run took"
    );
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(one_taken()),
        "and the carry is let go as its run ends, so an ask after it runs"
    );
    assert_eq!(
        given(dir.path()).len(),
        2,
        "two runs in all, never two at once"
    );
}

// What pi-carry says came of it is answered as it said it: rows that
// name what would go, on a machine's first run, and rows beside a
// failure. One that refuses the ask as put, one that says why it
// took nothing and one that ends saying nothing are each a refusal
// that says which, and a row in words this build can't read is left
// out and said in the log.
#[tokio::test]
async fn what_pi_carry_says_of_a_scratch_it_was_asked_to_take_is_answered_as_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lists = r#"echo '{"kind":"scratch","path":"runs","did":"listed","bytes":4096}'"#;
    let machine = skiff_left_its_scratch(dir.path(), lists);
    let listed = json!({"Settled": {
        "trees": [],
        "scratch_left": [{"path": "runs", "did": "listed", "bytes": 4096}],
        "let": 0,
    }});
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(listed.clone()),
        "a first run that only lists"
    );

    let fails = r#"echo '{"kind":"failed","why":"logs is in use."}'"#;
    let partly = format!("{lists}\n{fails}\nexit 1");
    stands_in(dir.path(), &fed_then(dir.path(), &partly));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Ok(listed),
        "rows said beside a failure are answered"
    );

    let keeps = "echo '{\"kind\":\"scratch\",\"path\":\"logs\",\"did\":\"kept\",\
                 \"why\":\"Its removal began.\"}'\nexit 1";
    stands_in(dir.path(), &fed_then(dir.path(), keeps));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch())
            .await
            .map(|answer| answer["Settled"]["scratch_left"].clone()),
        Ok(json!([{"path": "logs", "did": "kept", "why": "Its removal began."}])),
        "an entry whose removal began and didn't finish is answered as said"
    );

    let nothing = "echo '{\"kind\":\"failed\",\"why\":\"No carry of it is done here.\"}'\nexit 1";
    stands_in(dir.path(), &fed_then(dir.path(), nothing));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(
            "skiff's pi-carry took nothing of that scratch: No carry of it is done here."
                .to_owned()
        ),
        "a failure that names no entry"
    );

    let refuses = "echo '{\"kind\":\"failed\",\"why\":\"Unknown word.\"}'\nexit 64";
    stands_in(dir.path(), &fed_then(dir.path(), refuses));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(
            "skiff's pi-carry refused the ask as put, exiting 64, so nothing of that scratch \
             was taken; it is asked again once skiff runs a harness that holds this ask. It \
             said: Unknown word."
                .to_owned()
        ),
        "a pi-carry from before the ask"
    );

    stands_in(
        dir.path(),
        &fed_then(dir.path(), "echo 'it broke' >&2\nexit 3"),
    );
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch()).await,
        Err(
            "skiff's pi-carry ended with 3 and said nothing of that scratch, so nothing is \
             known taken; it is asked again"
                .to_owned()
        ),
        "one that ends saying nothing"
    );
    assert_eq!(
        crate::lines::said_holding("it broke"),
        ["pi-carry settle of s-harbour says: it broke"],
        "and what it said beside its answer is in the log, by its word and its session"
    );

    let later = format!(
        "{lists}\necho '{{\"kind\":\"scratch\",\"path\":\"logs\",\"did\":\"{}\"}}'",
        "d".repeat(65)
    );
    stands_in(dir.path(), &fed_then(dir.path(), &later));
    assert_eq!(
        asked_to_take(&machine, of_harbours_scratch())
            .await
            .map(|answer| answer["Settled"]["scratch_left"].clone()),
        Ok(json!([{"path": "runs", "did": "listed", "bytes": 4096}])),
        "a row said in a word past its bound is left out"
    );
    assert_eq!(
        crate::lines::said_holding("in words this build doesn't read").len(),
        1,
        "and the log says one line was left out"
    );
}

/// Tern's node in `dir`, named as the machine HARBOR's session
/// landed on: it holds that session's arrival from skiff, its own
/// book says skiff relayed it with the carry kept, the session's
/// arrival file says it was laid whole, and it reads skiff as one of
/// the person's own machines, so the file may be handed to it.
fn tern_landed_on_from_skiff(dir: &Path) -> Shared<Memory> {
    use super::super::super::{entries_said, recalled, said_held};
    let socket = recalled::socket_in(dir);
    // Made as the node makes it, open to nobody else.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(socket.parent().expect("its folder"))
        .expect("the node's folder is made");
    let at = jiff::Timestamp::now().as_millisecond();
    let booked = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "HARBOR",
                        "machine": MAKER, "held": "h-harbour", "relayed_from": "skiff",
                        "relay_proven": true, "arrival_kept": true});
    fs::write(socket.with_file_name("starts.jsonl"), format!("{booked}\n")).expect("a book");
    let mut node = entries_said::skiff_unserved(dir);
    MAKER.clone_into(&mut node.machine);
    node.held = dir.join("held");
    // A machine that shares hyphae keeps their scratch folders.
    node.scratch = Some(socket.with_file_name("scratch"));
    (node.store.put_machine(&fenced("skiff", &["remote"]))).expect("skiff is kept");
    // Heard since this node began, as a link up in this run is.
    let heard = jiff::Timestamp::now().as_millisecond();
    (node.store.mark_linked("skiff", heard)).expect("skiff is heard this run");
    let done = crate::carry::Done {
        started_before: None,
        session: "s-harbour".to_owned(),
    };
    let arrives = crate::carry::arriving(HARBOUR, "skiff", MAKER, &done, None);
    let command: Vec<&str> = arrives.command.iter().map(String::as_str).collect();
    said_held::holds(dir, "h-harbour", std::process::id(), &command);
    let scratch = socket.with_file_name("scratch");
    let outbox = scratch.join(HARBOUR).join("handover").join("outbox");
    fs::create_dir_all(&outbox).expect("the outbox is made");
    fs::write(outbox.join("s-harbour.arrival.json"), arrival().to_string())
        .expect("the arrival is written");
    node
}

// Two nodes, each with its own record: tern's, where HARBOR's
// session landed, reads the session's arrival file at its look and
// asks; skiff's, which the session left, judges the ask by its own
// record and runs its pi-carry, which here removes the folder. What
// crosses between them is what a link carries, said by the test's
// own hand: the ask as tern's node hands it to the link, with the
// machine skiff's end would name as who asks, and skiff's answer
// back. So the scratch on the machine left is gone with no session
// and no person asking, and tern's log says so.
#[tokio::test]
async fn the_landings_node_asks_and_the_scratch_on_the_machine_left_is_gone() {
    use super::super::super::carried as link;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (left, landing) = (dir.path().join("left"), dir.path().join("landing"));
    let runs = left.join("scratch").join(HARBOUR).join("runs");
    fs::create_dir_all(&runs).expect("the scratch left is made");
    fs::create_dir_all(&landing).expect("the landing's folder is made");
    fs::write(runs.join("log"), "l".repeat(4096)).expect("what the session left");
    let takes = format!(
        "rm -r '{}' && echo '{{\"kind\":\"scratch\",\"path\":\"runs\",\"did\":\"let go\",\
         \"bytes\":4096}}'",
        runs.display()
    );
    let skiff = skiff_left_its_scratch(&left, &takes);
    let tern = tern_landed_on_from_skiff(&landing);
    let skiffs_link = json!({"Carry": {"machine": "skiff", "settles_landed": true}});
    let (mut lines, mut writing) = link::carried(&tern, &skiffs_link).await;

    tern.settle_carries();
    let handed = link::heard(&mut lines).await;
    assert_eq!(
        handed["asked"],
        json!({"SettleLanded": {"session": "s-harbour", "arrival": arrival()}}),
        "tern's node asks by itself, handing the arrival file as it stands"
    );
    // The link's part: skiff's end names the machine its link proved.
    let mut asked = handed["asked"]["SettleLanded"].clone();
    asked["from"] = json!(MAKER);
    let reply = match asked_to_take(&skiff, asked).await {
        Ok(answer) => json!({ "Ok": answer }),
        Err(why) => json!({ "Err": why }),
    };
    link::said(&mut writing, &json!({"ask": handed["ask"], "reply": reply})).await;

    let line = "the scratch s-harbour's carry left on skiff is taken, at ask 1: 1 entry let go \
                holding 4096 bytes, none kept";
    let said = || crate::lines::said().iter().any(|one| one == line);
    eventually(
        &format!("tern's log never said: {line}; skiff answered {reply}"),
        said,
    )
    .await;
    assert!(
        !runs.exists(),
        "the folder the session left on skiff is gone"
    );
    assert_eq!(
        given(&left),
        [format!("settle {HARBOUR} --session s-harbour --landed")],
        "by skiff's pi-carry, asked once"
    );
}
