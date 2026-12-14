//! A document past what one answer holds, as the command reads it: a
//! piece an ask, given whole or not at all, with every wait and every
//! beginning again counted.

use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;
use std::time::Duration;

use serde_json::{Value, json};

/// The quest whose plan is read.
const QUEST: &str = "QEST-20261116-KESTRL";

/// Its plan, by the name its hypha lists.
const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

/// What a node's refusal of a piece ends on: the ask that begins the
/// read again.
const AGAIN: &str = "ask again with `begins` 0 and no `hash`";

/// What a read cut short ends on: the call that reads the plan again.
fn call() -> String {
    format!("`mycelium hyphae show {QUEST} {PLAN}` reads it again from its start")
}

/// A clock a case turns: each wait is kept by its least, and takes
/// that long of the clock and none of the case's own time.
#[derive(Default)]
struct Turned {
    /// The least of each wait, in the order they were waited.
    waited: Vec<Duration>,
    /// How long the read has taken, by this clock.
    spent: Rc<Cell<Duration>>,
}

/// The read of the plan through `ask`, by the clock `turned`. This
/// build reads no document in pieces, so nothing is asked and nothing
/// is read.
fn read(
    ask: impl FnMut(u64, Option<&str>) -> io::Result<Value>,
    turned: &mut Turned,
) -> io::Result<Value> {
    let _ = (ask, &turned.waited);
    Err(io::Error::other("this build reads no document in pieces"))
}

/// How long the process numbered `process` waits where it is to wait
/// `least` at the least, `nanos` into its read. This build draws no
/// wait, so each is the least.
fn drawn(least: Duration, process: u32, nanos: u128) -> Duration {
    let _ = (process, nanos);
    least
}

/// What a node answers for the piece of `text` from `begins` that is
/// `long` bytes at the most, under the hash `hash`: beside the
/// quest's record where it is the first.
fn piece_of(text: &str, begins: u64, long: usize, hash: &str) -> Value {
    let from = usize::try_from(begins).expect("a place in the text");
    let said = &text[from..text.len().min(from + long)];
    let record = if begins == 0 {
        json!({"id": QUEST})
    } else {
        Value::Null
    };
    let piece = json!({"text": said, "begins": begins, "of": text.len(), "hash": hash});
    json!({"record": record, "document": {"Piece": piece}})
}

/// Each ask a read made: where its piece began and the hash it said.
type Asked = Rc<RefCell<Vec<(u64, Option<String>)>>>;

/// A node that keeps each ask in `asked` and answers it as `answer`
/// does, which is given how many asks came before it.
fn node(
    asked: &Asked,
    mut answer: impl FnMut(usize, u64) -> io::Result<Value>,
) -> impl FnMut(u64, Option<&str>) -> io::Result<Value> {
    let asked = Rc::clone(asked);
    move |begins, hash| {
        let before = asked.borrow().len();
        asked.borrow_mut().push((begins, hash.map(str::to_owned)));
        answer(before, begins)
    }
}

/// What a read came to: its refusal's words, or what it was given.
fn refused(came: io::Result<Value>) -> String {
    came.map_or_else(|why| why.to_string(), |given| format!("given {given}"))
}

// A plan past one answer is read a piece an ask and given whole, in
// the shape a plan sent whole is: the first ask says where it begins
// and no hash,
// each after it says where the one before ended and the hash the
// first gave, and no wait is taken.
#[test]
fn a_document_past_one_answer_is_read_a_piece_an_ask_and_given_whole() {
    let text = "lift\nhover\ndive\n";
    let asked = Asked::default();
    let mut turned = Turned::default();

    let given = read(
        node(&asked, |_, begins| Ok(piece_of(text, begins, 6, "h-one"))),
        &mut turned,
    );

    assert_eq!(
        refused(given),
        format!(
            "given {}",
            json!({"record": {"id": QUEST}, "document": {"Said": text}})
        ),
        "the plan whole, beside the record the first piece came with"
    );
    let hashed = Some("h-one".to_owned());
    assert_eq!(
        *asked.borrow(),
        [(0, None), (6, hashed.clone()), (12, hashed)],
        "each piece asked from where the one before ended, under the first's hash"
    );
    assert_eq!(turned.waited, [Duration::ZERO; 0], "and no wait taken");
}

