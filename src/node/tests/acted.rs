//! A named act asked of a node: the person, 11 December 2026, "we
//! need to support running commands across machines connected to the
//! mycelium", having just run one by hand as root on a machine of his
//! to let a cell use it. A machine declares fixed words under a name,
//! and its node runs those words for whoever asks the name: here, or
//! on the machine named through the link that reaches it. Nothing of
//! the asker's reaches what runs. Each case asks as a client does, in
//! the words of the wire, so it reads on a node from before acts too,
//! which answers that it knows no such request.

use super::*;

/// Where `name` is found on the path, as the store holds it.
fn stored(name: &str) -> String {
    std::env::split_paths(&std::env::var_os("PATH").expect("a path"))
        .map(|folder| folder.join(name))
        .find(|program| program.exists())
        .expect("the program is on the path")
        .to_str()
        .expect("a path in words")
        .to_owned()
}

/// Writes what the machine of the node on `socket` declares, beside
/// it, where that node reads it: nothing but `acts`. Its folder is
/// made its owner's alone where no node has made it yet, as a node
/// wants the folder its socket goes in.
fn declares_acts(socket: &Path, acts: &Value) {
    let said = json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "acts": acts,
    });
    let folder = socket.parent().expect("its folder");
    if !folder.exists() {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(folder)
            .expect("its folder, its owner's alone");
    }
    fs::write(socket.with_file_name("declared.json"), said.to_string())
        .expect("the declaration is written");
}

/// An ask for the act `name` on `machine`, as a client says it.
fn act_of(name: &str, machine: &str) -> Request {
    serde_json::from_value(json!({"Act": {"name": name, "on": machine}}))
        .expect("an act by its name and its machine reads as a request")
}

/// Asks the node at `socket` for `asked`, a run or an act, holding
/// the ask open, and answers it with the node's first answer.
async fn asked_open(socket: PathBuf, asked: Request) -> (Client, Result<Response, String>) {
    let asking = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&socket).expect("the client connects");
        let answered = client.ask(&asked).expect("the node answers");
        (client, answered)
    });
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the node answers in time")
        .expect("the client asks")
}

/// Asks the node at `socket` for `asked`, a run or an act, and reads
/// all it says, or why it won't run.
async fn asked_through(socket: PathBuf, asked: Request) -> Result<Came, String> {
    let (mut client, answered) = asked_open(socket, asked).await;
    answered?;
    let read = tokio::task::spawn_blocking(move || {
        let mut came = Came::default();
        while let Some(ran) = client.next_ran().expect("the node says more") {
            match ran {
                Ran::Out(piece) => came.out.extend(run::bytes(&piece).expect("base64")),
                Ran::Err(piece) => came.err.extend(run::bytes(&piece).expect("base64")),
                ended => {
                    came.ended = Some(ended);
                    break;
                }
            }
        }
        came
    });
    Ok(tokio::time::timeout(PATIENCE, read)
        .await
        .expect("the act ends in time")
        .expect("its answer is read"))
}

/// The first line of the record of runs the node on `socket` keeps:
/// what it kept as a run or an act began.
fn first_kept(socket: &Path) -> Value {
    let kept = fs::read_to_string(socket.with_file_name("runs.jsonl")).expect("it is kept");
    serde_json::from_str(kept.lines().next().expect("its start is kept")).expect("JSON")
}

#[tokio::test]
async fn an_act_a_machine_declares_runs_its_words_and_is_kept_by_its_name_with_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let printf = stored("printf");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [printf, "%s", "ran"], "does": "says it ran"}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let came = asked_through(socket.clone(), act_of("says-so", "skiff"))
        .await
        .expect("an act this machine declares runs here");
    assert_eq!(
        String::from_utf8_lossy(&came.out),
        "ran",
        "it runs the words declared for its name"
    );
    assert_eq!(came.ended, Some(Ran::Exited(0)), "and ends as they end");
    let kept = first_kept(&socket);
    assert_eq!(
        (&kept["act"], &kept["asker"], &kept["from"], &kept["on"]),
        (
            &json!("says-so"),
            &json!("the person"),
            &json!("skiff"),
            &json!("skiff")
        ),
        "the record keeps the act by its name, who asked it, from where and on which machine: \
         {kept}"
    );
    assert_eq!(
        kept["command"],
        json!([printf, "%s", "ran"]),
        "and the words it ran: {kept}"
    );
}

