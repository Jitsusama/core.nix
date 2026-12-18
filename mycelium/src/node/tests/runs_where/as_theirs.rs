//! The tests of the person's run on a machine whose sessions run as
//! another account than its node: it goes through the words that
//! machine declares for its unfenced sessions, which run it as that
//! account, in that account's home; where the machine declares none
//! it is refused, in words under 240 characters that end on a way,
//! and never run as the node's own account. On a machine whose
//! sessions run as its node's account it goes through no words at
//! all, as it did.

use super::super::runs_beside::declared;
use super::super::*;
use super::{a_machine_launching_under, heard, refused};
use crate::declared::Kind;

/// What a run says of the launcher it went through, the fence its
/// stand-in names, or that it went through none; and of the words
/// that launcher was handed, how many they were.
const SAYS_ITS_LAUNCHER: &str = "echo ${FENCED:-through-no-launcher} ${HANDED:-unsaid}";

/// Declares on `link`'s machine the words its unfenced sessions' runs
/// go through: its strict fence's stand-in, saying it is unfenced
/// and how many words it was handed.
fn declares_unfenced_runs(link: &Shared<Memory>) {
    let mut said = crate::declared::read(&link.declared).expect("it declares");
    let fences = said.fence.as_mut().expect("its fences");
    let strict = fences.get(&Kind::Strict).cloned().expect("a strict fence");
    let none = crate::declared::Doors {
        runs: (strict.runs.iter())
            .map(|word| word.replace("FENCED=strict", "FENCED=none HANDED=$#"))
            .collect(),
        ..strict
    };
    fences.insert(Kind::None, none);
    fs::write(
        &link.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
}

/// The person's run of `script` on skiff, as its link's end hands on
/// one the machine that made it asked, naming `folder` or none.
fn the_persons_run(folder: Option<&Path>, script: &str) -> Run {
    Run {
        folder: folder.map(Path::to_owned),
        from: Some("tern".to_owned()),
        made: true,
        ..run_of("skiff", script)
    }
}

/// What a run `link` takes says on its output, to its end.
async fn said_by(link: &Shared<Memory>, asked: Run) -> String {
    let (_, said) = link.run(asked).await.expect("it is taken");
    let (out, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "it runs to its end");
    String::from_utf8_lossy(&out).into_owned()
}

// Measured on a made machine with no session up: a program of the
// person's account on the machine that made it asked `mycelium run
// --need machine=M` for a listing of M's session logs. M's node runs
// as one account and its sessions as another; the run went through
// no launcher, so it ran as the node's own account, listed the node's
// home and answered that M holds no log where it holds eighteen: a
// whole answer, and wrong. The same words asked by a session there
// went through its fence's launcher and read all of them.
#[tokio::test]
async fn the_persons_run_goes_through_the_words_declared_for_the_sessions_account() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_launching_under(dir.path(), &theirs);
    declares_unfenced_runs(&link);
    let within = dir.path().join("within");
    fs::create_dir(&within).expect("made");
    // Its command is three words, behind the plain shell's eight: the
    // home it runs in is one its sessions write, so it reads no
    // profile there, as the person's run sent to an agents' machine
    // as an agent's reads none. A login shell's words are six, which
    // would make nine.
    assert_eq!(
        said_by(&link, the_persons_run(Some(&within), SAYS_ITS_LAUNCHER)).await,
        "none 11\n",
        "through the words its unfenced sessions' runs go through, and no fence's, \
         behind the shell that reads no profile"
    );
    // The record of runs keeps it as the person's, as it was asked.
    let kept = fs::read_to_string(&link.runs.journal).expect("a record of runs");
    let began = kept
        .lines()
        .find(|said| said.contains("\"command\""))
        .expect("its line");
    let began: Value = serde_json::from_str(began).expect("the record's line");
    assert_eq!(began["by"], json!(By::Person), "kept as the person's");
}

// Its home is that account's, as an agent's run there has: one that
// names no folder begins in it, never in the node's own, and one it
// names from home is found under it, or refused as not there.
#[tokio::test]
async fn the_persons_run_there_begins_in_the_sessions_accounts_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_launching_under(dir.path(), &theirs);
    declares_unfenced_runs(&link);
    assert_eq!(
        said_by(&link, the_persons_run(None, "pwd -P")).await,
        format!(
            "{}\n",
            theirs.canonicalize().expect("it resolves").display()
        ),
        "one naming no folder begins in the home of the account it runs as"
    );
    let kept = theirs.join("kept/of-a-run");
    fs::create_dir_all(&kept).expect("made");
    let named = Path::new("kept/of-a-run");
    assert_eq!(
        said_by(&link, the_persons_run(Some(named), "pwd -P")).await,
        format!("{}\n", kept.canonicalize().expect("it resolves").display()),
        "one named from home is found under that account's home"
    );
    let gone = Path::new("none-such/of-a-run");
    assert_eq!(
        refused(&link, the_persons_run(Some(gone), "pwd -P")).await,
        format!(
            "skiff has no folder {} under {}, which the run names",
            gone.display(),
            theirs.display()
        ),
        "one that isn't there is refused, and nothing runs in the node's own home"
    );
}

// Where such a machine declares no words for its unfenced sessions,
// or words that can't be taken, nothing says how the person's run
// becomes that account's: it is refused, and nothing runs as the
// node. The terms of a refusal: its machine first, under 240
// characters with a name as long as a made machine's, ending on a
// way that works.
#[tokio::test]
async fn the_persons_run_is_refused_where_its_machine_declares_no_way_to_the_sessions_account() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_launching_under(dir.path(), &theirs);
    let ran = dir.path().join("ran");
    let leaves_a_mark = format!("echo ran > {}", ran.display());
    let within = dir.path().join("within");
    fs::create_dir(&within).expect("made");
    let asked = || the_persons_run(Some(&within), &leaves_a_mark);
    let unrun = "skiff runs the person's command only as its sessions' account, and declares no \
                 way to run it as its unfenced sessions run, so nothing ran; ask it from a \
                 session there, and say the lack here as a finding";
    // It declares a strict fence and an agent fence, and no words for
    // its unfenced sessions.
    assert!(
        declared(&link)["fence"]["none"].is_null(),
        "skiff declares no unfenced fence"
    );
    assert_eq!(refused(&link, asked()).await, unrun, "none declared");
    // Words that can't be taken are none: the run never falls to
    // going through no words.
    declares_unfenced_runs(&link);
    let mut said = declared(&link);
    let fit = said["fence"]["none"]["runs"].clone();
    let ended = fit.as_array().and_then(|words| words.split_last());
    let (_, unended) = ended.expect("they end");
    said["fence"]["none"]["runs"] = json!(unended);
    let written = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, written).expect("this machine's declaration is written");
    assert_eq!(refused(&link, asked()).await, unrun, "words that don't end");
    assert!(
        !ran.exists(),
        "and nothing ran, as the node's account or any"
    );
    let long = format!("kestrel-{}", "9".repeat(27));
    let at_its_longest = unrun.replacen("skiff", &long, 1);
    assert!(
        at_its_longest.chars().count() < 240,
        "under 240 characters with a name of 35: {at_its_longest}"
    );
    // With words that are fit it runs.
    said["fence"]["none"]["runs"] = fit;
    let written = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, written).expect("this machine's declaration is written");
    assert_eq!(
        said_by(&link, asked()).await,
        "",
        "it runs once they are fit"
    );
    assert!(ran.exists(), "and leaves its mark");
}
