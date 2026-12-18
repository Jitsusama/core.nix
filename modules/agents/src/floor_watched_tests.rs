//! The cases of `floor.rs` that run the loop's one line saying a
//! watch's telling to the floor (`Floor::paced_by`) against watches a
//! daemon keeps on a socket, in a file of their own so the floor and
//! its other cases stay short enough to read.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
use serde_json::{Value, json};

use super::{Floor, Lift, Moved};
use crate::served::Tier;

/// What the daemon here serves: the rows and the talks.
const SERVED: Domain = Domain {
    name: "agents",
    kinds: &["row", "talks"],
    sole: &[],
    named_only: &[],
};

/// A daemon serving one row on a socket in a folder of its own, which
/// goes with it.
struct Serving {
    shared: Arc<Shared>,
    folder: PathBuf,
}

impl Serving {
    /// One begun for the case named `case`, so two cases share no socket.
    fn begun(case: &str) -> Self {
        let named = format!("agents-floor-{case}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let shared = Shared::new(SERVED, Box::new(|_| None));
        let listener = serve::listen(&folder.join("agents.sock")).expect("the daemon's socket");
        serve::accept(Arc::clone(&shared), listener);
        shared.change(vec![row("kelp")], json!({}));
        Self { shared, folder }
    }

    /// A connection that asked `watch` and read its first answer, the
    /// watch held for as long as it is.
    fn watching(&self, watch: &Value) -> BufReader<UnixStream> {
        let mut asking =
            UnixStream::connect(self.folder.join("agents.sock")).expect("a connection");
        let patience = Some(Duration::from_secs(5));
        asking.set_read_timeout(patience).expect("a patience");
        writeln!(asking, "{watch}").expect("the watch is asked");
        let mut reading = BufReader::new(asking);
        reading
            .read_line(&mut String::new())
            .expect("its first answer");
        reading
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// The one row served, named `name`.
fn row(name: &str) -> Value {
    json!({"key": "row:agents:O", "kind": "row", "row": {"name": name}})
}

/// The time `ms` milliseconds ago.
fn ago(ms: u64) -> Instant {
    Instant::now()
        .checked_sub(Duration::from_millis(ms))
        .expect("a clock that has run a minute")
}

// Left to its own clock, the whole making was made a pace before the
// shut launcher was told of it.
#[test]
fn a_whole_making_owed_holds_a_paced_watch_and_runs_ahead_of_its_telling() {
    let serving = Serving::begun("paced");
    let mut reading = serving.watching(&json!({"id": "rows", "ask": "watch", "kind": "row",
        "place": "agents", "every": 10_000}));
    let mut floor = Floor::default();
    let mut made = |moved: Moved, at: Instant| {
        let made = floor.paced_by(&serving.shared).makes(moved, Lift::None, at);
        made.map(|_| floor.whole())
    };
    // The first making; a step nine and a half seconds ago, owed a
    // whole one since; and a turn now, with half a second left.
    let turns = [
        made(Moved::Doing, ago(30_000)),
        made(Moved::Doing, ago(9_500)),
        made(Moved::Nothing, ago(0)),
    ];
    let asked = Instant::now();
    serving.shared.mend(vec![row("wrack")], &[], json!({}));
    let mut line = String::new();
    let told = reading.read_line(&mut line).is_ok_and(|read| read > 0);
    assert_eq!(
        (turns, told && line.contains("wrack")),
        ([Some(true), Some(false), Some(true)], true),
        "whole first, the step light, and the whole making owed since made as \
         the watch's hold from then nears its end; and the row it made is told \
         as that hold ends, {:?} on, not a pace after: {line}",
        asked.elapsed()
    );
}

// A page of the map watches the talks alone, in no place and at no
// pace, for as long as it is open (local-sites' feed `agents`). Counted
// with what only a whole making makes, that one watch owed every step
// a whole making at once, where the talks are made whole whenever his
// talks or an inbox move and at no step between.
#[test]
fn a_watch_of_the_talks_alone_at_no_pace_leaves_a_step_light() {
    let serving = Serving::begun("talks");
    let _page = serving.watching(&json!({"id": 1, "ask": "watch", "kind": "talks",
        "fields": ["address", "talks"]}));
    let mut floor = Floor::default();
    let mut made = |moved: Moved, at: Instant| {
        let made = floor.paced_by(&serving.shared).makes(moved, Lift::None, at);
        made.map(|_| floor.last())
    };
    let whole = |why: &'static str| Some((Tier::Whole, Some(why)));
    let alone = [
        made(Moved::Doing, ago(30_000)),
        made(Moved::Doing, ago(28_000)),
        made(Moved::More, ago(26_000)),
    ];
    let _rows = serving.watching(&json!({"id": "all", "ask": "watch", "kind": "row",
        "place": "agents"}));
    let beside = made(Moved::Doing, ago(24_000));
    assert_eq!(
        (alone, beside),
        (
            [
                whole("none before"),
                Some((Tier::Light, None)),
                whole("more moved")
            ],
            whole("a watch unpaced")
        ),
        "with the talks alone watched: whole first, a step light, and his talk or \
         an inbox moving whole at once; a step beside a watch of the rows at no \
         pace whole at once, as before"
    );
}
