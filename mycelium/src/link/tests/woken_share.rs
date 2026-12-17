//! A link its share wakes: a gift to the machine at its other end is
//! said ahead of the link's next look at its pace.

use super::*;

/// A quest skiff shares beside the child.
const BESIDE: &str = "QEST-20261217-WOKEN1";

/// Gives tern `quest` on skiff, and tells the table of skiff's state
/// that its mark moved, as the state's watch does outside a test.
fn given_tern(home: &Places, quest: &str) {
    home.give("tern", quest).expect("given");
    home.told_moved(&home.state.join("given").join("tern").join(quest));
}

// A link looked at what it shares each second and no sooner, so
// each gift waited for the next look: a first give between two
// nodes took 1.30 s, a second of it spent so. Skiff gives tern one
// quest and, as that is said, a second: the look that said the
// first has just ended, so the link's own next look is a second on.
#[tokio::test(start_paused = true)]
async fn a_gift_to_the_other_ends_machine_is_said_ahead_of_the_links_next_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let home = top_and_child(dir.path(), None);
    std::fs::create_dir_all(home.quests.join(BESIDE)).expect("the quest made");
    let readme = "---\nparent: null\n---\n# Beside\n";
    std::fs::write(home.quests.join(BESIDE).join("README.md"), readme).expect("written");
    home.offer(BESIDE, &[]).expect("shared");
    let (mut lines, mut far) = skiff_sharing(home.clone(), true);
    says(&mut far, &opening("tern")).await;

    given_tern(&home, CHILD);
    heard_until(&mut lines, |frame| names(frame, CHILD)).await;
    given_tern(&home, BESIDE);
    // Half a second of the link's clock, which stands still but
    // for its waits: no measure of how busy the machine is.
    let second = heard_until(&mut lines, |frame| names(frame, BESIDE));
    let said = tokio::time::timeout(LOOK_EVERY / 2, second).await;
    assert!(
        said.is_ok(),
        "tern's second gift was said at the link's pace, half a second after its first \
         and more: the gift woke it for no look"
    );
}
