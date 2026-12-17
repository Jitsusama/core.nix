//! A run at a commit: a machine lays a commit of a repository it
//! declares in a scratch of the run's own and runs the command
//! there, strictly fenced whoever asked it.
//!
//! The person's words: "we need to support running
//! commands across machines connected to the mycelium." A run found
//! on the far machine only what that machine already held, so a
//! check of a change ran there only once somebody had carried the
//! change over by another road. Each case asks a run as the wire
//! says one, so it reads on a node from before the word too, which
//! refuses it as naming no command.

use super::super::acted::stored;
use super::super::makers::BESIDE;
use super::super::runs_beside::{QUEST as BESIDE_QUEST, a_machine_sharing, handed_on};
use super::asked_on::{crossed_to_wren, keeps_wren_paid_for};
use super::*;

/// A commit's id, whole.
pub(super) const ID: &str = "0123456789abcdef0123456789abcdef01234567";

/// `run` as the wire says one at the commit `id` of `repository`:
/// its command beside the commit, none of its own, and no folder.
pub(super) fn at_commit(run: &Run, repository: &str, id: &str) -> Run {
    serde_json::from_value(said_at_commit(run, repository, id)).expect("it reads back")
}

/// The same as JSON, for a case that says more beside it.
fn said_at_commit(run: &Run, repository: &str, id: &str) -> Value {
    let mut said = serde_json::to_value(run).expect("a run writes");
    let command = said["command"].take();
    said["commit"] = json!({"repository": repository, "id": id, "command": command});
    said["command"] = json!([]);
    (said.as_object_mut().expect("a run")).remove("folder");
    said
}

/// A run of `script` asked on skiff by the person, for `machine`.
pub(super) fn persons(machine: &str, script: &str) -> Run {
    Run {
        by: Some(By::Person),
        ..run_of(machine, script)
    }
}

/// Has skiff declare `repositories` beside what it declares.
pub(super) fn declares(link: &Shared<Memory>, repositories: &Value) {
    let said = fs::read(&link.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["repositories"] = repositories.clone();
    fs::write(&link.declared, said.to_string()).expect("its declaration is written");
}

/// The words that lay a commit by running `script` kept under `dir`,
/// which is handed the id and then the folder: a shell by its whole
/// path, since they are run with no path to find one on.
pub(super) fn lays(dir: &Path, script: &str) -> Value {
    let file = dir.join("lays");
    fs::write(&file, script).expect("the script is written");
    json!(["/bin/sh", file])
}

/// Has skiff declare the repository `nest`, laid by making the
/// folder and keeping the id asked in a file `laid` there.
fn declares_nest(link: &Shared<Memory>, dir: &Path) {
    let script = format!("{} \"$2\" && echo \"$1\" > \"$2/laid\"", stored("mkdir"));
    declares(link, &json!({"nest": {"lays": lays(dir, &script)}}));
}

/// The scratches skiff keeps under `dir` for runs at a commit, by
/// name, as they sort.
pub(super) fn kept(dir: &Path) -> Vec<String> {
    let Ok(held) = fs::read_dir(dir.join("scratch")) else {
        return Vec::new();
    };
    let mut kept: Vec<String> = held
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("commit."))
        .collect();
    kept.sort();
    kept
}

/// What a run said on its two outputs and how it ended.
pub(super) async fn heard_both(mut said: mpsc::Receiver<Ran>) -> (String, String, Ran) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    loop {
        let ran = tokio::time::timeout(PATIENCE, said.recv()).await;
        match ran.expect("the run ends in time") {
            Some(Ran::Out(piece)) => out.extend(run::bytes(&piece).expect("base64")),
            Some(Ran::Err(piece)) => err.extend(run::bytes(&piece).expect("base64")),
            Some(ended) => {
                let words = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
                return (words(out), words(err), ended);
            }
            None => panic!("the run says how it ended"),
        }
    }
}

