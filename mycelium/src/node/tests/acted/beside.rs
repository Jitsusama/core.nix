//! An act a worker machine beside this one asks, as this machine's
//! end of their link hands it on: where no person works it runs
//! only on that end's mark, believed as a run's is, as the words
//! this machine declares and of its asker's only the one word its
//! row says it takes, counted among that machine's runs and held to
//! their bounds, and only where its row says a machine beside may
//! ask it; and where a person works it runs as any act a link's end
//! hands on.
//!
//! The harm: a session on one worker machine asks another for the
//! review rounds it holds, by an act both declare, and every such
//! machine refuses it for naming no hypha, which an act never
//! names. The person's own machines run the same act and answer.

use super::super::makers::{BESIDE, Keeps, a_machine};
use super::super::runs_beside::{
    GOES_ON, NOTHING, a_machine_sharing, handed_on as run_handed_on, heard, refused, says_beside,
    says_beside_in_time, taken,
};
use super::dialled::{ACT, ASKER, act_from, acts_begun, declares_the_act};
use super::*;

/// What skiff says ahead of why it takes nothing of what its
/// link's end handed on as wren's.
const HANDED_ON: &str = "a run handed on as \"wren\"'s, a room beside,";

/// The act on skiff as its link's end hands on one that `machine`,
/// a worker machine beside it, asked: marked as that end let it.
fn handed_on(machine: &str) -> Run {
    Run {
        proven: true,
        ..act_from(machine, "skiff")
    }
}

/// The act `name` on skiff, asked with `word`, as its link's end
/// hands on one that wren, a worker machine beside it, asked.
fn handed_on_with(name: &str, word: Option<&str>) -> Run {
    let acting = crate::wire::Acting {
        name: name.to_owned(),
        asker: Some(ASKER.to_owned()),
        with: word.map(str::to_owned),
    };
    Run {
        act: Some(Box::new(acting)),
        ..handed_on(BESIDE)
    }
}

/// Has skiff declare the acts `rows` and no others.
fn declares_rows(link: &Shared<Memory>, rows: &Value) {
    let said = fs::read(&link.declared).expect("skiff declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["acts"] = rows.clone();
    fs::write(&link.declared, said.to_string()).expect("its acts are declared");
}

/// Has skiff declare [`ACT`] as the words `runs`, for a machine
/// beside it to ask too.
fn declares_it_runs(link: &Shared<Memory>, runs: &Value) {
    declares_rows(link, &json!({ACT: {"runs": runs, "beside": true}}));
}

// The act is this machine's own program, so the mark a run beside
// is taken by lets it with no hypha named: it runs the words skiff
// declares, as a strictly fenced agent's ask, is kept in the record
// of runs from the machine that asked, and the log says once that
// it ran as a machine beside's. It is one of that machine's runs
// here until it ends.
#[tokio::test]
async fn where_no_person_works_a_node_runs_the_act_its_links_end_let_a_machine_beside_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares_it_runs(&link, &json!([stored("printf"), "skiff ran"]));
    let before = crate::lines::said().len();
    let (on, said) = (link.run(handed_on(BESIDE)).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "skiff ran", Ran::Exited(0)),
        "it runs on skiff the words skiff declares"
    );
    let kept = acts_begun(&link);
    let [began] = kept.as_slice() else {
        panic!("the record of runs keeps the one act: {kept:?}");
    };
    let strict = By::Agent(crate::declared::Kind::Strict);
    assert_eq!(
        (&began["from"], &began["on"], &began["act"]),
        (&json!(BESIDE), &json!("skiff"), &json!(ACT)),
        "kept by its name, from the machine beside: {began}"
    );
    assert_eq!(
        (&began["asker"], &began["by"]),
        (&json!(ASKER), &json!(strict)),
        "with the address that asked, as a strictly fenced agent's: {began}"
    );
    let ran = "the act says-so runs for wren, a machine beside this one, counted among its \
               runs and held to their bounds";
    let said = crate::lines::said();
    let times = said[before..]
        .iter()
        .filter(|line| line.contains(ran))
        .count();
    assert_eq!(
        times,
        1,
        "the log says once that it ran as a machine beside's: {:?}",
        &said[before..]
    );
    says_beside_in_time(&link, &json!({"ran": 1})).await;
}

