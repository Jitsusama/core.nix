//! A quest whose README names a realm other than its node's, whose
//! documents stay as those of a quest marked to keep them home do:
//! the cases of the one judge of what leaves a machine, asked of a
//! quest's documents, by the node's own answers and by what its
//! links and its share read of the store.

use serde_json::{Value, json};

use super::super::agent_machines::answers;
use super::*;
use crate::node::document::{Mark, kept_home, mark_here};

/// The quest skiff's store holds.
const QUEST: &str = "QEST-20261116-SKIFFS";

/// A README that names a realm skiff's node, of the work realm,
/// isn't of.
const ANOTHERS: &str = "---\nrealm: personal\nstatus: active\n---\n# Row\n";

/// Where skiff's quests are kept under `dir`, [`QUEST`] among them
/// with `readme` as its README.
fn store_under(dir: &Path, readme: &str) -> PathBuf {
    let quests = dir.join("quests");
    fs::create_dir_all(quests.join(QUEST)).expect("its folder");
    fs::write(quests.join(QUEST).join("README.md"), readme).expect("its README");
    quests
}

/// Skiff's node in the work realm, keeping the store under `dir`
/// ([`store_under`]) and sharing it.
fn skiff_keeping(dir: &Path, readme: &str) -> Shared<Memory> {
    let places = Places {
        quests: store_under(dir, readme),
        scratch: dir.join("scratch"),
        home: dir.to_owned(),
        state: dir.join("state"),
    };
    let kernel = Processes::Folder(dir.join("proc"));
    let mut shared = holding_skiff(dir, Memory::default(), Some(places), kernel);
    shared.client = i32::try_from(std::process::id()).ok();
    shared.client_user = Some(rustix::process::geteuid().as_raw());
    shared
}

/// What `shared` answers an ask for [`QUEST`]'s `document`: what
/// stands under `Ok` and `Hypha`.
async fn hypha(shared: &Shared<Memory>, document: &str) -> Value {
    let asked = json!({"Hypha": {"quest": QUEST, "document": document}});
    let mut answered = answers(shared, asked).await;
    answered["Ok"]["Hypha"].take()
}

// RS4LJN's finding (f4946ea2): the road that answers a quest's
// documents asked only the mark, so a quest of another realm in a
// node's store was read whole to any end the node reads as here. Its
// node answers it as it answers one marked: by its id alone.
#[tokio::test]
async fn a_quest_whose_readme_names_another_realm_has_its_documents_kept_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_keeping(dir.path(), ANOTHERS);

    let view = hypha(&shared, "open").await;
    let named = hypha(&shared, "README.md").await;

    let record = json!({
        "id": QUEST, "key": format!("hypha:{QUEST}"), "kind": "hypha", "documents": [],
    });
    assert_eq!(
        (&view["document"]["Open"]["home"], &view["record"]),
        (&json!(true), &record),
        "its open view says its id alone, as of a quest kept home: {view}"
    );
    assert_eq!(
        named["document"],
        json!({"Kept": "Home"}),
        "and a document asked by name is kept: {named}"
    );
}

// A link and the share are handed the store and no realm, and ask
// before any node is: they read what the node keeping that store
// reads, so neither tells a name nor sends a file the node keeps.
#[tokio::test]
async fn a_link_and_the_share_keep_home_a_quest_of_another_realm_as_its_node_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let _shared = skiff_keeping(dir.path(), ANOTHERS);
    let store = dir.path().join("quests");

    assert!(
        kept_home(&store, QUEST),
        "what a link answering a quest and the share's copies ask says it is kept"
    );
    assert_eq!(
        mark_here(&store, QUEST),
        Mark::Home,
        "and so does what a link asks of each session it tells of"
    );
}

// What stays as it was: a quest that names its node's own realm, one
// that names none and one with no front matter are read as before,
// by the mark alone.
#[tokio::test]
async fn a_quest_that_names_its_nodes_realm_or_none_is_read_by_its_mark_alone() {
    for readme in [
        "---\nrealm: work\nstatus: active\n---\n# Row\n",
        "---\nstatus: active\n---\n# Row\n",
        "# Row\n",
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff_keeping(dir.path(), readme);
        let store = dir.path().join("quests");

        let view = hypha(&shared, "open").await;

        assert_ne!(
            view["document"]["Open"]["home"],
            json!(true),
            "nothing keeps it home: {readme:?}: {view}"
        );
        assert!(!kept_home(&store, QUEST), "nor to a link: {readme:?}");
        assert_eq!(mark_here(&store, QUEST), Mark::Open, "{readme:?}");
    }
}

// A store no node of this process keeps is read by its marks alone:
// nothing says which realm it is of, so nothing in it is another's.
#[test]
fn a_store_no_node_keeps_is_read_by_its_marks_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = store_under(dir.path(), ANOTHERS);

    assert!(
        !kept_home(&store, QUEST),
        "a README that names a realm keeps nothing home where no node says its own"
    );
}
