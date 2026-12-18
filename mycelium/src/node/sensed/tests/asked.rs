//! What a place that is no cell senses of what the node reads of
//! itself, asked at the node's socket (`Sense`): the whole state as the
//! node lists it, then a line as a unit beneath a sense moves, for as
//! long as the place stays. Each ask is written as a client's text, so
//! a node that never took the word refuses it here as it would there.

use std::time::Duration;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::*;

/// How long a test waits for a line it looks for.
const PATIENCE: Duration = Duration::from_secs(30);

/// One place's connection to a node's socket.
struct Place {
    lines: Lines<BufReader<OwnedReadHalf>>,
    _writing: OwnedWriteHalf,
}

impl Place {
    /// A place that asks the node of `shared` to sense `senses`, after
    /// the count `after`.
    async fn senses(shared: &Shared<Memory>, senses: &[&str], after: u64) -> Self {
        let ask = json!({"Sense": {"senses": senses, "after": after}});
        let (place, node) = UnixStream::pair().expect("a pair of sockets");
        tokio::spawn(crate::node::serve(node, shared.clone()));
        let (reading, mut writing) = place.into_split();
        let said = format!("{ask}\n");
        writing
            .write_all(said.as_bytes())
            .await
            .expect("the ask is written");
        Self {
            lines: BufReader::new(reading).lines(),
            _writing: writing,
        }
    }

    /// The next line the node says, or none where it hung up.
    async fn next(&mut self) -> Option<Value> {
        let line = tokio::time::timeout(PATIENCE, self.lines.next_line()).await;
        let line = line
            .expect("the node says a line in time")
            .expect("it reads");
        line.map(|line| serde_json::from_str(&line).expect("a line of JSON"))
    }

    /// The next line the node says.
    async fn hears(&mut self) -> Value {
        self.next().await.expect("a line, not the node hanging up")
    }

    /// Whether the node says nothing within a fifth of a second.
    async fn hears_nothing(&mut self) -> bool {
        let quiet = Duration::from_millis(200);
        tokio::time::timeout(quiet, self.lines.next_line())
            .await
            .is_err()
    }
}

/// What the node at `shared` takes of its own lines of `source` now.
fn says(shared: &Shared<Memory>, source: &str, lines: &[Value]) -> Found {
    let now = jiff::Timestamp::now().as_millisecond();
    shared
        .sensing
        .tray
        .found(source, lines, now)
        .expect("the node's own lines of what it keeps")
}

/// Waits until a line of `source` the node says is kept for no sense
/// of a cell or a place.
async fn kept_for_nobody(shared: &Shared<Memory>, source: &str, line: &Value) {
    let looking = async {
        while says(shared, source, std::slice::from_ref(line)).unwanted == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, looking)
        .await
        .expect("kept for nobody in time");
}

// The page that shows Joel his agents watches every cell and machine
// the node lists, which no cell is; asked once, it is told how they
// stand and then each move of what it senses, so it never asks again
// and again, and once it hangs up nothing more is kept for it.
#[tokio::test]
async fn a_place_is_told_how_things_stand_then_each_move_of_what_it_senses() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let mut place = Place::senses(&shared, &["machines/skiff on=reach"], 0).await;
    assert_eq!(
        place.hears().await,
        json!({"Ok": "Sensing"}),
        "an ask the node can answer is taken"
    );
    let whole = place.hears().await;
    assert_eq!(
        whole["told"],
        json!([{
            "sense": "machines/skiff on=reach", "unit": "machines/skiff/skiff",
            "seq": whole["seq"], "changed": [],
            "fields": {"reach": "ready", "sessions": "0"},
        }]),
        "how its own machine stands, as the node says it once a place asks, nothing changed"
    );
    let tern = json!({"unit": "machines/skiff/tern", "fields": {"reach": "ready", "sessions": 2}});
    assert_eq!(
        says(&shared, "machines", &[tern]).moved,
        1,
        "a machine a place alone senses is kept"
    );
    let moved = place.hears().await;
    assert_eq!(
        moved["told"],
        json!([{
            "sense": "machines/skiff on=reach", "unit": "machines/skiff/tern",
            "seq": moved["seq"], "changed": ["reach", "sessions"],
            "fields": {"reach": "ready", "sessions": "2"},
        }]),
        "a machine first said is told whole"
    );
    let busier =
        json!({"unit": "machines/skiff/tern", "fields": {"reach": "ready", "sessions": 3}});
    says(&shared, "machines", &[busier]);
    assert!(
        place.hears_nothing().await,
        "a move of no field its sense is on is no word to it"
    );
    let stopped =
        json!({"unit": "machines/skiff/tern", "fields": {"reach": "stopped", "sessions": 3}});
    says(&shared, "machines", &[stopped]);
    assert_eq!(
        place.hears().await["told"][0]["changed"],
        json!(["reach"]),
        "told with what moved alone"
    );
    drop(place);
    let wren = json!({"unit": "machines/skiff/wren", "fields": {"reach": "ready"}});
    kept_for_nobody(&shared, "machines", &wren).await;
}

