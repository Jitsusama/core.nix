//! A session that ran in a tree its machine cut, begun again in that tree
//! after a boot: its line keeps the tree's name and zone, and the start
//! that brings it back goes within the cut by that name, so pi resumes it
//! where its log lies. A line whose tree can't be believed, or whose
//! machine cuts none now, begins it nowhere, and one marked as begun with
//! no tree begins as it always did. The lines are laid as JSON, as a node
//! of any build keeps them, and the holder is a stand-in that says what it
//! was given.

use super::begins_again::{asked, begun, booted, left_by_a_boot, line, looks_and_begins_none};
use super::*;

// And of a tree taken down once nothing there begins in it again.
mod felled;

/// A name a start here gives a tree it has cut, and a zone.
const NAME: &str = "sprout-1796900000000-0a1b2c3d";
const ZONE: &str = "areas/rows";

/// Skiff's node over `dir` after a boot, as an agents' machine: its
/// sessions run apart, as the account its fences' launcher runs them as, so
/// each fenced start goes within that launcher, where alone a tree is cut.
fn booted_apart(dir: &Path) -> Shared<Memory> {
    let mut skiff = booted(dir);
    skiff.starts_apart = true;
    skiff.launches_as = Some(rustix::process::geteuid().as_raw());
    let theirs = dir.join("worker");
    fs::create_dir_all(&theirs).expect("the worker's home");
    skiff.launches_home = Some(theirs);
    skiff
}

/// Has `skiff` declare that it cuts a start's tree by a program at
/// `dir`'s `cut`, which is answered.
fn cuts_trees(skiff: &Shared<Memory>, dir: &Path) -> PathBuf {
    let cut = dir.join("cut");
    let mut said = crate::declared::read(&skiff.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees::cut_by(cut.clone()));
    fs::write(&skiff.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    cut
}

/// The launcher's words the holder was `given` to run each start
/// within, or none where it was given none.
fn within(given: &[String]) -> Vec<String> {
    if given.iter().any(|word| word == "--within") {
        serde_json::from_str(given_after(given, "--within")).expect("a launcher's words")
    } else {
        Vec::new()
    }
}

// On an agents' machine every session runs in a tree cut for its zone,
// entered by the words its start goes within, and its hold's folder is the
// worker's home. Until this the tree's name was kept nowhere, so a
// boot's return began pi's resume at home, where pi finds the log
// under another folder and asks, of a terminal nobody is at, whether
// to fork it. The line keeps the name and the zone, the start goes
// within the cut by that name, in the fence it ran in, and the node
// keeps the tree of the new hold with its lines, so its line keeps
// it too, and lays nothing in the holds folder.
#[tokio::test]
async fn a_session_that_ran_in_a_cut_tree_is_begun_again_within_the_cut_by_its_kept_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let cut = cuts_trees(&skiff, dir.path());
    let rows = json!({"ran": "fence", "tree": {"name": NAME, "zone": ZONE}});
    left_by_a_boot(&skiff, dir.path(), "t1", ("s-rows", "ROWS01"), &rows);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    let within = within(&given[0]);
    let at = within
        .iter()
        .position(|word| *word == cut.display().to_string())
        .unwrap_or_else(|| panic!("its start cuts its tree first: {:?}", given[0]));
    assert!(
        within[..at]
            .iter()
            .any(|word| word.contains("FENCED=fence")),
        "within the launcher of the fence it ran in: {within:?}"
    );
    assert_eq!(
        (within[at + 1].as_str(), within[at + 2].as_str()),
        (NAME, ZONE),
        "by the name and the zone its line keeps, never a fresh one: {within:?}"
    );
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-rows",
        "and what runs in the tree is pi's resume of it: {:?}",
        given[0]
    );
    let tree = format!("{}.tree", given_after(&given[0], "--id"));
    let kept = dir.path().join("comes-back").join(&tree);
    let said = fs::read_to_string(&kept).expect("the node keeps the tree with its lines");
    assert!(
        !dir.path().join("held").join(&tree).exists(),
        "and none in the holds folder"
    );
    assert_eq!(
        serde_json::from_str::<Value>(&said).expect("it is JSON"),
        json!({"name": NAME, "zone": ZONE}),
        "so the line of the hold it begins keeps the tree too"
    );
}

