//! A holder's wait for its turn: a held program that resumes a session,
//! such as `pi --session <id>`, starts only once its node lets it, so a
//! restart's sessions come back a few at a time rather than all at once
//! (the node's `turns` says how they are let through).
//!
//! Whatever goes wrong goes the old way: a node that isn't there, can't
//! be reached, is too old to know turns, or restarts while the holder
//! waits lets the program start at once, so no session is left
//! waiting for ever on a node that won't answer. One that took the ask
//! and then says nothing is such a node too: the holder asks to be
//! told while its turn waits, so silence longer than [`SILENT_MOST`]
//! after it was told so, or than [`UNHEARD_MOST`] before any word,
//! starts the program, and the node's log says it did.
//!
//! Long because the reading of a shell's script, which says the
//! session a command resumes, lies beside the wait it is read for.

use std::iter::Peekable;
use std::path::Path;
use std::str::Chars;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use crate::wire::{Reply, Request, Response};

/// How long a holder told that its turn waits hears nothing before it
/// starts its program: ten of the second a node leaves between saying
/// so, since a loaded node may stall for some, and starting every
/// waiting program then is the harm turns are there to stop.
pub const SILENT_MOST: Duration = Duration::from_secs(10);

/// How long a holder that asked to be told hears nothing at all before
/// it starts its program: as long as a node has to take clients after
/// a build it took, since one just started takes none until it has
/// read its store, for minutes, while the holders it is to hold back
/// ask. A running holder keeps the bound of the build it started on.
pub const UNHEARD_MOST: Duration = crate::take::started::TAKES_CLIENTS_WITHIN;

/// Whether `why` is how a node too old to know `TurnTold` refuses it:
/// by these opening words and that name, which stay as they are.
fn too_old(why: &str) -> bool {
    why.starts_with("not a request") && why.contains("`TurnTold`")
}

/// The words before the session a command resumes.
const RESUMING: [&str; 2] = ["--session", "--session-id"];

/// The session `command` resumes, by id, wherever its words name one
/// after `--session` or `--session-id`, whole or within the script a
/// shell runs, as `sh -c "... exec pi --session <id>"` does. A word is
/// only ever read whole: one holding a person's words, as
/// `QUEST_WORKFLOW_FIRST_TEXT=fix --session ...` does, names nothing. A
/// session named by its log's path, as
/// `.../2026-11-14T22-23-37-209Z_<id>.jsonl`, is the id that path ends in.
#[must_use]
pub fn resumed(command: &[String]) -> Option<String> {
    trimmed(named(command).first()?)
}

/// Whether `command` resumes `session`: by the very word it names, or a
/// log's path ending in it, as `.../<time>Z_<session>.jsonl`, since
/// [`resumed`] reads an `_` or a `.` as a log path's, and an id may hold
/// either. So `pi --session a_b` resumes `a_b`, though [`resumed`] says
/// `b`. It errs toward a match, as `x_a` resuming `a` too, and as any
/// word the command names a session by, not only the first, since a
/// match only refuses a reopening, where a miss would start a second pi.
#[must_use]
pub fn resumes(command: &[String], session: &str) -> bool {
    named(command).into_iter().any(|word| {
        let stem = Path::new(&word).file_stem().and_then(|stem| stem.to_str());
        word == session
            || stem == Some(session)
            || stem.is_some_and(|stem| {
                stem.strip_suffix(session)
                    .is_some_and(|it| it.ends_with('_'))
            })
    })
}

/// Whether `command` names `session` and no other: by the very word
/// after `--session` or `--session-id`, or by a log's path, a word
/// ending `.jsonl` whose name is the session or ends in it after its
/// last `_`, as `.../<time>Z_<session>.jsonl` does. Where
/// [`resumes`] errs toward a match, since a match there only holds a
/// start back, this errs toward none, for one that acts on the
/// match: so the bare word `x_a` names `x_a` and never `a`. A log's
/// path is read as its name is written, TIME, `_`, then the id, so
/// `..._x_a.jsonl` names `a`.
///
/// What it gives: a line kept of a hold, and a hold said for a
/// session begun again, is that session's own and never one whose
/// command only ends in its id.
#[must_use]
pub fn names(command: &[String], session: &str) -> bool {
    named(command).into_iter().any(|word| {
        let path = Path::new(&word);
        let stem = path.file_stem().and_then(|stem| stem.to_str());
        word == session
            || path.extension().is_some_and(|kind| kind == "jsonl")
                && stem.is_some_and(|stem| {
                    stem == session || stem.rsplit_once('_').is_some_and(|(_, id)| id == session)
                })
    })
}

