//! Start New Work, done as the launcher asks for it (Agents.qml): new
//! work begun from what Joel said, a link alone or words in a folder,
//! asked of the realm's node as a `Sprout` in the node's own protocol,
//! the line `mycelium sprout` sends (mycelium's PROTOCOL.md). The node
//! judges the folder, makes the quest and starts its session held in no
//! window, so the launcher runs no command for it and both ask the same
//! code. Only the shell and a portal may ask (asker.rs), since the node
//! takes this daemon for Joel, and the node is told which of the two it
//! was, a word this daemon writes from what it proved of its asker. The
//! one word an ask may say of its door is the shell's of its own talk
//! line (`surface`, as the node's key is named); no other is sent. A
//! start of that line's may also name the id its hypha is made as
//! (`quest_as`), which the void's program minted for it, so the line
//! can say the cell's address before the cell is up. An ask may say
//! as well that the person typed its words at the surface's own prompt
//! (`typed_here`, as the node's key is named): the boolean true says
//! so and nothing else does, and it is written to the node only of a
//! surface proved to have such a prompt, the shell or a portal. What
//! the words are is the node's to judge, which keeps the word in the
//! start's mark and refuses it of a link alone.
//!
//! A portal asks the same ask. What the node says is passed whole:
//! where it started the work (`sprouted`), and a refusal its judging
//! made (`judged`, beside its words and its code). Three ways no node
//! was asked have a code each, so a portal knows its own road to the
//! node is the one to take: `unproved` where what asked is neither
//! surface, `no-node` where this machine runs none, `other-realm` where
//! the ask names a realm this daemon's node isn't of. A node that was
//! asked and gave no answer in time is `unanswered`: it may still start
//! the work, so that is no leave to ask again. Every other refusal is
//! `unsprouted`, the node's and this daemon's alike: an ask that says
//! no sprout this daemon sends, and a node that couldn't be reached,
//! say so in their words alone. Nothing is kept of a portal's
//! start as the shell's is (starts.rs), so a hang-up before the answer
//! says nothing of whether the node was asked, and is no leave to ask
//! by another road.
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

use crate::asker;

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
pub const UNSURFACED: &str = "agents: the node here reads no `surface` on a sprout, so new \
     work asked for from the launcher or a portal is asked for again without it and starts \
     as it did before, read as the person's only by what they type to it: each start says \
     the word first, so the first after the node is updated keeps it; no more of these are \
     told of until the agents daemon starts again";

/// What the journal is told, once, where the node here read a sprout
/// only without the id its hypha is made as.
pub const UNNAMED: &str = "agents: the node here reads no `quest_as` on a sprout, so a cell \
     started for a line said at the talk line is asked for again without it and its address \
     is known only once it is up: each such start says the id first, so the first after the \
     node is updated keeps it; no more of these are told of until the agents daemon starts \
     again";

/// What the journal is told, once, where the node here read a sprout
/// only without the word that its words were typed.
pub const UNTYPED: &str = "agents: the node here reads no `typed_here` on a sprout, so new \
     work whose words the person typed starts with nothing vouching them theirs; told once \
     until the agents daemon starts again";

/// The codes a sprout that asked no node is refused by, beside
/// `unsprouted` for one that says no sprout the node could take.
const UNPROVED: &str = "unproved";
const NO_NODE: &str = "no-node";
const OTHER_REALM: &str = "other-realm";

/// Whether the journal was told [`UNSURFACED`] since the daemon began.
static UNSURFACED_TOLD: AtomicBool = AtomicBool::new(false);

/// Whether the journal was told [`UNNAMED`] since the daemon began.
static UNNAMED_TOLD: AtomicBool = AtomicBool::new(false);

/// Whether the journal was told [`UNTYPED`] since the daemon began.
static UNTYPED_TOLD: AtomicBool = AtomicBool::new(false);

/// The longest id a node carries for a hypha (mycelium's `quest` key).
const LONGEST_ID: usize = 40;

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