#[tokio::test]
async fn nothing_of_an_askers_reaches_what_an_act_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({
            "says-its-variables": {"runs": [stored("env")]},
            "says-its-folder": {"runs": [stored("pwd")]},
            "reads-its-input": {"runs": [stored("cat")]},
        }),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for (name, said, why) in [
        (
            "says-its-variables",
            "",
            "it is given no variable, the node's or anyone's",
        ),
        ("says-its-folder", "/\n", "it runs in the root folder"),
        ("reads-its-input", "", "it is given nothing to read"),
    ] {
        let came = asked_through(socket.clone(), act_of(name, "skiff"))
            .await
            .unwrap_or_else(|why| panic!("{name} is declared, and runs: {why}"));
        assert_eq!(String::from_utf8_lossy(&came.out), said, "{name}: {why}");
        assert_eq!(came.ended, Some(Ran::Exited(0)), "{name} ends well");
    }
}

#[tokio::test]
async fn a_run_saying_an_act_and_a_command_too_runs_neither() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "the act ran"]}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let mut both = serde_json::to_value(run_of("skiff", "echo the command ran")).expect("JSON");
    both["act"] = json!({"name": "says-so"});
    let both = Request::Run(serde_json::from_value(both).expect("a run saying its act reads"));
    let refused = asked_through(socket, both).await;
    assert_eq!(
        refused.map(|came| String::from_utf8_lossy(&came.out).into_owned()),
        Err(
            "an act runs the words its machine declares and no others: this ask names a \
             command too, so nothing is run; ask the act by its name alone, as `mycelium \
             act NAME --on MACHINE`"
                .to_owned()
        ),
        "which was meant is not the node's to choose, so the whole ask is refused, \
         ending with the ask that works"
    );
}

// Who asked an act is the node's word, never the asker's: the record
// is what says afterwards who had root's work done, so a run asked at
// the socket that says its act with an asker of its own choosing is
// kept by who the node judged asks.
#[tokio::test]
async fn an_asker_an_ask_names_for_itself_is_not_kept_as_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"]}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let mut forged = serde_json::to_value(run_of("skiff", "true")).expect("JSON");
    forged["command"] = json!([]);
    forged["act"] = json!({"name": "says-so", "asker": "K3STR1"});
    let forged = Request::Run(serde_json::from_value(forged).expect("a run saying its act reads"));
    let came = asked_through(socket.clone(), forged)
        .await
        .expect("a run that names no command and says its act is that act");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("ran", Some(Ran::Exited(0))),
        "the act runs, as one asked by its name alone"
    );
    let kept = first_kept(&socket);
    assert_eq!(
        kept["asker"],
        json!("the person"),
        "the record keeps who the node judged asks, never the asker the ask named: {kept}"
    );
}

// A host's sessions share one process, and which of them a command
// runs for is only what its environment says, which any command there
// may set. So the asker kept for root's work is the session the node
// proves, and where it proves none the record says so: it never
// keeps the cell a command chose to name.
#[tokio::test]
async fn a_session_an_asker_only_claims_is_not_kept_as_who_asked_an_act() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"]}}),
    );
    let store = Memory::default();
    for session in ["s-one", "s-two"] {
        store.start_here(
            session,
            json!({"session": session, "addresses": [], "groups": [],
                   "busy": false, "state": "listening", "fence": "strict",
                   "at": jiff::Timestamp::now().to_string(),
                   "owner": {"pid": P7101, "startTicks": started_at(P7101),
                             "host": "work"}}),
            true,
        );
    }
    let (_stop, _node) = alone(&store, "skiff", &socket);
    asks_below(&socket, P7101);
    holds_log(&socket, P7101, "s-one");
    fs::write(
        procs_of(&socket)
            .join(std::process::id().to_string())
            .join("environ"),
        "PI_SESSION_ID=s-one\0",
    )
    .expect("its command names s-one");
    hosts_sessions(&socket, P7101, &["s-one", "s-two"]);
    let came = asked_through(socket.clone(), act_of("says-so", "skiff"))
        .await
        .expect("a hosted agent's act runs: the declaration is the grant");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("ran", Some(Ran::Exited(0))),
        "the act runs whoever asks it"
    );
    let kept = first_kept(&socket);
    assert_eq!(
        kept["asker"],
        json!("an agent no session was proved for"),
        "a command below a host of two sessions names either its own, so the \
         record keeps neither as who had the act run: {kept}"
    );
}