// KP0L6A's term: one case that the run is strictly fenced though its
// asker is not. The person's own run here would run in no fence; at
// a commit it runs as a strictly fenced agent's, in the folder the
// machine laid, told the scratch around it as its temporary folder.
#[tokio::test]
async fn a_run_at_a_commit_runs_strictly_fenced_in_the_folder_laid_whoever_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_nest(&link, dir.path());
    let script = format!("{SAYS_WHERE}; read -r laid < laid; echo \"$laid\"");
    let each = [persons("skiff", &script), asked_from("gull", &script)];
    for (nth, asked) in each.into_iter().enumerate() {
        let asked = at_commit(&asked, "nest", ID);
        let (on, said) = link.run(asked).await.expect("it is taken");
        assert_eq!(on, "skiff", "it runs on the machine it named");
        let kept = kept(dir.path());
        assert_eq!(kept.len(), nth + 1, "a scratch of its own each: {kept:?}");
        let scratch = dir.path().join("scratch").join(&kept[nth]).join("tmp");
        let laid = fs::canonicalize(scratch.join("nest")).expect("the commit was laid");
        let (out, _, ended) = heard_both(said).await;
        assert_eq!(
            out,
            format!("strict\n{}\n{}\n{ID}\n", laid.display(), scratch.display()),
            "strictly fenced, begun in the folder laid, which holds the commit asked, and \
             told the scratch around it as its temporary folder"
        );
        assert_eq!(ended, Ran::Exited(0), "and it says how it ended");
    }
    let strict = By::Agent(crate::declared::Kind::Strict);
    let kept = begun(&link);
    assert_eq!(kept.len(), 2, "one line of the record a run: {kept:?}");
    for line in &kept {
        assert_eq!(
            (&line["by"], &line["commit"]),
            (&json!(strict), &json!({"repository": "nest", "id": ID})),
            "kept as a strictly fenced agent's, with the commit it ran at: {line}"
        );
    }
}

// KP0L6A's term: the refusal names the repositories the machine
// declares only up to 240 characters, then how many more.
#[tokio::test]
async fn a_repository_a_machine_doesnt_declare_is_refused_naming_those_it_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let asked = || at_commit(&persons("skiff", "true"), "roost", ID);
    let none = refused(&link, asked()).await;
    assert!(
        none.starts_with("skiff declares no repositories, so none named roost"),
        "a machine that declares none says so, itself first: {none}"
    );
    let row = json!({"lays": lays(dir.path(), "exit 0")});
    declares(&link, &json!({"nest": row.clone(), "perch": row.clone()}));
    let two = refused(&link, asked()).await;
    assert!(
        two.starts_with("skiff declares no repository named roost; it declares: nest, perch;"),
        "it names those it declares, as they sort: {two}"
    );
    assert!(
        two.ends_with("`mycelium run --need machine=skiff --commit NAME@ID -- COMMAND`"),
        "and ends on the ask that works: {two}"
    );
    let many: serde_json::Map<String, Value> = (0..40)
        .map(|nth| (format!("repository-{nth:02}"), row.clone()))
        .collect();
    declares(&link, &Value::Object(many));
    let many = refused(&link, asked()).await;
    assert!(
        many.contains("repository-15, and 24 more;") && !many.contains("repository-16"),
        "names past 240 characters are counted, not said: {many}"
    );
    assert!(kept(dir.path()).is_empty(), "and nothing was laid");
}

