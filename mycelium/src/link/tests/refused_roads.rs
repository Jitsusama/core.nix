//! What a refusal ends by where this end starts nothing for a worker,
//! where the other end is too old for an ask and where the person's
//! run comes over a link nothing proved: how the same ask is asked so
//! that it is answered, or that no ask of its asker's does it and
//! whom its asker tells. And that an ask answered no because its
//! asker is a worker is counted on this machine as it is refused.
//! And, in `refused_roads/`, a run one of the person's machines asks
//! another: which links prove who asks, so that it goes to the node,
//! and what its refusal over any other says would prove one.
//!
//! The owner's seat's order, 11 December 2026 (ce089263): a refusal
//! that says only what was wrong leaves whoever asked to guess what
//! works, and a session that guesses asks again and again. Each of
//! these said why and stopped there.

use super::*;

mod by_its_name;
mod proved_runs;

/// What skiff says ahead of why it starts nothing for tern.
const STARTS_NONE: &str = "skiff starts nothing for a worker but a gate or lend it answers: ";

/// A commit as a gate names one.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// A gate's start of the quest skiff gave tern, with `more` said of
/// it beside its command.
fn gate_saying(more: Value) -> Start {
    let mut start = json!({
        "work": {},
        "command": ["nix-offload", "answer", "QEST-20261124-SKIFF1", COMMIT],
    });
    let (Some(said), Value::Object(more)) = (start.as_object_mut(), more) else {
        panic!("a start and what else is said of it are objects");
    };
    said.extend(more);
    serde_json::from_value(start).expect("a start")
}

#[tokio::test]
async fn a_gate_refused_for_how_it_was_asked_says_how_the_same_gate_is_asked_again() {
    let quest = "QEST-20261124-SKIFF1";
    let shaped = "ask it again with a quest's id and then forty lowercase hex digits, and \
                  nothing after them";
    let asked = vec![
        gate_saying(json!({"command": ["nix-offload", "answer", quest]})),
        gate_saying(json!({"command": ["nix-offload", "answer", "skiff", COMMIT]})),
        gate_saying(json!({"command": ["nix-offload", "answer", quest, "0123"]})),
        gate_saying(json!({"folder": "work"})),
    ];
    let said = [
        format!(
            "a gate takes a quest and a commit, a lend a quest and an id (arguments): {shaped}"
        ),
        format!("that names no quest (quest): {shaped}"),
        format!("a commit or a lend's id is forty lowercase hex digits (commit): {shaped}"),
        "a gate runs in no folder of the asker's (folder): ask it again naming no folder"
            .to_owned(),
    ];
    let refused: Vec<Reply> = said
        .iter()
        .map(|why| Err(format!("{STARTS_NONE}{why}")))
        .collect();
    assert_eq!(
        starts_of_tern(Some("tern\n"), asked).await,
        refused,
        "a gate asked in a shape skiff doesn't answer is refused in words that end short of \
         how the same gate is asked so that it does"
    );
}

#[tokio::test]
async fn a_gate_of_a_quest_not_given_says_that_no_ask_does_it_and_whom_its_asker_tells() {
    let ungiven = gate_start("QEST-20261124-TERN22", COMMIT);
    assert_eq!(
        starts_of_tern(Some("tern\n"), vec![ungiven]).await,
        vec![Err(format!(
            "{STARTS_NONE}that quest wasn't given to it here (not-given): {NO_WORKERS}tern \
             asked skiff a gate or a lend of a quest it wasn't given"
        ))],
        "a gate of a quest skiff never gave tern is refused in words that leave tern's \
         session to ask again, or to ask the person"
    );
}

/// The steer of a cell that carries nothing.
fn steer_of_a_cell() -> steer::Steer {
    steer::Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    }
}

/// A start its node counted as asked by `by`: `"person"`, or a cell.
fn start_asked_by(by: Value) -> Start {
    let mut asked = json!({"at": 1, "words": "0".repeat(64)});
    asked["by"] = by;
    gate_saying(json!({"asked": asked}))
}

