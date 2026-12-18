//! An act asked kept: its node writes it down before it answers,
//! answers at once with a name, and asks the act's machine until
//! the act's program has run to an end there.
//!
//! The person, 18 December 2026, of a session on a cloud machine
//! whose review could not be posted while the one machine that
//! holds the sign-in was out of reach, on an older build or running
//! the act for another: "why do we keep on having cloud machines
//! blocked?!" and "i want for this to not be possible". An act was
//! asked once and never again, here or on the way, so each of those
//! lost the ask with the session that made it. Each case asks as a
//! client does, in the words of the wire, so it reads on a node
//! from before the word too, which reads no request in it.

use super::super::run_fed::asked_fed_through;
use super::*;

/// The act these cases keep.
const ACT: &str = "posts-a-review";

/// The folder a node on `socket` keeps its kept acts in.
fn book_of(socket: &Path) -> PathBuf {
    socket.with_file_name("acts-kept")
}

/// An ask for the act `name` on `machine`, kept, fed `bytes` bytes
/// where it is fed, as a client says it: so a node from before the
/// word refuses the whole ask.
fn act_kept(name: &str, machine: &str, bytes: Option<u64>) -> Request {
    let mut act = json!({"name": name, "on": machine, "kept": true});
    if let Some(bytes) = bytes {
        act["fed"] = json!(bytes);
    }
    serde_json::from_value(json!({"Act": act}))
        .expect("an act asked kept reads as a request of the node's socket")
}

/// Asks the node at `socket` to keep the act `name` on `machine`,
/// fed `input` where it has one, and answers the one line it is
/// answered, which names what was kept.
async fn kept_as(socket: &Path, name: &str, machine: &str, input: Option<&[u8]>) -> Value {
    let asked = act_kept(name, machine, input.map(|input| input.len() as u64));
    let came = match input {
        Some(input) => asked_fed_through(socket.to_owned(), asked, input.to_vec()).await,
        None => asked_through(socket.to_owned(), asked).await,
    };
    let came = came.unwrap_or_else(|why| panic!("an act asked kept is kept: {why}"));
    assert_eq!(
        came.ended,
        Some(Ran::Exited(0)),
        "it is answered as a run that says one line and ends 0: {}",
        String::from_utf8_lossy(&came.err)
    );
    serde_json::from_slice(&came.out).expect("its one line is JSON")
}

/// An ask of what is kept under `name`, saying `of` beside it, as
/// the node's socket is asked of a run laid before.
fn ran_of(name: &str, of: &Value) -> Request {
    let (machine, _) = name.rsplit_once(':').expect("a machine and its letters");
    let mut run = serde_json::to_value(run_of(machine, "true")).expect("JSON");
    run["command"] = json!([]);
    run["folder"] = Value::Null;
    run["ran"] = of.clone();
    run["ran"]["name"] = json!(name);
    Request::Run(serde_json::from_value(run).expect("an ask of one kept reads"))
}

/// What the node at `socket` answers of what is kept under `name`,
/// asked as `of` says: what it said on its output and its error,
/// and how the ask ended.
async fn asked_of(socket: &Path, name: &str, of: Value) -> (Vec<u8>, String, Option<Ran>) {
    let came = asked_through(socket.to_owned(), ran_of(name, &of))
        .await
        .unwrap_or_else(|why| panic!("an ask of one kept is answered: {why}"));
    let err = String::from_utf8_lossy(&came.err).into_owned();
    (came.out, err, came.ended)
}

/// How what is kept under `name` stands, as its one line says, and
/// how the ask of it ended.
async fn stands(socket: &Path, name: &str, of: Value) -> (Value, Option<Ran>) {
    let (out, err, ended) = asked_of(socket, name, of).await;
    let line = serde_json::from_slice(&out)
        .unwrap_or_else(|_| panic!("its one line is JSON: {:?}: {err}", ended));
    (line, ended)
}