/// Every session `command` names by `--session` or `--session-id`, under
/// any program or in a shell's `-c` script with its positional
/// parameters filled in: each such word, first to last, and each id that
/// word may end in where it is a log's path, as [`tails`] reads them.
/// It errs toward naming too many, as [`resumes`] does, since each is
/// only held to what stands. An id a script works out as it runs, or a
/// resume naming none, as `--continue`, is not found.
#[must_use]
pub fn sessions_named(command: &[String]) -> Vec<String> {
    let mut sessions = Vec::new();
    for word in named(command) {
        let ids = tails(&word);
        for session in std::iter::once(word).chain(ids) {
            if !session.is_empty() && !sessions.contains(&session) {
                sessions.push(session);
            }
        }
    }
    sessions
}

/// Each word [`sessions_named`] finds, as `command` writes it, never the
/// id a log's path ends in: the words pi may take for the start of an
/// id, which a path's tail never is.
#[must_use]
pub fn words_named(command: &[String]) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for word in named(command) {
        if !word.is_empty() && !words.contains(&word) {
            words.push(word);
        }
    }
    words
}

/// Each word of `command` as what it runs reads them: the script a
/// shell runs given as the words that shell makes of it
/// ([`script_words`]), every other word whole.
#[must_use]
pub fn words(command: &[String]) -> Vec<String> {
    command
        .iter()
        .enumerate()
        .flat_map(|(at, word)| {
            if is_script(command, at) {
                script_words(word, &command[at + 1..])
            } else {
                vec![word.clone()]
            }
        })
        .collect()
}

/// Each word naming a session `command` resumes, first to last, as
/// [`resumed`] finds the first, before it is read as a log's path.
fn named(command: &[String]) -> Vec<String> {
    let read = words(command);
    let words: Vec<&str> = read.iter().map(String::as_str).collect();
    words
        .iter()
        .enumerate()
        .filter_map(|(at, word)| {
            if let Some((flag, id)) = word.split_once('=')
                && RESUMING.contains(&flag)
            {
                return Some(id);
            }
            RESUMING
                .contains(word)
                .then(|| words.get(at + 1).copied())
                .flatten()
        })
        .map(str::to_owned)
        .collect()
}

/// Each id a log's path `named` may end in, as
/// `.../2026-11-14T22-23-37-209Z_<id>.jsonl` does: what follows each
/// `_` of its stem, longest first, since an id may hold an `_` itself,
/// as `a_b` does, or the whole stem where it holds none. It errs toward
/// naming too many, as [`resumes`] does, since each only holds a start
/// back, where a miss starts a second pi.
fn tails(named: &str) -> Vec<String> {
    let Some(stem) = Path::new(named).file_stem().and_then(|stem| stem.to_str()) else {
        return Vec::new();
    };
    let mut starts: Vec<usize> = stem.match_indices('_').map(|(at, _)| at + 1).collect();
    if starts.is_empty() {
        starts.push(0);
    }
    starts
        .into_iter()
        .map(|at| &stem[at..])
        .filter(|id| !id.is_empty() && !id.starts_with('-'))
        .map(str::to_owned)
        .collect()
}

/// The id `named` gives, where it may be a log's path, as
/// `.../2026-11-14T22-23-37-209Z_<id>.jsonl` is.
fn trimmed(named: &str) -> Option<String> {
    let id = Path::new(named).file_stem()?.to_str()?.rsplit('_').next()?;
    (!id.is_empty() && !id.starts_with('-')).then(|| id.to_owned())
}

/// The shells whose `-c` takes a script, by their program's file name.
const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "ksh", "mksh"];

/// What ends a word in a script outside quotes, besides a space.
const BETWEEN_WORDS: &str = ";&|()<>";

