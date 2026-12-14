//! Start New Work, done as the launcher asks for it (Agents.qml): new
//! work begun from what Joel said, a link alone or words in a folder,
//! asked of the realm's node as a `Sprout` in the node's own protocol,
//! the line `mycelium sprout` sends (mycelium's PROTOCOL.md). The node
//! judges the folder, makes the quest and starts its session held in no
//! window, so the launcher runs no command for it and both ask the same
//! code. Only the shell may ask (asker.rs), since the node takes this
//! daemon for Joel.
//!
//! Only what the launcher says is sent: the words as one, a folder as a
//! whole path, and never a `cwd`, since this daemon's own working folder
//! says nothing of where Joel is, nor the cell a sprout may name, which
//! the launcher never asks for. Work for elsewhere names the machine it
//! starts `on`, or what it `needs`, as the cloud (Joel, 2026-11-25: "we
//! need full integation, from pi, from cli, from laucnher, from
//! website"), and then its folder may be a place's name, a zone's
//! `//<path>` or a checkout's last step, since a whole path here is a
//! folder only on this machine.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The launcher's ask for it.
pub const ASK: &str = "sprout";

/// How long the node may take to start it: it answers once the session
/// is placed, in a second or two, and the launcher waits a minute, so the
/// node's silence is said before the launcher stops waiting.
const PATIENCE: Duration = Duration::from_secs(50);

/// How long the node may take to start work for elsewhere: it answers
/// once the session has started, and a start that needs a machine made
/// waits on the provider's make, then up to five minutes for the new
/// machine to link (mycelium's `LINKED_WITHIN`). No make has been timed
/// yet, so it's eight minutes, as mycelium's owner set it.
pub const PATIENCE_ELSEWHERE: Duration = Duration::from_mins(8);

/// What work may need of where it starts, as the node's sprout takes it:
/// the cloud alone, a machine that costs money, linked with room or made
/// from the node's providers' offers.
const NEEDS: [&str; 1] = ["cloud"];

/// What a node that took the ask but said nothing in time is told as:
/// it may still start the work, so asking again could start it twice.
const SILENT: &str =
    "the node didn't answer in time; it may still start it, so look in Agents before asking again";

/// The surface a sprout the shell asked comes from, as the node is told
/// it. What the word says is that the shell's own process asked this
/// daemon, which is what asker.rs proves of its peer, and the node keeps
/// it only where it proves the asker is this daemon, in the unit and of
/// the program the machine declares for it (mycelium's declared.rs). It
/// says nothing an asker's own line says. Whether the ask was the
/// person's own Return is the shell's to hold (the launcher's
/// Sprouting.js refuses a walk from outside), and a start the shell's
/// talk line or a link's offer began is the shell's as well.
const LAUNCHER: &str = "launcher";

/// How a node refuses a line it couldn't read as a request, whatever
/// kept it from reading, so that nothing of it began. A node from before
/// the word refuses a sprout that says its surface so: naming the key
/// (mycelium's wire/sprout.rs reads no key it doesn't know), or, where
/// the line's opening names a secret, in fixed words that name none
/// (mycelium's node/secret.rs).
const UNREAD: &str = "not a request";

/// The least the second ask waits, where the first left nothing.
const LEAST: Duration = Duration::from_secs(1);

/// What the journal is told, once, where the node here read the sprout
/// only without the word.
pub const UNSURFACED: &str = "agents: the node here reads no `surface` on a sprout, so the \
     launcher's new work is asked for again without it and starts as it did before, read \
     as the person's only by what they type to it: each start says the word first, so the \
     first after the node is updated keeps it; no more of these are told of until the \
     agents daemon starts again";

/// Whether the journal was told [`UNSURFACED`] since the daemon began.
static UNSURFACED_TOLD: AtomicBool = AtomicBool::new(false);

