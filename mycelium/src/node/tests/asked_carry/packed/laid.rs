//! The run a node lays to pack a session it claimed, and what
//! becomes of the claim by how that run and the hold's holder answer.
//!
//! The pack is the harness's own word, laid as a run in the fence
//! the node says the hold runs in and charged to the session, under
//! the word the claim names. From the claim until the run has put
//! the session's done file in place the wake wins: a holder that
//! answers no such claim, and a run that ends and leaves no done
//! file, each leave the claim lifted and the session told its carry
//! and woken, as it was before a node packed any.

use std::time::Instant;

use super::*;
use crate::carry::through;
use crate::declared::Kind;
use crate::hold::start::{Scope, Starter};
use crate::run::laid;

/// What stands in for a laid run's holder and runs nothing: it keeps
/// where its record lies, does what a case has its run do, and keeps
/// that record as held and ended by itself with a code before it
/// says it holds.
const PACKER: &str = r#"#!/bin/sh
while [ "$1" != --record ]; do shift; done
kept=$2
printf '%s' "$kept" > '@DIR@/pack-record'
: > "${kept%.json}.out"
@DOES@
read -r line < "$kept"
before=${line%%'"holder":0'*}
after=${line#*'"holder":0'}
end='"ended":{"at":1797000050,"code":@CODE@,"how":"its own","said":0}'
printf '%s"holder":1%s,%s}' "$before" "${after%\}}" "$end" > "$kept.packed"
mv "$kept.packed" "$kept"
echo 'held 1797000042'
"#;

/// Where skiff's session leaves its done file for a carry.
fn handover(node: &Shared<Memory>) -> PathBuf {
    let scratch = node.scratch.as_ref().expect("it shares a scratch");
    through::handover(scratch, QUEST, "skiff")
}

/// Has `node` start, as each laid run's holder, a stand-in
/// ([`PACKER`]) whose run does `does`, a line of shell, and ends
/// `code`.
fn packs_by(node: &mut Shared<Memory>, dir: &Path, code: i32, does: &str) {
    let program = dir.join("packs-holder");
    let script = PACKER
        .replace("@DIR@", &dir.display().to_string())
        .replace("@DOES@", does)
        .replace("@CODE@", &code.to_string());
    crate::stand_in::program(&program, &script);
    node.starter = Some(Arc::new(Starter {
        program,
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    }));
}

/// Answers the claim laid on [`HOLD`] as its holder does, once one
/// is laid: the hold's record says the run the claim names, or
/// `other` in its place, as a holder that answers another's claim.
fn holder_answers(node: &Shared<Memory>, other: Option<&'static str>) {
    let held = node.held.clone();
    std::thread::spawn(move || {
        let mark = held.join(format!("{HOLD}.claimed"));
        let record = held.join(format!("{HOLD}.json"));
        let until = Instant::now() + Duration::from_secs(30);
        while Instant::now() < until {
            let laid = fs::read(&mark).ok();
            let laid = laid.and_then(|mark| serde_json::from_slice::<Value>(&mark).ok());
            if let Some(claim) = laid {
                let run = other.map_or_else(|| claim["run"].clone(), |other| json!(other));
                says(&record, "claimed", run);
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    });
}

/// Asks skiff's node, as its link's end, the carry of its session to
/// tern, and leaves the node running, so the carry lays its pack.
async fn carried_to_tern(dir: &Path, node: &Shared<Memory>) {
    let end = as_its_links_end(dir, node);
    let told = answered(&end, Ok(asks("tern"))).await;
    assert!(
        matches!(told, Answer::Ok(Response::Carried(_))),
        "its node answers that it carries the session on: {told:?}"
    );
}

/// Stops `node`, so what carries its session on ends with the case.
fn stops(node: &Shared<Memory>) {
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// The pack is the harness's own word and every word of it the
// node's: the fence is the one the node says the hold runs in, the
// scratch is named because a fenced run has no such word of itself,
// and the run is the session's own, laid under the word its claim
// names so a second ask answers the first. Once it has put the done
// file in place the carry goes on from that file: the session was
// told nothing and nothing woke its hold.
#[tokio::test]
async fn a_claimed_sessions_pack_is_laid_as_its_own_run_under_the_word_its_claim_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut node = skiff_whose_session_rests(dir.path(), &store, ALL).await;
    let handover = handover(&node);
    fs::create_dir_all(&handover).expect("its handover is made");
    let done = handover.join(format!("{SESSION}.done.json"));
    let leaves = format!(
        r#"printf '%s' '{{"session":"{SESSION}","landsParked":true}}' > '{}'"#,
        done.display()
    );
    packs_by(&mut node, dir.path(), 0, &leaves);
    holder_answers(&node, None);

    carried_to_tern(dir.path(), &node).await;
    comes_of_looking("its pack leaves the session's done file", || done.exists()).await;
    let claimed = claim(&node);
    stops(&node);

    let kept = fs::read_to_string(dir.path().join("pack-record")).expect("a run was laid");
    let letters = Path::new(&kept).file_stem().and_then(|stem| stem.to_str());
    let journal = laid::kept_in(&node.runs.journal);
    let record = laid::record(&journal, letters.unwrap_or_default()).expect("its record is kept");
    let scratch = node.scratch.as_ref().expect("it shares a scratch");
    let workspaces = format!("PI_QUEST_WORKSPACES={}", scratch.display());
    let temporary = format!("TMPDIR={}", scratch.join(QUEST).join("tmp").display());
    let packs = [
        "env",
        "PI_SANDBOX=fence",
        workspaces.as_str(),
        temporary.as_str(),
        "pi-carry",
        QUEST,
        "--to",
        "tern",
        "--session",
        SESSION,
        "--parked",
    ];
    assert_eq!(
        record.command.iter().take(packs.len()).collect::<Vec<_>>(),
        packs.iter().collect::<Vec<_>>(),
        "the run is the harness's pack of that session for tern, told the fence its hold \
         runs in, where the hyphae's scratch lies and a temporary folder in its own"
    );
    assert_eq!(
        (record.by, record.quest.as_deref(), record.sessions),
        (
            By::Agent(Kind::Fence),
            Some(QUEST),
            vec![SESSION.to_owned()]
        ),
        "it is laid in the fence the node says the hold runs in, for its hypha, as the \
         session's own"
    );
    let line = kept_line(dir.path());
    assert_eq!(
        (json!(record.word), json!(record.life)),
        (
            line["packs"]["run"].clone(),
            line["packs"]["life_s"].clone()
        ),
        "under the word, and for the life, the carry's line says of its pack: {line}"
    );
    assert!(
        claimed.is_some(),
        "the claim holds once the done file is in place"
    );
    assert_eq!(
        told_its_session(dir.path()),
        Vec::<Value>::new(),
        "a session its node packed is told nothing"
    );
    assert!(
        !node.held.join(format!("{HOLD}.wake")).exists(),
        "and nothing wakes its hold"
    );
}

// A pack may end having packed nothing: the session is not resting
// after all, its scratch is too heavy, or the harness is from before
// the word and ends on it. Nothing was sent or removed, so the wake
// road is whole: the claim is lifted and the session told its carry
// and woken, the log saying why.
#[tokio::test]
async fn a_pack_that_ends_and_leaves_no_done_file_has_its_session_told_and_woken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut node = skiff_whose_session_rests(dir.path(), &store, ALL).await;
    packs_by(&mut node, dir.path(), 1, ":");
    holder_answers(&node, None);

    carried_to_tern(dir.path(), &node).await;
    comes_of_looking("its session is told its carry", || {
        !told_its_session(dir.path()).is_empty()
    })
    .await;
    stops(&node);

    assert!(
        dir.path().join("pack-record").exists(),
        "a pack was laid before its session was told"
    );
    assert_eq!(claim(&node), None, "the claim is lifted");
    assert!(
        node.held.join(format!("{HOLD}.wake")).exists(),
        "its hold is woken for it"
    );
    let why = crate::lines::said_holding("its pack ended and left no done file");
    assert_eq!(why.len(), 1, "the log says once why it was woken: {why:?}");
}

/// Whether `node` says the rest of the hypha `quest` went with the
/// pack it laid, asked as a carry asks it, on a thread that may
/// wait.
async fn rest_went(node: &Shared<Memory>, quest: &'static str) -> bool {
    let (node, within) = (node.clone(), tokio::runtime::Handle::current());
    tokio::task::spawn_blocking(move || node.rest_went(quest, &within))
        .await
        .expect("the asking ends")
}

// A carry runs no second program for what no session holds only on
// the node's word that its pack carried that too. The node says so
// of one run: the one it laid for that hypha with the word for the
// whole of it, read ended with the code that says all of it went,
// and asked after once. Of a hypha it laid no such run for, of a
// run that ended any other way, and asked a second time, it says
// no, and the carry runs the rest as it always did.
#[tokio::test]
async fn a_node_says_the_rest_went_only_of_the_pack_it_laid_for_the_hypha_that_ended_well() {
    const OTHER: &str = "QEST-20261115-JETTY";
    for code in [0, 1] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let mut node = skiff_whose_session_rests(dir.path(), &store, ALL).await;
        let handover = handover(&node);
        fs::create_dir_all(&handover).expect("its handover is made");
        let done = handover.join(format!("{SESSION}.done.json"));
        let leaves = format!("printf '{{}}' > '{}'", done.display());
        packs_by(&mut node, dir.path(), code, &leaves);
        holder_answers(&node, None);
        carried_to_tern(dir.path(), &node).await;
        comes_of_looking("its pack leaves the session's done file", || done.exists()).await;
        stops(&node);
        let kept = fs::read_to_string(dir.path().join("pack-record")).expect("a run was laid");
        let letters = Path::new(&kept).file_stem().and_then(|stem| stem.to_str());
        let journal = laid::kept_in(&node.runs.journal);
        let record = laid::record(&journal, letters.unwrap_or_default()).expect("its record");

        assert!(
            !rest_went(&node, OTHER).await,
            "of a hypha it laid no pack for with the word for the whole, it says no"
        );
        // Under a hypha no carry of this case asks after, so the
        // carry's own asking takes nothing from this one.
        node.rest_asked(OTHER, &record.name);
        assert_eq!(
            rest_went(&node, OTHER).await,
            code == 0,
            "of the run it laid so, it says the rest went only where that run ended well: \
             it ended {code}"
        );
        assert!(
            !rest_went(&node, OTHER).await,
            "and asked again of the same pack, it says no"
        );
    }
}

// A holder answers a claim by saying the run it honours. One that
// says another run than this carry's is not this carry's to pack
// under: no run is laid, and the session is told and woken.
#[tokio::test]
async fn a_hold_whose_holder_answers_another_run_is_packed_by_none_and_its_session_woken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut node = skiff_whose_session_rests(dir.path(), &store, ALL).await;
    packs_by(&mut node, dir.path(), 0, ":");
    holder_answers(&node, Some("packs-5e551011-1"));

    carried_to_tern(dir.path(), &node).await;
    comes_of_looking("its session is told its carry", || {
        !told_its_session(dir.path()).is_empty()
    })
    .await;
    stops(&node);

    assert!(
        !dir.path().join("pack-record").exists(),
        "no pack is laid under a claim its holder answers for another run"
    );
    assert_eq!(claim(&node), None, "the claim is lifted");
    assert!(
        node.held.join(format!("{HOLD}.wake")).exists(),
        "its hold is woken for it"
    );
}
