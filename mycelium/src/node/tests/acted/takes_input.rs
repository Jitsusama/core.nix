//! An act whose machine says the most input it is fed
//! (`takes.input`): fed its asker's input as a run is, by the lines
//! that follow its ask, and kept by its count; refused before
//! anything runs where its row says none, where more is said than
//! its row's most, and where the node judges its asker strictly
//! fenced.
//!
//! Cloud machines are to have the same access as the person's own. A
//! session on one posts a review through the person's own machine,
//! which holds the sign-in, so an act there is handed the review. A
//! review is no one word, so it goes as the act's standard input,
//! held to the bytes its row names.

use super::super::run_fed::{asked_fed_through, input_of, kept};
use super::takes_word::asks_as_a_session_in;
use super::*;

/// The act these cases feed.
const ACT: &str = "posts-a-review";

/// The most bytes [`ACT`] is fed, as its row says.
const MOST: u64 = 524_288;

/// Has the node on `socket` declare [`ACT`] as `cat`, fed [`MOST`]
/// bytes at most; `says-so` beside it, which takes nothing;
/// `reads-a-page`, which takes a word and no input; and
/// `sends-a-file`, which is fed as [`ACT`] is and hands a file.
fn declares_a_review_post(socket: &Path) {
    declares_acts(
        socket,
        &json!({
            ACT: {"runs": [stored("cat")], "takes": {"input": MOST}},
            "says-so": {"runs": [stored("printf"), "%s", "ran"]},
            "reads-a-page": {
                "runs": [stored("printf"), "%s"],
                "takes": {"https": ["pages.example"]},
            },
            "sends-a-file": {
                "runs": [stored("cat")],
                "takes": {"input": MOST},
                "hands": true,
            },
        }),
    );
}

/// An ask for the act `name` on `machine`, fed `bytes` bytes, as a
/// client says it: so a node from before an act's input refuses the
/// whole ask.
fn act_fed(name: &str, machine: &str, bytes: u64) -> Result<Request, String> {
    serde_json::from_value(json!({"Act": {"name": name, "on": machine, "fed": bytes}}))
        .map_err(|error| error.to_string())
}

/// Asks the node at `socket` for `name` on `machine`, feeds it
/// `input`, and reads all it says or why it won't run.
async fn fed_to(socket: &Path, name: &str, machine: &str, input: Vec<u8>) -> Result<Came, String> {
    let asked = act_fed(name, machine, input.len() as u64)?;
    asked_fed_through(socket.to_owned(), asked, input).await
}

/// How many runs the node on `socket` kept a record of.
fn kept_runs(socket: &Path) -> usize {
    fs::read_to_string(socket.with_file_name("runs.jsonl")).map_or(0, |kept| kept.lines().count())
}

// The input goes to the act's program as its standard input, whole
// and as it was sent, in more pieces than one. The record keeps the
// act by its name with how many bytes its ask said and how many
// reached the program, and never the bytes.
#[tokio::test]
async fn an_act_that_takes_input_reads_its_askers_whole_and_is_kept_by_its_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_review_post(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let input = input_of(300_000);
    let long = input.len() as u64;
    let came = fed_to(&socket, ACT, "skiff", input.clone())
        .await
        .unwrap_or_else(|why| panic!("an act whose row says input is fed it: {why}"));
    let err = String::from_utf8_lossy(&came.err);
    assert_eq!(came.ended, Some(Ran::Exited(0)), "it read its end: {err}");
    assert!(
        came.out == input,
        "every byte reached its program as it was sent: {} of {long} came back: {err}",
        came.out.len()
    );
    let (record, lines) = kept(&socket, 2).await;
    assert_eq!(
        (&lines[0]["act"], &lines[0]["input"], &lines[1]["input"]),
        (&json!(ACT), &json!(long), &json!(long)),
        "its start keeps its name and the bytes its ask said, its end those that reached \
         the program: {record}"
    );
    assert!(
        record.len() < 4096,
        "the record holds the count and never the bytes: {} bytes of record",
        record.len()
    );
}