/// A run of `true`, with `more` said of it beside its command.
fn run_said(more: Value) -> Run {
    let mut run = json!({"work": {}, "command": ["true"]});
    let (Some(said), Value::Object(more)) = (run.as_object_mut(), more) else {
        panic!("a run and what else is said of it are objects");
    };
    said.extend(more);
    serde_json::from_value(run).expect("a run")
}

/// What an ask tern is too old for hears first.
fn too_old_to(cannot: &str) -> String {
    format!("tern's mycelium is too old to {cannot}")
}

#[tokio::test]
async fn an_ask_of_an_end_too_old_for_it_says_that_no_ask_does_it_and_whom_its_asker_tells() {
    use crate::hold::end::Asker;
    let tells = "no ask of a cell's lifts that, and that isn't the person's to do by hand: tell \
                 your orchestrator, as a finding, naming tern";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        starts: false,
        ends: false,
        entries_as: false,
        ..realm("tern").hello()
    };
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let starter = Asker::Starter("20KSI7".to_owned());
    let session = Asker::Session("20KSI7".to_owned());
    let said = [
        (
            asks.ask("tern", start_asked_by(json!({"cell": "20KSI7"})))
                .await,
            "start sessions",
        ),
        (
            asks.reopen("tern", start_asked_by(json!({"cell": "20KSI7"})))
                .await,
            "judge a reopening",
        ),
        (
            Ok(asks.end("tern", "held", starter).await),
            "end a start for its starter",
        ),
        (
            Ok(asks.end("tern", "held", session).await),
            "end held sessions",
        ),
    ];
    for (reply, cannot) in said {
        assert_eq!(
            reply,
            Ok(Err(format!("{}: {tells}", too_old_to(cannot)))),
            "a cell told only that tern is too old to {cannot} is left to ask it again"
        );
    }
    // Tern says a session's entries, and reads no session as their
    // asker: it would answer a session's ask as the person's own.
    let entries = serde_json::from_value(json!({"session": "s1"})).expect("entries asked");
    let cannot = "say a session's entries to the session that asks";
    let by = crate::link::entries::Asker {
        session: "20ksi7".to_owned(),
        looser: false,
    };
    assert_eq!(
        (asks.entries("tern", entries, Some(by)).await).map(|_| ()),
        Err(format!(
            "{}: {tells}; until then ask the quest of the session they are of",
            too_old_to(cannot)
        )),
        "a session's ask is put to no end that would pass over which session asks"
    );
}

// Council 000179 (F1, F2, F9, F17, F24), 12 December 2026: the
// ending went to every ask but four, by its kind alone. So a node's
// own ask put «tell your orchestrator» in its log, and the person
// was told so of what only they ask.
#[tokio::test]
async fn an_ask_no_cell_makes_of_an_end_too_old_for_it_is_told_why_alone() {
    use crate::hold::end::Asker;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        updates: false,
        stood: false,
        stays: false,
        unbegun: false,
        weighs: false,
        ends: false,
        ..realm("tern").hello()
    };
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let said = [
        (Ok(asks.update("tern").await), "be asked to update"),
        (Ok(asks.stood("tern").await), "say how its take went"),
        (
            Ok(asks.stays("tern", false).await),
            "be asked to stay on the build it runs",
        ),
        (
            asks.unbegun("tern", "s1", None).await,
            "say whether an arrival began no session there",
        ),
        (
            asks.weigh("tern", gate_saying(json!({}))).await,
            weigh::CANNOT,
        ),
        (
            Ok(asks.end("tern", "held", Asker::Person).await),
            "end held sessions",
        ),
    ];
    for (reply, cannot) in said {
        assert_eq!(
            reply,
            Ok(Err(too_old_to(cannot))),
            "an ask a node or the person makes is told why tern can't {cannot}, and no \
             word meant for a cell"
        );
    }
}

