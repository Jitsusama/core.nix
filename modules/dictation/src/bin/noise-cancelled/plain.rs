//! Calls that skip noise cancelling, recording from a microphone itself
//! rather than its twin, as Joel's calls on the MV7 do until he picks a
//! cleaner by ear. Each is heard so it can be judged in the shadow
//! (shadow.rs) and offer Choose by Ear (offer.rs) as a twin's call does,
//! so the scorer learns from his real calls before he's picked at all.
//!
//! PipeWire's graph is followed as `pw-dump --monitor` prints it, as
//! call-transcripts follows it, and a call counts as modules/calls counts
//! one. While a call is on, every microphone a call records from, itself
//! or through a filter, is told to pipe.rs, which wakes its capture so the
//! worker hears it (worker.rs), and it's told no longer a few seconds
//! after no call does, since that capture alone would keep it running to
//! the call's end, and a filter before it. Nothing is cleaned while it's
//! heard, and nothing it hears leaves memory but the scorer's numbers. A
//! microphone whose twin is recorded from is the twin's call, and judged
//! as that. Which app the call is in, and what it records from, is said
//! in the journal, so each app's calls show whether it hears a twin.

use std::collections::{BTreeMap, BTreeSet};
use std::io::BufReader;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use calls::Call;
use dictation::graph::Graph;
use serde_json::Value;

/// How long to wait before following the graph again once pw-dump ends.
const AGAIN: Duration = Duration::from_mins(1);

/// How long a microphone stays heard once no call records from it, as
/// long as a call that stops recording counts as on: a call between
/// microphones, or one whose app reconnects, is heard as one call, and
/// two pieces would each need a minute of their own to be judged. One
/// fall-back of two seconds is so heard twelve at most, its two, a
/// call's five in ending and these five, far short of that minute. A
/// call that keeps coming back to a microphone inside the hold is heard
/// there throughout, as one made at it.
const HELD: Duration = calls::ENDS_AFTER;

/// The graph and the call, the microphones told to be heard, when each
/// of them no call records from any longer was first seen so, and what
/// the call was last said to record from.
pub struct Follower {
    graph: Graph,
    call: Call,
    heard: BTreeSet<String>,
    left: BTreeMap<String, Instant>,
    said: Option<(String, BTreeSet<String>)>,
}

impl Default for Follower {
    fn default() -> Self {
        Self {
            graph: Graph::default(),
            call: Call::Off,
            heard: BTreeSet::new(),
            left: BTreeMap::new(),
            said: None,
        }
    }
}

impl Follower {
    /// Takes in one of pw-dump's arrays.
    pub fn take(&mut self, array: &Value) {
        self.graph.take(array);
    }

    /// Steps the call on at `now`, answering the microphones to hear when
    /// they've changed: those a call records from while one is on, each
    /// for `HELD` longer, and until a call that is ending is over.
    pub fn stepped(&mut self, now: Instant) -> Option<BTreeSet<String>> {
        let was_ending = matches!(self.call, Call::Ending(_));
        self.call.step(self.graph.call().is_some(), now);
        let (on, ending) = match self.call {
            Call::On => (true, was_ending),
            Call::Ending(_) => (true, true),
            Call::Off | Call::Starting(_) => (false, false),
        };
        let mut heard = BTreeSet::new();
        if on {
            heard = self.graph.calls_microphones();
            for microphone in self.heard.difference(&heard) {
                self.left.entry(microphone.clone()).or_insert(now);
            }
            // A call that is ending keeps what it heard until it's over,
            // and each hold starts over as its app comes back, so an app
            // reconnecting, its link an array after it, is the one call,
            // as modules/calls counts it.
            if ending {
                for since in self.left.values_mut() {
                    *since = now;
                }
            }
            self.left.retain(|microphone, since| {
                !heard.contains(microphone) && now.duration_since(*since) < HELD
            });
            heard.extend(self.left.keys().cloned());
        } else {
            self.left.clear();
        }
        (heard != self.heard).then(|| {
            self.heard.clone_from(&heard);
            heard
        })
    }

    /// What to say of the call once it's on, each time its app or what it
    /// records from changes, so Joel's calls show whether each app hears a
    /// twin (plan item 8).
    pub fn recording(&mut self) -> Option<String> {
        let now = match self.call {
            Call::On => self.graph.call_records_from(),
            Call::Off | Call::Starting(_) | Call::Ending(_) => None,
        };
        if now == self.said {
            return None;
        }
        self.said.clone_from(&now);
        // A call let go of its microphone, as one ending does, says nothing.
        let (app, from) = now.filter(|(_, from)| !from.is_empty())?;
        let from: Vec<&str> = from.iter().map(String::as_str).collect();
        Some(format!(
            "the call in {app} records from {}",
            from.join(" and ")
        ))
    }

    /// How long until the call starts or ends, or a microphone no call
    /// records from is heard no longer, if nothing changes.
    pub fn due(&self, now: Instant) -> Option<Duration> {
        let held = self
            .left
            .values()
            .min()
            .map(|since| (*since + HELD).saturating_duration_since(now));
        self.call.due(now).or(held)
    }
}

/// Follows calls in a thread of its own for as long as this runs, telling
/// `told` the microphones to hear each time they change. A pw-dump that
/// won't start or ends is said, and followed again a minute later.
pub fn follow(told: impl Fn(BTreeSet<String>) + Send + 'static) {
    let started = thread::Builder::new()
        .name("call follower".into())
        .spawn(move || {
            loop {
                if let Err(why) = followed(&told) {
                    eprintln!("noise-cancelled: calls that skip it won't be heard: {why}");
                }
                told(BTreeSet::new());
                thread::sleep(AGAIN);
            }
        });
    if let Err(why) = started {
        eprintln!("noise-cancelled: the call follower wouldn't start: {why}");
    }
}

/// Follows the graph until pw-dump ends.
fn followed(told: &impl Fn(BTreeSet<String>)) -> Result<(), String> {
    let mut dump = Command::new("pw-dump")
        .args(["--monitor", "--no-colors"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|why| format!("pw-dump wouldn't start: {why}"))?;
    let out = dump.stdout.take().ok_or("pw-dump has no output")?;
    let (arrays, heard) = mpsc::channel();
    thread::spawn(move || {
        let read = serde_json::Deserializer::from_reader(BufReader::new(out)).into_iter::<Value>();
        for array in read {
            let Ok(array) = array else { break };
            if arrays.send(array).is_err() {
                break;
            }
        }
    });
    let mut follower = Follower::default();
    loop {
        let wait = follower
            .due(Instant::now())
            .unwrap_or(Duration::from_secs(3600));
        match heard.recv_timeout(wait) {
            Ok(array) => follower.take(&array),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if let Some(microphones) = follower.stepped(Instant::now()) {
            told(microphones);
        }
        if let Some(said) = follower.recording() {
            eprintln!("noise-cancelled: {said}");
        }
    }
    let _ = dump.wait();
    Err("pw-dump ended".to_owned())
}

#[cfg(test)]
#[path = "plain_tests.rs"]
mod tests;
