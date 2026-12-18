//! A stranger's run: a command whose code is not the person's own,
//! which a machine runs only through the words its strict fence
//! declares for one, and refuses where it declares none.
//!
//! A strictly fenced run on a worker machine reads the sign-in its
//! machine holds for a forge and reaches that forge. Such a fence
//! is right for the person's own code, and a commit anybody can
//! push is not that. Each case asks a run as the
//! wire says one, so it reads on a node from before the word too.

use super::super::acted::stored;
use super::super::runs_beside::{declared, strict_runs};
use super::asked_on::{crossed_to_wren, keeps_wren_paid_for};
use super::at_commit::{ID, at_commit, declares, heard_both, kept, lays, persons};
use super::*;
use crate::run::stranger;

/// What a run says of its fence and of what its launcher was told.
const SAYS: &str = "echo ${FENCED:-unfenced} ${STRANGER:-untold}";

/// What a run says of the folder it began in and of the temporary
/// folder it was told, leaving a file where it began.
const LEAVES: &str = "pwd -P; echo \"$TMPDIR\"; echo left > planted";

/// `run` as the wire says a stranger's.
fn strangers(run: &Run) -> Run {
    let mut said = serde_json::to_value(run).expect("a run writes");
    said["stranger"] = json!(true);
    serde_json::from_value(said).expect("it reads back")
}

/// Has skiff's strict fence declare `words` for a stranger's run;
/// none where they are null.
fn declares_strangers(link: &Shared<Memory>, words: &Value) {
    let mut said = declared(link);
    said["fence"]["strict"]["runs_stranger"] = words.clone();
    fs::write(&link.declared, said.to_string()).expect("its declaration is written");
}

/// The words every strictly fenced run goes through on skiff, its
/// launcher's stand-in telling what it starts that it is a
/// stranger's, as a launcher told so knows it.
fn told(link: &Shared<Memory>) -> Value {
    let mut told = strict_runs(link);
    told[2].insert_str(0, "export STRANGER=told; ");
    json!(told)
}

/// `machine` as it says itself with words for a stranger's run.
fn saying(machine: &facts::Machine) -> facts::Machine {
    let mut said = serde_json::to_value(machine).expect("a machine writes");
    said["declared"]["fence"]["strict"]["runs_stranger"] = json!(["/nix/store/0-run", "--"]);
    serde_json::from_value(said).expect("it reads back")
}

/// What skiff says of its fence `kind` as it measures itself.
fn says_of(link: &Shared<Memory>, kind: &str) -> Value {
    let said = serde_json::to_value(link.measure()).expect("a machine writes");
    said["declared"]["fence"][kind].clone()
}

// Whoever asks it, a stranger's run is fenced strictly and goes
// through the words declared for one, so its launcher is told every
// one; a run that says no such thing goes as it did.
#[tokio::test]
async fn a_strangers_run_goes_through_the_words_declared_for_one_whoever_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    for asked in [persons("skiff", SAYS), asked_from("gull", SAYS)] {
        let (on, said) = (link.run(strangers(&asked)).await).expect("it is taken");
        assert_eq!(on, "skiff", "it runs on the machine it named");
        let (out, _, ended) = heard_both(said).await;
        assert_eq!(
            (out.as_str(), ended),
            ("strict told\n", Ran::Exited(0)),
            "strictly fenced, through the words declared for a stranger's run"
        );
    }
    let strict = json!(By::Agent(crate::declared::Kind::Strict));
    for line in begun(&link) {
        assert_eq!(
            (&line["by"], &line["stranger"]),
            (&strict, &json!(true)),
            "kept as a strictly fenced agent's, and as a stranger's: {line}"
        );
    }
    let (_, said) = (link.run(persons("skiff", SAYS)).await).expect("it is taken");
    assert_eq!(
        heard_both(said).await.0,
        "unfenced untold\n",
        "the person's own run goes as it did"
    );
}

// A stranger's run began where every run asked from its machine
// begins, and wrote there, so a later run of the person's own code
// from that machine began beside what it left. It begins in a
// scratch made for it alone, gone before its asker reads its end.
#[tokio::test]
async fn a_strangers_run_begins_in_a_scratch_of_its_own_which_goes_as_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    let mut began = Vec::new();
    let gulls = asked_from("gull", LEAVES);
    for asked in [persons("skiff", LEAVES), gulls.clone(), gulls] {
        let (_, said) = (link.run(strangers(&asked)).await).expect("it is taken");
        let (out, _, ended) = heard_both(said).await;
        assert_eq!(ended, Ran::Exited(0), "it ran and left its file: {out}");
        let mut said = out.lines().map(PathBuf::from);
        let real = said.next().expect("it says where it began");
        let told = said.next().expect("it says the folder it was told");
        let own = told.parent().expect("a scratch holds it").to_path_buf();
        let name = own.file_name().and_then(|name| name.to_str());
        let name = name.unwrap_or_default().to_owned();
        assert!(
            own.parent() == Some(&dir.path().join("scratch")) && name.starts_with("stranger."),
            "it is told the temporary folder of a scratch made for it: {out}"
        );
        assert!(
            real.ends_with(Path::new(&name).join("tmp")),
            "and begins there: {out}"
        );
        assert!(!own.exists(), "which is gone as it ends: {out}");
        began.push(name);
    }
    began.dedup();
    assert_eq!(began.len(), 3, "each in a scratch of its own: {began:?}");
    let (_, said) = (link.run(asked_from("gull", "pwd -P; ls")).await).expect("it is taken");
    let (_, real) = scratch_for(dir.path(), "gull");
    assert_eq!(
        heard_both(said).await.0,
        format!("{}\n", real.display()),
        "the person's own code from gull begins where it did, beside nothing left"
    );
}