#[tokio::test]
async fn a_commit_its_machine_cant_lay_is_refused_with_its_last_words_and_nothing_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let script = "echo 'fatal: no such commit' >&2; exit 3";
    declares(&link, &json!({"nest": {"lays": lays(dir.path(), script)}}));
    let ran = dir.path().join("ran");
    let touches = format!(": > {}", ran.display());
    let why = refused(&link, at_commit(&persons("skiff", &touches), "nest", ID)).await;
    assert!(
        why.starts_with("skiff couldn't lay commit") && why.contains(ID),
        "the machine first, and the commit it couldn't lay: {why}"
    );
    assert!(
        why.contains("ended 3") && why.contains("fatal: no such commit"),
        "how what it declares to lay one ended, and its last words: {why}"
    );
    assert!(!ran.exists(), "the command never ran");
    assert!(
        kept(dir.path()).is_empty(),
        "and the scratch made for it is let go"
    );
    // A row whose words name no program by its whole path lays nothing.
    declares(&link, &json!({"nest": {"lays": ["git", "fetch"]}}));
    let unread = refused(&link, at_commit(&persons("skiff", "true"), "nest", ID)).await;
    assert!(
        unread.starts_with("skiff declares a repository named nest that its node doesn't read"),
        "a row no node reads is said as that, never as undeclared: {unread}"
    );
}

// A run at a commit says nothing else that names what runs or where:
// which was meant is not the node's to choose, so nothing is laid.
#[tokio::test]
async fn a_run_at_a_commit_saying_more_than_its_commit_is_refused_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_nest(&link, dir.path());
    let plain = said_at_commit(&persons("skiff", "true"), "nest", ID);
    let with = |key: &str, value: Value| {
        let mut said = plain.clone();
        said[key] = value;
        serde_json::from_value::<Run>(said).expect("it reads as a run")
    };
    for (asked, says) in [
        (
            with("command", json!(["true"])),
            "names a command of its own",
        ),
        (with("folder", json!("/var/empty")), "names a folder"),
        (with("act", json!({"name": "says-so"})), "says it is an act"),
    ] {
        let why = refused(&link, asked).await;
        assert!(why.contains(says), "one that {says} is refused so: {why}");
        assert!(
            why.ends_with(
                "`mycelium run --need machine=MACHINE --commit REPOSITORY@ID -- COMMAND`"
            ),
            "ending on the ask that works: {why}"
        );
    }
    for (repository, id) in [
        ("nest", "0123abc"),
        ("nest", &ID.to_uppercase()),
        ("../nest", ID),
    ] {
        let asked = at_commit(&persons("skiff", "true"), repository, id);
        let why = refused(&link, asked).await;
        assert!(
            why.starts_with("skiff lays a commit only by"),
            "{repository}@{id} names no commit to lay: {why}"
        );
    }
    let mut nowhere = at_commit(&persons("skiff", "true"), "nest", ID);
    nowhere.work.needs.clear();
    let why = refused(&link, nowhere).await;
    assert!(
        why.contains("names the one machine it runs on"),
        "a run at a commit is never placed: {why}"
    );
    assert!(kept(dir.path()).is_empty(), "and nothing was laid for any");
}

// What crosses a link is the run as it was asked: its command still
// beside its commit, so a far node from before the word runs nothing.
#[tokio::test]
async fn a_run_at_a_commit_is_handed_on_whole_as_a_strictly_fenced_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    keeps_wren_paid_for(&link);
    let asked = at_commit(&persons("wren", "true"), "nest", ID);
    let crossed = crossed_to_wren(&link, asked).await;
    assert_eq!(
        (&crossed["command"], &crossed["commit"]),
        (
            &json!([]),
            &json!({"repository": "nest", "id": ID, "command": ["/bin/sh", "-c", "true"]})
        ),
        "it names no command of its own and its commit holds the one asked: {crossed}"
    );
    assert_eq!(
        crossed["by"],
        json!(By::Agent(crate::declared::Kind::Strict)),
        "and it crosses as a strictly fenced agent's, though the person asked: {crossed}"
    );
    assert!(kept(dir.path()).is_empty(), "skiff itself lays nothing");
}

