//! What the machine a session will land on answers the end of its
//! link with the machine that session runs on, asked to lay the
//! pass ahead whose parts lie there or to drop that landing: skiff
//! is the landing, tern the machine that asks, and a `pi-carry` the
//! test writes stands in for the harness's, saying what it was
//! given, in which fence and with which temporary folder, and
//! answering as each case needs.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::starter_said::ends_link_with;
use super::*;

/// Why skiff refuses an asker that says no machine asks.
const NO_MACHINE: &str = "skiff lays a pass ahead only as the end of its link with the machine \
                          a session runs on asks it: ask it of the node where that session runs";

/// Why skiff refuses an asker not proved the end of its link with the
/// machine it says asks.
const NO_END: &str = "skiff lays a pass ahead only as the end of its link with the machine \
                      that asks, and this asker isn't proved that end: ask it of the node \
                      where that session runs";

/// Why skiff refuses an ask that names more than its bounds.
const NAMED_LONG: &str = "skiff takes no ask to lay a pass ahead that names no hypha or \
                          session, or one past 128 bytes or by a word a folder can't be named \
                          by: name both, each a folder's name of 128 bytes at most";

/// Why skiff refuses a session it reads as here.
const ARRIVED: &str = "skiff reads that session as standing here, or a start of it in hand, so \
                       it has arrived and no pass is laid ahead of it: send nothing ahead";

/// What a stand-in answers that laid pass 3 whole.
pub(super) const LAYS_THREE: &str = "echo '{\"kind\":\"ahead-laid\",\"session\":\"s-harbour\",\
                                     \"pass\":3,\"whole\":true,\"files\":12,\"bytes\":4096,\
                                     \"stayed\":[]}'";

/// What a stand-in answers that dropped the landing.
pub(super) const DROPS: &str =
    r#"echo '{"kind":"ahead-dropped","session":"s-harbour","had":true}'"#;

/// What `machine` answers an ask to lay a pass ahead said as `asked`
/// says at its socket: what it answers as JSON, or why it refused.
pub(super) async fn asked_to_lay(machine: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked = serde_json::from_value(json!({ "LayAheadAsked": asked }))
        .map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// The ask tern's node makes for HARBOR's session, which it reads
/// running in `fence`.
pub(super) fn of_harbour(fence: &str) -> Value {
    json!({"quest": HARBOUR, "session": "s-harbour", "fence": fence, "from": MAKER})
}

/// Puts in `dir` a `pi-carry` that writes down the fence it runs in,
/// the temporary folder it was told and what it was given, a line
/// each time, in `dir`'s `given`, and then runs `answer`.
fn stands_in(dir: &Path, answer: &str) {
    let given = dir.join("given").display().to_string();
    let script =
        format!("#!/bin/sh\necho \"${{FENCED:-unfenced}} $TMPDIR: $*\" >> {given}\n{answer}\n");
    stands_in_as(dir, &script);
}

/// Skiff, an agents' machine whose sessions run as an account of
/// their own, asked by the end of its link with tern, sharing
/// HARBOR's hypha with tern and keeping its scratch in `dir`, and
/// running the `pi-carry` there ([`stands_in`]), which runs
/// `answer`. Its record of carries lies in `dir`, so what it keeps
/// beside that record does too.
pub(super) fn skiff_landing(dir: &Path, answer: &str) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut machine, dir, MAKER);
    stands_in(dir, answer);
    machine.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "home".to_owned(),
        answers_within: Duration::from_secs(60),
    })));
    machine.scratch = Some(dir.join("scratch"));
    machine.carries = dir.join("carries.jsonl");
    let places = machine.shares.clone().expect("it shares");
    shares_quest(&places, HARBOUR, &[MAKER]);
    machine
}

/// What the stand-in in `dir` was given, a line each time it ran,
/// with the folder `dir` said as `DIR`.
pub(super) fn given_in(dir: &Path) -> Vec<String> {
    let within = dir.display().to_string();
    let said = given(dir).into_iter();
    said.map(|line| line.replace(&within, "DIR")).collect()
}

/// What the stand-in is given for HARBOR's session in `fence`,
/// followed by `more`.
pub(super) fn given_for_harbour(fence: &str, more: &str) -> String {
    format!(
        "{fence} DIR/scratch/{HARBOUR}/tmp: ahead {HARBOUR} --session s-harbour --from \
         tern{more}"
    )
}