// What a node that stopped while one ran left of it is read by no
// run after, so it goes as the next begins, whatever its age, and
// nothing else the scratch holds goes with it.
#[tokio::test]
async fn a_strangers_scratch_a_stopped_node_left_goes_as_the_next_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    let scratch = dir.path().join("scratch");
    let (left, others) = (scratch.join("stranger.7"), scratch.join("QEST-OTHERS"));
    for folder in [&left, &others] {
        fs::create_dir_all(folder.join("tmp")).expect("a scratch is made");
        fs::write(folder.join("tmp").join("planted"), "left").expect("a file is left");
    }
    let (_, said) = (link.run(strangers(&asked_from("gull", "true"))).await).expect("it is taken");
    assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
    assert!(!left.exists(), "what the stopped node left is gone");
    assert!(
        others.join("tmp").join("planted").exists(),
        "and a hypha's scratch is as it was"
    );
}

// A machine that keeps no scratch has nowhere of its own to begin
// one, so it refuses it and runs nothing, where it began it in the
// home of its account.
#[tokio::test]
async fn a_machine_keeping_no_scratch_refuses_a_strangers_run_and_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    link.scratch = None;
    for asked in [persons("skiff", "true"), asked_from("gull", "true")] {
        let why = match link.run(strangers(&asked)).await {
            Ok(_) => "it ran".to_owned(),
            Err(why) => why,
        };
        assert!(
            why.starts_with("skiff keeps no scratch to begin a stranger's run in")
                && why.ends_with("and say the lack here as a finding")
                && why.chars().count() < 240,
            "its machine first, and a way last: {why}"
        );
    }
    let kept = fs::read_to_string(&link.runs.journal).unwrap_or_default();
    assert!(kept.is_empty(), "and nothing ran for either: {kept}");
}

// A machine that declares no words for one refuses it, and never
// puts it through the words its own runs go through. Words declared
// for one are held to all a launcher's are, and the refusal names
// which words were read.
#[tokio::test]
async fn a_machine_declaring_no_words_for_a_strangers_run_refuses_it_and_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let asked = strangers(&persons("skiff", SAYS));
    let why = refused(&link, asked.clone()).await;
    assert_eq!(why, stranger::declares_none("skiff"));
    let runs = strict_runs(&link);
    let outside = dir.path().join("fence");
    fs::write(&outside, "#!/bin/sh\nexec \"$@\"\n").expect("a program is written");
    let outside = outside.display().to_string();
    let (ended, unended) = runs.split_last().expect("they end");
    let spares = [unended, &["--shared-tree".to_owned(), ended.clone()]].concat();
    let unfit = [
        (unended.to_vec(), "doesn't end with --"),
        (vec![outside, ended.clone()], "isn't in the Nix store"),
        (spares, "spares a tree"),
        (Vec::new(), "declares no way to run"),
    ];
    for (words, how) in unfit {
        declares_strangers(&link, &json!(words));
        let why = refused(&link, asked.clone()).await;
        assert!(
            why.contains(how) && why.ends_with(stranger::ITS_WORDS),
            "{how}: {why}"
        );
    }
    let kept = fs::read_to_string(&link.runs.journal).unwrap_or_default();
    assert!(kept.is_empty(), "and nothing ran for any: {kept}");
}