/// A repository as a start carries one, which a tree is cut of.
const REPOSITORY: &str = "github.com:owner/skiff";

/// Has `skiff` declare, beside its cut, that it cuts a tree of a
/// repository by a program at `dir`'s `cut-of`, which is answered.
fn cuts_repositories(skiff: &Shared<Memory>, dir: &Path) -> PathBuf {
    let program = dir.join("cut-of");
    let kept = fs::read(&skiff.declared).expect("what it declares");
    let mut said: Value = serde_json::from_slice(&kept).expect("JSON");
    said["trees"]["repository"] = json!(program);
    fs::write(&skiff.declared, said.to_string()).expect("written");
    program
}

// A session that ran in a tree cut of a repository is begun again in
// that tree as one in a zone's is: its line keeps the name and the
// repository, under a key of its own beside a zone that is the
// empty path, and the start goes within the cut by that name and
// the program the machine declares for a repository, never the one
// that cuts a zone's.
#[tokio::test]
async fn a_session_that_ran_in_a_tree_cut_of_a_repository_is_begun_again_in_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let cut = cuts_trees(&skiff, dir.path());
    let program = cuts_repositories(&skiff, dir.path());
    let as_cut = json!({"name": NAME, "zone": "", "repository": REPOSITORY});
    let rows = json!({"ran": "fence", "tree": as_cut.clone()});
    left_by_a_boot(&skiff, dir.path(), "t1", ("s-rows", "ROWS01"), &rows);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    let within = within(&given[0]);
    let at = within
        .iter()
        .position(|word| *word == program.display().to_string())
        .unwrap_or_else(|| panic!("its start cuts its tree first: {:?}", given[0]));
    assert_eq!(
        (within[at + 1].as_str(), within[at + 2].as_str()),
        (NAME, REPOSITORY),
        "by the name and the repository its line keeps: {within:?}"
    );
    assert!(
        !within.contains(&cut.display().to_string()),
        "and not by the program that cuts a zone's: {within:?}"
    );
    let tree = format!("{}.tree", given_after(&given[0], "--id"));
    let kept = dir.path().join("comes-back").join(&tree);
    let said = fs::read_to_string(&kept).expect("the node keeps the tree with its lines");
    assert_eq!(
        serde_json::from_str::<Value>(&said).expect("it is JSON"),
        as_cut,
        "so the line of the hold it begins keeps the tree too, as its own said it"
    );
}

// What a tree is cut of is given to a program too, so a line is
// believed of it only as a node here says it: a repository said as
// a zone, a zone said as a repository, a repository in any
// spelling but the one a start carries, or one said beside a zone
// that isn't empty, which is never read as the two joined, begins
// its session nowhere.
#[tokio::test]
async fn a_line_whose_tree_is_cut_of_what_no_node_here_says_so_begins_its_session_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    cuts_trees(&skiff, dir.path());
    cuts_repositories(&skiff, dir.path());
    for (id, of) in [
        ("v1", json!({"zone": REPOSITORY})),
        ("v2", json!({"zone": "", "repository": ZONE})),
        (
            "v3",
            json!({"zone": "", "repository": "github:Owner/Skiff"}),
        ),
        (
            "v4",
            json!({"zone": "", "repository": "-x.example:owner/skiff"}),
        ),
        ("v5", json!({"zone": ZONE, "repository": REPOSITORY})),
    ] {
        let mut tree = of;
        tree["name"] = json!(NAME);
        let forged = json!({"ran": "fence", "tree": tree});
        let session = (&*format!("s-{id}"), "FORG01");
        left_by_a_boot(&skiff, dir.path(), id, session, &forged);
    }

    skiff.settle_carries();
    for id in ["v1", "v2", "v3", "v4", "v5"] {
        let again = asked(dir.path(), id).await;
        let why = again["why"]
            .as_str()
            .unwrap_or_else(|| panic!("{id} begins: {again}"));
        assert!(
            why.contains("a tree whose name, or what it was cut of, no node here gives one"),
            "{id} is refused for the tree its line names: {why}"
        );
    }
    assert!(
        !dir.path().join("given").exists(),
        "and none of them was begun"
    );
}