// Counted with that machine's runs: four at once for one machine,
// so an act past them is refused as a run is, and an act that goes
// on is one of the four.
#[tokio::test]
async fn a_machine_besides_act_is_counted_among_the_runs_this_machine_takes_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares_it_runs(&link, &json!([stored("sleep"), "600"]));
    let (_, going) = (link.run(handed_on(BESIDE)).await).expect("skiff runs it");
    assert_eq!(
        says_beside(&link),
        json!({"going": {BESIDE: 1}, "ran": 1}),
        "while it goes it is one run going for the machine that asked"
    );
    let mut runs = Vec::new();
    for _ in 0..3 {
        runs.push(taken(&link, run_handed_on(BESIDE, GOES_ON)).await);
    }
    let mut other = handed_on(BESIDE);
    if let Some(act) = other.act.as_mut() {
        act.name = "says-more".to_owned();
    }
    let fifth = refused(&link, other).await;
    assert!(
        fifth.starts_with(HANDED_ON) && fifth.contains("4 runs for it go here already"),
        "an act past the four is refused as a run is: {fifth}"
    );
    drop((going, runs));
    says_beside_in_time(&link, &json!({"ran": 4})).await;
}

// And held to what a machine beside's run may say: an act that says
// more than 16 MiB is stopped and its asker told why.
#[tokio::test]
async fn a_machine_besides_act_is_stopped_once_it_says_more_than_a_run_beside_may() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares_it_runs(
        &link,
        &json!([stored("head"), "-c", "17000000", "/dev/zero"]),
    );
    let (_, said) = (link.run(handed_on(BESIDE)).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert!(
        out.len() <= 16 * 1024 * 1024,
        "no more than the most is handed on: {}",
        out.len()
    );
    assert!(
        matches!(&ended, Ran::Failed(why) if why.contains("said more than 16 MiB")),
        "it is stopped, and says why: {ended:?}"
    );
}

// The mark is all that lets it run, so an act that says more than
// its link's end hands on of any runs nothing and says which, as a
// run so marked does; and one whose asker is no link's end is told
// which bar held.
#[tokio::test]
async fn a_machine_besides_act_that_says_more_than_its_mark_covers_runs_nothing() {
    /// What a case changes of an act its link's end would hand on.
    type Changed = fn(&mut Run);
    let cases: [(&str, Changed, &str); 6] = [
        (
            "naming a folder",
            |run| run.folder = Some(std::env::temp_dir()),
            "names a folder to run in",
        ),
        (
            "said asked by the person",
            |run| run.asked_by = Some(By::Person),
            "is said asked by the person",
        ),
        (
            "pinned to no machine",
            |run| run.work.needs.clear(),
            "needs other of a machine than that it is skiff",
        ),
        (
            "needing another machine",
            |run| run.work.needs = vec![Need::Machine("osprey".to_owned())],
            "needs other of a machine than that it is skiff",
        ),
        (
            "preferring a machine",
            |run| run.work.prefers.push(Need::Machine("skiff".to_owned())),
            "prefers something of a machine",
        ),
        (
            "declaring a fence",
            |run| {
                run.work.fence = Some(DeclaredFence {
                    kind: FenceKind::Fence,
                    from: FenceFrom::Spawn,
                });
            },
            "declares a fence",
        ),
    ];
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    declares_the_act(&link);
    for (what, change, missed) in cases {
        let mut asked = handed_on(BESIDE);
        change(&mut asked);
        let why = refused(&link, asked).await;
        assert!(
            why.starts_with(HANDED_ON) && why.contains(missed),
            "one {what} runs nothing, and says which: {why}"
        );
    }
    link.client = Some(50);
    link.client_started = Some(500);
    let why = refused(&link, handed_on(BESIDE)).await;
    assert!(
        why.contains(NOTHING)
            && why.contains("it came marked as one a room beside asked")
            && why.contains("its asker isn't a link's end, since "),
        "an asker that is no link's end is told which bar held: {why}"
    );
    assert!(
        acts_begun(&link).is_empty(),
        "nothing is kept as begun: {:?}",
        acts_begun(&link)
    );
    assert_eq!(says_beside(&link), Value::Null, "and none was counted");
}

