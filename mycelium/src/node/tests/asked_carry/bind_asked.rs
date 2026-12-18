//! What the machine a session will land on answers the end of its
//! link with the machine that session runs on, asked to hold the
//! session's hypha for a pass ahead: an ask to lay that says
//! `bind`, which runs no program, and the ask to lay that follows
//! it. Skiff is the landing, which tern made; wren, a worker beside
//! it, is the machine that asks, and a `pi-carry` the test writes
//! says whether it ran.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::starter_said::ends_link_with;
use super::lay_ahead_asked::LAYS_THREE;
use super::*;

/// Why skiff refuses to hold a hypha, whatever kept it from it.
const UNHELD: &str = "skiff doesn't come to hold that hypha on the word of the machine that \
                      asks, so no pass ahead crosses to it; carry the session with no pass";

/// Why skiff refuses an ask that says two things at once.
const BOTH: &str = "skiff takes no ask that says both to hold a hypha for a pass ahead and to \
                    drop a pass ahead, and reads it as neither: ask for one of them";

/// Skiff, an agents' machine tern made, whose asker is the end of
/// its link with `from`, running a `pi-carry` in `dir` that writes
/// down that it ran. Its record of carries lies in `dir`, so the
/// book of the passes it laid does too.
fn skiff_asked_by(dir: &Path, from: &str) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut machine, dir, from);
    let given = dir.join("given").display().to_string();
    stands_in_as(dir, &format!("#!/bin/sh\necho \"$*\" >> {given}\n"));
    machine.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "home".to_owned(),
        answers_within: Duration::from_secs(60),
    })));
    machine.scratch = Some(dir.join("scratch"));
    machine.carries = dir.join("carries.jsonl");
    machine
}

/// The ask the node of `from` makes that HARBOR's hypha be held for
/// a pass of its session.
fn to_hold(from: &str) -> Value {
    json!({"quest": HARBOUR, "session": "s-harbour", "fence": "fence", "from": from,
           "bind": true})
}

/// The ask the node of `from` makes that the pass of HARBOR's
/// session be laid.
fn to_lay(from: &str) -> Value {
    json!({"quest": HARBOUR, "session": "s-harbour", "fence": "fence", "from": from})
}

/// Why skiff lays no pass for wren of a hypha it takes none of
/// wren's writing of, up to what its ledger says.
const UNSHARED: &str = "skiff lays no pass ahead for wren, whose hypha it doesn't hold as \
                        shared with it; send nothing ahead until it is shared: ";

/// What skiff answers once its `pi-carry` laid pass 3 whole.
fn laid_three() -> Value {
    json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}})
}

/// What `machine` answers `asked`, an ask to lay a pass ahead said
/// at its socket: what it answers as JSON, or why it refused.
async fn answers(machine: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked = serde_json::from_value(json!({ "LayAheadAsked": asked }))
        .map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

// The harm: a pass's parts are taken where the landing holds the
// session's ahead file, and that file crosses only to a machine
// that takes the other's writing of the hypha. A machine emptied
// onto a worker its maker never gave the hypha sent nothing ahead,
// since nothing on the landing could come to hold it. The node of
// the machine the session runs on asks, and the landing, which
// holds nothing of the hypha, holds it on that machine's word from
// then, with no program run.
#[tokio::test]
async fn a_landing_comes_to_hold_a_hypha_for_a_pass_as_the_machine_its_session_runs_on_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by(dir.path(), BESIDE);
    seen_on(&machine, "s-harbour", BESIDE);
    let places = machine.shares.clone().expect("it shares");
    assert_eq!(
        places.held_on_its_word(BESIDE, HARBOUR).ok(),
        Some(false),
        "the control: skiff holds nothing of the hypha on wren's word"
    );

    assert_eq!(
        answers(&machine, to_hold(BESIDE)).await,
        Ok(json!({"LaidAhead": {"bound": true}})),
        "it answers that it holds the hypha, and no pass"
    );
    assert_eq!(
        places.held_on_its_word(BESIDE, HARBOUR).ok(),
        Some(true),
        "and holds it on wren's own word from then"
    );
    assert_eq!(
        given(dir.path()),
        [""; 0],
        "its pi-carry ran for none of it"
    );
    assert_eq!(
        answers(&machine, to_hold(BESIDE)).await,
        Ok(json!({"LaidAhead": {"bound": true}})),
        "asked again, as a link that took over asks, it holds it still"
    );
}

// The harm, seen between two cloud machines neither of which made
// the other: the landing held the hypha for the pass and took its
// parts, and then refused to lay them, as of a hypha it doesn't
// share with the machine that asked. A ledger names the machines a
// hypha is shared with, and no exchange writes a worker beside
// into one, so no pass ever stood whole on a worker and every
// carry between two went whole. A landing lays the pass for the
// machine whose writing of the hypha it takes: here on that
// machine's own word, the ledger as the ahead file's crossing
// leaves it, naming no machine.
#[tokio::test]
async fn a_landing_lays_the_pass_it_holds_a_hypha_on_the_asking_machines_word_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by(dir.path(), BESIDE);
    stands_in_as(dir.path(), &format!("#!/bin/sh\n{LAYS_THREE}\n"));
    seen_on(&machine, "s-harbour", BESIDE);
    let places = machine.shares.clone().expect("it shares");
    shares_quest(&places, "QEST-20261115-OTHERS", &[]);
    let mut others = to_lay(BESIDE);
    others["quest"] = json!("QEST-20261115-OTHERS");
    let refused = answers(&machine, others).await;
    assert!(
        matches!(&refused, Err(why) if why.starts_with(UNSHARED)),
        "the control: a hypha skiff shares and takes nothing of wren's writing of has no \
         pass laid for wren: {refused:?}"
    );
    let refused = answers(&machine, to_lay(BESIDE)).await;
    assert!(
        matches!(&refused, Err(why) if why.starts_with(UNSHARED)),
        "nor has a hypha skiff holds nothing of: {refused:?}"
    );
    assert_eq!(
        places.held_on_its_word(BESIDE, HARBOUR).ok(),
        Some(false),
        "and an ask to lay makes skiff hold it on no word, as an ask to hold does"
    );

    assert_eq!(
        answers(&machine, to_hold(BESIDE)).await,
        Ok(json!({"LaidAhead": {"bound": true}})),
        "skiff holds the hypha on wren's own word"
    );
    shares_quest(&places, HARBOUR, &[]);
    assert_eq!(
        answers(&machine, to_lay(BESIDE)).await,
        Ok(laid_three()),
        "and lays the pass wren asks of it, its ledger naming no machine"
    );
}

