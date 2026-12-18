//! The command that clears a stranger's scratch, where it begins
//! anywhere but that scratch.

use super::*;

/// A folder under `dir` that is no scratch, holding a file that is
/// another's.
fn elsewhere(dir: &Path) -> PathBuf {
    let elsewhere = dir.join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder is made");
    fs::write(elsewhere.join("anothers"), "kept").expect("a file is left");
    elsewhere
}

/// Has skiff's strict fence declare, for a stranger's run, words
/// whose stand-in runs `first` ahead of all else it does.
pub(super) fn declares_strangers_first(link: &Shared<Memory>, first: &str) {
    let mut words = strict_runs(link);
    words[2].insert_str(0, &format!("export STRANGER=told; {first}; "));
    declares_strangers(link, &json!(words));
}

/// Asks skiff a stranger's run, which looks at what a stopped node
/// left as it begins, and hears it end well.
pub(super) async fn a_strangers_run_begins(link: &Shared<Memory>) {
    let (_, said) = (link.run(strangers(&asked_from("gull", "true"))).await).expect("it is taken");
    assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
}

// What clears a stranger's scratch deletes all under the folder it
// begins in, and it begins where the words a stranger's run goes
// through leave it: a launcher that can't enter the folder it was
// given starts elsewhere and says so. Begun there it deleted what
// lay there, another's. It is told the scratch it clears, and
// begun anywhere else it ends 64 and deletes nothing.
#[tokio::test]
async fn what_clears_a_scratch_deletes_nothing_where_it_begins_anywhere_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let elsewhere = elsewhere(dir.path());
    declares_strangers_first(&link, &format!("cd '{}'", elsewhere.display()));
    let left = dir.path().join("scratch").join("stranger.7");
    shut(&left.join("tmp").join("kept"));
    let stands = format!(
        "a stranger's run has ended, but its scratch at {} couldn't be taken away",
        left.display()
    );
    a_strangers_run_begins(&link).await;
    let ended = comes(|| !crate::lines::said_holding(&stands).is_empty()).await;
    opened(&left.join("tmp").join("kept"));
    assert!(ended, "what clears it ended: {:?}", crate::lines::said());
    assert!(
        elsewhere.join("anothers").exists(),
        "what lies where it began, which is no scratch, is deleted by nothing: {:?}",
        crate::lines::said()
    );
    let said = crate::lines::said_holding(&stands);
    assert!(
        said.iter().any(|line| line.contains("ended 64")),
        "and its scratch is said to stand, with how what clears it ended: {said:?}"
    );
}

// Told no scratch at all, and begun where `pwd -P` says nothing,
// as in a folder taken away, the two read alike and the words
// went on to the delete. Told none, they end 64.
#[test]
fn what_clears_a_scratch_ends_64_where_it_is_told_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gone = "mkdir gone && cd gone && rmdir ../gone && exec sh -c \"$0\" clears ''";
    let ended = std::process::Command::new("sh")
        .args(["-c", gone, stranger::CLEARS[2]])
        .current_dir(dir.path())
        .output()
        .expect("a shell runs");
    let said = String::from_utf8_lossy(&ended.stderr);
    assert_eq!(ended.status.code(), Some(64), "told no scratch: {said}");
}

// The road it was found by: a scratch taken away by another hand
// between its node opening it and the words it is cleared through
// beginning. A launcher that finds no folder where it began starts
// in another, and what cleared the scratch deleted all that lay
// there. It ends 64 there and deletes nothing, and its node says
// how it ended of a scratch that is gone.
#[tokio::test]
async fn what_clears_a_scratch_taken_away_under_it_deletes_nothing_where_its_launcher_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let elsewhere = elsewhere(dir.path());
    let taken = format!(
        "here=$(pwd -P); case \"$here\" in */stranger.7) chmod -R u+rwX . && rm -rf \"$here\";; \
         esac; [ -d \"$here\" ] || cd '{}'",
        elsewhere.display()
    );
    declares_strangers_first(&link, &taken);
    let left = dir.path().join("scratch").join("stranger.7");
    shut(&left.join("tmp").join("kept"));
    let named = left.display().to_string();
    a_strangers_run_begins(&link).await;
    let anothers = elsewhere.join("anothers");
    let said_of_it = || crate::lines::said_holding(&named);
    let ended = comes(|| !anothers.exists() || !said_of_it().is_empty()).await;
    opened(&left.join("tmp").join("kept"));
    assert!(ended, "what clears it ended: {:?}", crate::lines::said());
    assert!(
        anothers.exists(),
        "what lies where its launcher started is deleted by nothing: {:?}",
        crate::lines::said()
    );
    let gone = format!("a stranger's scratch at {named} is gone, but what clears it");
    let said = crate::lines::said_holding(&gone);
    assert!(
        said.iter().any(|line| line.contains("ended 64")),
        "and its node says how what clears it ended, the scratch being gone: {:?}",
        said_of_it()
    );
}