/// How what is kept under `name` stands once its line says what it
/// waits on: a refusal is kept as it comes, and nothing says when,
/// so this looks again every few milliseconds.
async fn waiting(socket: &Path, name: &str) -> Value {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let (line, _) = stands(socket, name, json!({})).await;
            if line["why"].is_string() {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("it says what it waits on in time")
}

// The case of 18 December: the machine runs the act for another.
// Asked kept, the ask is written down and answered its name at
// once, while that other still runs; it is asked again until the
// act's program has run, fed the input that was kept, and what the
// program wrote and the code it ended with are read by the name. A
// code other than 0 is an end as any: the program ran.
#[tokio::test]
async fn an_act_asked_kept_is_answered_its_name_at_once_and_asked_until_it_ran() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let gate = dir.path().join("gate");
    let script = format!(
        "if [ -e '{}' ]; then cat; exit 7; fi; sleep 600",
        gate.display()
    );
    declares_acts(
        &socket,
        &json!({ACT: {"runs": [stored("sh"), "-c", script], "takes": {"input": 4096}}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let (first, began) = asked_open(socket.clone(), act_of(ACT, "skiff")).await;
    assert!(
        matches!(began, Ok(Response::Running { .. })),
        "one of its name runs: {began:?}"
    );
    let kept = kept_as(&socket, ACT, "skiff", Some(b"the review")).await;
    let name = kept["kept"].as_str().expect("its name").to_owned();
    assert!(
        name.starts_with("skiff:") && name.len() == "skiff:".len() + 16,
        "its name is the machine that keeps it, a colon and sixteen letters: {kept}"
    );
    assert_eq!(
        (&kept["act"], &kept["on"]),
        (&json!(ACT), &json!("skiff")),
        "the line says the act and its machine: {kept}"
    );
    assert!(kept["kept_at"].is_i64(), "and when it was kept: {kept}");
    let waits = waiting(&socket, &name).await;
    assert_eq!(
        (&waits["state"], &waits["act"], &waits["on"]),
        (&json!("runs"), &json!(ACT), &json!("skiff")),
        "it stands as not yet ended, by its act and machine: {waits}"
    );
    assert!(
        waits["why"]
            .as_str()
            .is_some_and(|why| why.starts_with("skiff runs posts-a-review now, asked by")),
        "and says the refusal it waits on, in the refusing node's words: {waits}"
    );
    let (_, ended) = stands(&socket, &name, json!({})).await;
    assert_eq!(ended, Some(Ran::Exited(3)), "an ask of it ends 3 until then");
    fs::write(&gate, "").expect("the gate opens");
    drop(first);
    let (line, ended) = stands(&socket, &name, json!({"within": 30})).await;
    assert_eq!(
        (&line["state"], &line["code"], &line["how"]),
        (&json!("ended"), &json!(7), &json!("its own")),
        "asked again once the other ended, it ran, and its code is its end: {line}"
    );
    assert_eq!(ended, Some(Ran::Exited(7)), "which an ask of it ends with");
    assert!(
        line["asks"].as_u64().is_some_and(|asks| asks >= 2),
        "it says how often its machine was asked: {line}"
    );
    assert_eq!(line["why"], Value::Null, "and waits on nothing: {line}");
    let (out, err, ended) = asked_of(&socket, &name, json!({"output": true})).await;
    assert_eq!(
        (String::from_utf8_lossy(&out).as_ref(), ended),
        ("the review", Some(Ran::Exited(7))),
        "what its program wrote is read by the name, fed the input kept: {err}"
    );
}

// The case of 18 December: the machine is out of reach. Nothing
// began, so the ask is kept on its node's disk, and the node that
// starts again in the first one's place asks it as its link comes,
// with no session there to ask it.
#[tokio::test]
async fn an_act_kept_for_a_machine_out_of_reach_outlasts_its_node_and_runs_as_a_link_comes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let near_socket = dir.path().join("skiff").join("work.sock");
    let far_socket = dir.path().join("kestrel").join("work.sock");
    declares_acts(
        &far_socket,
        &json!({ACT: {"runs": [stored("cat")], "takes": {"input": 4096}}}),
    );
    let store = Memory::default();
    let (halt, node) = alone(&store, "skiff", &near_socket);
    asks_as_person(&near_socket);
    let kept = kept_as(&near_socket, ACT, "kestrel", Some(b"the review")).await;
    let name = kept["kept"].as_str().expect("its name").to_owned();
    let waits = waiting(&near_socket, &name).await;
    assert!(
        waits["why"]
            .as_str()
            .is_some_and(|why| why.contains("kestrel")),
        "it waits on a machine no link reaches, in the node's words: {waits}"
    );
    let record = book_of(&near_socket).join(format!(
        "{}.json",
        name.rsplit_once(':').expect("its letters").1
    ));
    assert!(
        record.exists(),
        "it is written down on disk: {}",
        record.display()
    );
    assert_eq!(
        fs::read(record.with_extension("in")).ok().as_deref(),
        Some(b"the review".as_slice()),
        "with the input it is fed, so a stop of its node loses neither"
    );
    drop(halt);
    let _ = tokio::time::timeout(PATIENCE, node).await;
    let (near_socket, nodes) = linked_to_kestrel_in(&store, dir.path(), true).await;
    let (line, ended) = stands(&near_socket, &name, json!({"within": 30})).await;
    assert_eq!(
        (&line["state"], &line["code"], ended),
        (&json!("ended"), &json!(0), Some(Ran::Exited(0))),
        "the node that started again asks it as kestrel's link comes: {line}"
    );
    let (out, err, _) = asked_of(&near_socket, &name, json!({"output": true})).await;
    assert_eq!(
        String::from_utf8_lossy(&out),
        "the review",
        "kestrel's program read the input that was kept: {err}"
    );
    let ran = first_kept(&far_socket);
    assert_eq!(
        (&ran["act"], &ran["from"], &ran["asker"]),
        (&json!(ACT), &json!("skiff"), &json!("the person")),
        "kestrel keeps it as any act asked of it: {ran}"
    );
    stop(nodes).await;
}

// A machine that declares no such act refuses it with nothing begun,
// so it is asked again, and runs once the machine declares it.
#[tokio::test]
async fn an_act_kept_that_its_machine_declares_no_row_for_runs_once_it_declares_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("true")]}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let kept = kept_as(&socket, ACT, "skiff", None).await;
    let name = kept["kept"].as_str().expect("its name").to_owned();
    let waits = waiting(&socket, &name).await;
    assert!(
        waits["why"]
            .as_str()
            .is_some_and(|why| why.starts_with("skiff declares no act named posts-a-review")),
        "it waits on the refusal, in the machine's words: {waits}"
    );
    declares_acts(
        &socket,
        &json!({ACT: {"runs": [stored("printf"), "%s", "posted"]}}),
    );
    let (line, ended) = stands(&socket, &name, json!({"within": 30})).await;
    assert_eq!(
        (&line["state"], &line["code"], ended),
        (&json!("ended"), &json!(0), Some(Ran::Exited(0))),
        "asked again, it ran once its machine declared it: {line}"
    );
    let (out, ..) = asked_of(&socket, &name, json!({"output": true})).await;
    assert_eq!(String::from_utf8_lossy(&out), "posted");
}

