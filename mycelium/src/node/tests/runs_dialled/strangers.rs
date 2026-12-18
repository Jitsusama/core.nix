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
use crate::hold::start::{Scope, Starter};
use crate::node::laid_run::named;
use crate::run::stranger;

mod elsewhere;
mod in_turn;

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

/// Has `link` start, as the holder of each run it lays, a stand-in
/// that keeps the words it was started with in the file answered
/// and says `held`.
fn holds(link: &mut Shared<Memory>, dir: &Path, held: &str) -> PathBuf {
    let (program, words) = (dir.join("holder"), dir.join("holder-words"));
    let script = format!(
        "#!/bin/sh\nfor word in \"$@\"; do echo \"$word\"; done > '{}'\necho '{held}'\n",
        words.display()
    );
    crate::stand_in::program(&program, &script);
    link.starter = Some(Arc::new(Starter {
        program,
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    }));
    words
}

/// `run` as the wire says one that lays its command under `key`,
/// said a stranger's beside it where `marked`, and made its own as
/// a node's socket makes a laying.
fn lays_under(run: &Run, key: &str, marked: bool) -> Run {
    let mut said = serde_json::to_value(run).expect("a run writes");
    said[key] = json!({"command": said["command"]});
    said["command"] = json!([]);
    if marked {
        said["stranger"] = json!(true);
    }
    let mut laid = serde_json::from_value(said).expect("it reads back");
    named(&mut laid).expect("it names what it lays");
    laid
}

/// The two ways a run says it lays a stranger's command: under the
/// key of its own, and marked a stranger's beside a plain laying,
/// as an ask written by hand may say it.
const EACH_WAY: [(&str, bool); 2] = [("laid_stranger", false), ("laid", true)];

/// The strangers' scratches `dir`'s machine holds.
fn strangers_left(dir: &Path) -> Vec<String> {
    let Ok(held) = fs::read_dir(dir.join("scratch")) else {
        return Vec::new();
    };
    held.filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("stranger."))
        .collect()
}

/// Whether `holds` comes to hold within as long as a test waits.
async fn comes(holds: impl Fn() -> bool) -> bool {
    let waiting = async {
        while !holds() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, waiting).await.is_ok()
}

/// Has skiff's strict fence declare, for a stranger's run, words
/// whose stand-in keeps in the file answered where each run through
/// them began, and ends 7, running nothing, one begun in a folder
/// named `stranger.7`.
fn declares_strangers_kept(link: &Shared<Memory>, dir: &Path) -> PathBuf {
    let went = dir.join("went");
    let mut words = strict_runs(link);
    let keeps = format!(
        "export STRANGER=told; pwd -P >> '{}'; \
         case \"$(pwd -P)\" in */stranger.7) exit 7;; esac; ",
        went.display()
    );
    words[2].insert_str(0, &keeps);
    declares_strangers(link, &json!(words));
    went
}

/// A folder at `at` its owner may not write, holding a file: what
/// another account wrote in a scratch is so to the node's own hand.
fn shut(at: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::create_dir_all(at).expect("a folder is made");
    fs::write(at.join("planted"), "left").expect("a file is left");
    fs::set_permissions(at, fs::Permissions::from_mode(0o500)).expect("it is shut");
}

/// Opens the folder at `at` to its owner again, so a test's own
/// folder goes with it.
fn opened(at: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    let _ = fs::set_permissions(at, fs::Permissions::from_mode(0o700));
}