// The owner's seat, 12 December 2026 (e71010c4): the person steers
// sessions on a room whose node is old every day, and was told to
// tell an orchestrator they don't have. An ask that says it is the
// person's is told why alone, as before the ending; so is one that
// can't say whose it is, which the person may be the asker of.
#[tokio::test]
async fn a_persons_ask_of_an_end_too_old_for_it_is_told_why_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        starts: false,
        steers: false,
        carries: false,
        runs: false,
        entries: false,
        ..realm("tern").hello()
    };
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let checked = steer::Steer {
        checked: true,
        ..steer_of_a_cell()
    };
    let said = [
        (
            asks.ask("tern", start_asked_by(json!("person"))).await,
            "start sessions",
        ),
        (
            asks.ask("tern", gate_saying(json!({}))).await,
            "start sessions",
        ),
        (
            asks.reopen("tern", start_asked_by(json!("person"))).await,
            "judge a reopening",
        ),
        (Ok(asks.steer("tern", checked).await), "carry steers"),
        (
            asks.carry("tern", "QEST-20261124-SKIFF1", "wren", true)
                .await,
            "carry sessions",
        ),
    ];
    for (reply, cannot) in said {
        assert_eq!(
            reply,
            Ok(Err(too_old_to(cannot))),
            "the person, told that tern is too old to {cannot}, is told to tell an \
             orchestrator as well"
        );
    }
    let persons = json!({"work": {}, "command": ["true"], "by": "Person"});
    let persons: Run = serde_json::from_value(persons).expect("a run the person asks");
    assert_eq!(
        asks.run("tern", persons).await.map(|_| ()),
        Err(too_old_to("run commands")),
        "the person's own run is told why tern can't run it, and no word meant for a cell"
    );
    let entries = serde_json::from_value(json!({"session": "s1"})).expect("entries asked");
    assert_eq!(
        asks.entries("tern", entries, None).await.map(|_| ()),
        Err(too_old_to("say a session's entries")),
        "entries, which don't say who asks them, are told why alone"
    );
}

// The ending goes only where an ask says a cell made it. These say
// nothing of a cell, and the person may ask each: a steer and a
// carry no node saw them ask, as from a machine whose node is from
// before that word, a run that doesn't say who asks it, and a
// cell's view, which they read at their own prompt.
#[tokio::test]
async fn an_ask_that_says_no_cell_made_it_of_an_end_too_old_for_it_is_told_why_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        steers: false,
        carries: false,
        runs: false,
        views: false,
        ..realm("tern").hello()
    };
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let view = crate::wire::CELL;
    let said = [
        (
            Ok(asks.steer("tern", steer_of_a_cell()).await),
            "carry steers",
        ),
        (
            asks.carry("tern", "QEST-20261124-SKIFF1", "wren", false)
                .await,
            "carry sessions",
        ),
        (
            Ok(asks
                .hypha("tern", "20KSI7", Some(view), "the worker's session in h1")
                .await),
            "answer a quest's view",
        ),
    ];
    for (reply, cannot) in said {
        assert_eq!(
            reply,
            Ok(Err(too_old_to(cannot))),
            "an ask that says nothing of a cell, told that tern is too old to {cannot}, is \
             told to tell an orchestrator as well"
        );
    }
    assert_eq!(
        asks.run("tern", run_said(json!({}))).await.map(|_| ()),
        Err(too_old_to("run commands")),
        "a run that doesn't say who asks it is told to tell an orchestrator as well"
    );
}