// A place that comes back says the count it read up to and is told
// only what moved after it; one past the node's count read from a
// node that began again, so it is told everything.
#[tokio::test]
async fn a_place_that_read_up_to_a_count_is_told_only_what_moved_after_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let mut first = Place::senses(&shared, &["machines/skiff"], 0).await;
    first.hears().await;
    first.hears().await;
    let tern = json!({"unit": "machines/skiff/tern", "fields": {"reach": "ready", "sessions": 2}});
    says(&shared, "machines", &[tern]);
    let read_to = first.hears().await["seq"].clone();
    let mut again = Place::senses(
        &shared,
        &["machines/skiff"],
        read_to.as_u64().expect("a count"),
    )
    .await;
    assert_eq!(
        again.hears().await,
        json!({"Ok": "Sensing"}),
        "a place that comes back is taken again"
    );
    assert_eq!(
        again.hears().await,
        json!({"seq": read_to, "told": []}),
        "nothing moved after what it read"
    );
    let mut afresh = Place::senses(&shared, &["machines/skiff"], 1_000_000).await;
    afresh.hears().await;
    let units = afresh.hears().await["told"]
        .as_array()
        .expect("what it is told")
        .iter()
        .map(|told| told["unit"].clone())
        .collect::<Vec<_>>();
    assert_eq!(
        units,
        [json!("machines/skiff/skiff"), json!("machines/skiff/tern")],
        "a count past the node's reads from none"
    );
}

// A term is judged as each move is: a cell that goes idle is no word
// to a place that senses busy cells, and one busy again is told so.
#[tokio::test]
async fn a_unit_whose_terms_hold_again_is_told_as_they_do() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let sense = "cells/skiff state=busy";
    let mut place = Place::senses(&shared, &[sense], 0).await;
    place.hears().await;
    assert_eq!(
        place.hears().await["told"],
        json!([]),
        "no cell is listed yet"
    );
    let cell = |state: &str| {
        let fields = json!({"state": state, "machine": "tern"});
        json!({"unit": "cells/skiff/tern/AAAAAA", "fields": fields})
    };
    says(&shared, "cells", &[cell("busy")]);
    assert_eq!(
        place.hears().await["told"][0]["changed"],
        json!(["machine", "state"]),
        "a busy cell first said is told whole"
    );
    says(&shared, "cells", &[cell("idle")]);
    assert!(place.hears_nothing().await, "an idle one is no busy cell");
    says(&shared, "cells", &[cell("busy")]);
    let again = place.hears().await;
    assert_eq!(
        again["told"][0]["changed"],
        json!(["state"]),
        "and busy again is told, though it was busy when last told"
    );
    assert_eq!(
        again["told"][0]["fields"]["state"], "busy",
        "told as it stands now: {again}"
    );
}

