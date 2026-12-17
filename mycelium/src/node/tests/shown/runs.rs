//! A run a session asks that its node sends on to another machine,
//! which carries the run's command and what it is fed off the machine
//! the session runs on: the cases of the one judge of what leaves a
//! machine, asked of a run.

use super::*;

/// What skiff's node refuses a run with that it would send on to
/// `to`, where nothing shows the session that asks to be its
/// realm's work: one line, whatever the reason, as the day's record
/// alone says which.
fn not_sent(to: &str) -> String {
    format!(
        "skiff sends {to} no run of this session: its node finds it on no hypha its realm \
         shares, so its words stay: run it on skiff instead"
    )
}

/// skiff's node, not running, its one session s-harbour on HARBOR's
/// quest, whose README is `readme` where one is given and else
/// names the realm; tern beside it, which the node has heard nothing
/// of this run, so it holds it as none of the person's own.
async fn skiff_beside_tern(socket: &Path, readme: Option<&str>) -> Shared<Memory> {
    if let Some(readme) = readme {
        harbours_readme(socket, readme);
    }
    easing_skiff(socket, &["remote"]).await
}

/// The node's word for an agent whose session it proved to be
/// `session`, strictly fenced, as it vouches for one whose ask it
/// took itself.
fn an_agent_of(session: Option<&str>) -> Arc<Vouched> {
    Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Strict),
        charged: session.map(str::to_owned),
        unfenced: None,
        sprouted_from: None,
    })
}

// A session on a machine nothing made asks a run, and its node
// sends the command and what the run is fed to a machine made to
// work. A session nothing shows to be the realm's work, a person's
// own among them, would send its own words off the person's
// machines that way, so the judge of what leaves a machine is asked
// of it (WCJQSG f6b8ce88, KP0L6A 9fc65833). The refusal is one a
// person reads at a terminal: under 240 characters at the longest
// name a machine has, ending on a way that works, since a run on
// the machine itself leaves nothing.
#[tokio::test]
async fn a_run_leaves_for_another_machine_only_from_a_session_shown_to_be_its_realms_work() {
    let rows = [
        (Some(UNSHOWN[0].0), Some("s-harbour"), "not-shown"),
        (Some(UNSHOWN[2].0), Some("s-harbour"), "kept-home"),
        (None, None, "no-quest"),
        (None, Some("s-harbour"), "may-leave"),
    ];
    for (readme, session, answer) in rows {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let shared = skiff_beside_tern(&socket, readme).await;
        let _stops = Stops(shared.stopped.clone());
        let agent = By::Agent(crate::declared::Kind::Strict);
        let goes = answer == "may-leave";
        assert_eq!(
            shared.run_may_leave((agent, None), session, "tern"),
            if goes { Ok(()) } else { Err(not_sent("tern")) },
            "asked by {session:?} where its record says {answer}"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            [json!(["run", session.unwrap_or_default(), answer])],
            "and the day's record keeps the judge's answer either way"
        );
    }
    let (here, to) = ("s".repeat(34), "t".repeat(34));
    let longest = not_sent(&to).replace("skiff", &here);
    assert!(
        longest.len() < 240 && longest.ends_with(&format!("run it on {here} instead")),
        "{} characters at the longest names: {longest}",
        longest.len()
    );
}

// Where the judge is asked of a run: only of a session's own words
// leaving a person's machines. The person's own run is no
// session's words. One another machine asked left that machine
// before it came here. One sent to another of the person's own
// machines takes nothing off them, as a carry there takes nothing.
#[tokio::test]
async fn a_run_that_takes_no_sessions_words_off_a_persons_machines_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = skiff_beside_tern(&socket, Some(UNSHOWN[0].0)).await;
    let _stops = Stops(shared.stopped.clone());
    let agent = By::Agent(crate::declared::Kind::Strict);
    let unshown = Some("s-harbour");
    assert_eq!(
        (
            shared.run_may_leave((By::Person, None), None, "tern"),
            shared.run_may_leave((agent, Some("wren")), unshown, "tern"),
        ),
        (Ok(()), Ok(())),
        "the person's own run goes, and one another machine asked"
    );
    let now = jiff::Timestamp::now().as_millisecond();
    let linked = shared.store.mark_linked("tern", now);
    linked.expect("standing");
    assert_eq!(
        shared.run_may_leave((agent, None), unshown, "tern"),
        Ok(()),
        "and one to a machine this node holds as the person's own"
    );
    assert_eq!(
        judged_in(&socket.with_file_name("leaves")),
        Vec::<Value>::new(),
        "each with the judge asked nothing"
    );
}

