//! A session regrown as its machine's node is asked: begun again as
//! pi's bare resume of it in the folder, the fence and on the model
//! its hold's line keeps, answered once it is present with how long
//! that took, and told so by the machine; and each ask that regrows
//! none. The ask is said as the JSON a client writes and the lines
//! are laid as JSON, as a node of any build reads either, and the
//! holder is a stand-in that says what it was given.

use super::agent_machines::answers;
use super::begins_again::{booted, judged, left_by_a_boot, line};
use super::*;
use crate::declared::Kind;

/// The node's own judgement that `by` asks, as a test hands it one.
fn judged_as(by: By) -> Arc<Vouched> {
    Arc::new(Vouched {
        by,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    })
}

/// Skiff's node over `dir` after a boot ([`booted`]), each ask of it
/// judged as asked by `by`, its steers laid in `dir`.
fn asked_by(dir: &Path, by: By) -> Shared<Memory> {
    let mut skiff = booted(dir);
    skiff.vouched = Some(judged_as(by));
    skiff.steers = dir.join("steer");
    skiff
}

/// Holds a session in `folder` as `id`, as [`holds_for_real`] does,
/// its record naming the command a regrow began it by, pi's bare
/// resume of `session`, as a holder's own record names what it was
/// given: laid before its socket answers, so the node never reads
/// the hold as one that resumes nothing.
fn holds_resuming(folder: &Path, id: &str, session: &str) -> LetGo {
    let (holder, program) = holds_running(folder, id, &["pi", "--session", session]);
    LetGo(vec![holder, program])
}

/// What skiff's node answers a regrow of `named`, with what its
/// holder was given where it began a hold, and what lets that hold
/// go. The hold is held for real once its holder is given it, and
/// `session` is said present as `address` from then, as its pi says
/// it once it has read its log.
async fn regrown(
    skiff: &Shared<Memory>,
    dir: &Path,
    named: &str,
    (session, address): (&str, &str),
) -> (Value, Vec<String>, LetGo) {
    let asking = answers(skiff, json!({"Regrow": {"session": named}}));
    tokio::pin!(asking);
    let given = dir.join("given");
    let started = tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                answered = &mut asking => break Err(answered),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            // Written whole beside it and renamed, so read whole.
            if let Ok(said) = fs::read_to_string(&given) {
                break Ok(said.lines().map(str::to_owned).collect::<Vec<_>>());
            }
        }
    })
    .await
    .expect("a regrow starts its session or answers");
    let words = match started {
        Ok(words) => words,
        Err(answered) => return (answered, Vec::new(), LetGo::default()),
    };
    fs::remove_file(&given).expect("what it was given is read once");
    let let_go = holds_resuming(&dir.join("held"), given_after(&words, "--id"), session);
    present(skiff, session, address);
    let answered = tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("a regrow answers once its session is present");
    (answered, words, let_go)
}

/// Why skiff's node regrows none of `named`, where it answers so
/// before it starts anything; else what it answered.
async fn refused(skiff: &Shared<Memory>, dir: &Path, named: &str) -> Result<String, Value> {
    let (answered, given, _let_go) = regrown(skiff, dir, named, ("s-none", "NONE01")).await;
    match answered["Err"].as_str() {
        Some(why) if given.is_empty() => Ok(why.to_owned()),
        _ => Err(json!({"answered": answered, "given": given})),
    }
}

/// Each steer waiting for `address` in `dir`'s inbox, as it was
/// written.
fn steered(dir: &Path, address: &str) -> Vec<Value> {
    let Ok(inbox) = fs::read_dir(dir.join("steer").join(address)) else {
        return Vec::new();
    };
    inbox
        .filter_map(Result::ok)
        .filter_map(|entry| fs::read(entry.path()).ok())
        .filter_map(|said| serde_json::from_slice(&said).ok())
        .collect()
}

/// Lays `lines`, each a JSON object, as the day `day` of the record a
/// harness keeps of its sessions' own ends, within the home skiff's
/// sessions launch as, which is `dir`'s `home` from then.
fn fallow_says(skiff: &mut Shared<Memory>, dir: &Path, day: &str, lines: &[Value]) {
    let home = dir.join("home");
    let folder = home.join(".local/state/pi/agentic-harness.pi/fallow");
    fs::create_dir_all(&folder).expect("the record's folder");
    let said: Vec<String> = lines.iter().map(|line| format!("{line}\n")).collect();
    let said = said.concat();
    fs::write(folder.join(format!("{day}.jsonl")), said).expect("its day");
    skiff.launches_home = Some(home);
}