// A node from before the word reads a run that names no command and
// refuses it so; its asker is told what that is, and whose to mend.
#[tokio::test]
async fn a_far_node_from_before_a_run_at_a_commit_is_said_as_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    keeps_wren_paid_for(&link);
    let older = "wren refused the run: nothing to run: name a command";
    let _wren = (link.asks).running_as("wren", vec![Ran::Failed(older.to_owned())]);
    let asked = at_commit(&persons("wren", "true"), "nest", ID);
    let (_, said) = (link.run(asked).await).expect("skiff hands it on to wren");
    let Ran::Failed(why) = heard(said).await.1 else {
        panic!("an older node runs nothing");
    };
    assert!(
        why.starts_with("wren's node is from before a run at a commit, so nothing ran there"),
        "what a node from before the word answers is said as what it is: {why}"
    );
}

// Every run at a commit is fenced as a strict agent's, and who asked
// it stays who the node judged: its command leaves this machine as
// any run's does, so the one judge of what leaves it is asked of an
// agent's, here one no session is proved of, and never of the
// person's own, which the two cases above hand on.
#[tokio::test]
async fn an_agents_run_at_a_commit_leaves_its_machine_only_as_a_run_of_its_session_would() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    keeps_wren_paid_for(&link);
    let wren = link.asks.running_as("wren", vec![Ran::Exited(0)]);
    let agents = Run {
        by: Some(By::Agent(crate::declared::Kind::Fence)),
        ..run_of("wren", "true")
    };
    assert_eq!(
        refused(&link, at_commit(&agents, "nest", ID)).await,
        "skiff sends wren no run of this session: its node finds it on no quest its realm \
         shares, so its words stay: run it on skiff instead",
        "an agent's is put to the judge as any run it asks is"
    );
    let crossed = wren.lock().expect("what wren was asked");
    assert!(crossed.is_empty(), "and wren is asked nothing");
}

// KP0L6A's terms: the end's line names the folder kept and when it
// goes; a laid commit is kept a day past its run's end and a machine
// keeps eight, the rest let go as the next such run begins.
#[tokio::test]
async fn a_laid_commit_is_kept_past_its_run_and_let_go_as_a_later_one_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_nest(&link, dir.path());
    let scratch = dir.path().join("scratch");
    let old = scratch.join("commit.1");
    fs::create_dir_all(old.join("tmp")).expect("an older run's scratch");
    let two_days = Duration::from_secs(2 * 24 * 60 * 60);
    let ended = std::time::SystemTime::now() - two_days;
    (fs::File::open(&old).and_then(|folder| folder.set_modified(ended)))
        .expect("it ended two days ago");
    for nth in 2..=8 {
        fs::create_dir_all(scratch.join(format!("commit.{nth}")).join("tmp"))
            .expect("a run's scratch, ended now");
    }
    let asked = at_commit(&persons("skiff", "true"), "nest", ID);
    let (_, said) = link.run(asked.clone()).await.expect("it is taken");
    let (_, err, ended) = heard_both(said).await;
    assert_eq!(ended, Ran::Exited(0), "it ran");
    let after = kept(dir.path());
    assert_eq!(
        after.len(),
        8,
        "the one ended two days ago is let go: {after:?}"
    );
    assert!(!old.exists(), "{after:?}");
    let made = |name: &&String| name.len() > "commit.8".len();
    let own = after
        .iter()
        .find(made)
        .expect("its own, named by when it began");
    let laid = scratch.join(own).join("tmp").join("nest");
    assert!(
        laid.join("laid").exists(),
        "what it laid is kept past its end"
    );
    let ending = err.lines().last().unwrap_or_default();
    assert!(
        ending.starts_with("skiff keeps") && ending.contains(&laid.display().to_string()),
        "its last line names the folder kept, the machine first: {err}"
    );
    assert!(
        ending.contains("or sooner once 8 later ones are kept"),
        "and when it goes: {err}"
    );
    let (_, said) = link.run(asked).await.expect("it is taken");
    assert_eq!(heard(said).await.1, Ran::Exited(0), "it ran");
    let after = kept(dir.path());
    assert_eq!(after.len(), 8, "a machine keeps eight: {after:?}");
    assert!(
        !scratch.join("commit.2").exists() && laid.exists(),
        "the oldest goes first, as the next begins: {after:?}"
    );
}