// A kept name is given to a program as the session's account, so a
// line is believed of its tree only where a node here could have
// written it: a name not of a sprout's shape, or a zone that is
// none, begins its session in no tree, and nowhere in its place,
// since anywhere else pi would ask whether to fork it.
#[tokio::test]
async fn a_line_whose_tree_no_node_here_names_begins_its_session_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    cuts_trees(&skiff, dir.path());
    for (id, name, zone) in [
        ("u1", "../w-another", ZONE),
        ("u2", "sprout-17969x-0a1b2c3d", ZONE),
        ("u3", NAME, "../outside"),
    ] {
        let forged = json!({"ran": "fence", "tree": {"name": name, "zone": zone}});
        left_by_a_boot(
            &skiff,
            dir.path(),
            id,
            (&format!("s-{id}"), "FORG01"),
            &forged,
        );
    }

    skiff.settle_carries();
    for id in ["u1", "u2", "u3"] {
        let again = asked(dir.path(), id).await;
        let why = again["why"]
            .as_str()
            .unwrap_or_else(|| panic!("{id} begins: {again}"));
        assert!(
            why.contains("a tree whose name, or what it was cut of, no node here gives one"),
            "{id} is refused for the tree its line names: {why}"
        );
    }
    assert!(!dir.path().join("given").exists(), "so nothing is started");
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and none is asked again in this boot"
    );
}

// Nor is a line another account could have written: it could name
// another session's tree, and the session would begin in that.
#[tokio::test]
async fn a_line_another_account_could_write_begins_its_session_in_no_tree_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    cuts_trees(&skiff, dir.path());
    let rows = json!({"tree": {"name": NAME, "zone": ZONE}});
    left_by_a_boot(&skiff, dir.path(), "v1", ("s-rows", "ROWS01"), &rows);
    let folder = dir.path().join("comes-back");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o777)).expect("it is opened");

    skiff.settle_carries();
    let again = asked(dir.path(), "v1").await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert!(
        why.contains("a tree") && why.contains("another account than this node's"),
        "a line open to another account is believed of no tree: {why}"
    );
    assert!(!dir.path().join("given").exists(), "so nothing is started");
}

// A session whose first cut failed began where its launcher stood
// and keeps its log there: its hold was marked so, and its line
// keeps the mark. It is begun as it always was, in its hold's
// folder, within no cut, whatever tree its line names.
#[tokio::test]
async fn a_line_marked_as_begun_with_no_tree_is_begun_in_its_folder_within_no_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let cut = cuts_trees(&skiff, dir.path());
    let stood = json!({"ran": "fence", "treeless": true,
                       "tree": {"name": NAME, "zone": ZONE}});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-stood", "STOOD1"), &stood);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    let within = within(&given[0]);
    assert!(
        !within.contains(&cut.display().to_string()) && !within.iter().any(|word| word == NAME),
        "no tree is cut for it: {within:?}"
    );
    assert!(
        given[0].contains(&dir.path().join("harbour").display().to_string()),
        "it is begun in its hold's folder: {:?}",
        given[0]
    );
    assert_eq!(given_after(&given[0], "--session"), "s-stood");
}

