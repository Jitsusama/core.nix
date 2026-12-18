//! An act a session asks kept on the worker socket: written down by
//! this node, answered its name at once, and asked of the machine it
//! names until its program has run there, by the road an act of
//! that session goes today; and what is kept read by its name on
//! the same socket.
//!
//! The person, 18 December 2026: "why the fuck does it have to go
//! through my laptop? that is shit!". A session on a worker machine
//! posts through the one machine that holds the sign-in, and while
//! no link reached that machine its ask was refused and lost: the
//! session could keep nothing past itself, so its node does.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;
use crate::wire::Request;

/// An act the person's machines declare.
const ACT: &str = "posts-a-review";

/// The act [`ACT`] on `machine`, fed eight bytes, as it crosses a
/// link for the session that asks in these cases: its name, its
/// machine, its count and that session's address, as a strictly
/// fenced agent's, and nothing else.
fn crossing_to(machine: &str) -> Run {
    let asked = json!({"Act": {"name": ACT, "on": machine, "fed": 8}});
    let Ok(Request::Act(act)) = serde_json::from_value(asked) else {
        panic!("an act reads as a request");
    };
    let mut run = act.run();
    run.by = Some(By::Agent(Kind::Strict));
    if let Some(act) = run.act.as_deref_mut() {
        act.asker = Some("4UHC5Q".to_owned());
    }
    run
}

/// The run `machine` was asked as its `nth`, once it was, with where
/// what it says goes: the node asks it as a link comes or a wait
/// ends, and nothing says when, so this looks again every few
/// milliseconds.
async fn asked_nth(
    machine: &Mutex<Vec<(Run, mpsc::Sender<Ran>)>>,
    nth: usize,
) -> (Run, mpsc::Sender<Ran>) {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let asked = machine.lock().expect("what it was asked").get(nth).cloned();
            if let Some(asked) = asked {
                return asked;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the machine is asked in time")
}

/// What a line answered as a run's output holds, as text.
fn said_out(line: Option<Value>) -> String {
    let line = line.expect("a line of its answer");
    let out = line["Out"]
        .as_str()
        .unwrap_or_else(|| panic!("it is no output: {line}"));
    String::from_utf8(STANDARD.decode(out).expect("base64")).expect("text")
}

// The case of 18 December: no link here reaches the machine that
// made this one. The act is kept all the same, for the session the
// node proved, and answered its name at once; as the link comes it
// is asked as any act of that session is, and asked again where the
// machine refuses it with nothing begun; and how it ended and what
// it wrote are read by its name on this socket.
#[tokio::test]
async fn a_session_asks_an_act_kept_while_no_link_reaches_its_machine_and_reads_it_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kept = json!({"on": "kestrel", "act": ACT, "fed": 8, "kept": true});
    let mut asking = asks(&skiff, kept);
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "skiff"}}})),
        "it is taken by this machine, which keeps it, though no link reaches kestrel"
    );
    let piece = json!({"Piece": "YSByZXZpZXc="}).to_string();
    let lines = format!("{piece}\n\"End\"\n");
    (asking.saying.write_all(lines.as_bytes()).await).expect("its input is said");
    let line: Value = serde_json::from_str(&said_out(asking.next().await)).expect("JSON");
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asking.next().await, None, "the connection ends with it");
    let name = line["kept"].as_str().expect("its name").to_owned();
    assert_eq!(
        (&line["act"], &line["on"], name.starts_with("skiff:")),
        (&json!(ACT), &json!("kestrel"), true),
        "its one line names what was kept, the act and its machine: {line}"
    );
    let letters = name.rsplit_once(':').expect("its letters").1;
    let book = skiff.runs.journal.with_file_name("acts-kept");
    let record = fs::read(book.join(format!("{letters}.json"))).expect("its record");
    let record: Value = serde_json::from_slice(&record).expect("JSON");
    assert_eq!(
        (
            &record["address"],
            &record["session"],
            &record["hypha"],
            &record["hold"],
            &record["input"]
        ),
        (
            &json!("4UHC5Q"),
            &json!("01a1"),
            &json!(QUEST),
            &json!("5e551011"),
            &json!(8)
        ),
        "the record keeps who asks as the node proved them, and the bytes it is fed: {record}"
    );
    assert_eq!(
        fs::read(book.join(format!("{letters}.in"))).ok().as_deref(),
        Some(b"a review".as_slice()),
        "and its input is written down beside it"
    );
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    let (first, says) = asked_nth(&kestrel, 0).await;
    assert_eq!(
        first,
        crossing_to("kestrel"),
        "as its link comes kestrel is asked the act, as any act of that session's is"
    );
    let busy = format!(
        "kestrel refused the run: kestrel runs {ACT} now, asked by 0SPR3Y: nothing is \
         queued, so ask it again once that one ends, as `mycelium act {ACT} --on kestrel`"
    );
    says.send(Ran::Failed(busy)).await.expect("it is refused");
    let (second, says) = asked_nth(&kestrel, 1).await;
    assert_eq!(second, first, "refused with nothing begun, it is asked again");
    (says.send(Ran::Out("cG9zdGVkCg==".to_owned())).await).expect("it writes");
    says.send(Ran::Exited(0)).await.expect("it ends");
    let of = json!({"on": "skiff", "ran": {"name": name, "within": 30}});
    let mut asking = asks(&skiff, of);
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "skiff"}}})),
        "an ask of what this machine keeps is answered here"
    );
    let stands: Value = serde_json::from_str(&said_out(asking.next().await)).expect("JSON");
    assert_eq!(
        (&stands["state"], &stands["code"]),
        (&json!("ended"), &json!(0)),
        "it ran to an end once kestrel took it: {stands}"
    );
    assert!(
        stands["asks"].as_u64().is_some_and(|asks| asks >= 3),
        "asked while no link reached kestrel, as it refused and as it ran: {stands}"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    let of = json!({"on": "skiff", "ran": {"name": name, "output": true}});
    let mut asking = asks(&skiff, of);
    asking.next().await;
    assert_eq!(
        said_out(asking.next().await),
        "posted\n",
        "and what the act wrote is read by the name"
    );
    assert_eq!(
        asked_of(&kestrel).len(),
        2,
        "once it ran, kestrel is asked it no more"
    );
}

// A strictly fenced hold asks no act on this socket, and none kept:
// it is refused as it is today, in the same line, with nothing
// written down.
#[tokio::test]
async fn a_strictly_fenced_hold_has_no_act_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    fs::remove_file(skiff.held.join("5e551011.fenced")).expect("what said its fence goes");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let kept = json!({"on": "kestrel", "act": ACT, "kept": true});
    assert_eq!(
        refused(&skiff, kept).await,
        "this node says 5e551011 runs strictly fenced, so 5e551011 asks no run on a room \
         beside skiff: only a hold its node says it started looser than strict asks one",
        "a strict hold is refused as it is for any act"
    );
    let book = skiff.runs.journal.with_file_name("acts-kept");
    let kept = fs::read_dir(&book).map_or(0, Iterator::count);
    assert_eq!(kept, 0, "and nothing is written down");
}