// A session's scratch sent ahead of its carry lay in parts where it
// would land, and nothing there could lay them: no session of that
// id runs there, and the machine it runs on reaches no program
// there. Its node asks the landing's, which runs `pi-carry ahead`
// as a session's account in the fence that session runs in, told
// the hypha's scratch, and answers the pass that stands.
#[tokio::test]
async fn a_machine_lays_a_pass_ahead_as_the_machine_its_session_runs_on_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), LAYS_THREE);
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}})),
        "the pass its pi-carry laid whole, and how much it held"
    );
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence", "")],
        "its pi-carry ran once, through the agent fence's launcher, told the hypha's \
         scratch as its temporary folder, and given the hypha, the session and who asks"
    );
    assert_eq!(
        crate::lines::said_holding("a pass ahead of its session be laid here"),
        ["tern's node asks that a pass ahead of its session be laid here"],
        "and the log says the run it began"
    );
}

// A landing no carry will follow is taken away by the same road:
// the ask says `drop`, its pi-carry is given `--dropped`, and the
// answer says it was dropped.
#[tokio::test]
async fn a_landing_is_dropped_as_the_machine_its_session_runs_on_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), DROPS);
    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops).await,
        Ok(json!({"LaidAhead": {"dropped": true}})),
        "the landing its pi-carry dropped, and no pass"
    );
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence", " --dropped")],
        "its pi-carry ran once, given the word that drops beside the lay's own"
    );
    assert_eq!(
        crate::lines::said_holding("landing here be dropped"),
        ["tern's node asks that its session's landing here be dropped"],
        "and the log says the drop it began"
    );
}

// The things a landing honours the ask by, each refusing alone where
// every other holds: the asker proved the end of its link with the
// machine that asks; the session not standing here; and the hypha
// shared here with the machine that asks. A refusal runs no
// pi-carry.
#[tokio::test]
async fn each_thing_a_landing_honours_an_ask_to_lay_by_refuses_it_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_landing(dir.path(), LAYS_THREE);

    // Who asks: a client that names no machine, a machine whose link
    // this asker isn't the end of, and a fenced process.
    let mut unnamed = of_harbour("fence");
    unnamed.as_object_mut().expect("an object").remove("from");
    assert_eq!(
        asked_to_lay(&machine, unnamed).await,
        Err(NO_MACHINE.to_owned()),
        "a client, which says no machine asks, has no pass laid"
    );
    let mut besides = of_harbour("fence");
    besides["from"] = json!(BESIDE);
    assert_eq!(
        asked_to_lay(&machine, besides).await,
        Err(NO_END.to_owned()),
        "nor the end of tern's link saying wren asks"
    );
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(NO_END.to_owned()),
        "nor a process that isn't the end of tern's link, saying tern asks"
    );
    (machine.client, machine.client_started) = (end, began);

    // Which hypha: one this machine doesn't share with tern.
    let mut unshared = of_harbour("fence");
    unshared["quest"] = json!("QEST-20261115-OTHERS");
    let why = asked_to_lay(&machine, unshared)
        .await
        .expect_err("a hypha not shared with tern has no pass laid for tern");
    assert!(
        why.starts_with(
            "skiff lays no pass ahead for tern, whose hypha it doesn't hold as shared with \
             it; send nothing ahead until it is shared: "
        ),
        "{why}"
    );

    // Where the session stands: here, which refuses a drop too.
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(ARRIVED.to_owned()),
        "no pass is laid ahead of a session that stands here"
    );
    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops).await,
        Err(ARRIVED.to_owned()),
        "nor is the landing of a session that arrived dropped"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and no refusal ran its pi-carry"
    );

    seen_on(&machine, "s-harbour", MAKER);
    assert!(
        asked_to_lay(&machine, of_harbour("fence")).await.is_ok(),
        "with each of them holding, the ask is honoured"
    );
}

// A session that ran on the landing once and left may land there
// again: that it was ever present refuses no pass, as it refuses
// saying no session began there.
#[tokio::test]
async fn a_pass_is_laid_ahead_of_a_session_that_ran_on_the_landing_once_and_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), LAYS_THREE);
    ended_on_the_machine(&machine, &["s-harbour"]);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}})),
        "a session that left is no session standing here, so its pass is laid"
    );
}

// An ask names a hypha and a session, and the node hands both to a
// program and joins the hypha to a folder: neither is taken past its
// bound, nor by a word that reads as an option or leads out of a
// folder.
#[tokio::test]
async fn an_ask_to_lay_that_names_more_than_its_bounds_is_refused_unrun() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), LAYS_THREE);
    let long = "s".repeat(129);
    for (quest, session) in [
        (HARBOUR, long.as_str()),
        (HARBOUR, ""),
        (HARBOUR, "--dropped"),
        (HARBOUR, "../s-harbour"),
        (HARBOUR, "s harbour"),
        (long.as_str(), "s-harbour"),
        ("", "s-harbour"),
        ("--session", "s-harbour"),
        ("QEST.20261115", "s-harbour"),
        ("../QEST-20261115-HARBOR", "s-harbour"),
    ] {
        let asked = json!({"quest": quest, "session": session, "fence": "fence", "from": MAKER});
        assert_eq!(
            asked_to_lay(&machine, asked).await,
            Err(NAMED_LONG.to_owned()),
            "{quest:?} and {session:?}"
        );
    }
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "none of them ran its pi-carry"
    );
    let most = "s".repeat(128);
    let asked = json!({"quest": HARBOUR, "session": most, "fence": "fence", "from": MAKER});
    assert!(
        asked_to_lay(&machine, asked).await.is_ok(),
        "a session of 128 bytes is taken"
    );
}

