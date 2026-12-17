//! The cases of `uses_far.rs`: what a node's answer for another
//! machine is read as, and the asker asking only while a cell there is
//! shown, one ask out to a machine at a time.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::sync::mpsc;

use super::*;

/// What a node says a session uses, with its processor time at `cpu`.
fn uses(cpu: u64) -> Value {
    json!({
        "at": "2026-12-14T12:00:05Z", "since": "2026-12-14T08:00:00Z",
        "cpu_usec": cpu, "memory_bytes": 2_000_000_000_u64,
        "memory_peak_bytes": 3_500_000_000_u64, "read_bytes": 1,
        "written_bytes": 2, "processes": 19,
    })
}

fn ids(named: &[&str]) -> Vec<String> {
    named.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn an_answer_says_each_session_asked_and_one_left_out_has_no_figure_there() {
    let now = Instant::now();
    let reply = json!({"Ok": {"Uses": {
        "s-3": uses(7), "s-5": {"at": 12}, "s-9": uses(1),
    }}});
    let asked = ids(&["s-3", "s-4", "s-5"]);
    let heard = answer("heron", &asked, Some(&reply), now);
    assert_eq!(heard.machine, "heron", "said by the machine asked");
    assert_eq!(heard.refused, None, "an answer is no refusal");
    let said = heard.said.expect("the node answered");
    let read = |id: &str| match said.get(id) {
        Some(Listed::Used(used)) => Some(used.cpu_usec),
        Some(Listed::Bare | Listed::Misread) | None => None,
    };
    assert_eq!(
        read("s-3"),
        Some(Some(7)),
        "a reading, as a record's is read"
    );
    assert_eq!(
        said.get("s-4"),
        Some(&Listed::Bare),
        "one the machine left out has no figure there, which is not nought"
    );
    assert_eq!(
        said.get("s-5"),
        Some(&Listed::Misread),
        "one in a shape that isn't read here is said so"
    );
    assert_eq!(
        said.get("s-9"),
        None,
        "and one nobody asked of is not taken"
    );
}

#[test]
fn a_refusal_is_kept_in_the_nodes_words_and_no_reply_is_no_answer() {
    let now = Instant::now();
    let why = "heron is reached by no link here now, so nothing there can be asked";
    let refused = answer("heron", &ids(&["s-3"]), Some(&json!({"Err": why})), now);
    assert_eq!(
        refused.refused.as_deref(),
        Some(why),
        "whole, as it was said"
    );
    assert_eq!(refused.said, None, "and it says no session's");
    let silent = answer("heron", &ids(&["s-3"]), None, now);
    assert_eq!(
        (silent.said, silent.refused),
        (None, None),
        "a node that didn't answer refused nothing"
    );
    let odd = answer("heron", &ids(&["s-3"]), Some(&json!({"Ok": "Noted"})), now);
    assert_eq!(
        (odd.said, odd.refused),
        (None, None),
        "nor did one that answered something else"
    );
}

#[test]
fn one_ask_is_out_to_a_machine_at_a_time() {
    let asking = Asking::default();
    assert!(asking.begins("heron"), "none is out to it yet");
    assert!(!asking.begins("heron"), "so a second waits on the first");
    assert!(asking.begins("dory"), "another machine is asked beside it");
    asking.ended("heron", &answer("heron", &[], None, Instant::now()));
    assert!(
        asking.begins("heron"),
        "and it is asked again once the first ended"
    );
}

#[test]
fn a_node_is_asked_only_while_a_cell_on_another_machine_is_shown() {
    let socket = std::env::temp_dir().join(format!("agents-far-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
    let node = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the node is asked");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).expect("a line");
        let reply = json!({"Ok": {"Uses": {"s-3": uses(7)}}});
        writeln!(answering, "{reply}").expect("the node answers");
        line
    });
    let shown = Arc::new(Mutex::new(Shown::new()));
    let (wake, woken) = mpsc::sync_channel(1);
    let (told, hears) = mpsc::channel();
    let asker = {
        let (socket, shown) = (socket.clone(), Arc::clone(&shown));
        thread::spawn(move || {
            let read = move || shown.lock().expect("what the case set").clone();
            ask_while_shown(&socket, &woken, read, move |answer| {
                let _ = told.send(answer);
                false
            });
        })
    };
    // Long enough for an asker that didn't wait to have asked; one
    // slow to start can only pass this, never fail it.
    assert!(
        hears.recv_timeout(Duration::from_millis(100)).is_err(),
        "nothing is asked while no cell elsewhere is shown"
    );
    (shown.lock().expect("what the case sets")).insert("heron".to_owned(), ids(&["s-3"]));
    wake.send(()).expect("an asker to wake");
    let answer = hears
        .recv_timeout(Duration::from_secs(30))
        .expect("it asks once one is shown");
    let request: Value =
        serde_json::from_str(&node.join().expect("the node was asked")).expect("an ask in JSON");
    assert_eq!(
        request,
        json!({"UsesOn": {"machine": "heron", "sessions": ["s-3"]}}),
        "the sessions shown there, by the machine's name"
    );
    assert_eq!(answer.machine, "heron", "heard as that machine's node's");
    assert!(
        matches!(
            answer.said.as_ref().and_then(|said| said.get("s-3")),
            Some(Listed::Used(_))
        ),
        "with the reading it passed on"
    );
    // Woken again, it sees that its hearer has gone.
    let _ = wake.send(());
    asker
        .join()
        .expect("the asker ends once its hearer has gone");
    let _ = std::fs::remove_file(socket);
}
