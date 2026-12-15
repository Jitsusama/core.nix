//! The node's table of senses taken again as its file is rewritten,
//! each a case of `super`.

use super::*;

/// How long a case waits on the node to take a table: the watch tells
/// at once, so only a loaded machine's slow thread makes it wait.
const PATIENCE: Duration = Duration::from_secs(30);

/// The table of [`table_in`], saying the source `threads` beside it.
fn saying_threads() -> String {
    json!({
        "open": [TERN],
        "unfenced": [SKIFF, "threads/harbour"],
        "sources": {"threads": {
            "units": [[["harbour"], ["channels"], "id"]],
            "fields": {"latest": "stamp", "replies": "count"},
        }},
    })
    .to_string()
}

/// Waits for `shared`'s node to tell that it took a table, saying
/// `what` where it doesn't within [`PATIENCE`].
async fn taken(serves_more: &Notify, what: &str) {
    let told = tokio::time::timeout(PATIENCE, serves_more.notified()).await;
    assert!(told.is_ok(), "{what}, which no telling said in time");
}

// A cloud machine's table is a file its root rewrites in place. The
// node read it once, as it started, so a unit or a source the person
// opened there stayed shut until something restarted the node.
#[tokio::test]
async fn a_table_rewritten_is_taken_again_with_no_restart() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    let serves_more = shared.sensing.serves_more();
    let gathering = tokio::spawn(shared.clone().gather_senses());
    taken(&serves_more, "the table is taken as the node starts").await;
    assert!(
        !shared.sensing.tray.says("threads"),
        "the table it started with says no source but its own"
    );
    // Written beside it and renamed over it, as a whole file is
    // put in place, so no read finds it half written.
    let file = shared.sensing.file.clone().expect("its table's file");
    let beside = file.with_extension("new");
    fs::write(&beside, saying_threads()).expect("written beside");
    fs::rename(&beside, &file).expect("renamed over it");
    taken(&serves_more, "the table rewritten is taken again").await;
    assert!(
        shared.sensing.tray.says("threads"),
        "the source the rewritten table says is served without a restart"
    );
    gathering.abort();
}