// On 16 December 2026 a lead session was begun again by a bare
// `pi --session ID` in its account's home, stood at a question on a
// terminal nobody had, and took root's hands three times to bring
// back. The node kept, in the line of its hold, the folder, the fence
// and the model it ran with: asked, it begins the session again by
// those, whoever asks, and answers once the session is present.
#[tokio::test]
async fn a_session_gone_is_regrown_by_its_line_and_answered_once_present_and_told_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let ran = json!({"ran": "none", "quest": "QEST-20261216-GONE01",
                     "flags": ["--model", "anthropic/claude-opus-5"]});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-gone", "GONE01"), &ran);

    let its = ("s-gone", "GONE01");
    let (answered, given, _let_go) = regrown(&skiff, dir.path(), "gone01", its).await;

    let regrew = &answered["Ok"]["Regrew"];
    assert!(regrew.is_object(), "it is regrown: {answered}");
    assert_eq!(
        given[given.len().saturating_sub(5)..],
        [
            "pi",
            "--session",
            "s-gone",
            "--model",
            "anthropic/claude-opus-5"
        ],
        "pi's bare resume on the model it ran on, and no other word: {given:?}"
    );
    let harbour = dir.path().join("harbour").display().to_string();
    assert!(
        given.contains(&harbour),
        "in the folder its line keeps: {given:?}"
    );
    let held = given_after(&given, "--id");
    assert_eq!(
        (
            &regrew["session"],
            &regrew["address"],
            &regrew["started"]["held"]
        ),
        (&json!("s-gone"), &json!("GONE01"), &json!(held)),
        "the same session, by its address, in the hold begun: {answered}"
    );
    assert_eq!(
        (regrew.get("ended"), regrew["took_ms"].is_u64()),
        (None, true),
        "no hold was ended for it, and it says how long it took: {answered}"
    );
    // The new hold's line is laid of the old one, which is taken away.
    let laid = line(dir.path(), held).expect("the new hold's line is kept");
    assert_eq!(
        (
            &laid["session"],
            &laid["address"],
            &laid["quest"],
            &laid["ran"]
        ),
        (
            &json!("s-gone"),
            &json!("GONE01"),
            &json!("QEST-20261216-GONE01"),
            &json!("none")
        ),
        "the line of the hold begun says what the old one said: {laid}"
    );
    assert_eq!(
        line(dir.path(), "a1"),
        None,
        "and the line of the hold it stood in is taken away"
    );
    // It is told so, once, by the machine.
    let told = steered(dir.path(), "GONE01");
    let [told] = told.as_slice() else {
        panic!("it is told once that it was regrown: {told:?}");
    };
    let text = told["text"].as_str().unwrap_or_default();
    assert_eq!(
        (&told["from"], &told["act"]),
        (&json!("machine"), &json!("regrown")),
        "by the machine, saying what it tells of: {told}"
    );
    assert!(
        text.contains("regrew you")
            && text.contains("asked by the person")
            && text.contains(&format!("the hold {held}"))
            && text.contains("no hold here held you any more"),
        "that it was regrown, at whose asking and into which hold: {text}"
    );
}

// A session regrown on a worker machine, whose row named the cell
// that asked for it, named none once it was present again: the
// regrow's start is the node's own, in a new hold, and it named
// nobody. The line keeps who asked for the session's cell, so the
// row names them in the hold begun and that hold's line keeps the
// word, laid of the old one before the session stands there.
#[tokio::test]
async fn a_session_regrown_names_the_maker_its_line_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let maker = json!({"cell": "OSPREY"});
    let made = json!({"ran": "none", "made_by": maker});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-gone", "GONE01"), &made);

    let its = ("s-gone", "GONE01");
    let (answered, given, _let_go) = regrown(&skiff, dir.path(), "GONE01", its).await;

    let held = given_after(&given, "--id");
    assert_eq!(
        answered["Ok"]["Regrew"]["started"]["held"],
        json!(held),
        "it is regrown: {answered}"
    );
    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), its, held, &none);
    judged(&skiff).await;
    let rows = skiff.lock().state.sessions();
    let row = rows.iter().find(|one| easing::id(one) == "s-gone");
    let row = serde_json::to_value(row).expect("a row in JSON");
    assert_eq!(
        (&row["held"], &row["made_by"]),
        (&json!(held), &maker),
        "its row names who asked for its cell in the hold begun: {row}"
    );
    let laid = line(dir.path(), held).expect("the new hold's line is kept");
    assert_eq!(laid["made_by"], maker, "as that hold's line does: {laid}");
}