// A carry's arrival on an agents' machine is cut no tree by this node: its
// hold's folder is the worker's home and its session stands in a
// tree its harness cut, so its line keeps none: a hold in the
// worker's home whose session says a folder under another root.
// Begun at home, pi finds its log under another
// folder and asks, of a terminal nobody is at, whether to fork it.
// Where sessions run as an account of their own the folder a start
// names is only where that account's program begins, so such a
// line is begun in the folder its session said.
#[tokio::test]
async fn a_line_that_keeps_no_tree_is_begun_where_its_session_stood_on_a_machine_apart() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let stood = dir.path().join("trees").join("w-sprout-1").join("src");
    fs::create_dir_all(&stood).expect("the tree it stood in");
    let arrived = json!({"ran": "fence", "cwd": stood});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-arrived", "ARRIV1"), &arrived);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert!(
        given[0].contains(&stood.display().to_string())
            && !given[0].contains(&dir.path().join("harbour").display().to_string()),
        "it is begun where it stood, not in its hold's folder: {:?}",
        given[0]
    );
    assert_eq!(given_after(&given[0], "--session"), "s-arrived");
}

// And where that folder lies in a tree closed to this node's own
// account, it is begun nowhere in its place: it waits as closed,
// and is begun there at the ask after the tree is opened.
#[tokio::test]
async fn a_line_that_keeps_no_tree_waits_where_its_sessions_folder_is_closed_to_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let top = dir.path().join("trees").join("w-sprout-2");
    let stood = top.join("src");
    fs::create_dir_all(&stood).expect("the tree it stood in");
    let arrived = json!({"ran": "fence", "cwd": stood});
    left_by_a_boot(&skiff, dir.path(), "a2", ("s-closed", "CLOSD1"), &arrived);

    fs::set_permissions(&top, fs::Permissions::from_mode(0o000)).expect("it is closed");
    skiff.settle_carries();
    let again = asked(dir.path(), "a2").await;
    fs::set_permissions(&top, fs::Permissions::from_mode(0o700)).expect("it is opened");
    // The system's account enters every folder, so nothing is closed
    // to a node that runs as it.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let why = again["why"].as_str().expect("why nothing began is kept");
    let closed = format!(
        "skiff{}{}, since its node holds it as account ",
        enters::CANT_BEGIN_IN,
        stood.display()
    );
    assert!(why.starts_with(&closed), "it is closed to the node: {why}");
    assert_eq!(again["waits"], json!(1), "it waits to be asked: {why}");
    let started = dir.path().join("given").exists();
    assert!(!started, "and nothing is started at home");
    asked_ago(dir.path(), "a2", 2);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert!(
        given[0].contains(&stood.display().to_string()),
        "the look after its wait begins it where it stood: {:?}",
        given[0]
    );
}

// Where the machine cuts no tree now, as one whose declaration
// can't be read yet, the start is refused and asked again as any
// refusal that may pass is: begun where it stood, pi would ask
// whether to fork the session.
#[tokio::test]
async fn a_session_that_ran_in_a_tree_begins_nowhere_while_its_machine_cuts_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    let rows = json!({"ran": "fence", "tree": {"name": NAME, "zone": ZONE}});
    left_by_a_boot(&skiff, dir.path(), "x1", ("s-rows", "ROWS01"), &rows);

    skiff.settle_carries();
    let again = asked(dir.path(), "x1").await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert!(
        why.contains("skiff cuts no tree for a start now") && why.contains(NAME),
        "it is refused for want of a cut: {why}"
    );
    assert!(
        again["waits"].as_u64().is_some_and(|waits| waits >= 1),
        "and is asked again, as a refusal that may pass is: {again}"
    );
    assert!(!dir.path().join("given").exists(), "so nothing is started");
}