// An act that takes input and is asked with none reads an empty
// input, as any act does: whether to feed it is its asker's.
#[tokio::test]
async fn an_act_that_takes_input_asked_with_none_reads_an_empty_input() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_review_post(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let came = asked_through(socket.clone(), act_of(ACT, "skiff")).await;
    assert_eq!(
        came.map(|came| (came.out, came.ended)),
        Ok((Vec::new(), Some(Ran::Exited(0)))),
        "asked by its name alone it reads its end at once, and is refused nothing"
    );
    let none = fed_to(&socket, ACT, "skiff", Vec::new()).await;
    assert_eq!(
        none.map(|came| (came.out, came.ended)),
        Ok((Vec::new(), Some(Ran::Exited(0)))),
        "and so it does fed no bytes"
    );
}

// Input is never dropped: an act whose row says none refuses the ask
// that says some follows, and one whose row says a most refuses a
// byte past it, each before anything runs and before a byte is read.
#[tokio::test]
async fn input_is_refused_an_act_that_takes_none_and_past_the_most_its_row_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_review_post(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let refused = |asked: Result<Request, String>| {
        let socket = socket.clone();
        async move { asked_through(socket, asked?).await.map(|came| came.ended) }
    };
    for bytes in [4, 0] {
        assert_eq!(
            refused(act_fed("says-so", "skiff", bytes)).await,
            Err(
                "skiff's act says-so takes no input, and this ask says input follows, so \
                 nothing is run: ask it without `--input`"
                    .to_owned()
            ),
            "an act that takes nothing refuses an ask that says {bytes} bytes follow"
        );
    }
    let worded = serde_json::from_value(json!({"Act": {
        "name": "reads-a-page", "on": "skiff", "with": "https://pages.example/", "fed": 4,
    }}));
    assert_eq!(
        refused(worded.map_err(|error| error.to_string())).await,
        Err(
            "skiff's act reads-a-page takes no input, and this ask says input follows, so \
             nothing is run: ask it without `--input`"
                .to_owned()
        ),
        "and so does one that takes a word and no input, its word a fit one"
    );
    assert_eq!(
        refused(act_fed(ACT, "skiff", MOST + 1)).await,
        Err(format!(
            "skiff's act {ACT} takes {MOST} bytes of input at most, and this ask's is {}, \
             so nothing is run: feed it {MOST} bytes or fewer",
            MOST + 1
        )),
        "a byte past the most its row says is refused by the count its ask says"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing was run or kept as run");
    let whole = fed_to(&socket, ACT, "skiff", input_of(8)).await;
    assert_eq!(
        whole.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "while input within its most still runs"
    );
}

// A row may say both that its act is fed and that it hands a file.
// Where its file goes is settled before anything runs, as for any
// act that hands one, so asked where the file could reach nobody it
// is refused in those words and no byte of its input is read.
#[tokio::test]
async fn an_act_that_is_fed_and_hands_a_file_is_refused_where_its_file_reaches_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_review_post(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let refused = fed_to(&socket, "sends-a-file", "skiff", input_of(8)).await;
    assert_eq!(
        refused.map(|came| came.ended),
        Err(crate::acts::unhanded::asked_here("skiff", "sends-a-file")),
        "a row that says input and a file is read, and asked on its own machine it is \
         refused as an act whose file could reach nobody"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing was run or kept as run");
}

// A strictly fenced session reads what is not the person's, and an
// act that is fed acts with what it is fed as the person: what one
// reads the other could be told to post. The node that judges the
// asker refuses it an act's input, as it refuses it an act's word.
#[tokio::test]
async fn an_asker_judged_strictly_fenced_feeds_an_act_no_input() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_review_post(&socket);
    let store = Memory::default();
    asks_as_a_session_in(&store, &socket, "strict");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let asked = act_fed(ACT, "skiff", 4).map(|asked| asked_through(socket.clone(), asked));
    let refused = match asked {
        Ok(asked) => asked.await.map(|came| came.ended),
        Err(why) => Err(why),
    };
    assert_eq!(
        refused,
        Err(
            "this node judges its asker strictly fenced, and such an asker feeds an act no \
             input, since the act may do with it what is the person's to do, so nothing is \
             asked: ask it from a session fenced looser than strict"
                .to_owned()
        ),
        "a strictly fenced asker is refused before any machine is asked"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing ran");
}

#[tokio::test]
async fn an_asker_judged_fenced_looser_feeds_an_act_its_input() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_review_post(&socket);
    let store = Memory::default();
    asks_as_a_session_in(&store, &socket, "fence");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let came = fed_to(&socket, ACT, "skiff", b"a review".to_vec()).await;
    assert_eq!(
        came.map(|came| (came.out, came.ended)),
        Ok((b"a review".to_vec(), Some(Ran::Exited(0)))),
        "a session in the agent fence feeds an act its input"
    );
}

// The machine that holds the sign-in is another than the one the
// session asks on: the input crosses the link a piece at a time, the
// machine that declares the act holds it to its row, and each node
// keeps the count.
#[tokio::test]
async fn an_acts_input_crosses_a_link_and_is_held_to_the_row_of_the_machine_that_declares_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let far_socket = dir.path().join("kestrel").join("work.sock");
    declares_a_review_post(&far_socket);
    let (near_socket, nodes) = linked_to_kestrel(dir.path(), true).await;
    let input = input_of(300_000);
    let long = input.len() as u64;
    let came = fed_to(&near_socket, ACT, "kestrel", input.clone())
        .await
        .unwrap_or_else(|why| panic!("skiff asks it of kestrel, fed: {why}"));
    let err = String::from_utf8_lossy(&came.err);
    assert_eq!(came.ended, Some(Ran::Exited(0)), "it read its end: {err}");
    assert!(
        came.out == input,
        "every byte reached kestrel's program as it was sent: {} of {long}: {err}",
        came.out.len()
    );
    for socket in [&near_socket, &far_socket] {
        let (record, lines) = kept(socket, 2).await;
        assert_eq!(
            (&lines[0]["act"], &lines[0]["input"], &lines[1]["input"]),
            (&json!(ACT), &json!(long), &json!(long)),
            "each machine keeps the act with its count: {record}"
        );
    }
    let past = act_fed(ACT, "kestrel", MOST + 1).expect("an ask");
    let past = asked_through(near_socket.clone(), past).await;
    assert_eq!(
        past.map(|came| came.ended),
        Ok(Some(Ran::Failed(format!(
            "kestrel refused the run: kestrel's act {ACT} takes {MOST} bytes of input at \
             most, and this ask's is {}, so nothing is run: feed it {MOST} bytes or fewer",
            MOST + 1
        )))),
        "kestrel, which declares the act, refuses a byte past its row's most in its own \
         words"
    );
    stop(nodes).await;
}

// A node from before an act's input refuses a fed act in its own
// older words, having run nothing. Its asker reads what that means
// and whose it is to mend, since no ask of its own mends it.
#[tokio::test]
async fn a_machine_from_before_an_acts_input_is_said_as_that_and_nothing_ran_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let older = format!(
        "kestrel refused the run: an act takes no input, so nothing was started: {}",
        crate::acts::TELLS
    );
    let _kestrel = shared.asks.running_as("kestrel", vec![Ran::Failed(older)]);
    let mut says = act_asked_of(&shared, ACT, "kestrel").await;
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Failed(format!(
            "kestrel's node is from before an act's input, so nothing ran there. What \
             mends it is a build of mycelium there that feeds an act its input, which is \
             for whoever keeps kestrel to bring about. No ask feeds an act there until \
             then: {}",
            crate::acts::TELLS
        ))),
        "what an older node answers a fed act is said as what it is"
    );
}