// A regrow begins a session by what a line says of it and nothing
// else, so it says why where no one line does: none names it here,
// its node is another machine's that no link reaches, or two holds
// each keep it.
#[tokio::test]
async fn a_regrow_names_one_line_kept_here_or_says_why_none_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);

    let none = refused(&skiff, dir.path(), "LOST01").await;
    assert_eq!(
        none.as_deref(),
        Ok(
            "skiff keeps no line of a hold that held LOST01, so nothing here says where it \
             began: a line stands while its hold lies and for a day past an end nobody \
             asked. `mycelium sessions` lists what is here"
        ),
        "a session no line names"
    );

    let afar = json!({"session": "s-far", "addresses": ["FAR001"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    (skiff.store.put_presence("s-far", "tern", &afar)).expect("tern's session is kept");
    skiff.read_sessions();
    let elsewhere = refused(&skiff, dir.path(), "FAR001").await;
    assert_eq!(
        elsewhere.as_deref(),
        Ok(
            "FAR001 is a session of tern, whose node wasn't asked: no link reaches tern \
             now. Ask it there"
        ),
        "a session of another machine that no link reaches"
    );

    let ran = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "b1", ("s-twin", "TWIN01"), &ran);
    left_by_a_boot(&skiff, dir.path(), "b2", ("s-twin", "TWIN01"), &ran);
    let twice = refused(&skiff, dir.path(), "s-twin").await;
    assert_eq!(
        twice.as_deref(),
        Ok(
            "the lines of the holds b1 and b2 each keep s-twin as theirs, and nothing here \
             tells which it stood in, so it is regrown by neither"
        ),
        "a session two holds' lines each keep"
    );
}

// One cell lives once: a session that is present is regrown by
// nothing, as a boot's own return begins none that lives.
#[tokio::test]
async fn a_session_that_is_present_is_regrown_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    left_by_a_boot(
        &skiff,
        dir.path(),
        "c1",
        ("s-here", "HERE01"),
        &json!({"ran": "none"}),
    );
    present(&skiff, "s-here", "HERE01");

    let lives = refused(&skiff, dir.path(), "HERE01").await;

    let why = lives.as_deref().unwrap_or_default();
    assert!(
        why.starts_with("s-here isn't regrown: "),
        "a session present here: {lives:?}"
    );
    assert!(line(dir.path(), "c1").is_some(), "and its line stands");
}

// 38740U's record, 16 December 2026: a session that ends itself says
// so in a line of its harness's own keeping, and takes it back in a
// later one where words came to it before its turn was over. A
// session that quit as it was asked to is begun again by no regrow.
// Any command of its account may write there, so a line refuses and
// proves nothing; and an end older than its hold is one a hand began
// it again after.
#[tokio::test]
async fn a_session_that_ended_itself_is_regrown_by_nothing_unless_it_took_that_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_by(dir.path(), By::Person);
    // Each hold began at 05:00:00Z on 9 December.
    let ran = json!({"ran": "none"});
    let end = |session: &str, at: &str, by: &str| {
        json!({"kind": "end", "session": session, "cell": "ANY001", "at": at, "by": by,
               "asker": "nobody", "open": 0})
    };
    let carried_on = |session: &str, at: &str| {
        json!({"kind": "carried-on", "session": session, "cell": "ANY001", "at": at,
               "why": "words came to it before its turn was over"})
    };
    let said = [
        end("s-quit", "2026-12-09T06:05:02.510Z", "itself"),
        json!({"kind": "fallow", "session": "s-quit", "at": "2026-12-09T06:05:03.000Z"}),
        end("s-back", "2026-12-09T06:05:02.510Z", "itself"),
        carried_on("s-back", "2026-12-09T06:05:02.557Z"),
        end("s-cut", "2026-12-09T06:05:02.510Z", "the person"),
        "not a line of JSON".into(),
    ];
    fallow_says(&mut skiff, dir.path(), "2026-12-09", &said);
    let before = [end("s-old", "2026-12-08T23:59:59.000Z", "itself")];
    fallow_says(&mut skiff, dir.path(), "2026-12-08", &before);
    left_by_a_boot(&skiff, dir.path(), "d1", ("s-quit", "QUIT01"), &ran);
    left_by_a_boot(&skiff, dir.path(), "d2", ("s-back", "BACK01"), &ran);
    left_by_a_boot(&skiff, dir.path(), "d3", ("s-cut", "CUT001"), &ran);
    left_by_a_boot(&skiff, dir.path(), "d4", ("s-old", "OLD001"), &ran);

    let quit = refused(&skiff, dir.path(), "QUIT01").await;
    assert_eq!(
        quit.as_deref(),
        Ok(
            "s-quit isn't regrown: it ended itself at 2026-12-09T06:05:02.51Z, as the record \
             its harness keeps of such ends says, and has taken that back in no line since. \
             A session that quit as it was asked to is begun again by its person alone"
        ),
        "a session whose newest line of an end is its own"
    );
    for (its, why) in [
        (("s-back", "BACK01"), "one that took its end back since"),
        (("s-cut", "CUT001"), "one another ended"),
        (("s-old", "OLD001"), "one whose end is older than its hold"),
    ] {
        let (answered, _, _let_go) = regrown(&skiff, dir.path(), its.1, its).await;
        assert_eq!(
            answered["Ok"]["Regrew"]["session"],
            json!(its.0),
            "{why} is regrown: {answered}"
        );
    }
}

