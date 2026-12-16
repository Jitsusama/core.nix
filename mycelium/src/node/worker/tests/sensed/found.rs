//! What a reader says it found through the worker socket, read as it
//! is written: a line is the object its reader wrote, whatever name
//! it is keyed by.

use std::time::Duration;

use serde_json::json;

use super::super::Client;
use super::{TERN, covered, lane, line, worker_machine};
use crate::node::tests::{P4242, alone_with};
use crate::store::memory::Memory;

/// Longer than an answer should take, so a case fails rather than
/// hangs.
const PATIENCE: Duration = Duration::from_secs(30);

// The library's own reader of a word takes a map of the one name it
// keeps to itself as the text under that name, read again. A line so
// written is the map its reader wrote, which names no unit, so the
// node refuses it as it refuses that map under any other name, and
// the line its text spells moves nothing.
#[tokio::test]
async fn a_line_put_as_text_under_the_librarys_own_name_is_refused_as_the_map_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), Some(P4242), true);
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let text = line(TERN, "draft", "no").to_string();
        let saying = |name: &str| json!({"Found": {"source": "changes", "lines": [{name: text}]}});
        let mut reader = Client::connect(&worker).patient(PATIENCE);
        let plain = reader.ask(&saying("any other name"));
        assert_eq!(
            plain["Ok"]["Found"]["refused"], 1,
            "the node here refuses a map that names no unit, so the case judges: {plain}"
        );
        let hidden = reader.ask(&saying("$serde_json::private::RawValue"));
        assert_eq!(
            [
                &hidden["Ok"]["Found"]["moved"],
                &hidden["Ok"]["Found"]["refused"]
            ],
            [&json!(0), &json!(1)],
            "wanted the line refused and nothing moved by the text under it: {hidden}"
        );
        let moved = json!({"Found": {"source": "changes", "lines": [line(TERN, "draft", "no")]}});
        assert_eq!(
            reader.ask(&moved)["Ok"]["Found"]["moved"],
            1,
            "the line itself, said after, is the first to move the unit"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