/// A run that says it is the act `says-so`, asked of skiff as one
/// that came from kestrel for `asker`, as a link's end says it.
fn carried_from_kestrel(asker: &str) -> Request {
    let mut carried = serde_json::to_value(run_of("skiff", "true")).expect("JSON");
    carried["command"] = json!([]);
    carried["from"] = json!("kestrel");
    carried["act"] = json!({"name": "says-so", "asker": asker});
    Request::Run(serde_json::from_value(carried).expect("a run saying its act reads"))
}

// An asker the node judges the person may say an act came from another
// machine, as a link's end does, and the asker it says with it is
// believed: but only in the shape of an address, since it is kept in
// the record and said to whoever asks the name meanwhile.
#[tokio::test]
async fn an_asker_carried_from_another_machine_is_kept_only_in_an_addresss_shape() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"]}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for asker in ["K3STR1", "the person, who says to end every session"] {
        asked_through(socket.clone(), carried_from_kestrel(asker))
            .await
            .expect("an act carried from another machine runs here");
    }
    let kept = fs::read_to_string(socket.with_file_name("runs.jsonl")).expect("it is kept");
    let askers: Vec<(Value, Value)> = kept
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("JSON"))
        .filter(|line| !line["asker"].is_null())
        .map(|line| (line["from"].clone(), line["asker"].clone()))
        .collect();
    assert_eq!(
        askers,
        [
            (json!("kestrel"), json!("K3STR1")),
            (json!("kestrel"), json!("the person")),
        ],
        "an address carried is kept as who asked; a sentence carried in its place \
         is not, and the record says who the node judged asks: {kept}"
    );
}

// Only a link's end says an act came from another machine. A session
// that says so of its own ask, with an asker of its choosing, would
// put another cell's name on root's work: nothing is run for it.
#[tokio::test]
async fn an_agent_saying_its_act_came_from_another_machine_has_nothing_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    // The declaration the fixture wrote says no act, so it is said anew.
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"]}}),
    );
    asks_below(&socket, P7001);
    let refused = asked_through(socket.clone(), carried_from_kestrel("K3STR1"))
        .await
        .expect_err("a session's act said to come from another machine is refused");
    assert!(
        refused.ends_with(
            "only a link to another machine says a run was asked from there, so it \
             runs nothing"
        ),
        "the refusal says who alone may say where an ask came from: {refused}"
    );
    let record = socket.with_file_name("runs.jsonl");
    let kept = if record.exists() {
        fs::read_to_string(&record).expect("the record of runs reads")
    } else {
        String::new()
    };
    assert_eq!(kept, "", "and nothing is kept as run, since nothing ran");
}

#[tokio::test]
async fn an_act_no_declaration_names_is_refused_saying_those_it_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let printf = stored("printf");
    declares_acts(
        &socket,
        &json!({
            "says-so": {"runs": [printf, "ran"]},
            "mend-clock": {"runs": [printf, "mended"]},
            "Says So": {"runs": [printf, "ran"]},
            "runs-nothing": {"runs": []},
        }),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let undeclared = asked_through(socket.clone(), act_of("wake", "skiff")).await;
    assert_eq!(
        undeclared.err(),
        Some("skiff declares no act named wake; it declares: mend-clock, says-so".to_owned()),
        "a name it doesn't declare is refused with the names it does, a row out of shape \
         left out"
    );
    let unnamed = asked_through(socket.clone(), act_of("Says So", "skiff")).await;
    assert_eq!(
        unnamed.err(),
        Some(
            "an act's name is one to 64 small letters, digits and dashes: ask one its \
             machine declares, as `mycelium act NAME --on MACHINE`"
                .to_owned()
        ),
        "a name that is none an act goes by is refused as that, declared or not, ending \
         with the ask that works"
    );
    let empty = asked_through(socket, act_of("runs-nothing", "skiff")).await;
    assert_eq!(
        empty.err(),
        Some(
            "skiff declares no act named runs-nothing; it declares: mend-clock, says-so".to_owned()
        ),
        "a row that runs no words declares no act"
    );
}