// A hold ended as asked is one somebody meant gone: its session is
// regrown by nothing, while one whose hold ended by itself is.
#[tokio::test]
async fn a_session_whose_hold_was_ended_as_asked_is_regrown_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let ran = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "e1", ("s-asked", "ASKD01"), &ran);
    left_by_a_boot(&skiff, dir.path(), "e2", ("s-fell", "FELL01"), &ran);
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the held folder");
    for (id, asked) in [("e1", true), ("e2", false)] {
        let ended = json!({"id": id, "command": ["pi"], "since": "2026-12-09T05:00:00Z",
                           "at": "2026-12-09T07:00:00Z", "signal": 15, "asked": asked});
        fs::write(held.join(format!("{id}.ended")), ended.to_string()).expect("its end");
    }

    let asked = refused(&skiff, dir.path(), "ASKD01").await;
    assert_eq!(
        asked.as_deref(),
        Ok(
            "s-asked isn't regrown: its hold e1 was ended as asked at 2026-12-09T07:00:00Z, \
             so whoever ended it meant it gone"
        ),
        "a session whose hold was ended as asked"
    );
    let its = ("s-fell", "FELL01");
    let (answered, _, _let_go) = regrown(&skiff, dir.path(), "FELL01", its).await;
    assert_eq!(
        answered["Ok"]["Regrew"]["session"],
        json!("s-fell"),
        "one whose hold ended unasked is regrown: {answered}"
    );
}

// VTE40Q's bound, 16 December 2026: a session that keeps going is
// looked at, never begun in a loop. The node counts each regrow it
// sets out on, whatever comes of it, and refuses the fourth within
// the hour, saying when the next may be asked.
#[tokio::test]
async fn a_session_is_regrown_three_times_an_hour_and_the_fourth_ask_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    left_by_a_boot(
        &skiff,
        dir.path(),
        "f1",
        ("s-loop", "LOOP01"),
        &json!({"ran": "none"}),
    );
    let its = ("s-loop", "LOOP01");
    let gone = json!({"session": "s-loop", "addresses": ["LOOP01"], "groups": []});

    // It is regrown and goes again, its hold with it, three times.
    for nth in ["first", "second", "third"] {
        let (answered, given, let_go) = regrown(&skiff, dir.path(), "LOOP01", its).await;
        assert!(
            answered["Ok"]["Regrew"].is_object(),
            "the {nth}: {answered}"
        );
        let held = given_after(&given, "--id").to_owned();
        drop(let_go);
        for kept in ["json", "sock"] {
            let _ = fs::remove_file(dir.path().join("held").join(format!("{held}.{kept}")));
        }
        skiff.store.start_here("s-loop", gone.clone(), false);
        skiff.read_sessions();
    }

    let fourth = refused(&skiff, dir.path(), "LOOP01").await;
    let why = fourth.as_deref().unwrap_or_default();
    assert!(
        why.starts_with(
            "s-loop isn't regrown: this node set out to regrow it 3 times within the hour, \
             and a session that keeps going is looked at before it is begun once more. The \
             next may be asked after "
        ),
        "the fourth within the hour: {fourth:?}"
    );
}

