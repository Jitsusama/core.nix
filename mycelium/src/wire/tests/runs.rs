//! A run as the socket reads it and writes it back: who a node that
//! recast it says asked it, where the machine that passes it on says
//! it was asked, and the words that lay one and ask of one laid.

use crate::declared::Kind;
use crate::wire::{By, Laid, LaidAs, LaidStands, OfLaid, Request, Run};

// Followup 507(b): a run a node recast, saying who asked it, is read
// and written as PROTOCOL.md says, so a node clearing it has it to
// clear, and a run that says nothing of it is written as before it was
// said.
#[test]
fn a_run_saying_who_asked_it_reads_and_writes_as_said() {
    let said = r#"{"Run":{"work":{},"command":["true"],"by":{"Agent":"fence"},"from":"tern","asked_by":"Person"}}"#;
    let request = serde_json::from_str::<Request>(said).expect("a run reads");
    let Request::Run(run) = &request else {
        panic!("a run: {request:?}");
    };
    assert_eq!(run.asked_by, Some(By::Person), "{said}");
    assert_eq!(run.by, Some(By::Agent(Kind::Fence)), "{said}");
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(written.contains(r#""asked_by":"Person""#), "{written}");
    assert_eq!(
        serde_json::from_str::<Request>(&written).expect("it reads back"),
        request
    );
    let plain = Run {
        asked_by: None,
        ..run.clone()
    };
    assert!(
        !serde_json::to_string(&plain)
            .expect("a run writes")
            .contains("asked_by"),
        "a run no node recast says nothing of it"
    );
}

// The person's words, 11 December 2026: "we need to support running
// commands across machines connected to the mycelium." On 16 December
// a session on a worker asked an act of a third machine through the
// machine that made its worker, and the third machine's record kept
// it as that machine's: a link's end knows only who dialled. So the
// node that passes an ask on for a worker says which worker.
#[test]
fn a_run_saying_where_it_was_asked_reads_and_writes_as_said() {
    let said = r#"{"Run":{"work":{},"command":["true"],"from":"tern","asked_on":"osprey"}}"#;
    let request = serde_json::from_str::<Request>(said).expect("a run reads");
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(
        written.contains(r#""asked_on":"osprey""#),
        "the machine it was asked on is written as it was read: {written}"
    );
    assert_eq!(
        serde_json::from_str::<Request>(&written).expect("it reads back"),
        request
    );
    let plain = r#"{"Run":{"work":{},"command":["true"],"from":"tern"}}"#;
    let plain = serde_json::from_str::<Request>(plain).expect("a run reads");
    assert!(
        !serde_json::to_string(&plain)
            .expect("a run writes")
            .contains("asked_on"),
        "a run no node passed on says nothing of it, as nodes before it wrote runs"
    );
}

#[test]
fn a_run_says_a_link_proved_it_only_where_one_did() {
    let said = r#"{"Run":{"work":{},"command":["true"],"from":"tern"}}"#;
    let Request::Run(run) = serde_json::from_str::<Request>(said).expect("a run reads") else {
        panic!("a run: {said}");
    };
    assert!(
        !run.proven,
        "a run saying nothing of it is proven by no link"
    );
    assert!(
        !serde_json::to_string(&run)
            .expect("a run writes")
            .contains("proven"),
        "and says nothing of it, as nodes before it wrote runs"
    );
    let proven = Run {
        proven: true,
        ..run
    };
    let written = serde_json::to_string(&proven).expect("a run writes");
    assert!(written.contains(r#""proven":true"#), "{written}");
    assert_eq!(
        serde_json::from_str::<Run>(&written).expect("it reads back"),
        proven
    );
}

// KP0L6A's ruling (915bf27f) on a run at a commit:
// its word carries its command, so a node from before the word reads
// a run that names none and runs nothing, where one that read the
// command beside it would run it with no commit laid.
#[test]
fn a_run_at_a_commit_names_its_command_beside_the_commit_and_none_of_its_own() {
    let said = r#"{"Run":{"work":{},"command":[],"commit":{"repository":"nest","id":"0123456789abcdef0123456789abcdef01234567","command":["true"]}}}"#;
    let request = serde_json::from_str::<Request>(said).expect("a run reads");
    let written = serde_json::to_value(&request).expect("a run writes");
    assert_eq!(
        written["Run"]["commit"],
        serde_json::json!({
            "repository": "nest",
            "id": "0123456789abcdef0123456789abcdef01234567",
            "command": ["true"],
        }),
        "the commit is written as it was read, its command inside it: {written}"
    );
    assert_eq!(
        written["Run"]["command"],
        serde_json::json!([]),
        "and the run names no command of its own, which an older node refuses: {written}"
    );
    let plain = r#"{"Run":{"work":{},"command":["true"]}}"#;
    let plain = serde_json::from_str::<Request>(plain).expect("a run reads");
    assert!(
        !serde_json::to_string(&plain)
            .expect("a run writes")
            .contains("commit"),
        "a run at no commit says nothing of one, as nodes before it wrote runs"
    );
}

// A word inside the commit that this build doesn't know may change
// what is laid, so the whole run is refused, never read past.
#[test]
fn a_run_at_a_commit_saying_a_word_no_commit_holds_is_no_run() {
    let said = r#"{"Run":{"work":{},"command":[],"commit":{"repository":"nest","id":"0123456789abcdef0123456789abcdef01234567","command":["true"],"depth":1}}}"#;
    assert!(
        serde_json::from_str::<Request>(said).is_err(),
        "a commit holds its repository, its id and its command and no other word"
    );
}

#[test]
fn a_run_saying_its_quest_reads_and_writes_as_said_and_one_naming_none_says_nothing() {
    let said =
        r#"{"Run":{"work":{},"command":["true"],"from":"tern","quest":"QEST-20261201-HARBOR"}}"#;
    let request = serde_json::from_str::<Request>(said).expect("a run reads");
    let Request::Run(run) = &request else {
        panic!("a run: {request:?}");
    };
    assert_eq!(run.quest.as_deref(), Some("QEST-20261201-HARBOR"));
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(
        written.contains(r#""quest":"QEST-20261201-HARBOR""#),
        "{written}"
    );
    let none = Run {
        quest: None,
        ..run.clone()
    };
    assert!(
        !serde_json::to_string(&none)
            .expect("a run writes")
            .contains("quest"),
        "a run of no quest says nothing of one, as nodes before it wrote runs"
    );
}

// KP0L6A's 93b90d67, 6 December 2026: a room's node started where
// no person works can't tell what the machine that made it relays
// from a room beside it's, so it takes each as an agent's or not at
// all. Its link's end says which its maker asked, in a word an
// older node passes over.
#[test]
fn a_relay_and_a_run_say_their_maker_asked_only_where_it_did_so_an_older_node_reads_them() {
    fn relay(made: bool) -> Request {
        Request::Relayed(crate::wire::RelayedStart {
            from: "kestrel".to_owned(),
            start: serde_json::from_str(r#"{"work":{},"command":["pi"]}"#).expect("a start"),
            proven: true,
            made,
        })
    }
    fn run(made: bool) -> Request {
        let run: Run = serde_json::from_str(r#"{"work":{},"command":["true"]}"#).expect("a run");
        Request::Run(Run { made, ..run })
    }
    let holds = |kind: &str, said: fn(bool) -> Request| {
        let unmade = serde_json::to_value(said(false)).expect("it writes");
        assert_eq!(
            unmade[kind].get("made"),
            None,
            "{kind}: one its maker didn't ask leaves the word out: {unmade}"
        );
        assert_eq!(
            serde_json::from_value::<Request>(unmade).expect("it reads back"),
            said(false),
            "{kind}: and one that leaves it out reads as not its maker's"
        );
        let made = serde_json::to_value(said(true)).expect("it writes");
        assert_eq!(
            made[kind]["made"],
            serde_json::Value::Bool(true),
            "{kind}: one its maker asked says so: {made}"
        );
        assert_eq!(
            serde_json::from_value::<Request>(made).expect("it reads back"),
            said(true),
            "{kind}: and reads back as said"
        );
    };
    holds("Relayed", relay);
    holds("Run", run);
}

// The person, 11 December 2026: "we need to support running
// commands across machines connected to the mycelium", having just
// run one by hand as root on a machine of his to let a cell use it.
// A named act is asked of a node by its name and its machine and
// by nothing else, so no word of an asker's is there to reach what
// runs: an ask saying more, or less, is no request at all.
#[test]
fn an_act_is_asked_by_its_name_and_its_machine_and_by_no_other_word() {
    let said = r#"{"Act":{"name":"wake-watcher","on":"tern"}}"#;
    let request = serde_json::from_str::<Request>(said).expect("an act reads");
    assert_eq!(
        serde_json::to_string(&request).expect("an act writes"),
        said,
        "an act writes as it was said"
    );
    for other in [
        r#"{"Act":{"name":"wake-watcher","on":"tern","command":["true"]}}"#,
        r#"{"Act":{"name":"wake-watcher","on":"tern","folder":"/"}}"#,
        r#"{"Act":{"name":"wake-watcher","on":"tern","asker":"K3STR1"}}"#,
        r#"{"Act":{"name":"wake-watcher"}}"#,
        r#"{"Act":{"on":"tern"}}"#,
    ] {
        assert!(
            serde_json::from_str::<Request>(other).is_err(),
            "an act saying more than its name and its machine, or less, is no request: \
             {other}"
        );
    }
}

// Between nodes an act is a run that names no command and says
// its act, with who asked it where a node proved a session asks.
// A run that is none writes no such key, so a node from before the
// word is sent every run as it was. What that node makes of a run
// that says its act is shown where a node hears it
// (`src/node/tests/acted.rs`), not here.
#[test]
fn a_run_says_the_act_it_is_only_where_it_is_one_and_any_other_writes_no_such_key() {
    let act = r#""act":{"name":"wake-watcher","asker":"K3STR1"}"#;
    let said = format!(r#"{{"Run":{{"work":{{}},"command":[],"from":"tern",{act}}}}}"#);
    let request = serde_json::from_str::<Request>(&said).expect("a run saying its act reads");
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(
        written.contains(act),
        "its act and who asked it are written as said: {written}"
    );
    assert_eq!(
        serde_json::from_str::<Request>(&written).expect("it reads back"),
        request,
        "what it writes reads back as the run it was, its act and asker among it"
    );
    let unasked = r#"{"Run":{"work":{},"command":[],"act":{"name":"wake-watcher"}}}"#;
    let request = serde_json::from_str::<Request>(unasked).expect("an act of no asker reads");
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(
        written.contains(r#""act":{"name":"wake-watcher"}"#),
        "an act no session was proved to ask says no asker: {written}"
    );
    let plain = r#"{"Run":{"work":{},"command":["true"]}}"#;
    let request = serde_json::from_str::<Request>(plain).expect("a run reads");
    let written = serde_json::to_value(&request).expect("a run writes");
    assert_eq!(
        written["Run"].get("act"),
        None,
        "a run that is no act writes no such key, as nodes before the word wrote runs: {written}"
    );
}

// WCJQSG's outcome: a run of code that is not the person's own gets
// no sign-in, no network and no write to his disk. Between nodes
// such a run says so, and one that is none writes no such key, so
// a node from before the word is sent every other run as it was.
#[test]
fn a_run_says_it_is_a_strangers_only_where_it_is_one() {
    let said = r#"{"Run":{"work":{},"command":["true"],"stranger":true}}"#;
    let request = serde_json::from_str::<Request>(said).expect("a stranger's run reads");
    let written = serde_json::to_value(&request).expect("a run writes");
    assert_eq!(
        written["Run"]["stranger"],
        serde_json::json!(true),
        "what it is is written as it was read: {written}"
    );
    for plain in ["", r#","stranger":false"#] {
        let said = format!(r#"{{"Run":{{"work":{{}},"command":["true"]{plain}}}}}"#);
        let request = serde_json::from_str::<Request>(&said).expect("a run reads");
        let written = serde_json::to_value(&request).expect("a run writes");
        assert_eq!(
            written["Run"].get("stranger"),
            None,
            "a run that is no stranger's writes no such key: {written}"
        );
    }
}

/// The run `said` reads as.
fn run_read(said: &str) -> Run {
    match serde_json::from_str::<Request>(said).expect("a run reads") {
        Request::Run(run) => run,
        other => panic!("a run: {other:?}"),
    }
}

// A run was a child of its machine's node, tied to its asker's
// connection, and a check a session laid died with that session. A
// run that is laid says so under a name of its own, with its command
// inside, so a node from before the word is left a run that names no
// command and refuses it before anything runs.
#[test]
fn a_run_that_is_laid_names_its_command_inside_its_laying_and_none_of_its_own() {
    let said = r#"{"Run":{"work":{},"command":[],"laid":{"command":["nix","build"],"life":900,"word":"gate-1"}}}"#;
    let run = run_read(said);
    let laid = Laid {
        command: vec!["nix".to_owned(), "build".to_owned()],
        life: Some(900),
        word: Some("gate-1".to_owned()),
        stranger: crate::run::stranger::Whose::Own,
    };
    assert_eq!(run.laid.as_deref(), Some(&laid), "{said}");
    assert!(run.command.is_empty() && run.ran.is_none(), "{run:?}");
    let written = serde_json::to_string(&Request::Run(run.clone())).expect("it writes");
    assert_eq!(
        run_read(&written),
        run,
        "it reads back as written: {written}"
    );
    let bare = r#"{"Run":{"work":{},"command":[],"laid":{"command":["true"]}}}"#;
    let written = serde_json::to_string(&Request::Run(run_read(bare))).expect("it writes");
    assert!(
        !written.contains("life") && !written.contains("word") && !written.contains("ran"),
        "a laying that says neither writes neither: {written}"
    );
    let tied = r#"{"Run":{"work":{},"command":[],"laid":{"command":["true"],"tied":true}}}"#;
    assert!(
        serde_json::from_str::<Request>(tied).is_err(),
        "a word of a laying this build doesn't know is refused, never read past"
    );
    let plain = run_read(r#"{"Run":{"work":{},"command":["true"]}}"#);
    let written = serde_json::to_string(&Request::Run(plain)).expect("it writes");
    assert!(
        !written.contains("laid") && !written.contains("ran"),
        "a run that isn't laid says nothing of it, as nodes before it wrote runs: {written}"
    );
}

// A node that lays runs and knows no stranger's laying lays one
// said `stranger` beside `laid` in a scratch it takes away as the
// laying's line is answered. So a stranger's laying rides under a
// key of its own, which such a node reads past, left a run that
// names no command; and a run names one key, never both.
#[test]
fn a_strangers_laying_rides_under_a_key_of_its_own_and_reads_back_as_written() {
    let said = r#"{"Run":{"work":{},"command":[],"stranger":true,"laid_stranger":{"command":["nix","build"],"life":900}}}"#;
    let written = serde_json::to_value(Request::Run(run_read(said))).expect("it writes");
    let run = &written["Run"];
    assert_eq!(
        (&run["laid_stranger"], run.get("laid"), &run["stranger"]),
        (
            &serde_json::json!({"command": ["nix", "build"], "life": 900}),
            None,
            &serde_json::json!(true)
        ),
        "its laying is written under its own key, and under no other: {written}"
    );
    assert_eq!(
        run_read(&written.to_string()),
        run_read(said),
        "it reads back as written: {written}"
    );
    let before: RunBefore = serde_json::from_value(run.clone()).expect("it reads past the key");
    assert!(
        before.command.is_empty() && before.laid.is_none(),
        "a node from before the key is left a run that names no command and lays none"
    );
    let both = r#"{"Run":{"work":{},"command":[],"laid":{"command":["true"]},"laid_stranger":{"command":["true"]}}}"#;
    let read = serde_json::from_str::<Request>(both);
    let twice = "a run lays one command, under `laid` or under `laid_stranger`, and this says \
                 both, so it is no run: say one of them alone";
    assert!(
        read.is_err_and(|error| error.to_string().contains(twice)),
        "a run that lays under both keys is no run"
    );
    let inside = r#"{"Run":{"work":{},"command":[],"laid":{"command":["true"],"stranger":true}}}"#;
    assert!(
        serde_json::from_str::<Request>(inside).is_err(),
        "no word inside a laying says whose code it runs"
    );
}

/// A run as a node from before a stranger's laying reads one: its
/// command and the laying it knows, any other key read past.
#[derive(serde::Deserialize)]
struct RunBefore {
    command: Vec<String>,
    #[serde(default)]
    laid: Option<serde_json::Value>,
}

// A laying's key and its run's own word each say whose code runs,
// and a reader that believed the laxer would lay a stranger's code
// as the person's own. The stricter holds, each pairing is written
// one way, under the key a node from before it reads past, and the
// key said as anything that is no laying is no run.
#[test]
fn a_laying_and_its_run_say_whose_code_runs_alike_and_the_stricter_holds() {
    let written = |laying: &str, stranger: &str| {
        let said = format!(
            r#"{{"Run":{{"work":{{}},"command":[]{stranger},"{laying}":{{"command":["true"]}}}}}}"#
        );
        let written = serde_json::to_value(Request::Run(run_read(&said))).expect("it writes");
        let run = &written["Run"];
        let strangers = run.get("stranger") == Some(&serde_json::json!(true));
        (
            run.get("laid").is_some(),
            run.get("laid_stranger").is_some(),
            strangers,
        )
    };
    let (own, strangers) = ((true, false, false), (false, true, true));
    let each = [
        ("laid", "", own),
        ("laid", r#","stranger":false"#, own),
        ("laid", r#","stranger":true"#, strangers),
        ("laid_stranger", r#","stranger":true"#, strangers),
        ("laid_stranger", "", strangers),
        ("laid_stranger", r#","stranger":false"#, strangers),
    ];
    for (laying, stranger, as_written) in each {
        assert_eq!(
            written(laying, stranger),
            as_written,
            "{laying}{stranger}: whether it is written under `laid`, under `laid_stranger`, \
             and as a stranger's"
        );
    }
    // One built here a stranger's, its laying saying nothing of it.
    let mut built = run_read(r#"{"Run":{"work":{},"command":[],"stranger":true}}"#);
    let laying = serde_json::json!({"command": ["true"]});
    built.laid = Some(Box::new(
        serde_json::from_value(laying).expect("a laying reads"),
    ));
    let built = serde_json::to_value(Request::Run(built)).expect("it writes");
    assert!(
        built["Run"].get("laid").is_none() && built["Run"].get("laid_stranger").is_some(),
        "no writer writes a stranger's laying under `laid`: {built}"
    );
    for none in ["null", "7", r#""true""#, "{}"] {
        for beside in ["", r#","laid":{"command":["true"]}"#] {
            let said =
                format!(r#"{{"Run":{{"work":{{}},"command":[],"laid_stranger":{none}{beside}}}}}"#);
            assert!(
                serde_json::from_str::<Request>(&said).is_err(),
                "the key said as no laying is no run: {said}"
            );
        }
    }
}

#[test]
fn an_ask_of_a_laid_run_names_it_and_nothing_to_run() {
    let said = r#"{"Run":{"work":{},"command":[],"ran":{"name":"tern:abcdefghijklmnop","within":60,"output":true,"end":true}}}"#;
    let run = run_read(said);
    let of = OfLaid {
        name: "tern:abcdefghijklmnop".to_owned(),
        within: Some(60),
        output: true,
        end: true,
    };
    assert_eq!(run.ran.as_deref(), Some(&of), "{said}");
    assert!(run.command.is_empty() && run.laid.is_none(), "{run:?}");
    let bare = r#"{"Run":{"work":{},"command":[],"ran":{"name":"tern:abcdefghijklmnop"}}}"#;
    let written = serde_json::to_string(&Request::Run(run_read(bare))).expect("it writes");
    assert!(
        written.contains(r#""ran":{"name":"tern:abcdefghijklmnop"}"#),
        "an ask that waits for nothing, of how it stands alone, writes its name alone: {written}"
    );
    let more =
        r#"{"Run":{"work":{},"command":[],"ran":{"name":"tern:abcdefghijklmnop","all":true}}}"#;
    assert!(
        serde_json::from_str::<Request>(more).is_err(),
        "a word of the ask this build doesn't know is refused, never read past"
    );
}

#[test]
fn the_lines_a_laid_run_is_answered_write_as_the_page_says() {
    let laid = LaidAs {
        laid: "tern:abcdefghijklmnop".to_owned(),
        machine: "tern".to_owned(),
        began_at: 1_797_000_000,
    };
    assert_eq!(
        serde_json::to_string(&laid).expect("it writes"),
        r#"{"laid":"tern:abcdefghijklmnop","machine":"tern","began_at":1797000000}"#
    );
    let runs = LaidStands {
        name: laid.laid.clone(),
        machine: "tern".to_owned(),
        state: "runs".to_owned(),
        began_at: 1_797_000_000,
        ended_at: None,
        code: None,
        signal: None,
        how: None,
        said: 12,
        cut_bytes: None,
    };
    assert_eq!(
        serde_json::to_string(&runs).expect("it writes"),
        r#"{"name":"tern:abcdefghijklmnop","machine":"tern","state":"runs","began_at":1797000000,"said":12}"#,
        "a run that still runs says no end, and one nothing cut says no cut"
    );
    let ended = LaidStands {
        state: "ended".to_owned(),
        ended_at: Some(1_797_000_060),
        signal: Some(15),
        how: Some("its life".to_owned()),
        said: 20_000_000,
        cut_bytes: Some(8_388_608),
        ..runs
    };
    let written = serde_json::to_string(&ended).expect("it writes");
    assert!(
        written.ends_with(
            r#""ended_at":1797000060,"signal":15,"how":"its life","said":20000000,"cut_bytes":8388608}"#
        ),
        "{written}"
    );
    assert_eq!(
        serde_json::from_str::<LaidStands>(&written).expect("it reads"),
        ended
    );
}

// An act may take one word of its asker's, which its machine's row
// holds to a shape. It is said beside the act's name, at the socket
// and between nodes, and left out where there is none, so a node
// from before the word is sent every other act as it was.
#[test]
fn an_act_says_the_word_it_is_asked_with_only_where_one_is_said() {
    let asked =
        r#"{"Act":{"name":"reads-a-page","on":"kestrel","with":"https://pages.example/a"}}"#;
    let request = serde_json::from_str::<Request>(asked).expect("an act with its word reads");
    assert_eq!(
        serde_json::to_string(&request).expect("it writes"),
        asked,
        "an act asked with a word writes it as said"
    );
    let act = r#""act":{"name":"reads-a-page","asker":"K3STR1","with":"https://pages.example/a"}"#;
    let said = format!(r#"{{"Run":{{"work":{{}},"command":[],"from":"tern",{act}}}}}"#);
    let request = serde_json::from_str::<Request>(&said).expect("a run saying its act reads");
    let written = serde_json::to_string(&request).expect("a run writes");
    assert!(
        written.contains(act),
        "between nodes its word is written beside its name and who asked: {written}"
    );
    let plain = r#"{"Act":{"name":"wake-watcher","on":"kestrel"}}"#;
    let request = serde_json::from_str::<Request>(plain).expect("an act reads");
    assert_eq!(
        serde_json::to_string(&request).expect("it writes"),
        plain,
        "an act asked with none writes no such key"
    );
}

// An act may be fed its asker's input, which its machine's row holds
// to so many bytes. The ask says how many follow, beside the act's
// name, and between nodes the run says them as a fed run does, naming
// no command: the road a fed run takes carries it, and no node from
// before reads a new name.
#[test]
fn an_act_says_how_many_bytes_it_is_fed_and_its_run_says_them_as_a_fed_run_does() {
    let asked = r#"{"Act":{"name":"posts-a-note","on":"kestrel","fed":8}}"#;
    let request = serde_json::from_str::<Request>(asked).expect("an act saying its input reads");
    assert_eq!(
        serde_json::to_string(&request).expect("it writes"),
        asked,
        "an act asked with input writes how many bytes follow as said"
    );
    let Request::Act(act) = request else {
        panic!("an act is read as one");
    };
    let run = serde_json::to_value(act.run()).expect("its run writes");
    assert_eq!(
        run["fed"],
        serde_json::json!({"command": [], "bytes": 8}),
        "between nodes it is a fed run that names no command: {run}"
    );
    assert_eq!(
        run["command"],
        serde_json::json!([]),
        "and none of its own: {run}"
    );
    assert_eq!(run["act"]["name"], "posts-a-note", "saying its act: {run}");
    let plain = r#"{"Act":{"name":"wake-watcher","on":"kestrel"}}"#;
    let Request::Act(act) = serde_json::from_str::<Request>(plain).expect("an act reads") else {
        panic!("an act is read as one");
    };
    let run = serde_json::to_value(act.run()).expect("its run writes");
    assert!(
        run.get("fed").is_none(),
        "an act asked with no input is a run that says none: {run}"
    );
}