// The person's words: "cloud machines and non
// cloud machines need to be treated the same". A worker machine laid
// a commit for every asker but a worker machine beside it, which is
// where nearly every session works. It lays one for that asker as
// for any: in a scratch of the run's own, never the scratch of the
// quest the run names, strictly fenced, counted among the runs it
// takes for the worker machines beside it.
#[tokio::test]
async fn a_run_at_a_commit_a_worker_machine_beside_asks_is_laid_in_a_scratch_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares_nest(&link, dir.path());
    let script = format!("{SAYS_WHERE}; read -r laid < laid; echo \"$laid\"");
    let asked = at_commit(&handed_on(BESIDE, &script), "nest", ID);
    let (on, said) = link.run(asked).await.expect("it is taken");
    assert_eq!(on, "skiff", "it runs on the machine it was asked of");
    let kept = kept(dir.path());
    let [own] = kept.as_slice() else {
        panic!("one scratch of its own: {kept:?}");
    };
    let scratch = dir.path().join("scratch").join(own).join("tmp");
    let laid = fs::canonicalize(scratch.join("nest")).expect("the commit was laid");
    assert_eq!(
        says_beside(&link),
        json!({"going": {BESIDE: 1}, "ran": 1}),
        "counted for the worker machine that asked"
    );
    let (out, err, ended) = heard_both(said).await;
    assert_eq!(
        out,
        format!("strict\n{}\n{}\n{ID}\n", laid.display(), scratch.display()),
        "strictly fenced, begun in the folder laid, which holds the commit asked, and \
         told the scratch around it as its temporary folder"
    );
    assert_eq!(ended, Ran::Exited(0), "and it says how it ended");
    assert!(
        err.lines()
            .last()
            .unwrap_or_default()
            .starts_with("skiff keeps what this run left at"),
        "its last line says where what it left is kept: {err}"
    );
    assert!(
        !dir.path().join("scratch").join(BESIDE_QUEST).exists(),
        "the scratch of the quest it names is neither made nor entered"
    );
    let strict = By::Agent(crate::declared::Kind::Strict);
    let kept = begun(&link);
    let [began] = kept.as_slice() else {
        panic!("one line of the record a run: {kept:?}");
    };
    assert_eq!(
        (&began["from"], &began["by"], &began["commit"]),
        (
            &json!(BESIDE),
            &json!(strict),
            &json!({"repository": "nest", "id": ID})
        ),
        "kept as that worker machine's, strictly fenced, with its commit: {began}"
    );
}

// A worker machine beside's run enters the folder this machine chose
// and no other, read again as it is entered. At a commit that is the
// folder laid: where what was laid there leads elsewhere, nothing
// runs.
#[tokio::test]
async fn a_run_at_a_commit_a_worker_machine_beside_asks_enters_the_folder_laid_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("another folder");
    let leads = format!("{} -s {} \"$2\"", stored("ln"), elsewhere.display());
    declares(&link, &json!({"nest": {"lays": lays(dir.path(), &leads)}}));
    let mark = elsewhere.join("ran");
    let script = format!("echo ran > {}", mark.display());
    let asked = at_commit(&handed_on(BESIDE, &script), "nest", ID);
    let why = refused(&link, asked).await;
    assert_eq!(
        why,
        format!(
            "a run handed on as {BESIDE:?}'s, a room beside, begins nowhere: the folder it \
             would enter isn't the one its commit was laid in"
        ),
    );
    assert!(!mark.exists(), "nothing ran");
    assert_eq!(says_beside(&link), Value::Null, "and none is counted taken");
}