// A cell may ask a regrow each four seconds of a session whose
// folder its node can't begin in. The first ends its hold; those
// after end none and begin none, and until this spent the hour's
// three all the same, so the ask made once the folder is mended
// was refused for an hour. A regrow that ends no hold and begins
// none thrashes nothing: it is none of the three.
#[tokio::test]
async fn a_regrow_that_ends_no_hold_and_begins_none_is_none_of_the_hours_three() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let gone = dir.path().join("gone");
    let sunk = json!({"ran": "none", "folder": gone, "cwd": gone});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-sunk", "SUNK01"), &sunk);

    let lacking = format!("s-sunk isn't regrown: {}", start::no_folder("skiff", &gone));
    for nth in ["first", "second", "third", "fourth"] {
        let refused = refused(&skiff, dir.path(), "SUNK01").await;
        assert_eq!(
            refused,
            Ok(lacking.clone()),
            "the {nth} is refused for its folder, and counted as no regrow"
        );
    }
}

// The same day's refusal said the machine had no such folder. It
// had: the folder lay in a tree only its sessions' account could
// enter, so the node's own account, which the holder of a start
// runs as, couldn't look at it. A session the node begins again in
// a folder closed to it is refused as closed, naming the folder
// that stops the node and whose it is to open.
#[tokio::test]
async fn a_regrow_in_a_folder_closed_to_the_node_names_what_stops_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let top = dir.path().join("shut");
    let within = top.join("in");
    fs::create_dir_all(&within).expect("its folder");
    let shut = json!({"ran": "none", "folder": dir.path(), "cwd": within});
    left_by_a_boot(&skiff, dir.path(), "c1", ("s-shut", "SHUT01"), &shut);
    let opens = format!(
        "s-shut isn't regrown: skiff can't begin this in {}, since its node holds it as \
         account ",
        within.display()
    );
    // A regrow names no folder, so its refusal ends on no asking
    // again that names one: on what mends it and whose that is.
    let ends = format!(
        ", which can't enter {top}; it is begun once {top} is opened to that account on \
         skiff, which is for whoever keeps skiff to bring about: {}",
        crate::acts::TELLS,
        top = top.display()
    );

    fs::set_permissions(&top, fs::Permissions::from_mode(0o000)).expect("it is closed");
    let refused = refused(&skiff, dir.path(), "SHUT01").await;
    fs::set_permissions(&top, fs::Permissions::from_mode(0o700)).expect("it is opened");
    // The system's account enters every folder, so nothing is closed
    // to a node that runs as it.
    if !rustix::process::geteuid().is_root() {
        let said = refused.unwrap_or_else(|regrew| format!("it was regrown: {regrew}"));
        assert!(
            said.starts_with(&opens) && said.ends_with(&ends),
            "as closed to the node, never as a folder the machine hasn't: {said}"
        );
    }
}

// VTE40Q's bound, the same day: a session that runs strictly fenced
// reads strangers' text, so nothing it asks ends a hold or begins a
// session. One in the agent fence asks as the person does.
#[tokio::test]
async fn a_regrow_asked_by_a_strictly_fenced_session_is_refused_and_a_fenced_one_is_heard() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_by(dir.path(), By::Agent(Kind::Strict));
    left_by_a_boot(
        &skiff,
        dir.path(),
        "g1",
        ("s-gone", "GONE01"),
        &json!({"ran": "none"}),
    );

    let strict = refused(&skiff, dir.path(), "GONE01").await;
    assert_eq!(
        strict.as_deref(),
        Ok(
            "a session that runs strictly fenced regrows none: it may read text a stranger \
             wrote, so nothing it asks ends a hold. Tell the cell that started you which \
             session is gone, as a finding"
        ),
        "asked by a strictly fenced session"
    );
    assert!(line(dir.path(), "g1").is_some(), "and its line stands");

    skiff.vouched = Some(judged_as(By::Agent(Kind::Fence)));
    let its = ("s-gone", "GONE01");
    let (answered, _, _let_go) = regrown(&skiff, dir.path(), "GONE01", its).await;
    assert_eq!(
        answered["Ok"]["Regrew"]["session"],
        json!("s-gone"),
        "asked by a fenced session: {answered}"
    );
}

