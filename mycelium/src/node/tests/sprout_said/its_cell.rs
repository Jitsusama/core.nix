//! Who a sprout's session is told sprouted it, where an agent's
//! process asks at the node's own socket and its sprout names no
//! asker: the cell skiff proves asks, or the one the sprout says it
//! comes from, and never the person; with neither it starts nothing,
//! in one line that ends on how to say the cell. A sprout that says
//! the person is behind it, one of a link alone, one that names its
//! asker and the person's own stand as asked. Each ask is read from
//! JSON, as the socket reads one, and each session's first words are
//! read as its holder was handed them.

use super::surface::handed;
use super::*;
use crate::declared::Kind;

/// The variable a start hands its session's first words in.
const FIRST: &str = "QUEST_WORKFLOW_FIRST_TEXT=";

/// An agent in the agent fence, which asks each sprout but the
/// person's own.
const AGENT: By = By::Agent(Kind::Fence);

/// Skiff asked by an agent, able to start that agent's session: an
/// agent fence declared whose launcher runs a command, and its
/// sessions' home a folder of the case's.
fn agents_skiff(dir: &Path) -> Shared<Memory> {
    let mut skiff = forking_skiff(dir, &[], AGENT);
    runs_commands(&mut skiff, dir);
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.fences_held = true;
    skiff.launches_as = Some(rustix::process::geteuid().as_raw());
    let theirs = dir.join("worker");
    fs::create_dir_all(&theirs).expect("its sessions' home");
    skiff.launches_home = Some(theirs);
    skiff
}

/// A sprout on skiff that begins with no repository, saying `more`
/// too, read as the node's own socket reads it.
fn asking(dir: &Path, more: &Value) -> Sprout {
    let mut asked = serde_json::to_value(sprout_on_skiff(dir)).expect("a sprout is JSON");
    asked["folder"] = json!("none");
    for (key, said) in more.as_object().into_iter().flatten() {
        asked[key] = said.clone();
    }
    serde_json::from_value(asked).expect("a sprout this node reads")
}

/// The first words `skiff` hands the session of the sprout that says
/// `more`, begun in `dir` by a holder that runs for real, with what
/// lets its hold go. A session of it is never present.
async fn first_told(skiff: &Shared<Memory>, dir: &Path, more: &Value) -> (String, LetGo) {
    let (given, let_go) = handed(skiff, dir, asking(dir, more)).await;
    let first = given.iter().find_map(|word| word.strip_prefix(FIRST));
    let first = first.unwrap_or_else(|| panic!("wanted its first words handed it: {given:?}"));
    (first.to_owned(), let_go)
}

/// The first words skiff, asked by `by` with no session proved to
/// ask, hands the session of the sprout that says `more`.
async fn told_asked_by(by: By, more: Value) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = match by {
        By::Person => forking_skiff(dir.path(), &[], by),
        By::Agent(_) => agents_skiff(dir.path()),
    };
    let (first, _held) = first_told(&skiff, dir.path(), &more).await;
    first
}

// What stands as asked: the person's own sprout is told the person
// sprouted it; an agent's that says the person is behind it is told
// so too, since a session's own start for the person says that; one
// of a link alone keeps the words a link is told in; and one that
// names its asker is told that cell, whatever it says it comes from.
#[tokio::test]
async fn a_sprout_that_says_who_asks_it_and_the_persons_own_are_told_as_they_say() {
    let persons = "The person sprouted this session";
    let first = told_asked_by(By::Person, json!({})).await;
    assert!(
        first.starts_with(&format!("{persons} from their words: \"make tea\".")),
        "the person's own sprout is told the person sprouted it: {first}"
    );
    let first = told_asked_by(AGENT, json!({"behind": true, "from": "HARBOR"})).await;
    assert!(
        first.starts_with(persons),
        "an agent's sprout that says the person is behind it is told so: {first}"
    );
    let link = "https://forge.example/rows/pull/7";
    let first = told_asked_by(AGENT, json!({"words": [link], "from": "HARBOR"})).await;
    assert!(
        first.starts_with(persons) && first.contains(&format!(" from {link}. ")),
        "an agent's sprout of a link alone keeps the words a link is told in: {first}"
    );
    let first = told_asked_by(AGENT, json!({"asker": "QUAY01", "from": "HARBOR"})).await;
    assert!(
        first.starts_with("The cell QUAY01 sprouted this session, naming HARBOR as"),
        "a sprout that names its asker is told that cell sprouted it: {first}"
    );
}