// A start is answered as started the moment its holder holds, and
// where the tree can't be cut the words it goes within run nothing:
// the line then reads as begun and is asked no more that boot, with
// no session there. The node can't see the cut fail, so a look says
// it of a line begun in a tree whose session isn't here ten minutes
// on, once.
#[tokio::test]
async fn a_session_begun_again_in_a_tree_and_not_here_ten_minutes_on_is_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fs::create_dir_all(dir.path().join("held")).expect("the held folder");
    let before = crate::lines::said().len();
    let boot = store::folders::boot_id().expect("this boot's id");
    let now = jiff::Timestamp::now();
    let begun_at = |minutes: i64| (now - jiff::SignedDuration::from_mins(minutes)).to_string();
    let (long, lately) = (begun_at(11), begun_at(2));
    for (id, session, at) in [("y1", "s-long", &long), ("y2", "s-lately", &lately)] {
        let line = json!({"ran": "fence", "tree": {"name": NAME, "zone": ZONE},
                          "again": {"boot": boot, "at": at, "waits": 0}});
        left_by_a_boot(&skiff, dir.path(), id, (session, "ROWS01"), &line);
    }
    let plain = json!({"ran": "fence", "again": {"boot": boot, "at": long, "waits": 0}});
    left_by_a_boot(&skiff, dir.path(), "y3", ("s-plain", "ROWS02"), &plain);

    skiff.keep_holds(&[], now);
    skiff.keep_holds(&[], now);
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "s-long, begun again at {long} in the tree {NAME} cut for {ZONE}, isn't here ten \
         minutes on, and no presence of it here says whether it ran since: its command \
         runs only once that tree is entered, so where it couldn't be cut nothing ran. It \
         isn't asked again before this machine next boots"
    );
    assert_eq!(said.matches(&told).count(), 1, "said once: {said}");
    assert!(
        !said.contains("s-lately, begun again") && !said.contains("s-plain, begun again"),
        "not of one begun since, nor of one in no tree: {said}"
    );
}

// The node keeps a start's tree with its lines before the holder
// starts. Where that can't be written the start goes on, since a
// start the person asked is not refused for a word about a later
// boot; the log says its line will keep no tree, and nothing is
// laid in the holds folder in its place.
#[tokio::test]
async fn a_tree_that_cant_be_kept_starts_its_hold_all_the_same_and_the_log_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _) = skiff_apart(dir.path(), false);
    declares_agent_fence(&skiff.declared, |_| {});
    cuts_trees(&skiff, dir.path());
    // A folder it was told of that others may enter is none it
    // writes a line or a tree in.
    let open = dir.path().join("open");
    fs::create_dir(&open).expect("a folder");
    fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).expect("it is opened");
    skiff.holds_kept = Some(open.clone());
    let before = crate::lines::said().len();
    let asked = Start {
        zone: Some(PathBuf::from(ZONE)),
        ..unfenced_pi(vec![Need::Machine("skiff".to_owned())], None)
    };
    let started = match skiff.relayed("tern", asked).await {
        Ok(Response::Started(started)) => started,
        other => panic!("the start goes on: {other:?}"),
    };
    assert!(
        started.launched && started.tree.is_none(),
        "answered as one a launcher began, in no tree, as its line keeps none: {started:?}"
    );
    let given = fs::read_to_string(dir.path().join("given")).expect("the holder was given it");
    let given: Vec<String> = given.lines().map(str::to_owned).collect();
    let id = given_after(&given, "--id");
    let logged = crate::lines::said()[before..].join("\n");
    let words = format!(
        "that the hold {id} is cut couldn't be kept with the lines of this node's holds, so \
         its line keeps none and a boot's return of its session begins where its launcher stood"
    );
    assert!(logged.contains(&words), "the log says so: {logged}");
    let held = dir.path().join("held").join(format!("{id}.tree"));
    let kept = fs::read_dir(&open).expect("it lists").count();
    assert!(
        !held.exists() && kept == 0,
        "and no tree is laid anywhere in its place"
    );
}

/// Has the line `dir` keeps of the hold `id` say its session was
/// last asked `minutes` before now.
fn asked_ago(dir: &Path, id: &str, minutes: i64) {
    let mut kept = line(dir, id).expect("its line");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    kept["again"]["at"] = json!(at.to_string());
    let file = dir.join("comes-back").join(format!("{id}.json"));
    fs::write(file, kept.to_string()).expect("its line, aged");
}