// An ask no line could answer is refused whole as it is made, naming
// the sense, so no place waits on what never comes; and the node
// hangs up then.
#[tokio::test]
async fn an_ask_no_line_could_answer_is_refused_naming_its_sense() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    for (senses, why) in [
        (
            &["machines/skiff on=price"][..],
            "machines/skiff on=price: machines has no field price: its fields are reach, \
             lay, layhold, laywhy, system, harness, updated, revision, started, sessions, \
             disk, workdisk",
        ),
        (
            &["cells/skiff on=colour"][..],
            "cells/skiff on=colour: cells has no field colour: its fields are state, machine, \
             quest, title",
        ),
        (
            &["changes/git.example/jsama/tern"][..],
            "changes/git.example/jsama/tern: an ask senses only what this node reads of \
             itself, cells and machines; any other source is sensed by a cell",
        ),
        (
            &["cells/tern"][..],
            "cells/tern: this node keeps cells/skiff and machines/skiff alone; a unit of \
             another node is asked of that node",
        ),
        (
            &["machines/tern/skiff"][..],
            "machines/tern/skiff: this node keeps cells/skiff and machines/skiff alone; a unit \
             of another node is asked of that node",
        ),
        (
            &[][..],
            "a Sense names at least one sense, as a cell says one: such as cells/skiff on=state",
        ),
    ] {
        let mut place = Place::senses(&shared, senses, 0).await;
        assert_eq!(place.hears().await, json!({"Err": why}), "{senses:?}");
        assert_eq!(
            place.next().await,
            None,
            "and the node hangs up: {senses:?}"
        );
    }
    let many: Vec<String> = (0..65)
        .map(|at| format!("cells/skiff/tern/A{at:05}"))
        .collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let mut place = Place::senses(&shared, &many, 0).await;
    assert_eq!(
        place.hears().await,
        json!({"Err": "a Sense names at most 64 senses"}),
        "a place senses no more than a cell may"
    );
    assert_eq!(place.next().await, None, "and the node hangs up");
}

// Each place holds a connection and a look at the tray each move, so
// sixteen at once is the most; one more is taken once one hangs up.
#[tokio::test]
async fn past_the_most_places_one_more_is_refused_until_one_hangs_up() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let mut places = Vec::new();
    for _ in 0..16 {
        let mut place = Place::senses(&shared, &["machines/skiff"], 0).await;
        assert_eq!(
            place.hears().await,
            json!({"Ok": "Sensing"}),
            "each of the sixteen is taken"
        );
        place.hears().await;
        places.push(place);
    }
    let mut one_more = Place::senses(&shared, &["machines/skiff"], 0).await;
    assert_eq!(
        one_more.hears().await,
        json!({"Err": "16 places sense this node already: one more is taken once one hangs up"}),
        "the seventeenth is told why and when"
    );
    places.pop();
    let looking = async {
        loop {
            let mut place = Place::senses(&shared, &["machines/skiff"], 0).await;
            if place.hears().await == json!({"Ok": "Sensing"}) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, looking)
        .await
        .expect("a place is taken once one hangs up");
}

// A place that wants the one line of a crossing, as a page that marks
// a machine once it holds too many sessions, is told as the count
// comes into its range and not at each move within it.
#[tokio::test]
async fn a_place_with_into_is_told_as_a_count_comes_into_its_range_and_not_as_it_moves_there() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let sense = "machines/skiff into=sessions sessions=3..";
    let mut place = Place::senses(&shared, &[sense], 0).await;
    assert_eq!(
        place.hears().await,
        json!({"Ok": "Sensing"}),
        "a sense with into is one the node answers"
    );
    assert_eq!(
        place.hears().await["told"],
        json!([]),
        "its own machine, which holds no session, stands outside the range"
    );
    let tern = |sessions: u32| {
        let fields = json!({"reach": "ready", "sessions": sessions});
        json!({"unit": "machines/skiff/tern", "fields": fields})
    };
    says(&shared, "machines", &[tern(2)]);
    assert!(
        place.hears_nothing().await,
        "a machine first said outside the range is no word to it"
    );
    says(&shared, "machines", &[tern(3)]);
    let reached = place.hears().await;
    assert_eq!(
        reached["told"],
        json!([{
            "sense": sense, "unit": "machines/skiff/tern", "seq": reached["seq"],
            "changed": ["sessions"], "fields": {"reach": "ready", "sessions": "3"},
        }]),
        "it is told as the count reaches the range"
    );
    says(&shared, "machines", &[tern(5)]);
    assert!(
        place.hears_nothing().await,
        "a move within the range is no word to it"
    );
    says(&shared, "machines", &[tern(1)]);
    assert!(
        place.hears_nothing().await,
        "nor is the count leaving the range"
    );
    says(&shared, "machines", &[tern(4)]);
    assert_eq!(
        place.hears().await["told"][0]["fields"]["sessions"],
        "4",
        "and it is told again as the count comes into the range again"
    );
}