// A repository others push to holds whatever they pushed, so a run
// at a commit of one is a stranger's by its machine's own word, and
// nothing its ask says turns that off. Any shape but `false` and
// nothing says so, as a machine kept says it is.
#[tokio::test]
async fn a_run_at_a_commit_of_a_repository_others_push_to_is_a_strangers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    let script = format!("{} \"$2\"", stored("mkdir"));
    let lays = lays(dir.path(), &script);
    let asked = at_commit(&persons("skiff", SAYS), "nest", ID);
    let each = [
        (Some(json!(true)), "told"),
        (Some(json!("its forks")), "told"),
        (Some(json!(false)), "untold"),
        (Some(Value::Null), "untold"),
        (None, "untold"),
    ];
    for (others, told) in each {
        let mut nest = json!({ "lays": lays });
        if let Some(others) = &others {
            nest["others_push"] = others.clone();
        }
        declares(&link, &json!({ "nest": nest }));
        let (_, said) = (link.run(asked.clone()).await).expect("it is taken");
        assert_eq!(
            heard_both(said).await.0,
            format!("strict {told}\n"),
            "a repository saying {others:?} of who pushes to it"
        );
    }
    // Refused before anything is laid where no words are declared.
    let laid = kept(dir.path()).len();
    declares(&link, &json!({"nest": {"lays": lays, "others_push": true}}));
    declares_strangers(&link, &Value::Null);
    let why = refused(&link, asked).await;
    assert_eq!(why, stranger::declares_none("skiff"));
    assert_eq!(
        kept(dir.path()).len(),
        laid,
        "and no commit was laid for it"
    );
}

// A node from before the word reads past it and would run such a
// command as the person's own. So it is handed on only to a machine
// whose own strict fence says the words for one, which a node from
// before the word never says.
#[tokio::test]
async fn a_strangers_run_is_handed_on_only_to_a_machine_that_says_it_runs_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    keeps_wren_paid_for(&link);
    let asked = strangers(&persons("wren", "true"));
    let why = refused(&link, asked.clone()).await;
    assert_eq!(
        why,
        stranger::says_none("wren"),
        "with nothing said to wren"
    );
    let wren = link
        .store
        .machines()
        .into_iter()
        .find(|one| one.name == "wren");
    let wren = saying(&wren.expect("skiff keeps wren"));
    link.store.put_machine(&wren).expect("what it said is kept");
    let crossed = crossed_to_wren(&link, asked).await;
    assert_eq!(
        (&crossed["stranger"], &crossed["by"]),
        (
            &json!(true),
            &json!(By::Agent(crate::declared::Kind::Strict))
        ),
        "it crosses as a stranger's, and as a strictly fenced agent's: {crossed}"
    );
}

// An act runs the words its machine declares and none of its
// asker's, so it is no stranger's code: one said to be both is
// refused whole, which was meant not being the node's to choose.
#[tokio::test]
async fn an_act_said_to_be_a_strangers_run_is_refused_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let mut said = serde_json::to_value(persons("skiff", "true")).expect("a run writes");
    said["command"] = json!([]);
    said["act"] = json!({"name": "wake-watcher"});
    said["stranger"] = json!(true);
    let asked = serde_json::from_value(said).expect("it reads back");
    assert_eq!(refused(&link, asked).await, stranger::no_act("skiff"));
}

// A machine says the words for a stranger's run only where its own
// launcher takes them, and only of its strict fence, so another
// machine judging it by them judges as a run there is judged.
#[tokio::test]
async fn a_machine_says_its_words_for_a_strangers_run_only_where_its_launcher_takes_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let none = says_of(&link, "strict");
    assert_eq!(none.get("runs_stranger"), None, "none declared: {none}");
    let told = told(&link);
    declares_strangers(&link, &told);
    assert_eq!(says_of(&link, "strict")["runs_stranger"], told);
    let mut said = declared(&link);
    said["fence"]["fence"] = said["fence"]["strict"].clone();
    said["fence"]["strict"]["runs_stranger"] = json!(["--"]);
    fs::write(&link.declared, said.to_string()).expect("its declaration is written");
    for kind in ["strict", "fence"] {
        let says = says_of(&link, kind);
        assert_eq!(
            says.get("runs_stranger"),
            None,
            "unfit words, or another fence's, aren't said: {says}"
        );
    }
}

// A command asks its node a stranger's run only where the node
// lists a machine that says the words for one: a node from before
// the word lists none, since it reads past them on every machine.
#[test]
fn a_command_asks_a_strangers_run_only_where_a_machine_listed_says_it_runs_one() {
    let (skiff, wren) = (
        fenced_each_way("skiff", false),
        fenced_each_way("wren", false),
    );
    let says = saying(&wren);
    let none = [skiff.clone(), wren];
    let one = [skiff, says];
    assert_eq!(
        stranger::unasked(&none, Some("wren")),
        Some(stranger::says_none("wren")),
        "the machine it names says none"
    );
    assert_eq!(stranger::unasked(&one, Some("wren")), None);
    assert_eq!(
        stranger::unasked(&one, Some("skiff")),
        Some(stranger::says_none("skiff")),
        "another machine's words run nothing on the one it names"
    );
    assert_eq!(
        stranger::unasked(&one, None),
        None,
        "one naming no machine is the node's to place where any says them"
    );
    assert_eq!(
        stranger::unasked(&none, None),
        Some(stranger::says_none("skiff")),
        "where none says them it is said of this machine, listed first"
    );
    assert_eq!(
        stranger::unasked(&[], Some("wren")),
        Some(stranger::says_none("wren"))
    );
}