// The pass is laid in the fence the asking node says its session
// runs in, and never in a looser one than the landing runs sessions
// in: a session said strict has its pass laid strict, and one said
// to run in no fence, on a machine whose sessions run as an account
// of their own, in the agent fence, since only a fence's launcher
// drops the run to that account.
#[tokio::test]
async fn a_pass_is_laid_in_the_fence_its_session_runs_in_and_no_looser_than_the_landings() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), LAYS_THREE);
    for said in ["strict", "none", "fence"] {
        assert!(
            asked_to_lay(&machine, of_harbour(said)).await.is_ok(),
            "a pass of a session said to run in {said}"
        );
    }
    assert_eq!(
        given_in(dir.path()),
        ["strict", "fence", "fence"].map(|fence| given_for_harbour(fence, "")),
        "each ran in the fence said, raised to the agent fence"
    );

    // A landing that declares no launcher for that fence runs
    // nothing, and says so as it refuses a run.
    declares_launcher(&dir.path().join("node.sock"), None);
    let why = asked_to_lay(&machine, of_harbour("fence"))
        .await
        .expect_err("no launcher runs it");
    assert!(
        why.starts_with(
            "skiff lays no pass ahead, having no way to run its pi-carry in that session's \
             fence; send nothing ahead: "
        ),
        "{why}"
    );
    assert_eq!(given(dir.path()).len(), 3, "and its pi-carry ran no more");
}

// The node of the machine left asks again as its link returns, and
// the first run may still be laying: a second ask of the same thing
// joins the run in hand and is answered what it answers, so one
// pass is never laid by two runs at once. An ask of another thing,
// a drop beside a lay, waits for the run's end and then runs.
#[tokio::test]
async fn a_second_ask_joins_the_run_in_hand_and_another_waits_its_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ends = dir.path().join("ends");
    // It waits no longer than its folder stands: a case that fails
    // takes the folder away, and its runtime ends only once every
    // pi-carry it ran has.
    let waits = format!(
        "case \"$*\" in *--dropped) {DROPS}; exit 0;; esac\n\
         while [ -d {} ] && [ ! -e {} ]; do sleep 0.05; done\n{LAYS_THREE}",
        dir.path().display(),
        ends.display()
    );
    let machine = skiff_landing(dir.path(), &waits);
    let asks = |asked: Value| {
        let machine = machine.clone();
        tokio::spawn(async move { asked_to_lay(&machine, asked).await })
    };
    let first = asks(of_harbour("fence"));
    let ran = || !given(dir.path()).is_empty();
    eventually("the first lay's pi-carry never ran", ran).await;
    let second = asks(of_harbour("fence"));
    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    let dropping = asks(drops);
    let waiting = || crate::lines::said_holding("waits on that run's end").len() == 2;
    eventually("the two asks beside the first never waited on it", waiting).await;
    assert_eq!(
        given(dir.path()).len(),
        1,
        "neither ran a pi-carry beside the first"
    );
    fs::write(&ends, "").expect("the first is let end");
    let laid = Ok(json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}}));
    assert_eq!(
        first.await.expect("the first ask ends"),
        laid,
        "the first is answered the pass its own run laid"
    );
    assert_eq!(
        second.await.expect("the second ask ends"),
        laid,
        "the second is answered what the run it joined answered"
    );
    assert_eq!(
        dropping.await.expect("the drop ends"),
        Ok(json!({"LaidAhead": {"dropped": true}})),
        "and the drop ran once the lay had ended"
    );
    assert_eq!(
        given_in(dir.path()),
        [
            given_for_harbour("fence", ""),
            given_for_harbour("fence", " --dropped")
        ],
        "one pi-carry for the two lays, and one for the drop after it"
    );
}