/// The id `said` names for the new work's hypha (`quest_as`), none where
/// it names none: held to the shape the node holds one to, letters,
/// digits and dashes with no dash first, so an id of no shape is said
/// here and no node is asked.
fn made_as(said: &Value) -> Result<Option<&str>, String> {
    let shaped = |id: &&str| {
        !id.starts_with('-')
            && id.len() <= LONGEST_ID
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    };
    match &said["quest_as"] {
        Value::Null => Some(None),
        Value::String(id) if id.is_empty() => Some(None),
        Value::String(id) => Some(id.as_str()).filter(shaped).map(Some),
        _ => None,
    }
    .ok_or_else(|| "the id named for the new work's hypha isn't one a node carries".to_owned())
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

/// The realm the node at `node` is of, which its socket is named for
/// (`<realm>.sock`, as the account's module starts this daemon), none
/// where its name says no plain word.
fn realm_of(node: &Path) -> Option<&str> {
    node.file_stem()
        .and_then(|realm| realm.to_str())
        .filter(|realm| plain(realm))
}

/// Why a sprout that names its `realm` isn't one for the node at `node`,
/// none where it names none or names that node's own: the realm isn't
/// one plain word, or it is another's, which this daemon asks nothing of.
fn elsewhere_realm(said: &Value, node: &Path) -> Option<Value> {
    let realm = match &said["realm"] {
        Value::Null => return None,
        Value::String(realm) if realm.is_empty() => return None,
        Value::String(realm) if plain(realm) => realm.as_str(),
        _ => return Some(refused("that realm's name isn't one plain word")),
    };
    let own = realm_of(node);
    (own != Some(realm)).then(|| {
        let own = own.map_or_else(
            || "a realm it can't name".to_owned(),
            |own| format!("the realm {own}"),
        );
        coded(
            OTHER_REALM,
            &format!(
                "new work starts here in {own} alone, and the ask named the realm {realm}, so \
                 nothing was started: `mycelium --realm {realm} sprout` asks that realm's node"
            ),
        )
    })
}

/// The answer to a sprout: `sprouted` with where the node started it,
/// whole, or an error in the node's words, with the code it refused by
/// where it gave one (`refusal`, as `needs_folder`) and its refusal whole
/// (`judged`), or why it wasn't asked: `asker` says which surface asked
/// (asker.rs), and `node` is the realm's, none where this machine runs no
/// node. A node from before a sprout said its surface is told of in the
/// journal once ([`UNSURFACED`]), and so is one from before a sprout
/// named the id its hypha is made as ([`UNNAMED`]) or said its words
/// were typed ([`UNTYPED`]).
pub fn answer(said: &Value, asker: Result<&str, String>, node: Option<&Path>) -> Value {
    answered(said, asker, node, &mut |line| {
        once(flag_of(line), || eprintln!("{line}"));
    })
}

/// What holds whether the journal was told `line`, one of the three it
/// is told of a node that reads a sprout only without a word.
fn flag_of(line: &str) -> &'static AtomicBool {
    if line == UNNAMED {
        &UNNAMED_TOLD
    } else if line == UNTYPED {
        &UNTYPED_TOLD
    } else {
        &UNSURFACED_TOLD
    }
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
/// A start of the talk line's that names the id its hypha is made as is
/// written with that first, and without it where the node couldn't read
/// it, told as [`UNNAMED`] by the same rule, before its surface goes.
/// A start that says its words were typed says so first of all, and is
/// written without the word where the node couldn't read it, told as
/// [`UNTYPED`]: it then starts with nothing vouching its words, and is
/// never refused for the word by this daemon. No other answer is asked
/// again, a silence least of all, since the work may have begun.
fn answered(
    said: &Value,
    asker: Result<&str, String>,
    node: Option<&Path>,
    told: &mut dyn FnMut(&str),
) -> Value {
    let Some(node) = node else {
        return coded(NO_NODE, "this machine runs no node to start new work on");
    };
    let surface = match asker {
        Ok(surface) => surface,
        Err(why) => return coded(UNPROVED, &why),
    };
    let typed = typed_here(said, surface);
    let surface = door(said, surface);
    if let Some(elsewhere) = elsewhere_realm(said, node) {
        return elsewhere;
    }
    let request = match request_of(said) {
        Ok(request) => request,
        Err(why) => return refused(&why),
    };
    // Only the line's own start names an id: no other door mints one.
    let id = match made_as(said) {
        Ok(id) => id.filter(|_| surface == asker::LINE),
        Err(why) => return refused(&why),
    };
    let patience = if elsewhere(&request) {
        PATIENCE_ELSEWHERE
    } else {
        PATIENCE
    };
    let began = Instant::now();
    // The sprout as it is first written, the fullest, and each way it
    // is written after, a word fewer each time, with what the journal
    // is told where the node read that one and not the one before.
    let mut first = surfaced(&request, surface);
    let mut again = vec![(request, UNSURFACED)];
    let words = [
        ("quest_as", id.map(Value::from), UNNAMED),
        ("typed_here", typed.then_some(Value::Bool(true)), UNTYPED),
    ];
    for (key, word, line) in words {
        if let Some(word) = word {
            again.insert(0, (first.clone(), line));
            first["Sprout"][key] = word;
        }
    }
    let mut replied = asked(node, &first, patience);
    for (next, line) in &again {
        if !replied.as_ref().is_ok_and(unread) {
            break;
        }
        replied = asked(node, next, left(patience, began.elapsed()));
        if replied.as_ref().is_ok_and(|reply| !unread(reply)) {
            told(line);
        }
    }
    match replied {
        Ok(reply) => match (&reply["Ok"]["Started"], &reply["Err"], refusal_of(&reply)) {
            (Value::Object(started), _, _) => json!({"sprouted": started}),
            (_, Value::String(why), _) => refused(why),
            (_, _, Some((code, why))) => {
                let mut answer = refused(why);
                if let Some(code) = code {
                    answer["error"]["refusal"] = json!(code);
                }
                // Not `refused`, which the shell's acts read as a code.
                answer["error"]["judged"] = judged(&reply).clone();
                answer
            }
            _ => refused(&format!("the node's answer couldn't be read: {reply}")),
        },
        Err(Unanswered::Unreached(why)) => refused(&format!("the node couldn't be reached: {why}")),
        Err(Unanswered::Silent) => silent(),
    }
}

/// The door a sprout is said to the node as asked from: the surface
/// `proved` of what asked, or the talk line's where that is the shell
/// and its ask says so (`surface`). No other word an ask says of its
/// door is sent, a portal's least of all, so a start names no door its
/// asker wasn't proved to hold.
fn door<'a>(said: &Value, proved: &'a str) -> &'a str {
    if proved == asker::LAUNCHER && said["surface"] == asker::LINE {
        asker::LINE
    } else {
        proved
    }
}