// A laid run goes on past the one line its laying is answered, and
// past its node. A stranger's was refused the laying by the command
// and, said at a socket, had its scratch taken away under it as
// that line was answered. Its node keeps the scratch beside the
// run's record, where the run's account reaches nothing, and it
// stands while the run goes; the run goes through the words
// declared for a stranger's run as any does.
#[tokio::test]
async fn a_strangers_run_that_is_laid_keeps_its_scratch_past_the_line_its_laying_is_answered() {
    for (key, marked) in EACH_WAY {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut link = a_machine_that_dialled(dir.path());
        declares_strangers(&link, &told(&link));
        let words = holds(&mut link, dir.path(), "held 1797000042");
        let asked = lays_under(&asked_from("gull", "true"), key, marked);
        let (on, said) = (link.run(asked).await).expect("it is laid here");
        let (out, _, ended) = heard_both(said).await;
        assert_eq!(
            (on.as_str(), ended),
            ("skiff", Ran::Exited(0)),
            "{key}: a laying ends 0: {out}"
        );
        let words = fs::read_to_string(&words).expect("the holder's words");
        let words: Vec<&str> = words.lines().collect();
        let left = strangers_left(dir.path());
        let [own] = &left[..] else {
            panic!("{key}: the one scratch made for it stands past its laying's line: {left:?}");
        };
        let own = dir.path().join("scratch").join(own);
        let kept = fs::read_dir(run::laid::kept_in(&link.runs.journal));
        let kept = kept.expect("where laid runs are kept");
        let said: Vec<String> = kept
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|kind| kind == "scratch"))
            .filter_map(|path| fs::read_to_string(path).ok())
            .collect();
        assert_eq!(
            said,
            [own.display().to_string()],
            "{key}: kept beside its record as the run's own"
        );
        assert!(
            (words.iter()).any(|word| word.starts_with("export STRANGER=told; ")),
            "{key}: through the words declared for a stranger's run: {words:?}"
        );
        assert!(
            own.join("tmp").is_dir(),
            "{key}: which stands past the line its laying is answered"
        );
        let kept = begun(&link);
        let newest = kept.last().expect("the record of runs keeps it");
        assert_eq!(
            (&newest["stranger"], newest["laid"].is_u64()),
            (&json!(true), true),
            "{key}: kept as a stranger's, and as laid: {newest}"
        );
    }
}

// A laying that fails laid nothing, so nothing is left of the
// scratch made for it.
#[tokio::test]
async fn a_strangers_laying_that_fails_leaves_no_scratch() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    holds(&mut link, dir.path(), "failed: it did not start");
    let asked = lays_under(&asked_from("gull", "true"), "laid_stranger", false);
    let (_, said) = (link.run(asked).await).expect("it is placed");
    let (out, _, ended) = heard_both(said).await;
    let why = "it wasn't laid: it did not start".to_owned();
    assert_eq!(ended, Ran::Failed(why), "nothing was laid: {out}");
    let none = comes(|| strangers_left(dir.path()).is_empty()).await;
    let left = strangers_left(dir.path());
    assert!(none, "nothing is left of the scratch made for it: {left:?}");
}

// A node that lays runs and knows no stranger's laying would lay
// one said `stranger` beside `laid` and take its scratch away under
// it. So it crosses a link under a key of its own, which such a
// node reads past, left a run that names no command; and only to a
// machine that says the words for a stranger's run.
#[tokio::test]
async fn a_strangers_laying_crosses_a_link_under_a_key_of_its_own() {
    for (key, marked) in EACH_WAY {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let link = a_machine_that_dialled(dir.path());
        keeps_wren_paid_for(&link);
        let own = persons("wren", "true");
        let asked = lays_under(&own, key, marked);
        let why = refused(&link, asked.clone()).await;
        assert_eq!(
            why,
            stranger::says_none("wren"),
            "{key}: with nothing said to a machine that says no words for one"
        );
        let mut machines = link.store.machines().into_iter();
        let wren = machines.find(|one| one.name == "wren");
        let wren = saying(&wren.expect("skiff keeps wren"));
        link.store.put_machine(&wren).expect("what it said is kept");
        let crossed = crossed_to_wren(&link, asked).await;
        assert_eq!(
            (
                &crossed["stranger"],
                crossed.get("laid"),
                &crossed["command"]
            ),
            (&json!(true), None, &json!([])),
            "{key}: as a stranger's, under no key a node from before this lays by: {crossed}"
        );
        assert_eq!(
            crossed["laid_stranger"]["command"],
            json!(own.command),
            "{key}: its command inside its own key: {crossed}"
        );
    }
}