// The words are believed as the rest of the declaration is, so a
// program in a system's profile, outside the store, is an act's as
// one inside it is: its word stays the same across builds, and a
// switch that changes nothing of an act starts no node again. Only a
// word that is no whole path is refused, since it would be found by
// where the node happens to stand.
#[tokio::test]
async fn an_act_runs_a_program_outside_the_store_and_none_named_by_no_whole_path() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    // Under its own name, since the program reads what it is from it.
    let outside = dir.path().join("profile").join("printf");
    fs::create_dir_all(outside.parent().expect("its folder")).expect("a profile");
    symlink(stored("printf"), &outside).expect("a program in a profile, outside the store");
    let outside = outside.to_str().expect("a path in words");
    declares_acts(
        &socket,
        &json!({
            "mend-clock": {"runs": [outside, "%s", "mended"]},
            "found-by-name": {"runs": ["printf", "ran"]},
            "found-from-here": {"runs": ["./printf", "ran"]},
        }),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let came = asked_through(socket.clone(), act_of("mend-clock", "skiff"))
        .await
        .expect("a program outside the store is an act's as the declaration says it");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("mended", Some(Ran::Exited(0))),
        "it runs by the word declared, wherever that leads"
    );
    for (name, program) in [("found-by-name", "printf"), ("found-from-here", "./printf")] {
        let refused = asked_through(socket.clone(), act_of(name, "skiff")).await;
        assert_eq!(
            refused.err(),
            Some(format!(
                "skiff's act {name} runs {program}, which is no whole path, so it isn't \
                 run. Its declaration is at fault: a session that meets this tells its \
                 orchestrator, as a finding"
            )),
            "a program named by no whole path is never looked for, and the refusal says \
             whose fault it is and who is told"
        );
    }
}

#[tokio::test]
async fn one_act_of_a_name_runs_on_a_machine_at_a_time_and_again_once_it_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({
            "waits": {"runs": [stored("sleep"), "600"]},
            "says-so": {"runs": [stored("printf"), "ran"]},
        }),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let (first, began) = asked_open(socket.clone(), act_of("waits", "skiff")).await;
    assert!(
        matches!(began, Ok(Response::Running { .. })),
        "the first of its name runs: {began:?}"
    );
    let second = asked_through(socket.clone(), act_of("waits", "skiff")).await;
    assert_eq!(
        second.err(),
        Some(
            "skiff runs waits now, asked by the person: nothing is queued, so ask it again \
             once that one ends"
                .to_owned()
        ),
        "a second of its name is refused while the first runs, saying who asked that one \
         and the ask that works"
    );
    let other = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    assert_eq!(
        other.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "an act of another name runs beside it"
    );
    // Its asker lets go, which stops the words the node ran; nothing
    // says when, so this asks again every few milliseconds.
    drop(first);
    let again = tokio::time::timeout(PATIENCE, async {
        loop {
            let (asking, began) = asked_open(socket.clone(), act_of("waits", "skiff")).await;
            drop(asking);
            if began.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    assert!(
        again.is_ok(),
        "once the first ended, an act of its name runs again"
    );
}

#[tokio::test]
async fn an_act_asked_by_a_session_is_kept_and_refused_by_that_sessions_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    // The declaration the fixture wrote says no act, so it is said anew.
    declares_acts(
        &socket,
        &json!({"waits": {"runs": [stored("sleep"), "600"]}}),
    );
    asks_below(&socket, P7001);
    let (first, began) = asked_open(socket.clone(), act_of("waits", "skiff")).await;
    assert!(
        matches!(began, Ok(Response::Running { .. })),
        "a session's act runs, as the person's does: the declaration is the grant: {began:?}"
    );
    let kept = first_kept(&socket);
    assert_eq!(
        (&kept["act"], &kept["asker"]),
        (&json!("waits"), &json!("WCJQSG")),
        "the record keeps the address of the session proved to ask: {kept}"
    );
    let second = asked_through(socket.clone(), act_of("waits", "skiff")).await;
    assert_eq!(
        second.err(),
        Some(
            "skiff runs waits now, asked by WCJQSG: nothing is queued, so ask it again \
             once that one ends"
                .to_owned()
        ),
        "and whoever asks the name meanwhile is told that address, and the ask that works"
    );
    drop(first);
}

#[tokio::test]
async fn an_act_asked_of_another_machine_runs_what_that_machine_declares_and_each_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let printf = stored("printf");
    let near_socket = dir.path().join("skiff").join("work.sock");
    let far_socket = dir.path().join("kestrel").join("work.sock");
    declares_acts(
        &near_socket,
        &json!({"says-so": {"runs": [printf, "skiff ran"]}}),
    );
    declares_acts(
        &far_socket,
        &json!({"says-so": {"runs": [printf, "kestrel ran"]}}),
    );
    let (near_socket, nodes) = linked_to_kestrel(dir.path(), true).await;
    let came = asked_through(near_socket.clone(), act_of("says-so", "kestrel"))
        .await
        .expect("skiff asks it of kestrel");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("kestrel ran", Some(Ran::Exited(0))),
        "the machine named runs the words it declares itself, never the asking machine's"
    );
    for socket in [&near_socket, &far_socket] {
        let kept = first_kept(socket);
        assert_eq!(
            (&kept["act"], &kept["asker"], &kept["from"], &kept["on"]),
            (
                &json!("says-so"),
                &json!("the person"),
                &json!("skiff"),
                &json!("kestrel")
            ),
            "each machine it crosses keeps the act, who asked and from where: {kept}"
        );
    }
    let undeclared = asked_through(near_socket, act_of("wake", "kestrel"))
        .await
        .expect("skiff asks it of kestrel");
    assert_eq!(
        undeclared.ended,
        Some(Ran::Failed(
            "kestrel refused the run: kestrel declares no act named wake; it declares: says-so"
                .to_owned()
        )),
        "what the machine named refuses comes back in its own words"
    );
    stop(nodes).await;
}