// A security reader's row, 16 December 2026: a boot's return of a
// session that ran in no fence is the node's own and no stop holds
// it, but a regrow is asked, and a cell that asks one while the
// person has stopped agents' starts would begin a session at a time
// of its choosing. So the stop holds every regrow but the person's.
#[tokio::test]
async fn the_persons_stop_of_agents_starts_holds_every_regrow_but_the_persons_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_by(dir.path(), By::Agent(Kind::Fence));
    let its = ("s-open", "OPEN01");
    left_by_a_boot(&skiff, dir.path(), "h1", its, &json!({"ran": "none"}));
    skiff.starts.stop().expect("agents' starts are stopped");

    let held = refused(&skiff, dir.path(), "OPEN01").await;
    assert_eq!(
        held.as_deref(),
        Ok(
            "s-open isn't regrown: a cell asks this regrow, so it is an agent's start, and \
             the person has stopped agents' starts or whether they did can't be read. It \
             waits for `mycelium starts resume`, which is the person's"
        ),
        "asked by a cell, of a session that ran in no fence"
    );
    assert!(line(dir.path(), "h1").is_some(), "and its line stands");

    skiff.vouched = Some(judged_as(By::Person));
    let (answered, _, _let_go) = regrown(&skiff, dir.path(), "OPEN01", its).await;
    assert_eq!(
        answered["Ok"]["Regrew"]["session"],
        json!("s-open"),
        "asked by the person, the stop standing: {answered}"
    );
}

// The wire's keeper's row, the same day: what an ask names is
// bounded where its type says, and one past it is refused whole. A
// session's id is 36 bytes and an address fewer, so a name of none
// or of more than 128 is looked for in no line.
#[tokio::test]
async fn a_regrow_that_names_no_session_or_one_past_128_bytes_is_refused_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    for (named, bytes) in [(String::new(), 0), ("A".repeat(129), 129)] {
        let long = refused(&skiff, dir.path(), &named).await;
        assert_eq!(
            long,
            Ok(format!(
                "a regrow names one session, by its id or its address, in 1 to 128 bytes, \
                 and this one is {bytes} bytes long: nothing was looked for"
            )),
            "a name of {bytes} bytes"
        );
    }
    let most = refused(&skiff, dir.path(), &"A".repeat(128)).await;
    assert!(
        most.as_deref()
            .is_ok_and(|why| why.starts_with("skiff keeps no line of a hold that held AAAA")),
        "a name of 128 bytes is looked for: {most:?}"
    );
}

/// Lays aside in `dir` the line of the hold `id`, which held the
/// session `its` names by id and address, in `dir`'s harbour in no
/// fence and ended at `ended` with nobody asking, as a look does once
/// the machine has outlived that end: the line an earlier boot left
/// ([`left_by_a_boot`]), said as one laid aside.
fn laid_aside(
    skiff: &Shared<Memory>,
    dir: &Path,
    id: &str,
    its: (&str, &str),
    ended: jiff::Timestamp,
) {
    let more = json!({"ran": "none", "ended": ended.to_string()});
    left_by_a_boot(skiff, dir, id, its, &more);
    let folder = dir.join("comes-back");
    fs::rename(
        folder.join(format!("{id}.json")),
        folder.join(format!("{id}.past")),
    )
    .expect("its line, aside");
}

/// Whether `dir` keeps the line of the hold `id` laid aside.
fn aside(dir: &Path, id: &str) -> bool {
    dir.join("comes-back").join(format!("{id}.past")).exists()
}