// Readers told to ask again together must not come back together,
// nor for good: an ask told so waits two seconds at the least, then
// four, then eight, and its fourth refusal ends the read in the words
// it came in; and a read's asks are asked again twelve times in all.
#[test]
fn an_ask_told_to_ask_again_waits_twice_as_long_each_time_and_not_for_good() {
    let busy = "this node is reading as many documents as it reads at once; ask again";
    let told = || Err(io::Error::other(busy));
    let text = "0123456789abcdefghij";
    let seconds =
        |each: &[u64]| -> Vec<Duration> { each.iter().copied().map(Duration::from_secs).collect() };

    let (asked, mut turned) = (Asked::default(), Turned::default());
    let stuck = |before: usize, begins: u64| match before {
        0 => Ok(piece_of(text, begins, 10, "h-one")),
        _ => told(),
    };
    let given = read(node(&asked, stuck), &mut turned);
    assert_eq!(refused(given), busy, "the refusal as it came");
    assert_eq!(
        turned.waited,
        seconds(&[2, 4, 8]),
        "three waits, each twice the last"
    );
    assert_eq!(
        asked.borrow().len(),
        5,
        "a piece, then one ask and three more of it"
    );

    // Each of seven pieces is told to ask again twice, then sent: the
    // seventh's first refusal is the thirteenth of the read.
    let (asked, mut turned) = (Asked::default(), Turned::default());
    let slow = |before: usize, begins: u64| match before % 3 {
        2 => Ok(piece_of(text, begins, 2, "h-one")),
        _ => told(),
    };
    let given = read(node(&asked, slow), &mut turned);
    assert_eq!(refused(given), busy, "the thirteenth refusal ends the read");
    assert_eq!(
        turned.waited,
        seconds(&[2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4]),
        "twelve waits a read, a piece's first wait two seconds again"
    );
}

// The wait itself is drawn so that commands told together to ask
// again come back apart: each from its least to twice it, never
// twice it, and sixty-four processes at one moment of their reads
// draw more than forty-eight waits between them.
#[test]
fn a_wait_is_drawn_from_its_least_to_twice_it_and_processes_draw_apart() {
    let least = Duration::from_secs(2);
    let waits: std::collections::BTreeSet<Duration> = (1..=64)
        .map(|process| drawn(least, process, 1_234_567))
        .collect();

    let (soonest, longest) = (waits.first().copied(), waits.last().copied());
    assert!(soonest >= Some(least), "none under its least: {soonest:?}");
    assert!(
        longest < Some(least * 2),
        "none twice its least: {longest:?}"
    );
    assert!(
        waits.len() > 48,
        "sixty-four processes draw more than forty-eight waits: {}",
        waits.len()
    );
    assert_ne!(
        drawn(least, 1, 7_654_321),
        drawn(least, 1, 1_234_567),
        "and one process draws another wait later in its read"
    );
}

// A plan written while it is read is no fault of the reader's: told
// so, in words that end on the ask that begins again, the read begins
// again from the start by itself, twice; the third time it ends, on
// the call that reads the plan again.
#[test]
fn a_document_written_under_its_read_is_begun_again_twice_and_then_refused_on_the_call() {
    let written = format!("{PLAN} of {QUEST} was written since its first piece was read: {AGAIN}");
    let text = "0123456789abcdefghij";

    let (asked, mut turned) = (Asked::default(), Turned::default());
    let ever = |_: usize, begins: u64| match begins {
        0 => Ok(piece_of(text, 0, 10, "h-one")),
        _ => Err(io::Error::other(written.clone())),
    };
    let given = read(node(&asked, ever), &mut turned);
    assert_eq!(
        refused(given),
        format!(
            "{PLAN} of {QUEST} was written three times while it was read, so none of it is \
             printed: {}",
            call()
        ),
        "written under each of three beginnings"
    );
    let begun: Vec<u64> = asked.borrow().iter().map(|(begins, _)| *begins).collect();
    assert_eq!(
        begun,
        [0, 10, 0, 10, 0, 10],
        "begun again twice, from the start"
    );
    assert_eq!(turned.waited, [Duration::ZERO; 0], "with no wait between");

    let (asked, mut turned) = (Asked::default(), Turned::default());
    let once = |before: usize, begins: u64| match (before, begins) {
        (0, _) => Ok(piece_of(text, 0, 10, "h-one")),
        (1, _) => Err(io::Error::other(written.clone())),
        (_, begins) => Ok(piece_of("written anew, whole", begins, 12, "h-two")),
    };
    let given = read(node(&asked, once), &mut turned);
    assert_eq!(
        refused(given),
        format!(
            "given {}",
            json!({"record": {"id": QUEST}, "document": {"Said": "written anew, whole"}})
        ),
        "written once under its read, it is given as it was written, and none of the older"
    );
}

// A read that is not whole in five minutes ends, saying how far it
// came and the call that reads the plan again: the clock is looked at
// before each ask.
#[test]
fn a_read_not_whole_in_five_minutes_ends_saying_how_far_it_came() {
    let text = "0123456789abcdefghij";
    let (asked, mut turned) = (Asked::default(), Turned::default());
    let spent = Rc::clone(&turned.spent);
    let each_takes = |_: usize, begins: u64| {
        spent.set(spent.get() + Duration::from_secs(60));
        Ok(piece_of(text, begins, 3, "h-one"))
    };

    let given = read(node(&asked, each_takes), &mut turned);

    assert_eq!(
        refused(given),
        format!(
            "{PLAN} of {QUEST} came to 15 of 20 bytes in five minutes, so none of it is \
             printed: {}",
            call()
        ),
        "five asks of a minute each, and the sixth is not made"
    );
    assert_eq!(asked.borrow().len(), 5, "the asks made");
}