/// The node's `Sprout` for what the launcher said, or why it asks for
/// nothing: no words, or a folder that isn't a whole path.
///
/// # Errors
///
/// Why it isn't a sprout the node could take, in words the launcher says.
pub fn request_of(said: &Value) -> Result<Value, String> {
    let words = said["text"]
        .as_str()
        .map(str::trim)
        .filter(|words| !words.is_empty())
        .ok_or("say what the work is: a link or a few words")?;
    let mut sprout = json!({"words": [words]});
    let on = named(said, "on")?;
    if let Some(on) = on {
        if !plain(on) {
            return Err("that machine's name isn't one plain word".to_owned());
        }
        sprout["on"] = json!(on);
    }
    let needs = needs_of(said)?;
    if !needs.is_empty() {
        sprout["needs"] = json!(needs);
    }
    let elsewhere = on.is_some() || !needs.is_empty();
    if let Some(folder) = named(said, "folder")? {
        let placed = folder.starts_with('/') || (elsewhere && plain(folder));
        if !placed {
            return Err(if elsewhere {
                "that place isn't a whole path or a place's name"
            } else {
                "that folder isn't a whole path"
            }
            .to_owned());
        }
        sprout["folder"] = json!(folder);
    }
    Ok(json!({"Sprout": sprout}))
}

/// Whether a sprout asks for work to start elsewhere than here, and so
/// may wait for a machine to be made (`PATIENCE_ELSEWHERE`).
fn elsewhere(request: &Value) -> bool {
    request["Sprout"].get("on").is_some() || request["Sprout"].get("needs").is_some()
}

/// Whether `name` is one plain word, as a machine's or a checkout's name
/// is (mycelium's places.rs): letters, digits, `-`, `_` and `.`, and not
/// opening with `-`, so nothing reads it as a flag.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.bytes().all(|byte| byte == b'.')
        && name.len() <= 200
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// What `said` needs of where it starts, each one of `NEEDS`, none where
/// it's left out or empty.
fn needs_of(said: &Value) -> Result<Vec<&str>, String> {
    match &said["needs"] {
        Value::Null => Ok(Vec::new()),
        Value::Array(needs) => needs
            .iter()
            .map(|need| {
                need.as_str()
                    .filter(|need| NEEDS.contains(need))
                    .ok_or_else(|| format!("a sprout needs only {}", NEEDS.join(" or ")))
            })
            .collect(),
        _ => Err("a sprout's needs are a list".to_owned()),
    }
}

/// The field of `said` named `field`, none where it's left out, null or
/// empty.
fn named<'a>(said: &'a Value, field: &str) -> Result<Option<&'a str>, String> {
    match &said[field] {
        Value::Null => Ok(None),
        Value::String(name) if name.is_empty() => Ok(None),
        Value::String(name) => Ok(Some(name)),
        _ => Err(format!("a sprout's {field} is a path")),
    }
}

/// The answer to a sprout: `sprouted` with where the node started it,
/// or an error in the node's words, with the code it refused by where it
/// gave one (`refusal`, as `needs_folder`), or why it wasn't asked: `asker` says
/// whether the shell asked, and `node` is the realm's, none where this
/// machine runs no node. A node from before a sprout said its surface is
/// told of in the journal once ([`UNSURFACED`]).
pub fn answer(said: &Value, asker: Result<(), String>, node: Option<&Path>) -> Value {
    answered(said, asker, node, &mut |line| {
        once(&UNSURFACED_TOLD, || eprintln!("{line}"));
    })
}

/// Does `say` the first time `told` is asked of, and never after.
fn once(told: &AtomicBool, say: impl FnOnce()) {
    if !told.swap(true, Ordering::Relaxed) {
        say();
    }
}

/// What a second ask may wait, `spent` of `patience` gone on the first,
/// so the two end within the one wait the launcher is told of; a moment
/// ([`LEAST`]) where nothing is left.
fn left(patience: Duration, spent: Duration) -> Duration {
    patience.saturating_sub(spent).max(LEAST)
}

