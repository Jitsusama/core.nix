//! The tests of a review asked of the person elsewhere than GitHub,
//! which the reviews receptor names: fed to the cell whose quest
//! claims the change as GitHub's is, only where the person's table
//! says the source, beside GitHub's own asking of a change of the same
//! name and never in its place, and ahead of Slack's.

use super::*;

/// The quest that claims the changes.
const QUEST: &str = "QEST-20261118-KESTRL";

/// The node of `skiff` in realm `work`, its quest claiming `claims`
/// for one live cell, with the folder its receptors keep.
fn stood(claims: &[&str]) -> (tempfile::TempDir, PathBuf, Shared<Memory>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    fs::create_dir_all(&receptors).expect("its folder");
    fs::set_permissions(&receptors, fs::Permissions::from_mode(0o700)).expect("kept");
    let quests = dir.path().join("quests");
    let readme = quests.join(QUEST).join("README.md");
    fs::create_dir_all(readme.parent().expect("a folder")).expect("its folder");
    fs::write(readme, claiming(QUEST, "work", claims, &["s-claims"])).expect("written");
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        Given {
            receptors: Some(receptors.clone()),
            ..bare("/nowhere/steer".into(), None)
        },
        to_dial,
    );
    shared.lock().state.set_sessions(vec![on_quest(
        "s-claims", "KESTRL1", "skiff", "idle", QUEST,
    )]);
    assert!(
        shared
            .forages
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .read(&quests, QUEST),
        "its quest is read"
    );
    (dir, receptors, shared)
}

/// Has `source`'s receptor name each of `numbers` of `jsama/tern` as a
/// review asked, and read.
fn names(receptors: &Path, source: receptor::Source, numbers: &[u64]) {
    let named: Vec<_> = numbers
        .iter()
        .map(|number| {
            (
                feed::Named::Change("jsama/tern".to_owned(), *number),
                feed::Reason::ReviewAsked,
            )
        })
        .collect();
    feed::write(receptors, source, "work", &named, jiff::Timestamp::now())
        .expect("its items are kept");
    feeding::reading(receptors, source, "work");
}

/// Every line the node kept, as who said it and its words, sorted.
fn lines(shared: &Shared<Memory>) -> Vec<(String, String)> {
    let mut lines: Vec<_> = shared
        .store
        .message_ids(0)
        .iter()
        .map(|id| {
            let said = shared.store.message(id).expect("it is in the store");
            let word = |said: &Value| said.as_str().unwrap_or_default().to_owned();
            assert_eq!(said["to"], json!(["@KESTRL1"]), "to its cell alone: {said}");
            assert_eq!(said["intent"], "fyi", "a feeding starts no turn: {said}");
            (word(&said["from"]), word(&said["text"]))
        })
        .collect();
    lines.sort();
    lines
}

/// The line `source`'s receptor's cell says of `jsama/tern`'s `number`.
fn asked(source: &str, number: u64) -> (String, String) {
    (
        format!("{source}@skiff"),
        format!(
            "ground: claimed by {QUEST}\n{source}: your person's review is asked on \
             jsama/tern#{number}"
        ),
    )
}

#[tokio::test]
async fn a_review_asked_elsewhere_is_fed_to_the_cell_claiming_it_where_the_table_says_so() {
    use receptor::Source::{Github, Reviews, Slack};
    let (_dir, receptors, shared) = stood(&["jsama/tern#12", "jsama/tern#13"]);
    names(&receptors, Reviews, &[12, 14]);

    // A table that leaves the source out feeds nothing from it.
    shared.feed_once(&receptors, &[Github, Slack]).await;
    assert_eq!(lines(&shared), [], "a source the table leaves out fed");

    // Said, its claimed change is fed once, and one no quest claims
    // is fed to nobody.
    shared
        .feed_once(&receptors, &[Github, Slack, Reviews])
        .await;
    shared
        .feed_once(&receptors, &[Github, Slack, Reviews])
        .await;
    assert_eq!(lines(&shared), [asked("reviews", 12)]);
}

#[tokio::test]
async fn githubs_asking_and_one_elsewhere_never_stand_in_for_each_other_and_slack_defers() {
    use receptor::Source::{Github, Reviews, Slack};
    let all = [Github, Slack, Reviews];
    let (_dir, receptors, shared) = stood(&["jsama/tern#12", "jsama/tern#13", "jsama/tern#15"]);

    // An item names no host, so the same name in GitHub's file and in
    // the reviews receptor's is two changes: each is said, whichever
    // named its own first, and in one pass as well.
    names(&receptors, Reviews, &[12]);
    names(&receptors, Github, &[13]);
    shared.feed_once(&receptors, &all).await;
    assert_eq!(lines(&shared), [asked("github", 13), asked("reviews", 12)]);
    names(&receptors, Reviews, &[12, 13]);
    names(&receptors, Github, &[12, 13]);
    shared.feed_once(&receptors, &all).await;
    assert_eq!(
        lines(&shared),
        [
            asked("github", 12),
            asked("github", 13),
            asked("reviews", 12),
            asked("reviews", 13),
        ],
        "a change of one host was held back by its namesake on another"
    );

    // A Slack message naming a change either has fed says nothing
    // more, GitHub's having let it go or not, and one naming a change
    // neither has is said.
    names(&receptors, Github, &[13]);
    names(&receptors, Slack, &[12, 13, 15]);
    shared.feed_once(&receptors, &all).await;
    assert_eq!(
        lines(&shared),
        [
            asked("github", 12),
            asked("github", 13),
            asked("reviews", 12),
            asked("reviews", 13),
            asked("slack", 15),
        ],
        "Slack said again what another fed, or left unsaid what none had"
    );
}