/// Whether the word `at` in `command` is a script a shell runs: the one
/// after its `-c`, alone or among other flags as `-lc` and `-lic` are,
/// where the program those flags follow is a shell. Another program's
/// `-c`, as pi's own, takes no script, so its next word stays whole.
pub(super) fn is_script(command: &[String], at: usize) -> bool {
    let Some(before) = at.checked_sub(1) else {
        return false;
    };
    let flags = &command[before];
    let short = flags
        .strip_prefix('-')
        .is_some_and(|letters| letters.chars().all(|letter| letter.is_ascii_alphabetic()));
    if !short || !flags.contains('c') {
        return false;
    }
    command[..before]
        .iter()
        .rev()
        .find(|word| !word.starts_with('-'))
        .and_then(|program| Path::new(program).file_name()?.to_str())
        .is_some_and(|name| SHELLS.contains(&name))
}

/// The words a shell makes of `script`, its quotes taken off: what's
/// within quotes, `"..."`, `'...'` or bash's `$'...'`, or after a
/// backslash, stays within its word. A positional parameter, `$3` or
/// `${3}`, is what `given` holds there, `$0` first, as a script handed
/// its arguments reads them; nothing else is expanded.
pub(super) fn script_words(script: &str, given: &[String]) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    // The quote open: ', ", or $ for bash's $'...', whose backslash
    // escapes its next letter.
    let mut quote: Option<char> = None;
    let mut letters = script.chars().peekable();
    while let Some(letter) = letters.next() {
        let held = match quote {
            Some('\'') if letter == '\'' => {
                quote = None;
                None
            }
            Some('\'') => Some(letter.to_string()),
            Some(open) => match letter {
                '"' if open == '"' => {
                    quote = None;
                    None
                }
                '\'' if open == '$' => {
                    quote = None;
                    None
                }
                '\\' => escaped(&mut letters, open == '"'),
                '$' if open == '"' => Some(parameter(&mut letters, given)),
                _ => Some(letter.to_string()),
            },
            None => match letter {
                '\'' | '"' => {
                    quote = Some(letter);
                    Some(String::new())
                }
                '$' if letters.peek() == Some(&'\'') => {
                    letters.next();
                    quote = Some('$');
                    Some(String::new())
                }
                '\\' => escaped(&mut letters, false),
                '$' => Some(parameter(&mut letters, given)),
                _ if letter.is_whitespace() || BETWEEN_WORDS.contains(letter) => {
                    words.extend(word.take());
                    None
                }
                _ => Some(letter.to_string()),
            },
        };
        if let Some(held) = held {
            word.get_or_insert_with(String::new).push_str(&held);
        }
    }
    words.extend(word);
    words
}

/// What a backslash makes of the letter after it: nothing of a newline,
/// which only continues the line, else that letter. Within double
/// quotes (`quoted`) only `$`, `` ` ``, `"` and `\` are escaped; before
/// any other letter the backslash stays.
fn escaped(letters: &mut Peekable<Chars<'_>>, quoted: bool) -> Option<String> {
    match letters.next() {
        None | Some('\n') => None,
        Some(letter) if quoted && !"$`\"\\".contains(letter) => Some(format!("\\{letter}")),
        Some(letter) => Some(letter.to_string()),
    }
}

/// What follows a `$` in a script: the positional parameter it names,
/// `$3` or `${3}`, from `given`, `$0` first, empty when unset; any other
/// `$` stays as it is.
fn parameter(letters: &mut Peekable<Chars<'_>>, given: &[String]) -> String {
    let at = match letters.peek() {
        Some(digit) if digit.is_ascii_digit() => {
            letters.next().and_then(|digit| digit.to_digit(10))
        }
        Some('{') => {
            // Only `${`, digits, then `}` names one; anything else in the
            // braces leaves the `$` as it is, and the letters unread.
            let mut ahead = letters.clone();
            ahead.next();
            let mut digits = String::new();
            while let Some(digit) = ahead.next_if(char::is_ascii_digit) {
                digits.push(digit);
            }
            if ahead.next() == Some('}') {
                *letters = ahead;
                digits.parse::<u32>().ok()
            } else {
                None
            }
        }
        _ => None,
    };
    match at {
        Some(at) => usize::try_from(at)
            .ok()
            .and_then(|at| given.get(at))
            .cloned()
            .unwrap_or_default(),
        None => "$".to_owned(),
    }
}

