//! The sessions' drawers, made only while a watch names them. The shell
//! watches a drawer by its key while it is drawn, and those beside it
//! ahead (Agents.qml's `drawersWatched`), and nothing else reads one;
//! yet every session's was drawn at each whole making, a third of the
//! daemon's work with the launcher shut and none watched
//! (`Inputs::drawers`, 34% of the loop's thread; perf, 2026-12-17).
//!
//! So a making draws those a watch names ([`Drawn`]). One a watch
//! first names is drawn at the loop's next turn, ahead of any making,
//! and told to it as a change ([`Served::draw_named`]); a watch that
//! names one not yet drawn is answered without it, never with an empty
//! drawer, since daemon-serve's `records_of` passes over a key it
//! holds no record of. One no watch names any more goes with the next
//! whole making, which takes the drawers it made in place of the
//! last's (`Served::take`).
//!
//! How many were drawn so, and in how long, is said once a minute in
//! which any was: the fill is a wait Joel sees where the drawer he is
//! on is the one first named, so it is counted, and bound by no clock.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use daemon_serve::serve::Shared;
use serde_json::{Value, json};

use super::{Moved, Served};
use crate::drawer;

/// The sessions whose drawers a making draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Drawn {
    /// Every session's, as a case and the contract read a making, and
    /// as the daemon would make before its loop first asks who watches.
    #[default]
    All,
    /// Those whose drawers' keys are among these, and no other.
    Named(BTreeSet<String>),
}

impl Drawn {
    /// Whether the drawer of the session at `address` is drawn.
    pub fn draws(&self, address: &str) -> bool {
        match self {
            Self::All => true,
            Self::Named(keys) => keys.contains(&drawer::key(address)),
        }
    }
}

/// How long the drawers drawn as a watch first named them are counted
/// before they are said.
const SAID_EVERY: Duration = Duration::from_secs(60);

/// Which drawers are made, and how many were drawn as a watch first
/// named them since `since`, in how long.
#[derive(Debug, Default)]
pub(super) struct Drawing {
    named: Drawn,
    since: Option<Instant>,
    drawn: usize,
    took: Duration,
}

impl Drawing {
    /// What the journal is told at `now` of those drawn as a watch
    /// first named them: nothing until [`SAID_EVERY`] has passed since
    /// the count began, and nothing of a count of none.
    fn said(&mut self, now: Instant) -> Option<String> {
        let since = *self.since.get_or_insert(now);
        let over = now.saturating_duration_since(since);
        if over < SAID_EVERY {
            return None;
        }
        self.since = Some(now);
        let (drawn, took) = (
            std::mem::take(&mut self.drawn),
            std::mem::take(&mut self.took),
        );
        // The milliseconds are the drawing's alone: how long a watch
        // waited for the loop's turn before it is not known here, and
        // the launcher's own line of a drawer's frame says it.
        let (drawers, named) = match drawn {
            0 => return None,
            1 => ("drawer", "it"),
            _ => ("drawers", "them"),
        };
        Some(format!(
            "agents: {drawn} {drawers} drawn in {} ms as a watch first named {named}, over {} s",
            took.as_millis(),
            over.as_secs()
        ))
    }
}

impl Served {
    /// The sessions whose drawers a making is to draw for it.
    pub fn drawn(&self) -> &Drawn {
        &self.drawing.named
    }

    /// Has the drawers `shared`'s watches name by key be the ones made
    /// from here on, and has `draw` draw those of them not served yet,
    /// each told to the watches as a change. The loop's, at each turn
    /// before a making may run: a watch beginning or ending wakes it
    /// (watching.rs's `follow`), so one first named is drawn then.
    pub fn draw_named(
        &mut self,
        shared: &Shared,
        draw: impl FnOnce(&BTreeSet<String>) -> Vec<Value>,
    ) {
        let moved = self.name(shared.keys_watched(), draw);
        if !moved.is_empty() {
            shared.mend(moved.changed, &moved.gone, json!({}));
        }
        if let Some(line) = self.drawing.said(Instant::now()) {
            eprintln!("{line}");
        }
    }