// Who asks is kept as the node proved them, its session, its
// address and its hypha, so only they take it back: a session of
// another hypha is refused, and one taken back is asked no more and
// kept no longer.
#[tokio::test]
async fn an_act_kept_is_taken_back_only_by_a_session_of_its_hypha_or_the_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7001);
    let kept = kept_as(&socket, "says-so", "kestrel", None).await;
    let name = kept["kept"].as_str().expect("its name").to_owned();
    let letters = name.rsplit_once(':').expect("its letters").1;
    let file = book_of(&socket).join(format!("{letters}.json"));
    let record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("JSON");
    assert_eq!(
        (
            &record["act"],
            &record["on"],
            &record["address"],
            &record["session"],
            &record["hypha"]
        ),
        (
            &json!("says-so"),
            &json!("kestrel"),
            &json!("WCJQSG"),
            &json!("s-steward"),
            &json!("QEST-20261007-WCJQSG")
        ),
        "the record keeps the act, its machine and who asks as the node proved them: {record}"
    );
    asks_below(&socket, P7003);
    let refused = asked_through(socket.clone(), ran_of(&name, &json!({"end": true}))).await;
    assert_eq!(
        refused.err(),
        Some(format!(
            "{name} was kept for a session of QEST-20261007-WCJQSG, asked on skiff: only a \
             session of the hypha an act was kept for, and the person, take it back, so it \
             is asked on"
        )),
        "a session of another hypha takes none back"
    );
    assert!(file.exists(), "and it is kept on");
    let refused = asked_through(socket.clone(), ran_of(&name, &json!({"output": true}))).await;
    assert_eq!(
        refused.err(),
        Some(format!(
            "{name} was kept for a session of QEST-20261007-WCJQSG, asked on skiff: only a \
             session of the hypha an act was kept for, and the person, read what it wrote, \
             so nothing of that is told: ask how it stands without `--output`"
        )),
        "nor reads what its program wrote, which is its hypha's"
    );
    let (line, _) = stands(&socket, &name, json!({})).await;
    assert_eq!(line["state"], json!("runs"), "how it stands is told to any: {line}");
    asks_below(&socket, P7001);
    let (line, ended) = stands(&socket, &name, json!({"end": true})).await;
    assert_eq!(
        (&line["state"], &line["how"], ended),
        (&json!("ended"), &json!("asked"), Some(Ran::Exited(0))),
        "a session of its hypha takes it back: {line}"
    );
    let (_, err, ended) = asked_of(&socket, &name, json!({})).await;
    assert_eq!(ended, Some(Ran::Exited(4)), "it is kept no longer: {err}");
    assert!(
        err.starts_with(&format!("nothing is kept under {name} on skiff")),
        "which an ask of it says: {err}"
    );
    assert!(!file.exists(), "and its record is gone from the disk");
}