/// Waits until the node serving `socket` gives `session` its turn.
/// Where it says it can't, can't be asked, or is silent for longer
/// than [`SILENT_MOST`] while the turn waits or [`UNHEARD_MOST`] before
/// any word, the program starts at once, as before nodes gave turns;
/// a start on silence is said on the holder's log, since nothing else
/// tells it from a turn. A node too old to tell a holder that it waits
/// is asked the way it knows, which no silence ends.
pub async fn wait(socket: &Path, session: &str) {
    let session = session.to_owned();
    let told = Request::TurnTold {
        session: session.clone(),
    };
    match answered(socket, &told, true).await {
        Answered::Starts => {}
        Answered::Refused => {
            answered(socket, &Request::Turn { session }, false).await;
        }
        Answered::Silent(most) => crate::lines::say(&format!(
            "mycelium: its node said nothing for {} seconds while {session} waited its \
             turn, so its program starts out of turn",
            most.as_secs()
        )),
    }
}

/// How a node answered an ask for a turn.
#[derive(Debug, PartialEq, Eq)]
enum Answered {
    /// Its turn came, or its node went, wasn't there, or refused one.
    Starts,
    /// The node said nothing for this long, the most it is waited on.
    Silent(Duration),
    /// A node too old to know the ask refused it.
    Refused,
}