// The same between two workers one machine made and gave the hypha:
// the landing takes the other's writing of it by their maker's kept
// word, shares it with that maker alone, and lays the pass. Where
// the maker said nothing of the machine that asks, it lays none.
#[tokio::test]
async fn a_landing_lays_the_pass_of_a_hypha_its_maker_said_the_asking_machine_writes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by(dir.path(), BESIDE);
    stands_in_as(dir.path(), &format!("#!/bin/sh\n{LAYS_THREE}\n"));
    seen_on(&machine, "s-harbour", BESIDE);
    let places = machine.shares.clone().expect("it shares");
    shares_quest(&places, HARBOUR, &[MAKER]);
    let refused = answers(&machine, to_lay(BESIDE)).await;
    assert!(
        matches!(&refused, Err(why) if why.starts_with(UNSHARED)),
        "the control: tern having said nothing of wren and the hypha, no pass is laid for \
         wren: {refused:?}"
    );

    let said = places.state.join("siblings").join(BESIDE).join(HARBOUR);
    fs::create_dir_all(&said).expect("the folder of what tern said of wren and the hypha");
    for word in ["given", "writes"] {
        fs::write(said.join(word), "").expect("tern's word is kept");
    }
    assert_eq!(
        answers(&machine, to_lay(BESIDE)).await,
        Ok(laid_three()),
        "tern having said wren writes the hypha, skiff lays the pass wren asks of it"
    );
}

// Where the landing can't read whether it takes the asking
// machine's writing of a hypha, its ledger alone says, and a
// refusal that said only that the hypha isn't shared would send
// its reader after a share that may well stand. So it says besides
// that the reading failed, and why: here what skiff keeps of which
// machine made it names no machine.
#[tokio::test]
async fn a_refusal_says_where_what_a_landing_takes_of_the_asking_machine_was_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by(dir.path(), BESIDE);
    stands_in_as(dir.path(), &format!("#!/bin/sh\n{LAYS_THREE}\n"));
    seen_on(&machine, "s-harbour", BESIDE);
    let places = machine.shares.clone().expect("it shares");
    shares_quest(&places, HARBOUR, &[MAKER]);
    fs::write(places.state.join("made-by"), "no machine's name").expect("written");

    let refused = answers(&machine, to_lay(BESIDE)).await;
    let unread = ", and whether this machine takes that machine's writing of it couldn't be \
                  read: ";
    assert!(
        matches!(&refused, Err(why) if why.starts_with(UNSHARED) && why.contains(unread)),
        "the refusal says the reading failed, beside what the ledger says: {refused:?}"
    );
}

// Why a landing doesn't come to hold a hypha says what it holds:
// here a ledger of the hypha, which it shares with its maker. Told
// to the machine that asks, that would answer any machine beside
// it for any hypha it names. So the asker hears one sentence,
// whatever kept the landing from it, and the log alone says which.
#[tokio::test]
async fn a_landing_that_holds_some_of_a_hypha_refuses_in_one_sentence_and_its_log_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by(dir.path(), BESIDE);
    let places = machine.shares.clone().expect("it shares");
    shares_quest(&places, HARBOUR, &[MAKER]);

    assert_eq!(
        answers(&machine, to_hold(BESIDE)).await,
        Err(UNHELD.to_owned()),
        "one fixed sentence, naming nothing it holds"
    );
    assert_eq!(
        places.held_on_its_word(BESIDE, HARBOUR).ok(),
        Some(false),
        "and it holds the hypha on wren's word no more than it did"
    );
    let said = crate::lines::said_holding("be held here for a pass ahead");
    assert_eq!(said.len(), 1, "the log says the refusal once: {said:?}");
    assert!(
        said[0].starts_with(
            "wren's node asks that a hypha be held here for a pass ahead of its session, \
             refused: this machine holds "
        ),
        "and why, which is what skiff holds of it: {said:?}"
    );
    assert_eq!(
        given(dir.path()),
        [""; 0],
        "its pi-carry ran for none of it"
    );
}

// An ask that says both `bind` and `drop` is one no node of this
// build makes. Read as a hold it would keep a landing its asker
// meant gone, and read as a drop it would take one away under a
// pass being bound: it is refused, and neither is done.
#[tokio::test]
async fn an_ask_that_says_both_hold_and_drop_is_refused_and_is_read_as_neither() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by(dir.path(), BESIDE);
    let places = machine.shares.clone().expect("it shares");
    let mut both = to_hold(BESIDE);
    both["drop"] = json!(true);

    assert_eq!(
        answers(&machine, both).await,
        Err(BOTH.to_owned()),
        "an ask that says both is taken as one of them, or refused in other words"
    );
    assert_eq!(
        places.held_on_its_word(BESIDE, HARBOUR).ok(),
        Some(false),
        "the hypha is held on no word"
    );
    assert_eq!(
        given(dir.path()),
        [""; 0],
        "and its pi-carry dropped nothing"
    );
}