// An act brings of its asker's only the one word its row says it
// takes, and this machine judges that word as for any asker. A word
// handed an act that takes none, one off the hosts its row names,
// and none where its row takes one each run nothing, in the row's
// words; one on a host the row names is handed the program as its
// last word.
#[tokio::test]
async fn a_machine_besides_act_is_handed_only_the_word_its_row_says_it_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let takes = json!({"https": ["pages.example"]});
    declares_rows(
        &link,
        &json!({
            ACT: {"runs": [stored("printf"), "%s"], "takes": takes, "beside": true},
            "says-more": {"runs": [stored("printf"), "ran"], "beside": true},
        }),
    );
    let page = "https://pages.example/rounds";
    let cases = [
        (
            "says-more",
            Some(page),
            "skiff's act says-more takes no word, and this ask hands it one, so nothing is run",
        ),
        (
            ACT,
            Some("https://other.example/rounds"),
            "This ask's word is no such address, so nothing is run",
        ),
        (
            ACT,
            None,
            "skiff's act says-so takes one word, an https address, and this ask hands it none",
        ),
    ];
    for (name, word, missed) in cases {
        let why = refused(&link, handed_on_with(name, word)).await;
        assert!(
            why.starts_with("skiff's act ") && why.contains(missed),
            "{name} with {word:?} runs nothing, in its row's words: {why}"
        );
    }
    assert!(
        acts_begun(&link).is_empty(),
        "nothing is kept as begun: {:?}",
        acts_begun(&link)
    );
    assert_eq!(says_beside(&link), Value::Null, "and none was counted");
    let asked = handed_on_with(ACT, Some(page));
    let (on, said) = (link.run(asked).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", page, Ran::Exited(0)),
        "a word on a host its row names is handed the program as its last"
    );
    says_beside_in_time(&link, &json!({"ran": 1})).await;
}

// The declaration alone is no grant to a machine beside: any session
// there asks in its machine's name, so an act runs for one only
// where its row says a machine beside may ask it. A row that leaves
// the word out, or says it may not, runs nothing, in words that say
// what mends it: the log keeps the refusal once and says no run of
// it, and nothing is kept as begun or counted.
#[tokio::test]
async fn a_machine_besides_act_runs_only_where_its_row_says_a_machine_beside_may_ask_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let runs = json!([stored("printf"), "skiff ran"]);
    declares_rows(
        &link,
        &json!({
            ACT: {"runs": runs, "beside": true},
            "sets-aside": {"runs": runs},
            "spends": {"runs": runs, "beside": false},
        }),
    );
    for name in ["sets-aside", "spends"] {
        let before = crate::lines::said().len();
        let why = refused(&link, handed_on_with(name, None)).await;
        assert_eq!(
            why,
            format!(
                "skiff runs its act {name} for no machine beside it, and wren is one, so \
                 nothing is run. What mends it is its row saying \"beside\": true, in \
                 skiff's configuration, which is for whoever keeps skiff to bring about. \
                 No ask from a machine beside skiff runs {name} there until then: a \
                 session that meets this tells its orchestrator, as a finding"
            ),
            "a row that doesn't say a machine beside may ask it runs nothing for one"
        );
        let said = crate::lines::said();
        let of_it: Vec<&String> = said[before..]
            .iter()
            .filter(|line| line.contains(&format!("act {name} ")))
            .collect();
        assert_eq!(
            of_it,
            [&format!("a run is refused: {why}")],
            "the log keeps the refusal once, and no line that it ran"
        );
    }
    assert!(
        acts_begun(&link).is_empty(),
        "nothing is kept as begun: {:?}",
        acts_begun(&link)
    );
    assert_eq!(says_beside(&link), Value::Null, "and none was counted");
    let (on, said) = (link.run(handed_on(BESIDE)).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "skiff ran", Ran::Exited(0)),
        "the row that says so runs for the machine beside"
    );
    says_beside_in_time(&link, &json!({"ran": 1})).await;
}

// What runs is read of this machine's own declaration, never of the
// ask's word that it is an act: a name skiff doesn't declare is
// refused in the words any asker of it reads, and counted nowhere.
#[tokio::test]
async fn a_machine_besides_act_this_machine_doesnt_declare_is_refused_as_any_askers_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares_the_act(&link);
    let mut asked = handed_on(BESIDE);
    if let Some(act) = asked.act.as_mut() {
        act.name = "wakes".to_owned();
    }
    let why = refused(&link, asked).await;
    assert_eq!(
        why,
        "skiff declares no act named wakes; it declares: says-so; ask one of those by its \
         name, as `mycelium act NAME --on MACHINE`",
        "it is refused as an act skiff doesn't declare"
    );
    assert!(
        acts_begun(&link).is_empty(),
        "nothing is kept as begun: {:?}",
        acts_begun(&link)
    );
    assert_eq!(says_beside(&link), Value::Null, "and none was counted");
    let undeclaring = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(undeclaring.path());
    let why = refused(&link, handed_on(BESIDE)).await;
    assert!(
        why.starts_with("skiff declares no acts, so none named says-so"),
        "and on a machine that declares none, as that: {why}"
    );
}