/// What the node serving `socket` answers `ask` for a turn, each line
/// saying that the turn waits read past. Where it is `bounded`, no line
/// within [`UNHEARD_MOST`], or [`SILENT_MOST`] once told so, is silence.
async fn answered(socket: &Path, ask: &Request, bounded: bool) -> Answered {
    let Ok(stream) = UnixStream::connect(socket).await else {
        return Answered::Starts;
    };
    let (reading, mut writing) = stream.into_split();
    let Ok(mut line) = serde_json::to_vec(ask) else {
        return Answered::Starts;
    };
    line.push(b'\n');
    if writing.write_all(&line).await.is_err() {
        return Answered::Starts;
    }
    let mut lines = BufReader::new(reading).lines();
    // Until its first word the node may not have taken the ask at all.
    let mut silent_most = bounded.then_some(UNHEARD_MOST);
    loop {
        let next = lines.next_line();
        let heard = match silent_most {
            Some(most) => match tokio::time::timeout(most, next).await {
                Ok(heard) => heard,
                Err(_) => return Answered::Silent(most),
            },
            None => next.await,
        };
        // Its going away, as a node restarting does, ends the wait.
        let Ok(Some(said)) = heard else {
            return Answered::Starts;
        };
        match serde_json::from_str::<Reply>(&said) {
            Ok(Ok(Response::Waits)) => silent_most = silent_most.map(|_| SILENT_MOST),
            Ok(Err(why)) if too_old(&why) => return Answered::Refused,
            // Any other line is the turn or a refusal: it starts.
            _ => return Answered::Starts,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};

    use super::*;

    fn words(all: &[&str]) -> Vec<String> {
        all.iter().map(|word| (*word).to_owned()).collect()
    }

    // Round council-20261125T115239116-000008: a relayed start is held
    // to every session it names, by whatever program, in whatever shape.
    #[test]
    fn every_session_a_command_names_is_found_whatever_runs_it() {
        let cases: [(&[&str], &[&str]); 8] = [
            (&["pi", "--session", "s-1", "--thinking", "high"], &["s-1"]),
            (&["env", "A=b", "pi", "--session=s-1", "go"], &["s-1"]),
            (&["/nix/store/x-pi/bin/pi", "--session-id", "s-2"], &["s-2"]),
            (
                &["sh", "-c", "exec pi --session \"$1\"", "sh", "s-3"],
                &["s-3"],
            ),
            (
                &["pi", "--session", "/l/2026-11-14T22-23-37-209Z_s-4.jsonl"],
                &["/l/2026-11-14T22-23-37-209Z_s-4.jsonl", "s-4"],
            ),
            // An id holding an `_` is held by its log's path as by its own.
            (
                &["pi", "--session", "/l/2026-11-14T22-23-37-209Z_a_b.jsonl"],
                &["/l/2026-11-14T22-23-37-209Z_a_b.jsonl", "a_b", "b"],
            ),
            (&["pi", "--session", "a", "--session", "a"], &["a"]),
            (&["pi", "QUEST_WORKFLOW_FIRST_TEXT=fix --session s-5"], &[]),
        ];
        for (command, sessions) in cases {
            assert_eq!(
                sessions_named(&words(command)),
                words(sessions),
                "{command:?}"
            );
        }
    }

    #[test]
    fn a_command_resumes_the_session_it_names() {
        let cases = [
            (words(&["pi", "--session", "01a1-ab"]), Some("01a1-ab")),
            (
                words(&["pi", "--session-id", "01a1-cd", "--model", "m"]),
                Some("01a1-cd"),
            ),
            (words(&["pi", "--session=01a1-ef"]), Some("01a1-ef")),
            (
                words(&[
                    "pi",
                    "--session",
                    "/h/.pi/agent/sessions/--h-src--/2026-11-14T22-23-37-209Z_01a1-gh.jsonl",
                ]),
                Some("01a1-gh"),
            ),
            (
                words(&[
                    "sh",
                    "-c",
                    "cd /h/src/harbour && QUEST=REEF01 exec pi --session \"01a1-ij\"",
                ]),
                Some("01a1-ij"),
            ),
            (words(&["pi"]), None),
            (words(&["pi", "--session"]), None),
            (words(&["pi", "--session", "--model"]), None),
        ];
        resumes(cases);
    }

    // Round council-20261125T054114584-000006 (F5): an id holding an
    // `_` or a `.` is read as a log path's, so its holder went unseen.
    #[test]
    fn a_command_resumes_an_id_holding_what_a_path_would() {
        for id in ["a_b", "a.b", "01a1-gh"] {
            assert!(
                super::resumes(&words(&["pi", "--session", id]), id),
                "pi --session {id} resumes {id}"
            );
            assert!(
                super::resumes(
                    &words(&["sh", "-c", &format!("exec pi --session={id}")]),
                    id
                ),
                "so does a script naming it"
            );
            let log =
                format!("/h/.pi/agent/sessions/--h-src--/2026-11-14T22-23-37-209Z_{id}.jsonl");
            assert!(
                super::resumes(&words(&["pi", "--session", &log]), id),
                "and a log's path ending in it (round 7's F1)"
            );
        }
        let log = "/h/.pi/agent/sessions/--h-src--/2026-11-14T22-23-37-209Z_01a1-gh.jsonl";
        assert!(
            super::resumes(&words(&["pi", "--session", log]), "01a1-gh"),
            "a log's path resumes the id it ends in"
        );
        assert!(
            !super::resumes(&words(&["pi", "--session", "a_b"]), "a"),
            "and nothing but what it names"
        );
        assert!(
            !super::resumes(&words(&["pi"]), "a_b"),
            "one naming none resumes none"
        );
        // Round council-20261125T103525593-000003: a session named after
        // another is resumed too, since pi may take the last.
        assert!(
            super::resumes(
                &words(&["sh", "-c", "tool --session-id q; exec pi --session x"]),
                "x"
            ),
            "a script naming one before the pi still resumes the pi's"
        );
        assert!(
            super::resumes(&words(&["pi", "--session", "d", "--session", "x"]), "x"),
            "and so does a command naming two"
        );
    }

    fn resumes<const N: usize>(cases: [(Vec<String>, Option<&str>); N]) {
        for (command, session) in cases {
            assert_eq!(
                resumed(&command).as_deref(),
                session,
                "{command:?} resumes {session:?}"
            );
        }
    }

    #[test]
    fn a_word_holding_a_persons_words_names_no_session() {
        let cases = [
            (
                words(&[
                    "env",
                    "QUEST_WORKFLOW_FIRST_TEXT=fix --session 01a1-no",
                    "pi",
                ]),
                None,
            ),
            (
                words(&[
                    "env",
                    "QUEST_WORKFLOW_FIRST_TEXT=fix --session 01a1-no",
                    "pi",
                    "--session",
                    "01a1-kl",
                ]),
                Some("01a1-kl"),
            ),
            (
                words(&[
                    "sh",
                    "-c",
                    "QUEST_WORKFLOW_FIRST_TEXT='fix --session 01a1-no' exec pi",
                ]),
                None,
            ),
            (
                words(&[
                    "sh",
                    "-c",
                    "T=\"say \\\"--session 01a1-no\\\"\" exec pi --session '01a1-mn'",
                ]),
                Some("01a1-mn"),
            ),
            (words(&["pi", "fix --session 01a1-no"]), None),
            // pi's own -c takes no script, so a person's words after it stay whole.
            (words(&["pi", "-c", "fix --session 01a1-no"]), None),
        ];
        resumes(cases);
    }

    #[test]
    fn a_shells_script_names_its_session_as_the_shell_reads_it() {
        let cases = [
            (
                words(&["/bin/bash", "-lc", "cd ~/src && exec pi --session 01a1-op"]),
                Some("01a1-op"),
            ),
            (
                words(&["zsh", "-lic", "T=\"it's --session 01a1-no\" exec pi"]),
                None,
            ),
            (
                words(&[
                    "bash",
                    "-c",
                    "T=$'don\\'t use --session 01a1-no now' exec pi",
                ]),
                None,
            ),
            // A carry's start names the session it resumes as its third argument.
            (
                words(&[
                    "sh",
                    "-c",
                    "pi-carry arrive \"$1\" --session \"${3}\" || exit; exec pi --session \"$3\"",
                    "pi-carry",
                    "QEST-1",
                    "tern",
                    "01a1-qr",
                ]),
                Some("01a1-qr"),
            ),
            (
                words(&["sh", "-c", "(cd x;exec pi --session 01a1-st)"]),
                Some("01a1-st"),
            ),
            (
                words(&["sh", "-c", "exec pi --session 01a1-uv>log"]),
                Some("01a1-uv"),
            ),
            (
                words(&["sh", "-c", "exec pi --session \\\n  01a1-wx"]),
                Some("01a1-wx"),
            ),
        ];
        resumes(cases);
    }

    /// A stand-in node at `socket`, answering each ask as `answers` says
    /// of it and of how many came before: each line after so many
    /// milliseconds. An empty line hangs up; else it keeps the connection.
    fn node_saying(
        socket: &Path,
        answers: impl Fn(&str, usize) -> Vec<(u64, &'static str)> + Send + 'static,
    ) -> tokio::sync::mpsc::UnboundedReceiver<String> {
        let listener = tokio::net::UnixListener::bind(socket).expect("the node's socket binds");
        let (asks, asked) = tokio::sync::mpsc::unbounded_channel();
        tokio::spawn(async move {
            let mut before = 0;
            while let Ok((stream, _)) = listener.accept().await {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(ask)) = lines.next_line().await else {
                    continue;
                };
                let says = answers(&ask, before);
                before += 1;
                let _ = asks.send(ask);
                tokio::spawn(async move {
                    for (after, line) in says {
                        tokio::time::sleep(Duration::from_millis(after)).await;
                        if line.is_empty() {
                            return;
                        }
                        let _ = writing.write_all(format!("{line}\n").as_bytes()).await;
                    }
                    // It keeps the connection, as a silent node does.
                    let _ = lines.next_line().await;
                });
            }
        });
        asked
    }

    /// How long `wait` takes at `socket` on the test's paused clock.
    async fn waited(socket: &Path, most: u64) -> Duration {
        let began = tokio::time::Instant::now();
        tokio::time::timeout(Duration::from_secs(most), wait(socket, "01a1-ab"))
            .await
            .expect("its program starts");
        began.elapsed()
    }

    const WAITS: &str = r#"{"Ok":"Waits"}"#;
    const TURN: &str = r#"{"Ok":"Turn"}"#;

    // Council 000037: a node that took the ask and never answered kept
    // a woken program waiting. 000070: one yet to say a word may be
    // reading its store at start, for minutes.
    #[tokio::test(start_paused = true)]
    async fn a_node_that_says_nothing_is_waited_on_for_seconds_only() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("work.sock");
        let mut asked = node_saying(&socket, |_, _| vec![(0, WAITS)]);
        let took = waited(&socket, 40).await;
        assert_eq!(
            took.as_secs(),
            10,
            "told that it waits and then nothing, it starts ten seconds on"
        );
        let ask = asked.recv().await.expect("the node was asked");
        assert_eq!(
            serde_json::from_str::<Value>(&ask).ok(),
            Some(json!({"TurnTold": {"session": "01a1-ab"}})),
            "it asks to be told while its turn waits"
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [one] if one.contains("said nothing for 10 seconds")
                && one.contains("01a1-ab") && one.contains("out of turn")),
            "its node's log says it started on silence: {said:?}"
        );
        // One that has said nothing at all is waited on for minutes.
        let unheard = dir.path().join("unheard.sock");
        let _asked = node_saying(&unheard, |_, _| Vec::new());
        let took = waited(&unheard, 3600).await;
        assert_eq!(took.as_secs(), 900, "as long as a node has, no longer");
        // As is one that takes no client yet, the ask left unread.
        let unread = dir.path().join("unread.sock");
        let _bound = std::os::unix::net::UnixListener::bind(&unread).expect("it binds");
        assert_eq!(waited(&unread, 3600).await.as_secs(), 900, "the same");
        let said = crate::lines::said();
        let long = |one: &String| one.contains("nothing for 900 seconds");
        assert!(said.len() == 3 && said[1..].iter().all(long), "{said:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_holder_told_its_turn_waits_goes_on_waiting_for_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("work.sock");
        // A node late by nine of its seconds, over and over, is live.
        let late = [vec![(0, WAITS)], vec![(9000, WAITS); 3], vec![(9000, TURN)]].concat();
        let _asked = node_saying(&socket, move |_, _| late.clone());
        let took = waited(&socket, 60).await;
        assert_eq!(
            took.as_secs(),
            36,
            "a node that keeps saying it waits, however late, is waited on"
        );
        // Its first word may be minutes late, as a starting node's.
        let slow = dir.path().join("slow.sock");
        let _asked = node_saying(&slow, |_, _| vec![(840_000, WAITS), (1000, TURN)]);
        assert_eq!(waited(&slow, 3600).await.as_secs(), 841, "its turn");
        // One told so each second, for longer than either bound, waits.
        let long = dir.path().join("long.sock");
        let told = [vec![(1000, WAITS); 1199], vec![(1000, TURN)]].concat();
        let _asked = node_saying(&long, move |_, _| told.clone());
        assert_eq!(waited(&long, 3600).await.as_secs(), 1200, "its turn");
        // One that goes away while it waits ends the wait as a turn.
        let gone = dir.path().join("gone.sock");
        let _asked = node_saying(&gone, |_, _| vec![(0, WAITS), (2000, "")]);
        assert_eq!(waited(&gone, 60).await.as_secs(), 2, "its node went");
        let said = crate::lines::said();
        assert!(said.is_empty(), "none started on silence: {said:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_too_old_to_tell_is_asked_the_way_it_knows() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("work.sock");
        // It refuses the first ask, and gives the second its turn late.
        let mut asked = node_saying(&socket, |_, before| match before {
            0 => vec![(0, r#"{"Err":"not a request: unknown variant `TurnTold`"}"#)],
            _ => vec![(1_000_000, TURN)],
        });
        let took = waited(&socket, 3600).await;
        assert_eq!(
            took.as_secs(),
            1000,
            "asked the old way, it waits however long"
        );
        let _told = asked.recv().await.expect("the node was asked");
        let again = asked.recv().await.expect("and asked again");
        assert_eq!(
            serde_json::from_str::<Value>(&again).ok(),
            Some(json!({"Turn": {"session": "01a1-ab"}})),
            "the way an older node knows"
        );
        // One that answers the second ask with no reply at all starts it.
        let older = dir.path().join("older.sock");
        let mut asked = node_saying(&older, |_, before| match before {
            0 => vec![(0, r#"{"Err":"not a request: unknown variant `TurnTold`"}"#)],
            _ => vec![(0, "neither")],
        });
        assert_eq!(waited(&older, 60).await.as_secs(), 0, "refused both ways");
        let both = [asked.recv().await, asked.recv().await].map(|ask| {
            let ask: Value = serde_json::from_str(&ask.expect("it was asked")).expect("JSON");
            ask.as_object().and_then(|ask| ask.keys().next().cloned())
        });
        assert_eq!(both, [Some("TurnTold".to_owned()), Some("Turn".to_owned())]);
        // A refusal for any other reason, one in like words included,
        // isn't an older node's, nor is a reply this holder doesn't
        // know: the program starts, and nothing is asked the old way.
        for says in [
            r#"{"Err":"stopping"}"#,
            r#"{"Err":"not a request this node answers: `Turn`"}"#,
            r#"{"Ok":"Later"}"#,
        ] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let refusing = dir.path().join("work.sock");
            let mut asked = node_saying(&refusing, move |_, _| vec![(0, says)]);
            assert_eq!(waited(&refusing, 60).await.as_secs(), 0, "{says}");
            let _told = asked.recv().await.expect("the node was asked");
            assert!(asked.try_recv().is_err(), "and asked once only: {says}");
        }
    }

    #[tokio::test]
    async fn no_node_means_no_wait() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            wait(&dir.path().join("work.sock"), "01a1-ab"),
        )
        .await
        .expect("a holder with no node to ask starts its program at once");
    }
}