/// [`answer`], telling `told` each time the node asked read the sprout
/// only without its surface. The sprout is written with the surface the
/// shell is; a node that couldn't read that line began nothing, so the
/// same sprout is written once more without the word, and starts as the
/// launcher's did before. The journal is told only where the node then
/// read it, since a line it reads neither way says nothing of the word.
/// No other answer is asked again, a silence least of all, since the
/// work may have begun.
fn answered(
    said: &Value,
    asker: Result<(), String>,
    node: Option<&Path>,
    told: &mut dyn FnMut(&str),
) -> Value {
    let Some(node) = node else {
        return refused("this machine runs no node to start new work on");
    };
    let request = match asker.and_then(|()| request_of(said)) {
        Ok(request) => request,
        Err(why) => return refused(&why),
    };
    let patience = if elsewhere(&request) {
        PATIENCE_ELSEWHERE
    } else {
        PATIENCE
    };
    let began = Instant::now();
    let first = asked(node, &surfaced(&request, LAUNCHER), patience);
    let replied = match first {
        Ok(reply) if unread(&reply) => {
            let again = asked(node, &request, left(patience, began.elapsed()));
            if again.as_ref().is_ok_and(|reply| !unread(reply)) {
                told(UNSURFACED);
            }
            again
        }
        other => other,
    };
    match replied {
        Ok(reply) => match (&reply["Ok"]["Started"], &reply["Err"], refusal_of(&reply)) {
            (Value::Object(started), _, _) => json!({"sprouted": started}),
            (_, Value::String(why), _) => refused(why),
            (_, _, Some((code, why))) => {
                let mut answer = refused(why);
                if let Some(code) = code {
                    answer["error"]["refusal"] = json!(code);
                }
                answer
            }
            _ => refused(&format!("the node's answer couldn't be read: {reply}")),
        },
        Err(Unanswered::Unreached(why)) => refused(&format!("the node couldn't be reached: {why}")),
        Err(Unanswered::Silent) => silent(),
    }
}

/// `request`, a `Sprout`, saying the `surface` it comes from.
fn surfaced(request: &Value, surface: &str) -> Value {
    let mut surfaced = request.clone();
    surfaced["Sprout"]["surface"] = json!(surface);
    surfaced
}

/// Whether `reply` is the node's own refusal of a line it couldn't read
/// ([`UNREAD`]), and so of nothing begun: not one its judging made, nor
/// another machine's it passes on, which has that machine's name ahead.
fn unread(reply: &Value) -> bool {
    reply["Err"]
        .as_str()
        .is_some_and(|why| why.starts_with(UNREAD))
}

/// The code and words of a refusal its judging made, as the node says
/// one, `{"Refused": {"code", "why"}}` (mycelium's PROTOCOL.md), alone or
/// under `Ok`; none where it gave no words, and no code where it gave
/// none that's a plain word of letters and underscores.
pub(crate) fn refusal_of(reply: &Value) -> Option<(Option<&str>, &str)> {
    let refusal = reply
        .get("Refused")
        .or_else(|| reply["Ok"].get("Refused"))?;
    let code = refusal["code"].as_str().filter(|code| {
        !code.is_empty()
            && code
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
    });
    let why = refusal["why"].as_str().filter(|why| !why.is_empty())?;
    Some((code, why))
}

/// Why the node gave no answer: it couldn't be reached, so nothing was
/// asked, or it took the ask and fell silent, so the work may yet start.
pub(crate) enum Unanswered {
    Unreached(io::Error),
    Silent,
}

fn refused(why: &str) -> Value {
    json!({"error": {"code": "unsprouted", "message": why}})
}

/// A silent node's answer, coded apart from a refusal, so the launcher
/// journals it as a start that may yet begin rather than one that didn't.
fn silent() -> Value {
    json!({"error": {"code": "unanswered", "message": SILENT}})
}