    /// Holds the sessions' drawers among `keys`, every key a watch
    /// names by key, as the ones to make, and takes what `draw` draws
    /// of those not served yet, answering them. What it draws that was
    /// not asked of it is left out, so a drawer is served only while
    /// it is named.
    fn name(
        &mut self,
        keys: BTreeSet<String>,
        draw: impl FnOnce(&BTreeSet<String>) -> Vec<Value>,
    ) -> Moved {
        let ours = drawer::key("");
        let named: BTreeSet<String> = keys
            .into_iter()
            .filter(|key| key.starts_with(&ours))
            .collect();
        let lacking: BTreeSet<String> = named
            .iter()
            .filter(|key| !self.records.contains_key(*key))
            .cloned()
            .collect();
        self.drawing.named = Drawn::Named(named);
        if lacking.is_empty() {
            return Moved::default();
        }
        let began = Instant::now();
        let mut moved = Moved::default();
        for drawn in draw(&lacking) {
            let key = drawn["key"].as_str().filter(|key| lacking.contains(*key));
            if let Some(key) = key.map(str::to_owned) {
                self.records.insert(key, drawn.clone());
                moved.changed.push(drawn);
            }
        }
        self.drawing.drawn += moved.changed.len();
        self.drawing.took += began.elapsed();
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawer_of(address: &str, said: &str) -> Value {
        json!({"key": drawer::key(address), "kind": "drawer", "drawer": {"title": said}})
    }

    fn keys(named: &[&str]) -> BTreeSet<String> {
        named.iter().map(|key| (*key).to_owned()).collect()
    }

    #[test]
    fn a_making_draws_every_drawer_until_told_which_are_named_and_then_those_alone() {
        let mut served = Served::default();
        let before = (served.drawn().draws("A"), served.drawn().draws("B"));
        // A landing's drawer and a place's are named by key too, and
        // are none of the sessions'.
        let named = keys(&["drawer:agents:A", "landed-drawer:agents:k", "drawer:cell:B"]);
        served.name(named, |_| Vec::new());
        assert_eq!(
            (
                before,
                (served.drawn().draws("A"), served.drawn().draws("B")),
                served.drawn().clone(),
            ),
            (
                (true, true),
                (true, false),
                Drawn::Named(keys(&["drawer:agents:A"])),
            ),
            "every session's before the loop says who watches; then A's, which a watch names, \
             and not B's, whose key names a place's drawer and no session's"
        );
    }

    #[test]
    fn a_drawer_first_named_is_drawn_once_and_told_as_a_change() {
        let mut served = Served::default();
        let named = keys(&["drawer:agents:A", "drawer:agents:B"]);
        let mut asked = Vec::new();
        let first = served.name(named.clone(), |lacking| {
            asked.push(lacking.clone());
            // One drawn that nobody asked for is left out, and B has
            // no session, so nothing is drawn for it.
            vec![drawer_of("A", "first"), drawer_of("C", "unasked")]
        });
        let again = served.name(named.clone(), |lacking| {
            asked.push(lacking.clone());
            Vec::new()
        });
        let held = ["A", "B", "C"].map(|one| served.get(&drawer::key(one)).cloned());
        assert_eq!(
            (first, again, asked, held),
            (
                Moved {
                    changed: vec![drawer_of("A", "first")],
                    gone: Vec::new(),
                },
                Moved::default(),
                vec![named, keys(&["drawer:agents:B"])],
                [Some(drawer_of("A", "first")), None, None],
            ),
            "A's drawer is told whole the turn it is first named and held from then, so the \
             next turn asks for B's alone, which no session has; C's, which nobody named, is \
             not served"
        );
    }

    #[test]
    fn nothing_is_drawn_while_every_drawer_named_is_served() {
        let mut served = Served::default();
        served.name(keys(&["drawer:agents:A"]), |_| vec![drawer_of("A", "held")]);
        let mut drew = false;
        let moved = served.name(keys(&["drawer:agents:A"]), |_| {
            drew = true;
            vec![drawer_of("A", "again")]
        });
        assert_eq!(
            (moved, drew, served.get("drawer:agents:A").cloned()),
            (Moved::default(), false, Some(drawer_of("A", "held"))),
            "a drawer held is left to the makings, which draw it again as its session moves"
        );
    }

    // The loop's one line, run against a watch: the drawer Joel opens
    // is named by a watch before any making has drawn it.
    #[test]
    fn a_watch_naming_a_drawer_not_yet_drawn_is_answered_without_it_and_then_told_it() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixStream;

        use daemon_serve::asks::Domain;
        use daemon_serve::serve;

        const DRAWERS: Domain = Domain {
            name: "agents",
            kinds: &["row", "drawer"],
            sole: &[],
            named_only: &[],
        };
        let folder = std::env::temp_dir().join(format!("agents-drawn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let shared = Shared::new(DRAWERS, Box::new(|_| None));
        let listener = serve::listen(&folder.join("agents.sock")).expect("the daemon's socket");
        serve::accept(std::sync::Arc::clone(&shared), listener);
        let mut asking = UnixStream::connect(folder.join("agents.sock")).expect("a connection");
        let patience = Some(Duration::from_secs(5));
        asking.set_read_timeout(patience).expect("a patience");
        let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
        let mut heard = || {
            let mut line = String::new();
            reading
                .read_line(&mut line)
                .expect("a line from the daemon");
            serde_json::from_str::<Value>(&line).expect("a line of JSON")
        };
        let mut served = Served::default();
        served.draw_named(&shared, |_| vec![drawer_of("A", "unwatched")]);
        let watch = json!({"id": "ahead", "ask": "watch", "keys": ["drawer:agents:A"]});
        writeln!(asking, "{watch}").expect("the watch is asked");
        let first = heard();
        served.draw_named(&shared, |_| vec![drawer_of("A", "first")]);
        let told = heard();
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(
            (
                &first["records"],
                &told["changed"],
                served.drawn().draws("A")
            ),
            (&json!([]), &json!([drawer_of("A", "first")]), true),
            "no drawer is drawn while no watch names one; the watch's first answer holds no \
             record for the key, and no empty drawer; and the loop's next turn draws it and \
             tells the watch it whole, from when every making draws it"
        );
    }

    #[test]
    fn those_drawn_at_a_naming_are_said_once_a_minute_in_which_any_was() {
        let began = Instant::now();
        let mut served = Served::default();
        let none = served.drawing.said(began);
        served.name(keys(&["drawer:agents:A", "drawer:agents:B"]), |_| {
            vec![drawer_of("A", "a"), drawer_of("B", "b")]
        });
        served.drawing.took = Duration::from_millis(7);
        let early = served.drawing.said(began + Duration::from_secs(59));
        let said = served.drawing.said(began + Duration::from_secs(61));
        let quiet = served.drawing.said(began + Duration::from_secs(125));
        served.name(keys(&["drawer:agents:C"]), |_| vec![drawer_of("C", "c")]);
        served.drawing.took = Duration::from_millis(3);
        let one = served.drawing.said(began + Duration::from_secs(190));
        assert_eq!(
            (none, early, said, quiet, one),
            (
                None,
                None,
                Some(
                    "agents: 2 drawers drawn in 7 ms as a watch first named them, over 61 s"
                        .to_owned()
                ),
                None,
                Some(
                    "agents: 1 drawer drawn in 3 ms as a watch first named it, over 65 s"
                        .to_owned()
                ),
            ),
            "nothing until a minute has passed, the two drawn then with how long drawing \
             them took, nothing of the minute after, in which none was, and one said as one"
        );
    }
}