// On a machine made to work nothing is asked, as of a carry: what
// runs there was started by the realm's own nodes or judged as it
// left another, and its store holds a quest's README only once its
// share has crossed.
#[tokio::test]
async fn a_machine_made_to_work_sends_on_a_run_the_judge_wasnt_asked_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = carries_itself::skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    machine.read_sessions();
    let agent = By::Agent(crate::declared::Kind::Fence);
    assert_eq!(
        (
            machine.run_may_leave((agent, None), Some("01b2"), "tern"),
            judged_in(&machine.carries.with_file_name("leaves")),
        ),
        (Ok(()), Vec::new()),
        "a worker that keeps which machine made it sends on the run of a session on a quest \
         whose README it doesn't hold"
    );
}

// The door itself: a run its node places on another machine is put
// to the judge before anything of it is said to a link, and one
// refused is told the judge's line and no other machine's words.
#[tokio::test]
async fn a_run_placed_on_another_machine_is_put_to_the_judge_before_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut shared = skiff_beside_tern(&socket, Some(UNSHOWN[0].0)).await;
    let _stops = Stops(shared.stopped.clone());
    // tern as a worker this node's link reached: a run is placed
    // there, and it is none of the person's own.
    let mut tern = fenced("tern", &["remote"]);
    tern.worker = true;
    shared.store.put_machine(&tern).expect("kept");
    let now = jiff::Timestamp::now().as_millisecond();
    let linked = shared.store.mark_linked("tern", now);
    linked.expect("standing");
    shared.vouched = Some(an_agent_of(Some("s-harbour")));
    let asked = Run {
        by: Some(By::Agent(crate::declared::Kind::Strict)),
        ..run_of("tern", "true")
    };
    let ran = shared.run(asked).await.map(drop);
    assert_eq!(
        (ran, judged_in(&socket.with_file_name("leaves"))),
        (
            Err(not_sent("tern")),
            vec![json!(["run", "s-harbour", "not-shown"])]
        ),
        "an unshown session's run for tern is refused by the judge, its answer kept"
    );
}

// An act that is fed carries its asker's input off the machine the
// session runs on, as a fed run does, so the same judge is asked
// before anything of it is said to a link. Its refusal ends on the
// ask that still works: the act is declared on the other machine
// alone, so nothing runs it here instead.
#[tokio::test]
async fn an_acts_input_for_another_machine_is_put_to_the_judge_before_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut shared = skiff_beside_tern(&socket, Some(UNSHOWN[0].0)).await;
    let _stops = Stops(shared.stopped.clone());
    // tern as none of the person's own, as the run above has it.
    let mut tern = fenced("tern", &["remote"]);
    tern.worker = true;
    shared.store.put_machine(&tern).expect("kept");
    let now = jiff::Timestamp::now().as_millisecond();
    let linked = shared.store.mark_linked("tern", now);
    linked.expect("standing");
    shared.vouched = Some(an_agent_of(Some("s-harbour")));
    let asked = json!({"Act": {"name": "posts-a-review", "on": "tern"}});
    let Ok(Request::Act(act)) = serde_json::from_value(asked) else {
        panic!("an act reads");
    };
    let fed = run::fed::Fed {
        command: Vec::new(),
        bytes: 8,
    };
    let asked = Run {
        fed: Some(Box::new(fed)),
        ..act.run()
    };
    let ran = shared.run(asked).await.map(drop);
    let not_fed = "skiff sends tern no input of this session: its node finds it on no hypha \
                   its realm shares, so its words stay and nothing is asked: ask the act \
                   without `--input`";
    assert_eq!(
        (ran, judged_in(&socket.with_file_name("leaves"))),
        (
            Err(not_fed.to_owned()),
            vec![json!(["run", "s-harbour", "not-shown"])]
        ),
        "an unshown session's input for tern's act is refused by the judge, its answer kept"
    );
    let (here, to) = ("s".repeat(34), "t".repeat(34));
    let longest = not_fed.replace("skiff", &here).replace("tern", &to);
    assert!(
        longest.len() < 240,
        "{} characters at the longest names: {longest}",
        longest.len()
    );
}
