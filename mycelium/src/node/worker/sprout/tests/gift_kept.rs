//! What a worker machine's node tells of a hypha a sprout gave the
//! worker machine beside it, as a node from before this kept it,
//! of its asker's own hypha: a line of each gift that stood, in
//! the file beside its carries a node keeps a sprout's gifts in.
//!
//! The machine that made both gives the hypha there by the carries
//! a worker machine it made tells it left it, and what a session
//! begun under such a gift writes comes home by that alone. So a
//! line that stands in the file is told among the node's carries
//! as one that left skiff for the machine given, named by the
//! sprout's id where a carry names its session, the newest alone
//! of each machine and hypha, whichever node wrote it.

use super::beside::skiff_beside_machines;
use super::*;

/// The hypha the gifts kept here are of.
const WORKED: &str = "QEST-20261106-KP0L6A";

/// A line of the gift of [`WORKED`] the sprout `sprout` made `to`,
/// as the node that made it kept it at this moment.
fn gift(sprout: &str, to: &str) -> Value {
    json!({"at": jiff::Timestamp::now().to_string(), "sprout": sprout,
           "quest": WORKED, "from": "skiff", "to": to, "left": true})
}

/// Has skiff keep its carries under `dir`, with `gifts` standing in
/// the file a node from before this kept its sprouts' gifts in.
fn keeps_gifts(skiff: &mut Shared<Memory>, dir: &Path, gifts: &[Value]) {
    let kept = dir.join("kept");
    fs::create_dir_all(&kept).expect("where it keeps its carries");
    skiff.carries = kept.join("carries.jsonl");
    let lines: Vec<String> = gifts.iter().map(Value::to_string).collect();
    let lines = lines.join("\n") + "\n";
    fs::write(kept.join("carries-given.jsonl"), lines).expect("the gifts kept");
}

/// What skiff's node tells, among its carries, that names no
/// session: the sprout, the machine given and the hypha of each.
fn told_given(skiff: &Shared<Memory>) -> Vec<(String, String, String)> {
    let told = skiff.store.told_carries().remove("skiff");
    let told = told.unwrap_or_default().into_iter();
    let said = |line: &Value, name: &str| line[name].as_str().unwrap_or_default().to_owned();
    told.filter(|line| line.get("session").is_none())
        .map(|line| {
            (
                said(&line, "sprout"),
                said(&line, "to"),
                said(&line, "quest"),
            )
        })
        .collect()
}

// A sprout gives no machine the hypha its asker works now. A line
// a node from before this kept of one is of a session that may
// write its hypha yet on the machine beside, so it is told for its
// day as it was.
#[tokio::test]
async fn pin_that_a_gift_a_node_before_this_kept_is_told_the_newest_of_each_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let gifts = [
        gift("sprout-0a0a0a0a", "tern"),
        gift("sprout-1b1b1b1b", "wren"),
        gift("sprout-2c2c2c2c", "tern"),
    ];
    keeps_gifts(&mut skiff, dir.path(), &gifts);
    assert_eq!(told_given(&skiff), Vec::new(), "nothing told yet");

    skiff.tell_carries();

    let of = |sprout: &str, to: &str| (sprout.to_owned(), to.to_owned(), WORKED.to_owned());
    assert_eq!(
        told_given(&skiff),
        [of("sprout-2c2c2c2c", "tern"), of("sprout-1b1b1b1b", "wren")],
        "one line of each machine given the hypha, the newest first"
    );
}