// The hold of 16 December's lead session might as well have ended:
// a pi that gives up at a question nobody answers ends its hold with
// nobody asking, the look two minutes on took its line, and from
// then nothing on the machine said where the session had begun. So
// that look lays the line aside in place of taking it: no boot and
// no look begins a session by it, and a regrow asked within the day
// takes it back and begins the session where it says.
#[tokio::test]
async fn a_line_its_machine_outlived_is_laid_aside_and_regrown_by_when_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let boot = store::folders::boot_id().expect("this boot's id");
    let now = jiff::Timestamp::now();
    let ended = (now - jiff::SignedDuration::from_mins(3)).to_string();
    let its = ("s-past", "PAST01");
    let said = json!({"boot": boot, "ran": "none", "ended": ended});
    left_by_a_boot(&skiff, dir.path(), "p1", its, &said);

    // Read before the look, which reads the node's state itself.
    let sessions = skiff.lock().state.sessions();
    for look in ["the look that outlives its end", "and the look after"] {
        skiff.keep_holds(&sessions, now);
        assert_eq!(
            (line(dir.path(), "p1"), aside(dir.path(), "p1")),
            (None, true),
            "{look}: no line a boot or a look reads, and one laid aside"
        );
    }
    let laid: Value = fs::read(dir.path().join("comes-back").join("p1.past"))
        .ok()
        .and_then(|laid| serde_json::from_slice(&laid).ok())
        .expect("what is laid aside reads as a line");
    assert_eq!(
        (&laid["session"], &laid["ended"], &laid["folder"]),
        (
            &json!("s-past"),
            &json!(ended),
            &json!(dir.path().join("harbour"))
        ),
        "it says what the line said, and when its hold ended: {laid}"
    );

    let (answered, given, _let_go) = regrown(&skiff, dir.path(), "PAST01", its).await;
    assert_eq!(
        answered["Ok"]["Regrew"]["session"],
        json!("s-past"),
        "asked within the day: {answered}"
    );
    let harbour = dir.path().join("harbour").display().to_string();
    assert!(given.contains(&harbour), "in its line's folder: {given:?}");
    let held = given_after(&given, "--id");
    assert!(
        line(dir.path(), held).is_some_and(|new| new["session"] == json!("s-past")),
        "the hold begun keeps its line"
    );
    assert_eq!(
        (line(dir.path(), "p1"), aside(dir.path(), "p1")),
        (None, false),
        "and nothing is kept of the old one, aside or not"
    );
}

// What is laid aside is believed as a line is, only where no other
// account could have written it; and it is no store that grows: one
// goes a day after its hold ended, as a line names its session
// again, where it doesn't read, and the oldest past 256.
#[tokio::test]
async fn a_line_laid_aside_is_believed_as_the_nodes_own_alone_and_goes_within_a_day() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let now = jiff::Timestamp::now();
    let ago = |seconds: i64| now - jiff::SignedDuration::from_secs(seconds);
    let folder = dir.path().join("comes-back");

    laid_aside(&skiff, dir.path(), "w1", ("s-open", "OPEN01"), ago(600));
    fs::set_permissions(folder.join("w1.past"), fs::Permissions::from_mode(0o666))
        .expect("another account may write it");
    let none = refused(&skiff, dir.path(), "OPEN01").await;
    assert_eq!(
        none.as_deref(),
        Ok(
            "skiff keeps no line of a hold that held OPEN01, so nothing here says where it \
             began: a line stands while its hold lies and for a day past an end nobody \
             asked. `mycelium sessions` lists what is here"
        ),
        "one another account could have written is no line"
    );
    fs::remove_file(folder.join("w1.past")).expect("it is taken away by hand");

    laid_aside(
        &skiff,
        dir.path(),
        "d1",
        ("s-day", "DAY001"),
        ago(25 * 3600),
    );
    laid_aside(&skiff, dir.path(), "d2", ("s-named", "NAMED1"), ago(3600));
    left_by_a_boot(&skiff, dir.path(), "n2", ("s-named", "NAMED1"), &json!({}));
    laid_aside(&skiff, dir.path(), "d3", ("s-hour", "HOUR01"), ago(3600));
    fs::write(folder.join("d4.past"), "no line").expect("one that doesn't read");
    let sessions = skiff.lock().state.sessions();
    skiff.keep_holds(&sessions, now);
    let stand = ["d1", "d2", "d3", "d4"].map(|id| aside(dir.path(), id));
    assert_eq!(
        stand,
        [false, false, true, false],
        "a day old, named by a line, an hour old, unread"
    );

    for older in 0..257_i64 {
        let its = (format!("s-m{older}"), format!("M{older:05}"));
        let (id, ended) = (format!("m{older}"), ago(7200 + older));
        laid_aside(&skiff, dir.path(), &id, (&its.0, &its.1), ended);
    }
    skiff.keep_holds(&sessions, now);
    let kept = fs::read_dir(&folder)
        .expect("the folder is listed")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|kind| kind == "past"))
        .count();
    let ends = ["d3", "m0", "m254", "m255", "m256"].map(|id| aside(dir.path(), id));
    assert_eq!(
        (kept, ends),
        (256, [true, true, true, false, false]),
        "of 258 the two that ended first go"
    );
}

mod carried;
mod laid_before;
mod under_way;
