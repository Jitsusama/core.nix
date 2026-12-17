//! `mycelium sprout` as a worker's session asks it, naming a
//! repository by its host where it would name a folder: the spelling
//! goes to the worker socket as it was said, for the node to cut a
//! tree of that repository, and a folder so named where its asker
//! stands is meant before the word.

mod sprout;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};

// A cell whose work was in another repository named it as a tree's
// record spells one, and its `--in github:owner/skiff` went to the
// worker socket as a folder made whole from where it stood, refused
// as one its tree lacked. The spelling goes as said, for the node to
// cut a tree of that repository, where nothing there is so named; a
// folder so named where it stands goes whole, as any does.
#[test]
fn a_sprout_below_naming_a_repository_says_its_spelling_to_the_worker_socket() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("worker.sock");
    let refused = || always(serde_json::json!({"Err": "asked of the worker socket"}));
    let asked = node_answering(&socket, vec![refused(), refused(), refused()]);
    let worker = Some(socket.as_path());
    let spelled = ["github:owner/skiff", "example.com:Owner/Skiff"];
    for word in spelled {
        let (ran, said) = worker_sprouts(home.path(), &rows, worker, &["--in", word]);
        assert!(
            !ran && said.contains("asked of the worker socket"),
            "{word}: the worker socket is asked, and judges it: {said}"
        );
    }
    std::fs::create_dir_all(rows.join(spelled[0])).expect("a folder of that name");
    let (_, said) = worker_sprouts(home.path(), &rows, worker, &["--in", spelled[0]]);
    let folders: Vec<serde_json::Value> = (asked.lock().expect("the asks kept").iter())
        .map(|ask| serde_json::from_str::<serde_json::Value>(ask).expect("an ask is JSON"))
        .map(|ask| ask["Sprout"]["folder"].clone())
        .collect();
    assert_eq!(
        folders[..2],
        spelled.map(|word| serde_json::json!(word)),
        "each spelling as said, and no folder made of it"
    );
    // By its end alone: a temporary folder may lie behind a link.
    let whole = &folders[2];
    assert!(
        (whole.as_str()).is_some_and(|folder| {
            folder.starts_with('/') && folder.ends_with("src/rows/github:owner/skiff")
        }),
        "a folder so named where it stands goes whole, as any: {whole}, {said}"
    );
}