/// Has skiff's store hold `session` as one that runs here no more,
/// its presence last written `minutes` before now and saying `more`
/// besides.
fn written_ago(skiff: &Shared<Memory>, session: &str, minutes: i64, more: &Value) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let mut said = json!({"session": session, "addresses": ["ROWS01"], "groups": [],
                          "busy": false, "at": at.to_string()});
    for (key, value) in more.as_object().into_iter().flatten() {
        said[key] = value.clone();
    }
    skiff.store.start_here(session, said, false);
    skiff.read_sessions();
}

/// One look of skiff's node at its holds and the lines kept of them.
fn looks_at_holds(skiff: &Shared<Memory>) {
    let sessions = skiff.lock().state.sessions();
    skiff.keep_holds(&sessions, jiff::Timestamp::now());
}

// A start is answered as started once its holder holds, and words
// that can cut no tree run no command and end their hold: the line
// read as begun, and nothing asked it again that boot. The session's
// presence tells the two apart. One the boot left, written before
// the begin and not since, says its command never ran: once no hold
// here resumes it, the line is marked as waiting with why, and the
// look that finds its wait over asks it again. While a hold here
// still resumes it, its cut may yet run, so it is left as begun.
#[tokio::test]
async fn a_session_whose_tree_wasnt_entered_is_asked_again_once_no_hold_here_resumes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    cuts_trees(&skiff, dir.path());
    let rows = json!({"ran": "fence", "tree": {"name": NAME, "zone": ZONE}});
    left_by_a_boot(&skiff, dir.path(), "t1", ("s-rows", "ROWS01"), &rows);
    written_ago(&skiff, "s-rows", 30, &json!({}));
    let before = crate::lines::said().len();

    skiff.settle_carries();
    let (first, let_go) = begun(dir.path(), 1).await;
    assert!(
        asked(dir.path(), "t1").await["why"].is_null(),
        "it reads as begun"
    );
    // Its words could cut no tree, so they ran no command and ended
    // their hold.
    drop(let_go);
    let held = dir.path().join("held");
    for ending in ["json", "sock"] {
        let file = format!("{}.{ending}", given_after(&first[0], "--id"));
        fs::remove_file(held.join(file)).expect("its hold is over");
    }
    asked_ago(dir.path(), "t1", 11);
    let resumes = json!({"id": "r9", "command": ["pi", "--session", "s-rows"],
                         "folder": dir.path().join("harbour"),
                         "holder": std::process::id(), "pid": 4242,
                         "since": jiff::Timestamp::now().to_string()});
    fs::write(held.join("r9.json"), resumes.to_string()).expect("its record");
    fs::write(held.join("r9.sock"), "").expect("its socket");
    looks_at_holds(&skiff);
    let waits = line(dir.path(), "t1").expect("its line");
    assert!(
        waits["again"]["why"].is_null() && waits["uncut"].is_null(),
        "left as begun while a hold here resumes it: {waits}"
    );

    fs::remove_file(held.join("r9.json")).expect("the hold is over");
    fs::remove_file(held.join("r9.sock")).expect("the hold is over");
    looks_at_holds(&skiff);
    looks_at_holds(&skiff);
    let marked = line(dir.path(), "t1").expect("its line");
    let why = marked["again"]["why"].as_str().unwrap_or_default();
    assert!(
        why.contains(NAME) && why.contains("so its command never ran"),
        "marked with why once no hold resumes it: {marked}"
    );
    assert_eq!(
        (marked["again"]["waits"].as_u64(), marked["uncut"].as_u64()),
        (Some(1), Some(1)),
        "as waiting, its first time: {marked}"
    );
    let rows = skiff.holds_kept_told().expect("it tells what it keeps");
    let row = rows.iter().find(|one| one.session == "s-rows");
    let row = row.expect("it tells the line");
    assert_eq!(
        (
            row.state.as_str(),
            row.again.as_ref().map(|again| &again["why"])
        ),
        ("waits", Some(&json!(why))),
        "and told as waiting, with why"
    );
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "s-rows, which the boot before this one ended in the hold t1, isn't begun again \
         yet, and is asked again while this boot lasts: {why}"
    );
    assert_eq!(said.matches(&told).count(), 1, "said once: {said}");

    // Its wait over, the next look asks its start again. Here that
    // is seconds after the first, which the book of starts still
    // holds as coming back; on a machine eleven minutes lie between.
    asked_ago(dir.path(), "t1", 2);
    skiff.settle_carries();
    let again = tokio::time::timeout(PATIENCE, async {
        loop {
            let again = line(dir.path(), "t1").expect("its line")["again"].clone();
            if again["waits"] == 2 {
                break again;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("it is asked again");
    let why = again["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("s-rows is coming back already"),
        "by a start of it the node asked itself: {again}"
    );
}

// A session that came back, ran and was ended, by its person or by
// itself, isn't here ten minutes on either, and no hold resumes it.
// Its presence says it ran: its harness writes one as its last
// word, after the begin. A look marks nothing of it and says
// nothing, so nothing begins a session its person ended; until this
// the log said of it that nothing ran.
#[tokio::test]
async fn a_session_that_ran_since_it_was_begun_again_is_neither_marked_nor_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fs::create_dir_all(dir.path().join("held")).expect("the held folder");
    let before = crate::lines::said().len();
    let boot = store::folders::boot_id().expect("this boot's id");
    let long = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(11)).to_string();
    let line_of = json!({"ran": "fence", "tree": {"name": NAME, "zone": ZONE},
                         "again": {"boot": boot, "at": long, "waits": 0}});
    left_by_a_boot(&skiff, dir.path(), "z1", ("s-quit", "ROWS01"), &line_of);
    let at = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(3)).to_string();
    written_ago(&skiff, "s-quit", 3, &json!({"state": "ended", "ended": at}));

    looks_at_holds(&skiff);
    looks_at_holds(&skiff);
    let kept = line(dir.path(), "z1").expect("its line");
    assert!(
        kept["again"]["why"].is_null() && kept["again"]["waits"] == 0 && kept["uncut"].is_null(),
        "its line stays as begun: {kept}"
    );
    let said = crate::lines::said()[before..].join("\n");
    assert!(
        !said.contains("s-quit"),
        "and nothing is said of it: {said}"
    );
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "so nothing begins it again"
    );
}