// A run says an agent asks it wherever its node couldn't tell who
// did, and the person's own run is sent to a room as an agent's
// with who asked beside it, so neither says a cell made it.
#[tokio::test]
async fn a_run_of_an_end_too_old_for_it_is_told_why_alone_whoever_it_says_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        runs: false,
        ..realm("tern").hello()
    };
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let plainly = "run the person's command without its home's profile and tools";
    let said = [
        (
            Some(By::Agent(Kind::Strict)),
            None,
            "a strictly fenced agent",
            "run commands",
        ),
        (
            Some(By::Agent(Kind::Fence)),
            None,
            "a fenced agent",
            "run commands",
        ),
        (
            Some(By::Agent(Kind::Strict)),
            Some(By::Person),
            "an agent, for the person who typed it",
            plainly,
        ),
    ];
    for (by, asked_by, whose, cannot) in said {
        let run = Run {
            by,
            asked_by,
            ..run_said(json!({}))
        };
        assert_eq!(
            asks.run("tern", run).await.map(|_| ()),
            Err(too_old_to(cannot)),
            "a run that says {whose} asks it is told to tell an orchestrator as well"
        );
    }
}

// What this machine's node reads whole, or by its last words, stays
// as it was: a node tells a build from before an ask from an ask
// unanswered by these words, and says what follows in its own.
#[tokio::test]
async fn an_ask_a_node_reads_the_refusal_of_is_refused_in_the_words_it_reads() {
    use crate::wire::StartsAct;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        stands: false,
        starts_of: false,
        stops: false,
        hyphae: false,
        ..realm("tern").hello()
    };
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let dropped = crate::stop_kept::Act::Drop("s1".to_owned());
    let said = [
        (
            asks.stands("tern", vec!["s1".to_owned()]).await,
            crate::link::stands::CANNOT,
        ),
        (
            asks.starts_of("tern", StartsAct::List).await,
            crate::starts_of::AN_OLDER_END_CANNOT,
        ),
        (
            asks.stops("tern", dropped).await,
            crate::stop_kept::AN_OLDER_END_CANNOT,
        ),
        (
            Ok(asks
                .hypha("tern", "QEST-20261124-SKIFF1", None, "20KSI7")
                .await),
            "answer a quest asked of it",
        ),
    ];
    for (reply, cannot) in said {
        assert_eq!(
            reply,
            Ok(Err(too_old_to(cannot))),
            "what a node reads whole as an end from before the ask gained words it doesn't \
             read: {cannot}"
        );
    }
}

// Proof is weighed first, so a run the person asked over a link
// nothing proved was told only what a session does, and the person
// reading it was left no road. It reads both, the person's first.
#[tokio::test]
async fn a_persons_run_over_a_link_nothing_proved_reads_the_persons_road_first() {
    const UNPROVED: &str = "skiff runs nothing for tern: nothing proved it is tern, neither the \
                            key this link came in by nor this node's dial of a line of its SSH \
                            file: ";
    let tells = crate::acts::TELLS;
    let asked = Run {
        asked_by: Some(By::Person),
        ..packed(Some(GIVEN))
    };
    let persons = Run {
        by: Some(By::Person),
        ..packed(Some(GIVEN))
    };
    let runs = vec![asked, persons, packed(Some(GIVEN))];

    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::Unproven, runs).await;

    let both = format!(
        "{UNPROVED}ask it from the machine that made skiff, if one did, whose runs it takes; no \
         ask of a made machine's lifts that nothing proved tern, and that isn't the person's \
         to do by hand: {tells}, that skiff holds nothing that proves tern"
    );
    let a_sessions = format!(
        "{UNPROVED}no ask of a made machine's lifts that, and that isn't the person's to do \
         by hand: {tells}, that skiff holds nothing that proves tern"
    );
    assert_eq!(
        failed,
        [both.clone(), both, a_sessions],
        "one the person asked, one that says it is theirs, and one that says no person, \
         which reads as it did"
    );
    assert!(
        handed.is_empty(),
        "and its node is asked nothing: {handed:?}"
    );

    // An end nothing proved is told nothing of what skiff keeps, so
    // the person's road reads the same where no machine made skiff.
    let persons = Run {
        by: Some(By::Person),
        ..packed(Some(GIVEN))
    };
    let (unmade, _) = runs_asked_of_skiff(Word::Unmade, Reached::Unproven, vec![persons]).await;
    assert_eq!(
        unmade,
        [format!(
            "{UNPROVED}ask it from the machine that made skiff, if one did, whose runs it \
             takes; no ask of a made machine's lifts that nothing proved tern, and that \
             isn't the person's to do by hand: {tells}, that skiff holds nothing that proves tern"
        )],
        "the person's run where skiff keeps no machine that made it, which reads as where \
         it keeps one, word for word"
    );
}