// Where a person works a link's end is judged the person's, so an
// act it hands on from any machine runs, marked or not, and is
// counted among no machine's runs: nothing of that changes.
#[tokio::test]
async fn where_a_person_works_a_machine_besides_act_runs_as_any_act_a_links_end_hands_on() {
    for marked in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
        declares_the_act(&link);
        let asked = Run {
            proven: marked,
            ..act_from(BESIDE, "skiff")
        };
        let (on, said) = (link.run(asked).await).expect("skiff runs it");
        let (out, ended) = heard(said).await;
        assert_eq!(
            (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
            ("skiff", "skiff ran", Ran::Exited(0)),
            "marked {marked}: it runs on skiff the words skiff declares"
        );
        assert_eq!(
            says_beside(&link),
            Value::Null,
            "marked {marked}: and is counted among no machine's runs"
        );
    }
}

// Where no person works every asker is judged an agent's, so only a
// mark a link's end may say lets another machine's act run. One no
// end marked, one marked as let on the machine's own word of its
// maker, which no end says of an act, and one whose mark isn't
// believed of its asker each run nothing, and nothing is kept as
// begun or counted.
#[tokio::test]
async fn where_no_person_works_an_act_whose_mark_is_none_or_not_believed_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    declares_the_act(&link);
    let unmarked = act_from(BESIDE, "skiff");
    let alike = Run {
        made_alike: true,
        ..act_from(BESIDE, "skiff")
    };
    let both = Run {
        made_alike: true,
        ..handed_on(BESIDE)
    };
    for (what, asked) in [
        ("no end marked", unmarked),
        ("marked as let on its machine's own word", alike),
        ("marked both ways", both),
    ] {
        let why = refused(&link, asked).await;
        assert!(why.contains(NOTHING), "one {what} runs nothing: {why}");
    }
    link.starts_apart = false;
    let why = refused(&link, handed_on(BESIDE)).await;
    assert!(
        why.contains(NOTHING),
        "where sessions run as the node's own account the mark is no proof: {why}"
    );
    link.starts_apart = true;
    link.client = Some(50);
    link.client_started = Some(500);
    let why = refused(&link, handed_on(BESIDE)).await;
    assert!(
        why.contains(NOTHING),
        "an asker that is no link's end saying the mark runs nothing: {why}"
    );
    assert!(
        acts_begun(&link).is_empty(),
        "nothing is kept as begun: {:?}",
        acts_begun(&link)
    );
    assert_eq!(
        says_beside(&link),
        Value::Null,
        "and none was counted among a machine's runs"
    );
    // A link's end lets a machine beside by a key the machine that
    // made this one pinned, so a machine keeping no maker takes no
    // mark.
    let other = tempfile::tempdir().expect("a temporary folder");
    let (link, _) = a_machine(other.path(), Keeps::None, false);
    declares_the_act(&link);
    let why = refused(&link, handed_on(BESIDE)).await;
    assert!(
        why.ends_with("runs nothing asked from another machine"),
        "a machine that keeps no maker runs nothing so marked: {why}"
    );
}

// The node's own bar on a hypha rests on no end's word: of what is
// marked as a machine beside's and names no hypha, one that names a
// command, or runs at a commit, misses its hypha as a run does,
// whatever act it says.
#[test]
fn a_marked_act_that_names_a_command_or_a_commit_misses_its_hypha_at_the_node() {
    let misses = |run: &Run| crate::node::run_beside::misses(run, "skiff");
    let named = Run {
        command: vec!["echo".to_owned(), "ran".to_owned()],
        ..handed_on(BESIDE)
    };
    let commit = crate::run::at_commit::Commit {
        repository: "nest".to_owned(),
        id: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        command: vec!["true".to_owned()],
    };
    let laid = Run {
        commit: Some(Box::new(commit)),
        ..handed_on(BESIDE)
    };
    for (what, run) in [("a command", named), ("a commit", laid)] {
        assert_eq!(
            misses(&run).as_deref(),
            Some("names no hypha"),
            "an act that names {what} too is held to a hypha"
        );
    }
}