/// A node of skiff's reaching no machine, which keeps its runs and
/// reads its declaration under `dir`, asked as the node asks itself,
/// vouching that the person does: no client is there to judge.
fn skiff_asked_by_the_person(dir: &Path) -> Shared<Memory> {
    let mut shared = skiff_alone_keeping(dir);
    shared.runs = Arc::new(runs_of(&dir.join("node.sock")));
    shared.declared = dir.join("declared.json");
    shared.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    shared
}

/// The act `name` on `machine` as the run it is between nodes.
fn act_as_a_run(name: &str, machine: &str) -> Run {
    let act = crate::wire::Act {
        name: name.to_owned(),
        on: machine.to_owned(),
    };
    act.run()
}

/// Asks `shared` the act `name` of `machine`, another's, answering
/// what it says as it goes.
async fn act_asked_of(shared: &Shared<Memory>, name: &str, machine: &str) -> mpsc::Receiver<Ran> {
    let asked = shared.run(act_as_a_run(name, machine)).await;
    asked.expect("the act is asked of its machine").1
}

/// What an act that was asked says next, from `says`.
async fn next_said(says: &mut mpsc::Receiver<Ran>) -> Option<Ran> {
    tokio::time::timeout(PATIENCE, says.recv())
        .await
        .expect("the act says how it went in time")
}

// Council, 11 December 2026: what crosses a link for an act was said
// to be made of its name and its machine alone, and no case held it.
// A run saying its act beside a folder, a quest, who it was asked by,
// what it would rather have and an asker of its own choosing crosses
// as the act's name and machine with who the node judged asks, and
// with nothing else it said.
#[tokio::test]
async fn an_act_crosses_a_link_as_its_name_and_its_machine_and_nothing_else_its_run_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let kestrel = shared.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    let mut said = run_of("kestrel", "true");
    said.command = Vec::new();
    said.act = Some(crate::wire::Acting {
        name: "says-so".to_owned(),
        asker: Some("T3RN22".to_owned()),
    });
    said.quest = Some("QEST-20261115-HARBOR".to_owned());
    said.asked_by = Some(By::Person);
    (said.proven, said.made, said.made_alike) = (true, true, true);
    said.work.prefers = vec![Need::Machine("tern".to_owned())];
    said.work.tolerates = vec!["disk-filling".to_owned()];
    said.work.may_wait = true;
    let (on, mut says) = shared.run(said).await.expect("skiff asks it of kestrel");
    assert_eq!(on, "kestrel", "it runs on the machine it names");
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Exited(0)),
        "what kestrel says of it comes back"
    );
    let crossed = kestrel.lock().expect("what kestrel was asked");
    let [(crossed, _)] = crossed.as_slice() else {
        panic!("kestrel is asked one run: {}", crossed.len());
    };
    let mut only = act_as_a_run("says-so", "kestrel");
    only.by = Some(By::Person);
    assert_eq!(
        crossed, &only,
        "what crosses is the act's name and machine with who the node judged asks: no \
         folder, quest, preference or mark its run said, and no asker it named itself"
    );
}