// Pieces are put together only where each follows the one before: one
// that begins elsewhere, says another hash or another length, holds
// nothing, or runs past the text's end is put beside nothing, and a
// node that sends more pieces than any text comes to is read no
// further. No ask mends a node that answers so, and the refusal says
// who is told.
#[test]
fn a_piece_that_does_not_follow_the_one_before_is_put_beside_nothing() {
    let text = "0123456789abcdefghij";
    let astray = format!(
        "the node answered a piece of {PLAN} of {QUEST} that doesn't follow the one before it, \
         so none of it is printed, and no ask mends that: tell your orchestrator, as a finding"
    );
    let first = || piece_of(text, 0, 10, "h-one");
    // Each but the last two is as long as what the text has left, so
    // one put beside the first would make a text of the whole's length.
    let others: [(&str, Value); 5] = [
        ("begins elsewhere", piece_of(text, 5, 10, "h-one")),
        ("says another hash", piece_of(text, 10, 10, "h-two")),
        (
            "says another length",
            piece_of("0123456789abcdefghijk", 10, 11, "h-one"),
        ),
        ("holds nothing", piece_of(text, 10, 0, "h-one")),
        (
            "is no piece",
            json!({"record": null, "document": {"Said": "abcdefghij"}}),
        ),
    ];
    for (how, second) in others {
        let (asked, mut turned) = (Asked::default(), Turned::default());
        let answer = |before: usize, _: u64| Ok(if before == 0 { first() } else { second.clone() });
        let given = read(node(&asked, answer), &mut turned);
        assert_eq!(refused(given), astray, "a second piece that {how}");
    }

    let (asked, mut turned) = (Asked::default(), Turned::default());
    let past = json!({"text": "0123456789", "begins": 0, "of": 5, "hash": "h-one"});
    let whole = json!({"record": {"id": QUEST}, "document": {"Piece": past}});
    let answer = |_: usize, _: u64| Ok(whole.clone());
    let given = read(node(&asked, answer), &mut turned);
    assert_eq!(
        refused(given),
        astray,
        "a piece that runs past the text's end"
    );
    assert_eq!(asked.borrow().len(), 1, "and nothing is asked after it");

    let long = "x".repeat(300);
    let (asked, mut turned) = (Asked::default(), Turned::default());
    let crumbs = |_: usize, begins: u64| Ok(piece_of(&long, begins, 1, "h-one"));
    let given = read(node(&asked, crumbs), &mut turned);
    assert_eq!(
        refused(given),
        format!(
            "{PLAN} of {QUEST} came in more than 256 pieces, which no document a node sends \
             runs to, so none of it is printed, and no ask mends that: tell your orchestrator, \
             as a finding"
        ),
        "three hundred pieces of a letter each"
    );
    assert_eq!(
        asked.borrow().len(),
        256,
        "and no piece asked past the most"
    );
}

// A node from before a document was read in pieces knows no ask
// for one, and says so in words of its own that name no way on. The
// command says it in its own, ending on a read that node answers.
#[test]
fn a_node_from_before_pieces_is_said_in_the_commands_own_words() {
    let older = format!(
        "{PLAN} of {QUEST} is longer than one answer holds, and the node asked is from before \
         a long document was read in pieces, so none of it is printed: `mycelium hyphae show \
         {QUEST} --open` reads what the quest leaves open"
    );
    for why in [
        "not a request: unknown variant `HyphaPiece`, expected one of `Hello`, `Hypha`",
        "not an ask of the worker socket: unknown field `begins`, expected one of `quest`",
    ] {
        let (asked, mut turned) = (Asked::default(), Turned::default());
        let given = read(node(&asked, |_, _| Err(io::Error::other(why))), &mut turned);
        assert_eq!(refused(given), older, "a node that answers {why:?}");
        assert_eq!(asked.borrow().len(), 1, "asked once and no more");
    }
}

// A plan written shorter between the answer that said it too long and
// the first piece's ask is sent whole, and one kept by then is kept:
// the first ask's answer, where it holds no piece, is the read's.
#[test]
fn a_first_ask_answered_with_no_piece_is_given_as_it_came() {
    for document in [json!({"Said": "# Short Now\n"}), json!({"Kept": "Token"})] {
        let answer = json!({"record": {"id": QUEST}, "document": document});
        let (asked, mut turned) = (Asked::default(), Turned::default());
        let given = read(node(&asked, |_, _| Ok(answer.clone())), &mut turned);
        assert_eq!(
            refused(given),
            format!("given {answer}"),
            "the answer as it came"
        );
    }
}
