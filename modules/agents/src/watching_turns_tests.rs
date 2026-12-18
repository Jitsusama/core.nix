//! A cell's turns from a daemon's own socket, a spend watch standing
//! in (`cell_turns.rs`): the watch asked only as the shell says the
//! place shown while a watch holds it, its answer told on the place's
//! watch by a making nothing else stirred, and Earlier's ask taken.
//! The loop's turns are taken by the case's own hand.

use std::sync::mpsc::{self, Receiver};

use serde_json::Value;

use super::tests::{Wired, asker, wired_to};
use super::*;
use crate::cell_turns::asked::tests::{page, watch};

/// The place of the contract's cell's turns.
const PLACE: &str = "cell/TIDE01/turns";

/// How long a case waits on the watch standing in, or on a waking.
const PATIENCE: Duration = Duration::from_secs(10);

/// The watch's newest page of the contract's cell: two turns, with
/// older ones kept.
const NEWEST: [i64; 2] = [300, 200];

/// A daemon's places wired to a socket and to a spend watch standing
/// in, which answers the newest page, and the one turn before it to an
/// ask that names a `before`.
struct Stood {
    wired: Wired,
    inputs: Arc<RwLock<Inputs>>,
    /// The socket of the watch standing in, taken away with the case.
    socket: std::path::PathBuf,
    /// Each ask the watch standing in was sent.
    asks: Receiver<Value>,
    /// One for each time the asking woke the loop.
    woken: Receiver<()>,
}

impl Stood {
    /// One for `case`, holding the contract's realm before the watch
    /// was asked anything.
    fn of(case: &str) -> Self {
        let (socket, asks) = watch(case, |ask| {
            Some(match ask.get("before") {
                Some(_) => page(&[100], false),
                None => page(&NEWEST, true),
            })
        });
        let wired = wired_to(case, None);
        let unasked = crate::contract::inputs_but(|realm| {
            realm.as_object_mut().expect("a realm").remove("turns");
        });
        let inputs = wired.places.holding(unasked);
        let (stirs, woken) = mpsc::channel();
        let kept = Arc::clone(&read(&inputs).turns);
        let stir = move || {
            let _ = stirs.send(());
        };
        let view = wired.places.asks.in_view();
        view.pricing(Some(socket.clone()), kept, stir);
        Self {
            wired,
            inputs,
            socket,
            asks,
            woken,
        }
    }

    /// One connection to the daemon's socket.
    fn asker(&self) -> impl FnMut(Value) -> Value + use<> {
        asker(&self.wired.folder)
    }

    /// The keys of the place's rows now, in the order they are drawn,
    /// read on a connection of its own, which holds no watch.
    fn listed(&self) -> Vec<String> {
        let ask = json!({"id": "now", "ask": "list", "kind": "row", "place": PLACE});
        keys(&self.asker()(ask))
    }

    /// Whether the watch standing in was asked nothing, given long
    /// enough for an asking that didn't wait to have reached it; one
    /// slow to start can only pass this, never fail it.
    fn unasked(&self) -> bool {
        self.asks.recv_timeout(Duration::from_millis(200)).is_err()
    }

    /// The next ask the watch standing in was sent.
    fn asked(&self) -> Option<Value> {
        self.asks.recv_timeout(PATIENCE).ok()
    }

    /// Waits for one ask to be answered whole, the loop woken as it
    /// goes out and as its answer comes, and takes the loop's turn:
    /// whether the places owed a making with nothing else moved.
    fn made(&mut self) -> bool {
        for _ in 0..2 {
            self.woken
                .recv_timeout(PATIENCE)
                .expect("the loop is woken");
        }
        self.turned()
    }

    /// Takes the loop's turn of what moved alone.
    fn turned(&mut self) -> bool {
        let inputs = read(&self.inputs);
        self.wired.places.serve_moved(&self.wired.shared, &inputs)
    }

    /// Takes the loop's turns until nothing is owed a making: a watch
    /// begun owes one, which a case of what the turns alone owe takes
    /// first.
    fn rests(&mut self) {
        while self.turned() {}
    }
}

impl Drop for Stood {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.wired.folder);
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// The keys of the rows `answer` lists, in the order they are drawn.
fn keys(answer: &Value) -> Vec<String> {
    let records = answer["records"].as_array().into_iter().flatten();
    let mut rows: Vec<(i64, String)> = records
        .filter_map(|record| {
            let order = record["row"]["order"].as_i64()?;
            Some((order, record["key"].as_str()?.to_owned()))
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, key)| key).collect()
}