// A node from before named acts reads past the word and refuses the
// run that is left, which names no command, in words that say
// nothing of acts. Its asker hears what that means and who is told;
// any other failure comes as the machine said it.
#[tokio::test]
async fn an_older_nodes_refusal_of_an_act_is_heard_as_what_it_means_and_any_other_as_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let unread = "kestrel refused the run: nothing to run: name a command";
    let full = "tern refused the run: its disk is full";
    let _kestrel = shared
        .asks
        .running_as("kestrel", vec![Ran::Failed(unread.to_owned())]);
    let _tern = shared
        .asks
        .running_as("tern", vec![Ran::Failed(full.to_owned())]);
    let mut says = act_asked_of(&shared, "says-so", "kestrel").await;
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Failed(
            "kestrel's node is from before named acts, so nothing ran there, and nothing \
             asked runs one there until it takes a newer node: a session that meets this \
             tells its orchestrator, as a finding"
                .to_owned()
        )),
        "an older node's refusal of a run with no command is said as what it means, \
         with who is told"
    );
    let mut says = act_asked_of(&shared, "says-so", "tern").await;
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Failed(full.to_owned())),
        "any other failure is heard as the machine said it"
    );
}

// Council, 11 December 2026: three of an act's refusals left no line
// in the node's log, so whoever keeps the machine read nothing there
// of an act asked and refused. Each leaves one, as a run's does, and
// ends with the ask that works.
#[tokio::test]
async fn each_refusal_of_an_act_leaves_one_line_in_the_nodes_log_and_names_the_ask_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    declares_acts(
        &dir.path().join("node.sock"),
        &json!({"waits": {"runs": [stored("sleep"), "600"]}}),
    );
    let running = shared.acts.begin("waits", "K3STR1", "skiff");
    let _running = running.expect("nothing of the name runs yet");
    let mut several = act_as_a_run("waits", "skiff");
    several.work.needs.push(Need::Machine("kestrel".to_owned()));
    let mut nowhere = act_as_a_run("waits", "skiff");
    nowhere.work.needs.clear();
    let unnamed = act_as_a_run("Says So", "skiff");
    let again = "nothing is queued, so ask it again once that one ends";
    let named = "as `mycelium act NAME --on MACHINE`";
    for (asked, ends, how) in [
        (act_as_a_run("waits", "skiff"), again, "a name running now"),
        (unnamed, named, "a name none goes by"),
        (several, named, "one naming two machines"),
        (nowhere, named, "one naming no machine"),
    ] {
        let before = crate::lines::said().len();
        let Err(why) = shared.run(asked).await else {
            panic!("{how} is refused, and it was begun");
        };
        assert!(
            why.ends_with(ends),
            "{how} is refused ending with the ask that works: {why}"
        );
        let said = crate::lines::said();
        let logged: Vec<&String> = said[before..]
            .iter()
            .filter(|line| line.starts_with("a run is refused"))
            .collect();
        assert_eq!(
            logged,
            [&format!("a run is refused: {}", why.escape_debug())],
            "{how} leaves its refusal in the node's log, once"
        );
    }
}

// Council, 11 December 2026: an act handed on to another machine was
// counted nowhere, so the room it ran on could be let go, or its link
// rested, under it. It counts as a run handed on does, from before
// its machine answers until it says how it ended.
#[tokio::test]
async fn an_act_handed_on_counts_as_a_run_on_its_machine_until_it_says_how_it_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let kestrel = shared.asks.running_as("kestrel", Vec::new());
    let mut says = act_asked_of(&shared, "says-so", "kestrel").await;
    assert_eq!(
        shared.demand.runs_on("kestrel"),
        1,
        "while it runs there it is one run handed on to kestrel, which holds its room"
    );
    let ends = {
        let asked = kestrel.lock().expect("what kestrel was asked");
        let (_, ends) = asked.first().expect("kestrel was asked the act");
        ends.clone()
    };
    (ends.send(Ran::Exited(0)).await).expect("kestrel says how it ended");
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Exited(0)),
        "how it ended comes back"
    );
    assert_eq!(
        shared.demand.runs_on("kestrel"),
        0,
        "once it said how it ended it counts no more"
    );
}
