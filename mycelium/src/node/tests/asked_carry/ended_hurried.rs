//! A carry whose hypha has ended at both ends of a link, as the node
//! of the machine it left settles it: skiff is the machine left, tern
//! the one its session went to, and the mark is laid as the end of a
//! link that holds the hypha's scratch lays it.

use super::settle_asked::{kept_of_settling, skiff_left_by_harbour};
use super::*;

/// What a stand-in answers that lets two trees go.
const LETS_TWO_GO: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":2}'"#;

// A carry is settled a day after it was ordered, so a carry back
// within the day lands on trees still whole. A hypha that has ended
// at both ends of a link is carried back no more, and its scratch,
// which holds the done file a settling reads, waits on that settling:
// the node's look settles the carry inside its day.
#[tokio::test]
async fn a_look_settles_an_arrived_carry_inside_its_day_once_its_ended_hypha_is_marked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_by_harbour(dir.path(), LETS_TWO_GO);
    let marks = dir.path().join("settles-ended");
    fs::create_dir_all(&marks).expect("the marks' folder is made");
    let mark = json!({"at": jiff::Timestamp::now().to_string()}).to_string();
    fs::write(marks.join(format!("{HARBOUR}.jsonl")), mark).expect("the mark is laid");

    machine.settle_carries();
    let settled = json!({"did": "settled", "let": 2});
    let waited = tokio::time::timeout(PATIENCE, async {
        while kept_of_settling(dir.path()).last() != Some(&settled) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    assert!(
        waited.await.is_ok(),
        "wanted the carry, ordered a minute ago and seen on tern, settled by the look \
         that finds its hypha marked; skiff keeps {:?}",
        kept_of_settling(dir.path())
    );
    assert_eq!(
        given(dir.path()),
        [format!("settle {HARBOUR} --session s-harbour")],
        "pi-carry is asked once, of the whole carry"
    );
}