/// The person's start of pi on skiff, carrying a zone.
fn carrying_a_zone() -> Start {
    Start {
        zone: Some(PathBuf::from(ZONE)),
        ..unfenced_pi(vec![Need::Machine("skiff".to_owned())], None)
    }
}

// A start a launcher began as another account was answered the
// folder that launcher was asked to begin it in and nothing more,
// so a sprout's line named a folder its session never stood in. The
// answer says that a launcher began it, and the tree the lines of
// this node's holds keep of it, by the name its cut was given.
#[tokio::test]
async fn a_start_whose_tree_is_cut_answers_the_tree_its_line_keeps_and_who_began_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, theirs) = skiff_apart(dir.path(), false);
    declares_agent_fence(&skiff.declared, |_| {});
    let cut = cuts_trees(&skiff, dir.path());
    skiff.holds_kept = Some(dir.path().join("comes-back"));

    let started = match skiff.relayed("tern", carrying_a_zone()).await {
        Ok(Response::Started(started)) => started,
        other => panic!("a start carrying a zone starts: {other:?}"),
    };

    let kept = format!("{}.tree", started.held);
    let kept = fs::read_to_string(dir.path().join("comes-back").join(kept))
        .expect("the node keeps the tree with its lines");
    let said = serde_json::to_value(&started.tree).expect("JSON");
    assert_eq!(
        said,
        serde_json::from_str::<Value>(&kept).expect("it is JSON"),
        "the tree its line keeps, by name and zone"
    );
    let given = fs::read_to_string(dir.path().join("given")).expect("the holder was given it");
    let given: Vec<String> = given.lines().map(str::to_owned).collect();
    let within = within(&given);
    let at = within
        .iter()
        .position(|word| *word == cut.display().to_string())
        .unwrap_or_else(|| panic!("its start cuts its tree: {given:?}"));
    assert_eq!(
        (&said["name"], &said["zone"]),
        (&json!(within[at + 1]), &json!(ZONE)),
        "which is the one its cut was given: {within:?}"
    );
    assert!(
        started.launched,
        "and that a launcher began it as another account: {started:?}"
    );
    assert_eq!(
        started.folder, theirs,
        "in the folder that launcher was asked to begin it in"
    );
}