// On a machine whose launcher runs a stranger's code as another
// account, what the run wrote is that account's, and the node's own
// hand was refused it: every scratch stood, each a whole build. One
// its own hand is refused is cleared through the words the run went
// through, begun in the scratch itself, and then goes.
#[tokio::test]
async fn a_scratch_the_nodes_own_hand_is_refused_is_cleared_by_the_words_its_run_went_through() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let went = declares_strangers_kept(&link, dir.path());
    let shuts = "mkdir kept && echo left > kept/planted && chmod 500 kept && pwd -P";
    let (_, said) = (link.run(strangers(&asked_from("gull", shuts))).await).expect("it is taken");
    let (out, _, ended) = heard_both(said).await;
    assert_eq!(ended, Ran::Exited(0), "it ran and shut what it left: {out}");
    let began = PathBuf::from(out.trim());
    let own = began.parent().expect("a scratch holds it").to_path_buf();
    let gone = comes(|| !own.exists()).await;
    opened(&began.join("kept"));
    assert!(
        gone,
        "its scratch goes, cleared as the account that wrote in it: {:?}",
        crate::lines::said()
    );
    let went = fs::read_to_string(went).expect("where each run through them began");
    assert_eq!(
        went.lines().map(Path::new).collect::<Vec<_>>(),
        [began.as_path(), own.as_path()],
        "the run, and then what cleared its scratch, begun in the scratch itself"
    );
}

// What a stopped node left is cleared the same way as the next
// stranger's run begins, where the node's own hand is refused it.
#[tokio::test]
async fn what_a_stopped_node_left_that_its_own_hand_is_refused_goes_by_those_words_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    let left = dir.path().join("scratch").join("stranger.7");
    shut(&left.join("tmp").join("kept"));
    let (_, said) = (link.run(strangers(&asked_from("gull", "true"))).await).expect("it is taken");
    assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
    let gone = comes(|| !left.exists()).await;
    opened(&left.join("tmp").join("kept"));
    assert!(
        gone,
        "what the stopped node left goes, cleared as the account that wrote in it: {:?}",
        crate::lines::said()
    );
}

// Each stranger's run that began said again, of every scratch that
// stood, that it couldn't be taken away: 1,692 lines for 28 of them
// on one machine. One that stands after what clears it ended is
// said once, and tried again as each later stranger's run begins:
// tried by none, a removal that failed once for any passing reason
// left a whole build standing until its node started again.
#[tokio::test]
async fn a_scratch_that_cant_be_taken_away_is_said_once_and_tried_again_by_each_later_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let went = declares_strangers_kept(&link, dir.path());
    let left = dir.path().join("scratch").join("stranger.7");
    shut(&left.join("tmp").join("kept"));
    let stands = format!(
        "a stranger's run has ended, but its scratch at {} couldn't be taken away",
        left.display()
    );
    let said_of_it = || crate::lines::said_holding(&stands).len();
    let cleared = || {
        let went = fs::read_to_string(&went).unwrap_or_default();
        let cleared = went.lines().filter(|began| began.ends_with("/stranger.7"));
        cleared.count()
    };
    let mut each = Vec::new();
    for nth in 1..=2 {
        let asked = strangers(&asked_from("gull", "true"));
        let (_, said) = (link.run(asked).await).expect("it is taken");
        assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
        let tried = comes(|| cleared() >= nth && said_of_it() > 0).await;
        each.push((tried, said_of_it(), cleared()));
    }
    opened(&left.join("tmp").join("kept"));
    assert_eq!(
        each,
        [(true, 1, 1), (true, 1, 2)],
        "said once that it stands, and tried again by the later run: {:?}",
        crate::lines::said()
    );
}