// A pass with no scratch names trees and holds nothing of the
// scratch; its line says `bare`, and that it isn't whole, as a pass
// that left files out does. So it is read first and answered as
// itself, a pass with no scratch and no failure. What the line says came of the session's trees is
// handed on as it is said, on a pass laid, one with no scratch and a drop
// alike, and past 2048 bytes as written only that it was said.
#[tokio::test]
async fn a_pass_with_no_scratch_is_answered_as_one_and_what_came_of_the_trees_is_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let line = |more: Value| {
        let mut said = json!({"kind": "ahead-laid", "session": "s-harbour", "pass": 6});
        said.as_object_mut()
            .expect("a line")
            .extend(more.as_object().expect("its keys").clone());
        format!("cat <<'SAID'\n{said}\nSAID")
    };
    let cut = json!({"cut": 2, "named": ["core.nix", "world"]});
    let bare = line(json!({"whole": false, "bare": true, "trees": cut}));
    let machine = skiff_landing(dir.path(), &bare);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {"pass": 6, "no_scratch": true, "trees": cut}})),
        "a pass with no scratch is no pass that failed, and says no files of it"
    );

    let failed = json!({"not": "the tree's branch is checked out elsewhere"});
    stands_in(
        dir.path(),
        &line(json!({"whole": true, "files": 12, "bytes": 4096, "trees": failed})),
    );
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {"pass": 6, "files": 12, "bytes": 4096, "trees": failed}})),
        "a cut that failed is said beside the pass that stands"
    );

    let long = json!({"named": ["t".repeat(2048)]});
    stands_in(dir.path(), &line(json!({"whole": true, "trees": long})));
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {
            "pass": 6,
            "trees": {"not": "what came of its trees is past the 2048 bytes handed on"},
        }})),
        "trees past their bound are said as too long, never as none"
    );

    stands_in(
        dir.path(),
        "echo '{\"kind\":\"ahead-dropped\",\"session\":\"s-harbour\",\"had\":true,\
         \"trees\":{\"cut\":0}}'",
    );
    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops).await,
        Ok(json!({"LaidAhead": {"dropped": true, "trees": {"cut": 0}}})),
        "a drop says what came of the trees too"
    );
}

// What pi-carry says came of it is answered in its words, held to
// what an answer gives: why no pass was laid, cut at 240 bytes on a
// character, and whether only a whole pass can be laid next; a pass
// laid but for files it left out is no pass that stands. One that
// refuses the ask as put, or ends saying nothing, is a refusal that
// says which.
#[tokio::test]
async fn what_pi_carry_says_of_a_pass_it_didnt_lay_is_answered_within_bounds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let fails = "echo '{\"kind\":\"failed\",\"why\":\"Pass 4 needs pass 3, and pass 2 stands.\",\
                 \"wholeNext\":true}'\nexit 1";
    let machine = skiff_landing(dir.path(), fails);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {
            "why": "Pass 4 needs pass 3, and pass 2 stands.",
            "whole_next": true,
        }})),
        "why no pass was laid, in its pi-carry's words, and that a whole one goes next"
    );

    let long = format!("{}é and more", "w".repeat(239));
    stands_in(
        dir.path(),
        &format!(
            "cat <<'SAID'\n{}\nSAID\nexit 1",
            json!({"kind": "failed", "why": long})
        ),
    );
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {"why": "w".repeat(239)}})),
        "a why past 240 bytes is cut on a character, and says nothing of the next pass"
    );

    let partly = "echo '{\"kind\":\"ahead-laid\",\"session\":\"s-harbour\",\"pass\":5,\
                  \"whole\":false,\"files\":3,\"bytes\":90,\"stayed\":[\"a.log\"]}'";
    stands_in(dir.path(), partly);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(json!({"LaidAhead": {
            "why": "pass 5 was laid but for files it left out, so it doesn't stand whole",
            "whole_next": true,
        }})),
        "a pass that left files out stands as none, and a whole one is laid next"
    );

    stands_in(
        dir.path(),
        "echo '{\"kind\":\"failed\",\"why\":\"Unknown word.\"}'\nexit 64",
    );
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(
            "skiff's pi-carry refused the ask as put, exiting 64, so no pass was laid: send \
             nothing ahead until its pi-carry is a build that holds this ask"
                .to_owned()
        ),
        "a pi-carry that exits 64 refused the ask as put, whatever it wrote"
    );
    stands_in(dir.path(), "exit 0");
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err("skiff's pi-carry laid no pass and didn't say why, ending 0: ask again".to_owned()),
        "one that ends well having said nothing laid no pass"
    );
    stands_in(dir.path(), "echo 'it broke' >&2\nexit 3");
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err("skiff's pi-carry laid no pass and didn't say why, ending 3: ask again".to_owned()),
        "nor one that fails saying nothing an answer is made of, which names how it ended"
    );
    assert_eq!(
        crate::lines::said_holding("it broke"),
        ["pi-carry ahead of s-harbour says: it broke"],
        "and what it said beside its answer is in the log, by its word and its session"
    );
}