/// Asks the node at `socket` for `request`, one line of its own protocol
/// with no hello, waiting up to `patience` on each step, and gives its
/// one line back, or a line it couldn't read as null.
pub(crate) fn asked(
    socket: &Path,
    request: &Value,
    patience: Duration,
) -> Result<Value, Unanswered> {
    let mut stream = UnixStream::connect(socket).map_err(Unanswered::Unreached)?;
    stream
        .set_read_timeout(Some(patience))
        .and_then(|()| stream.set_write_timeout(Some(patience)))
        .map_err(Unanswered::Unreached)?;
    writeln!(stream, "{request}").map_err(|_| Unanswered::Silent)?;
    let mut line = String::new();
    match BufReader::new(stream).read_line(&mut line) {
        Ok(read) if read > 0 => Ok(serde_json::from_str(&line).unwrap_or(Value::Null)),
        _ => Err(Unanswered::Silent),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;
    use std::thread;

    use super::*;

    fn ask(more: &Value) -> Value {
        let mut said = json!({"ask": ASK, "text": "  https://github.com/o/r/issues/7  "});
        if let (Some(said), Some(more)) = (said.as_object_mut(), more.as_object()) {
            said.extend(more.clone());
        }
        said
    }

    #[test]
    fn what_joel_said_is_the_sprout_the_node_takes() {
        assert_eq!(
            request_of(&ask(&json!({}))),
            Ok(json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"]}})),
            "the words as one, trimmed, with no folder, no cwd"
        );
        assert_eq!(
            request_of(&ask(&json!({"folder": "/home/j/src/r",
                "from": "P9R1KI", "cwd": "/home/j/elsewhere"}))),
            Ok(
                json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
                "folder": "/home/j/src/r"}})
            ),
            "a folder goes as said; a cell and a cwd never do"
        );
        assert_eq!(
            request_of(&ask(&json!({"folder": "/home/j/src/r", "on": "skiff"}))),
            Ok(
                json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
                "folder": "/home/j/src/r", "on": "skiff"}})
            ),
            "a machine named goes as said"
        );
        for place in ["core.nix", "//system/reef"] {
            assert_eq!(
                request_of(&ask(&json!({"folder": place, "needs": ["cloud"]}))),
                Ok(
                    json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
                    "folder": place, "needs": ["cloud"]}})
                ),
                "work for the cloud names its place by name: {place}"
            );
        }
        assert_eq!(
            request_of(&ask(&json!({"needs": []}))),
            Ok(json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"]}})),
            "no needs are none"
        );
        assert_eq!(
            request_of(&ask(&json!({"folder": ""}))),
            Ok(json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"]}})),
            "an empty one is none"
        );
    }

    #[test]
    fn only_work_for_elsewhere_waits_for_a_machine_made() {
        let request = |more: &Value| request_of(&ask(more)).expect("a sprout");
        assert!(
            !elsewhere(&request(&json!({"folder": "/home/j/src/r"}))),
            "here"
        );
        assert!(
            elsewhere(&request(&json!({"on": "skiff"}))),
            "on a machine named"
        );
        assert!(
            elsewhere(&request(&json!({"needs": ["cloud"]}))),
            "in the cloud"
        );
    }

    #[test]
    fn a_sprout_of_nothing_or_nowhere_asks_nothing() {
        for (said, why) in [
            (json!({"ask": ASK, "text": "  "}), "no words"),
            (json!({"ask": ASK}), "no text"),
            (json!({"ask": ASK, "text": 7}), "text that isn't words"),
            (
                ask(&json!({"folder": "src/r"})),
                "a folder that isn't a whole path",
            ),
            (ask(&json!({"folder": 7})), "a folder that isn't a path"),
            (
                ask(&json!({"folder": "core.nix"})),
                "a place's name for work started here",
            ),
            (
                ask(&json!({"folder": "src/r", "needs": ["cloud"]})),
                "a place that's neither a whole path nor a name",
            ),
            (
                ask(&json!({"needs": ["gpu"]})),
                "a need the launcher never asks",
            ),
            (ask(&json!({"needs": "cloud"})), "needs that aren't a list"),
            (ask(&json!({"on": "--all"})), "a machine named as a flag"),
            (ask(&json!({"on": "sk iff"})), "a machine of two words"),
            (
                ask(&json!({"folder": "..", "needs": ["cloud"]})),
                "a place named as the folder above",
            ),
        ] {
            assert!(
                request_of(&said).is_err_and(|refused| !refused.is_empty()),
                "{why} asks nothing, and says why"
            );
        }
    }

    /// A node standing in at a socket named for `name`, which answers
    /// each ask it is sent with the next of `replies`, hanging up with
    /// no word where that is empty, and gives back the lines it was sent
    /// once they are spent.
    fn nodes(
        name: &str,
        replies: Vec<&'static str>,
    ) -> (std::path::PathBuf, thread::JoinHandle<Vec<String>>) {
        let socket =
            std::env::temp_dir().join(format!("agents-sprout-{name}-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let asked = thread::spawn(move || {
            let sent = replies.into_iter().map(|reply| {
                let (stream, _) = listener.accept().expect("the sprout asks the node");
                let mut answering = stream.try_clone().expect("a stream to answer on");
                let mut line = String::new();
                BufReader::new(stream).read_line(&mut line).expect("a line");
                if !reply.is_empty() {
                    writeln!(answering, "{reply}").expect("the sprout answered");
                }
                line
            });
            sent.collect()
        });
        (socket, asked)
    }

    /// A node that answers one ask with `reply` and gives back its line.
    fn node(name: &str, reply: &'static str) -> (std::path::PathBuf, thread::JoinHandle<String>) {
        let (socket, asked) = nodes(name, vec![reply]);
        let first = thread::spawn(move || asked.join().expect("the node stood in").remove(0));
        (socket, first)
    }

    #[test]
    fn a_sprout_is_answered_with_where_the_node_started_it() {
        let (socket, asked) = node(
            "started",
            concat!(
                r#"{"Ok": {"Started": {"machine": "osprey", "held": "h1", "#,
                r#""folder": "/home/j/src/r", "attach": ["mycelium", "join", "h1"]}}}"#,
            ),
        );
        let answer = answer(
            &ask(&json!({"folder": "/home/j/src/r"})),
            Ok(()),
            Some(&socket),
        );
        // The answer is held to first, so one that never asked fails here
        // rather than waiting on a node nothing reaches.
        assert_eq!(
            answer,
            json!({"sprouted": {"machine": "osprey", "held": "h1", "folder": "/home/j/src/r",
                "attach": ["mycelium", "join", "h1"]}}),
            "where it started, as the node says"
        );
        let line = asked.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        let line: Value = serde_json::from_str(&line).expect("one line of JSON");
        assert_eq!(
            line,
            json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
                "folder": "/home/j/src/r", "surface": "launcher"}}),
            "one Sprout line, with no hello, saying the surface the shell is"
        );
    }

    /// How a node from before the word answers a sprout that says its
    /// surface, as serde words a key it doesn't know.
    const BEFORE: &str = concat!(
        r#"{"Err": "not a request: unknown field `surface`, "#,
        r#"expected one of `words`, `folder`"}"#,
    );

    /// A start, as a node answers one.
    const STARTED: &str = r#"{"Ok": {"Started": {"machine": "osprey", "held": "h1"}}}"#;

    #[test]
    fn a_node_from_before_surfaces_is_asked_again_without_one() {
        let (socket, asked) = nodes("before", vec![BEFORE, STARTED]);
        let answer = answer(&ask(&json!({})), Ok(()), Some(&socket));
        // Held to first, as above: one that asked once never joins below.
        assert_eq!(
            answer,
            json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
            "the same sprout starts once the word is left out"
        );
        let lines = asked.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        let lines: Vec<Value> = lines
            .iter()
            .map(|line| serde_json::from_str(line).expect("a line of JSON"))
            .collect();
        let words = json!(["https://github.com/o/r/issues/7"]);
        assert_eq!(
            lines,
            [
                json!({"Sprout": {"words": words, "surface": "launcher"}}),
                json!({"Sprout": {"words": words}})
            ],
            "first with the surface, then the same without it, and nothing more"
        );
    }

    /// How such a node answers where the line's opening names a secret
    /// (mycelium's node/secret.rs): in fixed words that name no key.
    const BEFORE_NAMING_A_SECRET: &str = concat!(
        r#"{"Err": "not a request: a line that named a secret's value "#,
        r#"didn't read as one, and is quoted nowhere"}"#,
    );

    /// A line the node reads with the word or without it no better, as
    /// it answers the first ask and then the second.
    const NEVER_READ: [&str; 2] = [
        r#"{"Err": "not a request: unknown field `surface`, expected `words`"}"#,
        r#"{"Err": "not a request: unknown field `needs`, expected `words`"}"#,
    ];

    /// Another machine's refusal as the node passes it on, its name ahead.
    const QUOTED: &str =
        r#"{"Err": "skiff said: not a request: unknown field `surface`, expected `words`"}"#;

    /// What the launcher's plain ask is answered by the node at `socket`,
    /// and how often the journal was told its one line.
    fn told_of(socket: &Path) -> (Value, usize) {
        let mut told = 0;
        let answer = answered(&ask(&json!({})), Ok(()), Some(socket), &mut |line| {
            assert_eq!(line, UNSURFACED, "the journal's one line");
            told += 1;
        });
        (answer, told)
    }

    /// The lines the node standing in at `socket` was sent, once it ends.
    fn sent(socket: &Path, stood: thread::JoinHandle<Vec<String>>) -> Vec<Value> {
        let lines = stood.join().expect("the node stood in");
        let _ = std::fs::remove_file(socket);
        let read = |line: &String| serde_json::from_str(line).expect("a line of JSON");
        lines.iter().map(read).collect()
    }

    fn unsprouted(why: &str) -> Value {
        json!({"error": {"code": "unsprouted", "message": why}})
    }

    #[test]
    fn a_node_that_reads_the_sprout_only_without_its_surface_is_told_of_and_asked_so_anew() {
        let started = json!({"sprouted": {"machine": "osprey", "held": "h1"}});
        for (name, before) in [("told", BEFORE), ("secret", BEFORE_NAMING_A_SECRET)] {
            let (socket, stood) = nodes(name, vec![before, STARTED, before, STARTED]);
            let twice = [told_of(&socket), told_of(&socket)];
            assert_eq!(
                twice,
                [(started.clone(), 1), (started.clone(), 1)],
                "{name}: the work starts each time, and the journal is told of each"
            );
            let surfaced: Vec<bool> = sent(&socket, stood)
                .iter()
                .map(|line| line["Sprout"]["surface"] == "launcher")
                .collect();
            assert_eq!(
                surfaced,
                [true, false, true, false],
                "{name}: each start says the word first, whatever the node made of the last"
            );
        }
    }

    #[test]
    fn a_line_the_node_reads_neither_way_is_its_answer_and_told_of_nowhere() {
        let (socket, stood) = nodes("neither", NEVER_READ.to_vec());
        // Held to first: an answer in the first refusal's words asked once,
        // and the stand-in below would wait on an ask that never comes.
        let why = "not a request: unknown field `needs`, expected `words`";
        assert_eq!(
            told_of(&socket),
            (unsprouted(why), 0),
            "the second ask's words, and no line saying it reads no surface, which isn't known"
        );
        let _ = sent(&socket, stood);
    }

    #[test]
    fn what_the_node_makes_of_the_sprout_without_its_surface_is_the_answer() {
        let judged = r#"{"Refused": {"code": "needs_folder", "why": "say where it works"}}"#;
        let mut refused = unsprouted("say where it works");
        refused["error"]["refusal"] = json!("needs_folder");
        let (socket, stood) = nodes("judged", vec![BEFORE, judged]);
        assert_eq!(
            told_of(&socket),
            (refused, 1),
            "a refusal its judging made: the node read the line, so the journal is told"
        );
        let _ = sent(&socket, stood);
        // The start is there for a third ask that must not come.
        let (socket, stood) = nodes("then-hung", vec![BEFORE, "", STARTED]);
        assert_eq!(
            told_of(&socket),
            (silent(), 0),
            "a hang-up: nothing is known of what the node reads, and it isn't asked again"
        );
        assert!(
            asked(&socket, &json!("the case's own"), PATIENCE).is_ok(),
            "the stand-in answered the case's line"
        );
        assert_eq!(
            sent(&socket, stood).last(),
            Some(&json!("the case's own")),
            "the line after the two asks is the case's"
        );
    }

    #[test]
    fn a_node_that_took_the_sprout_and_hung_up_is_not_asked_again() {
        // The start is there for an ask that must not come: one that did
        // would be answered it, and the answer below would be no silence.
        let (socket, stood) = nodes("hung", vec!["", STARTED]);
        assert_eq!(
            told_of(&socket),
            (silent(), 0),
            "silence is the answer, since the work may have begun"
        );
        // The case's own line ends the stand-in's wait.
        let ended = asked(&socket, &json!("the case's own"), PATIENCE);
        assert!(ended.is_ok(), "the stand-in answered the case's line");
        let lines = sent(&socket, stood);
        assert_eq!(
            (lines.len(), &lines[1]),
            (2, &json!("the case's own")),
            "the sprout was sent once, and the next line is the case's"
        );
    }

    #[test]
    fn an_answer_the_node_made_of_a_sprout_it_read_is_asked_once() {
        let mut judged = unsprouted("say where it works");
        judged["error"]["refusal"] = json!("needs_folder");
        let quoted = "skiff said: not a request: unknown field `surface`, expected `words`";
        let others = [
            (
                STARTED,
                json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
            ),
            (
                r#"{"Refused": {"code": "needs_folder", "why": "say where it works"}}"#,
                judged,
            ),
            (QUOTED, unsprouted(quoted)),
        ];
        for (at, (reply, wanted)) in others.into_iter().enumerate() {
            let (socket, stood) = nodes(&format!("other-{at}"), vec![reply]);
            // One asked again finds its node gone or silent, and says that
            // in place of the node's answer.
            assert_eq!(
                told_of(&socket),
                (wanted, 0),
                "reply {at} is the answer, and the journal is told nothing"
            );
            assert_eq!(sent(&socket, stood).len(), 1, "reply {at}: asked once");
        }
    }

    #[test]
    fn the_journal_is_told_once_however_often_such_a_node_is_met() {
        let (told, mut said) = (AtomicBool::new(false), 0);
        for _ in 0..3 {
            once(&told, || said += 1);
        }
        assert_eq!(said, 1, "told the first time, and never after");
    }

    #[test]
    fn the_second_ask_waits_what_the_first_left_of_the_whole() {
        let secs = Duration::from_secs;
        assert_eq!(
            [
                left(secs(50), secs(20)),
                left(secs(50), secs(50)),
                left(secs(50), secs(70))
            ],
            [secs(30), LEAST, LEAST],
            "what is left of the wait, and a moment where nothing is"
        );
    }

    #[test]
    fn a_sprout_the_node_refuses_says_the_nodes_words() {
        let (socket, asked) = node(
            "refused",
            r#"{"Err": "/home/j isn't a repository's folder"}"#,
        );
        let answer = answer(&ask(&json!({})), Ok(()), Some(&socket));
        assert_eq!(
            answer,
            json!({"error": {"code": "unsprouted",
                "message": "/home/j isn't a repository's folder"}}),
            "the node's own reason"
        );
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
    }

    #[test]
    fn a_sprout_the_node_refuses_by_code_says_its_words_and_code() {
        for (name, reply) in [
            (
                "coded",
                r#"{"Refused": {"code": "needs_folder", "why": "say which"}}"#,
            ),
            (
                "coded-ok",
                r#"{"Ok": {"Refused": {"code": "needs_folder", "why": "say which"}}}"#,
            ),
        ] {
            let (socket, asked) = node(name, reply);
            assert_eq!(
                answer(&ask(&json!({})), Ok(()), Some(&socket)),
                json!({"error": {"code": "unsprouted", "message": "say which",
                    "refusal": "needs_folder"}}),
                "{name}: the node's words, and the code it refused by"
            );
            let _ = asked.join();
            let _ = std::fs::remove_file(&socket);
        }
        for (name, reply) in [
            (
                "odd-code",
                r#"{"Refused": {"code": "Needs Folder", "why": "say which"}}"#,
            ),
            ("no-code", r#"{"Refused": {"why": "say which"}}"#),
        ] {
            let (socket, asked) = node(name, reply);
            assert_eq!(
                answer(&ask(&json!({})), Ok(()), Some(&socket)),
                json!({"error": {"code": "unsprouted", "message": "say which"}}),
                "{name}: its words alone, with no code that isn't one"
            );
            let _ = asked.join();
            let _ = std::fs::remove_file(&socket);
        }
        let (socket, asked) = node("no-words", r#"{"Refused": {"code": "needs_folder"}}"#);
        let answer = answer(&ask(&json!({})), Ok(()), Some(&socket));
        assert!(
            answer["error"]["message"]
                .as_str()
                .is_some_and(|why| why.starts_with("the node's answer couldn't be read")),
            "one with no words is unread: {answer}"
        );
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
    }

    #[test]
    fn a_node_that_took_the_ask_and_fell_silent_may_yet_start_it() {
        let socket =
            std::env::temp_dir().join(format!("agents-sprout-silent-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let held = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the sprout asks the node");
            // Held open, saying nothing, past the patience below.
            thread::sleep(Duration::from_millis(600));
            drop(stream);
        });
        let request = request_of(&ask(&json!({}))).expect("a sprout");
        let answered = asked(&socket, &request, Duration::from_millis(200));
        assert!(
            matches!(answered, Err(Unanswered::Silent)),
            "a node that took the ask and said nothing is silent, never unreached"
        );
        assert_eq!(
            silent(),
            json!({"error": {"code": "unanswered", "message": SILENT}}),
            "and is said as one that may still start it, coded apart from a refusal"
        );
        assert!(
            SILENT.contains("may still start it"),
            "it says so: {SILENT}"
        );
        let _ = held.join();
        let _ = std::fs::remove_file(&socket);
    }

    #[test]
    fn a_node_answer_that_isnt_a_sprouts_is_unread() {
        for (name, reply) in [
            ("other", r#"{"Ok": {"Other": 1}}"#),
            ("garbled", "not json"),
        ] {
            let (socket, asked) = node(name, reply);
            let answer = answer(&ask(&json!({})), Ok(()), Some(&socket));
            assert!(
                answer["error"]["message"]
                    .as_str()
                    .is_some_and(|why| why.starts_with("the node's answer couldn't be read")),
                "{name}: {answer}"
            );
            let _ = asked.join();
            let _ = std::fs::remove_file(&socket);
        }
    }

    #[test]
    fn a_sprout_not_the_shells_or_with_no_node_isnt_asked() {
        let gone = std::env::temp_dir().join("agents-sprout-no-node.sock");
        let not_shell = answer(
            &ask(&json!({})),
            Err("only the launcher starts new work here".to_owned()),
            Some(&gone),
        );
        assert_eq!(
            not_shell,
            json!({"error": {"code": "unsprouted",
                "message": "only the launcher starts new work here"}}),
            "anyone but the shell is refused before the node is asked"
        );
        let nowhere = answer(&ask(&json!({"folder": "src"})), Ok(()), Some(&gone));
        assert!(
            nowhere["error"]["message"]
                .as_str()
                .is_some_and(|why| why.contains("whole path")),
            "a sprout it can't send says why: {nowhere}"
        );
        let unreached = answer(&ask(&json!({})), Ok(()), Some(&gone));
        assert!(
            unreached["error"]["message"]
                .as_str()
                .is_some_and(|why| why.starts_with("the node couldn't be reached: ")),
            "a node that isn't there wasn't reached, so nothing started: {unreached}"
        );
        let none = answer(&ask(&json!({})), Ok(()), None);
        assert_eq!(
            none["error"]["message"],
            json!("this machine runs no node to start new work on"),
            "with no node, nothing could start it: {none}"
        );
    }
}