/// Keeps, where the node whose record of runs is `journal` keeps its
/// laid runs, one that runs and began in `scratch`: its record, the
/// scratch beside it and its holder's lock, taken here and answered,
/// so it runs for as long as that is held.
fn a_laid_run_that_began_in(journal: &Path, scratch: &Path) -> fs::File {
    use std::os::unix::ffi::OsStrExt as _;
    let (kept, letters) = (run::laid::kept_in(journal), "abcdefghijklmnop");
    fs::create_dir_all(&kept).expect("where laid runs are kept");
    let record = run::laid::Kept {
        name: format!("skiff:{letters}"),
        by: By::Agent(crate::declared::Kind::Strict),
        quest: None,
        from: "gull".to_owned(),
        sessions: Vec::new(),
        word: None,
        command: vec!["true".to_owned()],
        life: 600,
        holder: std::process::id(),
        began_at: 1,
        cut_bytes: 0,
        ended: None,
    };
    run::laid::keep(&kept, letters, &record).expect("its record is kept");
    let beside = |kind: &str| kept.join(format!("{letters}.{kind}"));
    fs::write(beside("scratch"), scratch.as_os_str().as_bytes()).expect("its scratch is kept");
    let lock = fs::File::create(beside("lock")).expect("its lock is made");
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).expect("it is held");
    lock
}

// A node that starts looks once at what a node before it left,
// whether or not a stranger's run is ever asked of it: what no
// laid run runs in goes, and a laid run's stands, its node having
// started again under it.
#[tokio::test]
async fn a_node_that_starts_takes_away_what_a_node_before_it_left_and_no_laid_run_runs_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shares = Places {
        quests: dir.path().join("quests"),
        scratch: dir.path().join("scratch"),
        home: dir.path().join("home"),
        state: dir.path().join("state"),
    };
    let (left, held) = (
        shares.scratch.join("stranger.7"),
        shares.scratch.join("stranger.8"),
    );
    let others = shares.scratch.join("QEST-OTHERS");
    for folder in [&left, &held, &others, &shares.quests, &shares.home] {
        fs::create_dir_all(folder.join("tmp")).expect("a folder is made");
    }
    fs::create_dir_all(&shares.state).expect("a folder is made");
    let socket = one_budget::socket_in(dir.path());
    let _runs = a_laid_run_that_began_in(&socket.with_file_name("runs.jsonl"), &held);
    let none = Vec::<Piped>::new();
    let _running = node_sharing(
        &Memory::default(),
        "skiff",
        none,
        None,
        &socket,
        Some(shares),
    );
    let gone = comes(|| !left.exists()).await;
    assert!(gone, "what a node before it left goes as it starts");
    assert!(
        held.join("tmp").is_dir() && others.join("tmp").is_dir(),
        "and what a laid run runs in stands, as does a hypha's own scratch"
    );
}

// A scratch a laid run that runs began in is that run's for as long
// as its holder lives, whichever node looks: the node that laid it
// may have started again. What says so is the node's own record of
// the run, which the run's account can't reach: a lock taken on a
// scratch itself, as a stranger's code could take one, keeps
// nothing. One no laid run runs in goes as before.
#[tokio::test]
async fn a_scratch_a_running_laid_run_began_in_is_let_go_by_no_later_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_strangers(&link, &told(&link));
    let scratch = dir.path().join("scratch");
    let (held, locked) = (scratch.join("stranger.7"), scratch.join("stranger.8"));
    for folder in [&held, &locked] {
        fs::create_dir_all(folder.join("tmp")).expect("a scratch is made");
    }
    let runs = a_laid_run_that_began_in(&link.runs.journal, &held);
    let theirs = fs::File::open(&locked).expect("the scratch opens");
    rustix::fs::flock(&theirs, rustix::fs::FlockOperation::LockExclusive).expect("it is locked");
    let (_, said) = (link.run(strangers(&asked_from("gull", "true"))).await).expect("it is taken");
    assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
    assert!(
        held.join("tmp").is_dir(),
        "what a laid run runs in stands as a stranger's run begins"
    );
    assert!(
        !locked.exists(),
        "and a lock on a scratch itself keeps nothing"
    );
    drop(runs);
    let (_, said) = (link.run(strangers(&asked_from("gull", "true"))).await).expect("it is taken");
    assert_eq!(heard_both(said).await.2, Ran::Exited(0), "it ran");
    assert!(!held.exists(), "and goes once its holder holds it no more");
}