/// Whether `said` says the person typed its words at the prompt of the
/// surface `proved` of what asks: the boolean true of its own key and
/// nothing else, and only of a surface that has such a prompt, the
/// shell, for its launcher and its talk line, or a portal. It is read
/// of what was proved and never of the door an ask says, and what the
/// words are is left to the node.
fn typed_here(said: &Value, proved: &str) -> bool {
    let prompts = [asker::LAUNCHER, asker::PORTAL];
    said["typed_here"] == Value::Bool(true) && prompts.contains(&proved)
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

/// The refusal the node's judging made, whole as it said it, alone or
/// under `Ok`; null where `reply` holds none.
fn judged(reply: &Value) -> &Value {
    reply
        .get("Refused")
        .unwrap_or_else(|| &reply["Ok"]["Refused"])
}

/// The code and words of a refusal its judging made, as the node says
/// one, `{"Refused": {"code", "why"}}` (mycelium's PROTOCOL.md), alone or
/// under `Ok`; none where it gave no words, and no code where it gave
/// none that's a plain word of letters and underscores.
pub(crate) fn refusal_of(reply: &Value) -> Option<(Option<&str>, &str)> {
    let refusal = judged(reply);
    let code = refusal["code"].as_str().filter(|code| {
        !code.is_empty()
            && code
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
    });
    let why = refusal["why"].as_str().filter(|why| !why.is_empty())?;
    Some((code, why))
}

/// Why the node gave no answer: it couldn't be reached, or the ask
/// couldn't be written to it, so nothing was asked; or it took the ask
/// and fell silent or hung up, so the work may yet start.
pub(crate) enum Unanswered {
    Unreached(io::Error),
    Silent,
}

fn refused(why: &str) -> Value {
    coded("unsprouted", why)
}

/// A refusal by `code`, in the words `why`.
fn coded(code: &str, why: &str) -> Value {
    json!({"error": {"code": code, "message": why}})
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
    let stream = UnixStream::connect(socket).map_err(Unanswered::Unreached)?;
    asked_over(stream, request, patience)
}

/// Asks `request` over `stream`, a line to the node already reached.
fn asked_over(
    mut stream: UnixStream,
    request: &Value,
    patience: Duration,
) -> Result<Value, Unanswered> {
    stream
        .set_read_timeout(Some(patience))
        .and_then(|()| stream.set_write_timeout(Some(patience)))
        .map_err(Unanswered::Unreached)?;
    // A line that couldn't be written whole is one the node never read
    // as an ask, so it began nothing: unreached, not silent.
    writeln!(stream, "{request}").map_err(Unanswered::Unreached)?;
    let mut line = String::new();
    match BufReader::new(stream).read_line(&mut line) {
        Ok(read) if read > 0 => Ok(serde_json::from_str(&line).unwrap_or(Value::Null)),
        _ => Err(Unanswered::Silent),
    }
}

#[cfg(test)]
mod tests;