/// What an act asked kept is refused with where its node couldn't
/// keep it: the node answers that it takes the ask, and then fails
/// it in one line, as a run that never began.
async fn unkept(socket: &Path, name: &str, machine: &str) -> String {
    let came = asked_through(socket.to_owned(), act_kept(name, machine, None)).await;
    match came {
        Ok(came) => match came.ended {
            Some(Ran::Failed(why)) => why,
            other => panic!("it isn't kept, and its node says why: {other:?}"),
        },
        Err(why) => panic!("it is taken as an ask, and then refused: {why}"),
    }
}

/// Whether `refusal`, which names the machine `skiff`, is a line
/// under 240 bytes where its machine's name is the longest one, 34
/// letters.
fn is_a_line(refusal: &str) -> bool {
    refusal.len() - "skiff".len() + 34 < 240 && !refusal.contains('\n')
}

// A node keeps 64 that have not ended, and refuses one more with
// nothing kept: its refusal names the machine first, is a line, and
// ends on the ways its asker has, taking one back or asking it once.
#[tokio::test]
async fn a_node_that_keeps_64_acts_not_ended_refuses_one_more_and_says_the_ways_past_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for _ in 0..64 {
        kept_as(&socket, ACT, "kestrel", None).await;
    }
    let refusal = unkept(&socket, ACT, "kestrel").await;
    assert_eq!(
        refusal,
        "skiff keeps 64 acts asked kept that have not ended, the most it keeps, so this one \
         isn't kept and nothing is asked: take one back with `mycelium ran NAME --end`, or \
         ask this one without `--kept`"
    );
    assert!(is_a_line(&refusal), "it is a line: {refusal}");
    let records = fs::read_dir(book_of(&socket)).expect("the book");
    let records = records.filter_map(Result::ok).filter(|entry| {
        (entry.file_name().to_str()).is_some_and(|name| name.ends_with(".json"))
    });
    assert_eq!(records.count(), 64, "and nothing is written of the one refused");
}

// The folder is held whole to a count of bytes, 1 GiB, an act not
// ended counted as its input and what its program may write. Where
// those not ended leave one more no place, it is refused the same
// way; an input that large is laid here as a file with a hole, so
// the case writes nothing of it.
#[tokio::test]
async fn a_node_whose_kept_acts_not_ended_fill_its_bytes_refuses_one_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let kept = kept_as(&socket, ACT, "kestrel", None).await;
    let name = kept["kept"].as_str().expect("its name");
    let letters = name.rsplit_once(':').expect("its letters").1;
    let book = book_of(&socket);
    let record = fs::read(book.join(format!("{letters}.json"))).expect("its record");
    let other = "a".repeat(16);
    let input = fs::File::create(book.join(format!("{other}.in"))).expect("an input");
    input.set_len(1 << 30).expect("a file with a hole");
    fs::write(book.join(format!("{other}.json")), record).expect("a second record");
    let refusal = unkept(&socket, ACT, "kestrel").await;
    assert_eq!(
        refusal,
        "skiff keeps acts asked kept in 1073741824 bytes at the most, which those not ended \
         fill, so this one isn't kept and nothing is asked: take one back with `mycelium ran \
         NAME --end`, or ask this one without `--kept`"
    );
    assert!(is_a_line(&refusal), "it is a line: {refusal}");
}

// A node that can't write its book keeps nothing and asks nothing:
// its refusal names the machine first, says why in a few words, and
// ends on the way that keeps nothing.
#[tokio::test]
async fn a_node_that_cant_write_an_act_down_refuses_it_and_says_to_ask_it_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    fs::write(book_of(&socket), "no folder").expect("a file where the book would lie");
    let refusal = unkept(&socket, ACT, "kestrel").await;
    assert!(
        refusal.starts_with(
            "skiff couldn't write this act down, so it isn't kept and nothing is asked: "
        ) && refusal.ends_with(". Ask it without `--kept`, which asks it once and keeps nothing"),
        "it says what failed and the way past it: {refusal}"
    );
    assert!(is_a_line(&refusal), "it is a line: {refusal}");
}