#[test]
fn the_spend_watch_is_asked_a_cells_turns_only_as_the_launcher_shows_them() {
    let mut stood = Stood::of("turns-shown");
    let mut ask = stood.asker();
    // The shell watches the place the selection's row steps to, ahead
    // of any step in to it.
    let _taken = ask(json!({"id": "page", "ask": "shown", "place": "cell/TIDE01"}));
    let ahead = ask(
        json!({"id": "rows", "ask": "watch", "kind": ["row", "head"],
        "place": PLACE}),
    );
    assert_eq!(
        keys(&ahead),
        ["row:cell/TIDE01/turns:over"],
        "a place watched ahead holds its one row, of the mark"
    );
    assert!(
        stood.unasked(),
        "and asks the spend watch nothing: he may only be passing its row"
    );

    // Said shown on a connection that watches nothing of it, by a
    // shell that has let its watch go or by anything else: no watch
    // holds the place, so nothing is believed shown.
    let mut other = stood.asker();
    let _taken = other(json!({"id": "in", "ask": "shown", "place": "cell/SKIF01/turns"}));
    assert!(
        stood.unasked(),
        "a place said shown that no watch holds asks the watch nothing"
    );
    stood.rests();

    let _taken = ask(json!({"id": "in", "ask": "shown", "place": PLACE}));
    assert_eq!(
        stood.asked(),
        Some(json!({"id": 1, "ask": "turns", "session": "s-tide01", "limit": 48})),
        "stepped in to, the watch is asked the cell's session's newest turns"
    );
    assert!(
        stood.made(),
        "turns answered owe the places a making, though nothing else moved"
    );
    assert_eq!(
        stood.listed(),
        [
            "row:cell/TIDE01/turns:over",
            "row:cell/TIDE01/turns:turn:300",
            "row:cell/TIDE01/turns:turn:200",
            "row:cell/TIDE01/turns:earlier",
        ],
        "and the place lists what the watch answered"
    );
    assert!(
        !stood.turned() && stood.unasked(),
        "a making asks the watch nothing, and nothing more is owed"
    );

    let _taken = ask(json!({"id": "out", "ask": "shown"}));
    stood
        .woken
        .recv_timeout(PATIENCE)
        .expect("the loop is woken as what was held is let go");
    assert!(
        stood.turned(),
        "the launcher shut, what was held is let go, which owes a making"
    );
    assert_eq!(
        (stood.listed(), stood.unasked()),
        (vec!["row:cell/TIDE01/turns:over".to_owned()], true),
        "and the place is back to its one row of the mark, the watch asked nothing"
    );
}

#[test]
fn earlier_is_taken_from_the_shell_and_asks_the_watch_the_page_before() {
    let mut stood = Stood::of("turns-earlier");
    let mut watching = stood.asker();
    let _rows = watching(
        json!({"id": "rows", "ask": "watch", "kind": ["row", "head"],
        "place": PLACE}),
    );
    let _taken = watching(json!({"id": "in", "ask": "shown", "place": PLACE}));
    assert!(
        stood.asked().is_some() && stood.made(),
        "the place shown asks the watch its newest page, which is made"
    );
    // Asked on a connection of its own, which is told no watch's rows
    // between its answers; as Earlier's row serves it and the shell
    // sends it whole.
    let mut ask = stood.asker();
    let mut refused = |address: &str, before: Value| {
        let said = ask(json!({"id": "e", "ask": "turns", "address": address, "before": before}));
        said["error"]["code"].clone()
    };
    assert_eq!(
        [
            refused("TIDE01", json!("200")),
            refused("TIDE01", json!(200.5)),
            refused("TIDE01", Value::Null),
            refused("tide 01", json!(200)),
            refused("", json!(200)),
        ],
        [(); 5].map(|()| json!("not-an-ask")),
        "a before that is no whole number, or an address of no address's shape, is no ask"
    );
    assert!(stood.unasked(), "and the watch is asked nothing for it");
    let taken = ask(json!({"id": "e", "ask": "turns", "address": "TIDE01", "before": 200}));
    assert_eq!(
        taken,
        json!({"id": "e", "turns": "TIDE01"}),
        "Earlier is answered at once, its rows following by the watch"
    );
    assert_eq!(
        stood.asked(),
        Some(
            json!({"id": 1, "ask": "turns", "session": "s-tide01", "limit": 48,
            "before": 200})
        ),
        "and the watch is asked the turns before the page's last"
    );
    assert!(stood.made(), "the page before owes the places a making");
    assert_eq!(
        stood.listed(),
        [
            "row:cell/TIDE01/turns:over",
            "row:cell/TIDE01/turns:turn:100"
        ],
        "the page before takes the place of the one shown, with no Earlier past the oldest"
    );
}
