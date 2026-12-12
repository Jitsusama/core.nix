//! What the tests of `mycelium sprout` asked of a node from before
//! one of a sprout's words share: what a node answers a sprout that
//! began, at either socket, the one ask a node standing in kept, a
//! node that reads a sprout as an older one read it and refuses any
//! key it doesn't know in serde's own words, and the command's answer
//! read as the JSON it printed.

use std::path::Path;

use crate::sprout::{Answer, worker_sprout};

/// What a node answers a sprout that started, in `folder`.
pub fn started_in(folder: &Path) -> serde_json::Value {
    serde_json::json!({"Ok": {"Started": {
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
    }}})
}

/// What a worker socket answers a sprout whose lane began.
pub fn sprouted() -> serde_json::Value {
    serde_json::json!({"Ok": {"Sprouted": {"machine": "tern", "held": "7e7e7e7e"}}})
}

/// The one ask in `asked`, read as JSON.
pub fn the_one_ask(asked: &std::sync::Mutex<Vec<String>>) -> serde_json::Value {
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(asked.len(), 1, "one ask: {asked:?}");
    serde_json::from_str(&asked[0]).expect("an ask is JSON")
}

/// What an older node made of a sprout it read whole: nothing a
/// stand-in keeps.
pub trait Read {
    /// Lets go of each key it read.
    fn read(self);
}

/// A sprout as an older node read one: the keys named, and any
/// other refuses the ask, in serde's own words.
macro_rules! a_sprout_read_before {
    ($(#[$note:meta])* $name:ident { $($key:ident),* }) => {
        $(#[$note])*
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct $name {
            $(#[serde(default)] $key: Option<serde_json::Value>,)*
        }

        impl Read for $name {
            fn read(self) {
                let Self { $($key),* } = self;
                drop(($($key),*));
            }
        }
    };
}

pub(crate) use a_sprout_read_before;

/// An ask as a socket reads one that is a sprout.
#[derive(serde::Deserialize)]
pub enum Asked<S> {
    Sprout(S),
}

/// How a node's own socket opens its refusal of a line it can't read.
pub const NOT_A_REQUEST: &str = "not a request";

/// How a worker socket opens its refusal of a line it can't read.
pub const NOT_AN_ASK: &str = "not an ask of the worker socket";

/// What an older node, reading a sprout as `S`, answers the line it
/// was asked, made as such a node makes it: serde's own refusal of a
/// key its sprout doesn't know, after `cannot_read`, as the socket
/// wraps any line it can't read, so new wording from serde reaches
/// the command here as it would there. A sprout it reads whole it
/// answers `started`.
pub fn as_a_node_reading<S>(cannot_read: &'static str, started: serde_json::Value) -> Answer
where
    S: serde::de::DeserializeOwned + Read + 'static,
{
    Box::new(
        move |ask: &str| match serde_json::from_str::<Asked<S>>(ask.trim_end()) {
            Ok(Asked::Sprout(read)) => {
                read.read();
                started
            }
            Err(error) => serde_json::json!({"Err": format!("{cannot_read}: {error}")}),
        },
    )
}

/// What `mycelium sprout` with `named` printed as its answer, asked
/// from `rows` with `-o json`, and whether it ran well.
pub fn answered_as_json(
    home: &Path,
    rows: &Path,
    worker: Option<&Path>,
    named: &[&str],
) -> (bool, serde_json::Value) {
    let named = [named, &["-o", "json"]].concat();
    let ran = worker_sprout(home, rows, worker, &named)
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout);
    let answer = serde_json::from_str(printed.trim_end())
        .unwrap_or_else(|error| panic!("one line of JSON, not {printed:?}: {error}"));
    (ran.status.success(), answer)
}