// Where sessions run as the node's own account the node reads the
// folder a start begins in, so its answer says no launcher began it
// as another; one that goes within a launcher there has its tree
// cut all the same and says it, and one within none says neither
// word, as a node from before them.
#[tokio::test]
async fn a_start_the_nodes_own_account_runs_says_its_tree_and_no_launcher() {
    for (fence, cut) in [(Some(crate::declared::Kind::Fence), true), (None, false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _) = skiff_apart(dir.path(), true);
        declares_agent_fence(&skiff.declared, |_| {});
        cuts_trees(&skiff, dir.path());
        skiff.holds_kept = Some(dir.path().join("comes-back"));
        skiff.starts_apart = false;
        skiff.launches_as = None;
        skiff.launches_home = None;

        let placed = (skiff.machine.clone(), carrying_a_zone(), (fence, PATIENCE));
        let started = match skiff.start_on(placed.0, placed.1, placed.2).await {
            Ok(Response::Started(started)) => started,
            other => panic!("one placed here in {fence:?} starts: {other:?}"),
        };

        assert!(
            !started.launched,
            "no launcher began one in {fence:?} as another account: {started:?}"
        );
        assert_eq!(
            started.tree.as_ref().map(|tree| tree.zone.as_path()),
            cut.then_some(Path::new(ZONE)),
            "and one in {fence:?} says the tree cut for it, where one is: {started:?}"
        );
    }
}

// A cut that fails leaves the person's start to begin where its
// launcher stood, and its hold is marked as begun with no tree. A
// sprout is answered once its session is present, which is after
// its cut ran: where the hold is marked it says no tree, since its
// session stands in none, and the launcher's word stands.
#[tokio::test]
async fn a_sprout_whose_hold_began_with_no_tree_answers_none_once_its_session_is_present() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), "5e55");
    let_go.0.extend([holder, program]);
    present_running(&skiff, ("s-rows", "ROWS01"), program);
    let came = || Started {
        folder: dir.path().to_owned(),
        launched: true,
        tree: Some(crate::wire::CutTree::of_zone(
            NAME.to_owned(),
            PathBuf::from(ZONE),
        )),
        ..Started::held_on(skiff.machine.clone(), "5e55".to_owned(), Vec::new())
    };
    let proved = |came: Started| async {
        match tokio::time::timeout(PATIENCE, skiff.proved(came, PATIENCE)).await {
            Ok(Ok(Response::Started(started))) => started,
            other => panic!("a session of it is present: {other:?}"),
        }
    };

    let entered = proved(came()).await;
    assert_eq!(entered.tree, came().tree, "a hold not marked says its tree");

    let mark = hold::stood::stood(&skiff.held, "5e55");
    hold::stood::mark(&mark).expect("its hold is marked as begun with no tree");
    let stood = proved(came()).await;
    assert!(
        stood.tree.is_none() && stood.launched,
        "one marked says no tree, and that a launcher began it: {stood:?}"
    );
}
