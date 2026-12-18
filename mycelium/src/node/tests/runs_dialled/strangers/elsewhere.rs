//! The command that clears a stranger's scratch, where it begins
//! anywhere but that scratch.

use super::*;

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
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder is made");
    fs::write(elsewhere.join("anothers"), "kept").expect("a file is left");
    let mut words = strict_runs(&link);
    let moves = format!("export STRANGER=told; cd '{}'; ", elsewhere.display());
    words[2].insert_str(0, &moves);
    declares_strangers(&link, &json!(words));
    let left = dir.path().join("scratch").join("stranger.7");
    shut(&left.join("tmp").join("kept"));
    let stands = format!(
        "a stranger's run has ended, but its scratch at {} couldn't be taken away",
        left.display()
    );
    let (_, said) = (link.run(strangers(&asked_from("gull", "true"))).await).expect("it is taken");
    assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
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