// How often this end answers a worker no where it answers a machine
// made for the person, and which asks, is known only where each is
// counted as it is refused: a session that meets one tells of it
// late, once, or never.
#[tokio::test]
async fn an_ask_answered_no_because_its_asker_is_a_worker_is_counted_on_this_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = Places {
        quests: dir.path().join("quests"),
        scratch: dir.path().join("scratch"),
        home: dir.path().join("home"),
        state: dir.path().join("state"),
    };
    std::fs::create_dir_all(&here.quests).expect("skiff's quests");
    std::fs::create_dir_all(&here.state).expect("skiff's own folder");
    let state = here.state.clone();
    let starting = steering(dir.path());
    let began = jiff::Timestamp::now().as_second();
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let tern = Connection {
            worker: true,
            ..connection(reading, writing)
        };
        run(
            Memory::default(),
            &realm("skiff"),
            tern,
            Some(here),
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let start = |ask| Frame::Start {
        ask,
        start: Box::new(gate_start("QEST-20261124-SKIFF1", COMMIT)),
        within: None,
    };
    let frames = [
        Frame::Hello(realm("tern").hello()),
        Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        },
        start(1),
        Frame::Update { ask: 2 },
        start(3),
    ];
    says(&mut far_writing, &frames).await;
    let mut lines = BufReader::new(far_reading).lines();
    let mut answers = BTreeMap::new();
    tokio::time::timeout(PATIENCE, async {
        while answers.len() < 3 {
            let line = lines.next_line().await.expect("the pipe reads");
            let line = line.expect("skiff answers");
            let frame = serde_json::from_str::<Frame>(&line).expect("a frame");
            if let Frame::Started { ask, reply } = frame {
                answers.insert(ask, reply);
            }
        }
    })
    .await
    .expect("skiff answers each ask");
    let updates = "skiff updates nothing for a worker";
    let refused: Vec<Reply> = [makers::ONLY_A_SPROUT, updates, makers::ONLY_A_SPROUT]
        .iter()
        .map(|said| Err((*said).to_owned()))
        .collect();
    assert_eq!(
        answers.into_values().collect::<Vec<_>>(),
        refused,
        "each is answered as it was, in the same words"
    );
    let kept = crate::unlike::read(&crate::unlike::kept_in(&state, "work"), began);
    let counts: Vec<(&str, u64)> = (kept.kinds.iter())
        .map(|(name, counted)| (name.as_str(), counted.count))
        .collect();
    assert_eq!(
        counts,
        [("link:start", 2), ("link:update", 1)],
        "and counted in skiff's own folder, by what was asked"
    );
}

// A machine heard as a worker for what both ends declare, which no
// key proved and no dial of this node's reached as one, is refused
// the lane it sprouts here as it is each start, and skiff's node is
// handed nothing.
#[tokio::test]
async fn a_sprout_of_a_machine_only_declared_a_worker_is_refused_as_its_every_start() {
    let declared = Back {
        heard: Heard::Declared,
        carry: None,
        ..Back::ASKED
    };

    let (reply, handed) = start_asked_back(declared, makers::a_sprout()).await;

    let refused = reply.expect_err("skiff refuses the start");
    assert!(
        refused.starts_with("skiff starts nothing for tern"),
        "it is refused as an unproven machine beside is: {refused}"
    );
    assert!(
        handed.is_empty(),
        "skiff's node is handed nothing: {handed:?}"
    );
}
