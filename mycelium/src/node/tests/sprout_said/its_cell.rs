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
pub(super) fn agents_skiff(dir: &Path) -> Shared<Memory> {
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
/// ask, hands the session of the sprout that says `more`. The
/// person's begins in a folder of the case's: with no repository it
/// would begin under the home of whoever runs the case, and a build
/// may run it with none.
async fn told_asked_by(by: By, mut more: Value) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = match by {
        By::Person => {
            more["folder"] = json!(sprout_on_skiff(dir.path()).folder);
            forking_skiff(dir.path(), &[], by)
        }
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

/// What skiff says of an agent's sprout that says nothing of who
/// asks it where no cell is proved to ask and it names none, whole.
const NO_CELL: &str = "an agent's sprout that says nothing of the person is told as a cell's \
                       ask, and this node proves no cell's session asks this one, so nothing \
                       was started: say the cell that asks with `--asker ADDRESS`";

/// The pi the stand-in kernel proves owns the session on skiff.
const PI: i32 = P7003;

// An agent's process is not the person, so the session of its sprout
// that names no asker is never told the person sprouted it. Where
// skiff proves no session asks, the cell the sprout says it comes
// from is the one told, as the harness's own sprout names it.
#[tokio::test]
async fn an_agents_sprout_that_names_no_asker_is_told_the_cell_it_comes_from_sprouted_it() {
    let first = told_asked_by(AGENT, json!({"from": "HARBOR"})).await;
    assert!(
        first.starts_with("The cell HARBOR sprouted this session from its words: \"make tea\"."),
        "its session is told the cell it comes from sprouted it, a peer's ask: {first}"
    );
    assert!(
        !first.contains("The person sprouted"),
        "nothing tells its session the person sprouted it: {first}"
    );
}

// Where skiff proves which session asks, by the pi that owns it, its
// cell is the one told, whatever the sprout says it comes from: the
// node's own proof is taken before its asker's word.
#[tokio::test]
async fn an_agents_sprout_that_names_no_asker_is_told_the_cell_skiff_proves_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = agents_skiff(&dir);
    skiff.processes = Arc::new(Processes::Folder(dir.join("proc")));
    let socket = dir.join("node.sock");
    let mut presence = listening("s-here", &["HERE01"]);
    presence["owner"] = json!({"pid": PI, "startTicks": started_at(PI)});
    skiff.store.start_here("s-here", presence, true);
    skiff.read_sessions();
    pi_runs(&socket, PI, UNFENCED);
    holds_log(&socket, PI, "s-here");
    skiff.logs = socket.with_file_name("sessions");
    skiff.hosts = socket.with_file_name("hosts");
    (skiff.client, skiff.client_started) = (Some(PI), Some(started_at(PI)));
    let (first, _held) = first_told(&skiff, &dir, &json!({"from": "QUAY01"})).await;
    assert!(
        first.starts_with("The cell HERE01 sprouted this session"),
        "its session is told the cell skiff proves asks sprouted it: {first}"
    );
}

// With no cell proved to ask and none named, nothing says which cell
// the session would answer to, so the sprout starts nothing: one line
// that ends on how to say the cell, and no holder is handed a start.
#[tokio::test]
async fn an_agents_sprout_that_names_no_asker_and_no_cell_starts_nothing_and_says_the_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = agents_skiff(dir.path());
    let answered = answered(&skiff, asking(dir.path(), &json!({}))).await;
    let Answer::Err(why) = answered else {
        panic!("wanted it refused in the node's own words: {answered:?}");
    };
    assert_eq!(
        why, NO_CELL,
        "the refusal says what is missing and ends on how to say the cell"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder was handed a start"
    );
}
