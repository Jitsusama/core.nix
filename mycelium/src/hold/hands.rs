//! What a start's command hands its session through `env`, kept out
//! of every argument list.
//!
//! A command tells a new session its first words and gives it its
//! seed as words of `env`, as `env QUEST_WORKFLOW_FIRST_TEXT=WORDS pi`
//! does. Every account of a machine reads the arguments of each
//! process there. A holder's stand for as long as its session lives,
//! and so do those of a launcher that stays beside what it runs. So
//! what a cell wrote as a session's first words was shown to every
//! account, and a program that looked for another by a name among
//! arguments found the session whose words said that name.
//!
//! The words go another way, and reach the session as they did:
//!
//! - Whoever starts a holder shows it the command less those words
//!   ([`Hands::shown`]), says [`HANDED`], and hands it the whole on
//!   its standard input, a pipe only the two hold ([`hand`]): each
//!   word ended by a NUL byte, as the kernel says a process's
//!   arguments, since no word of a command can hold one.
//! - The holder reads the whole back ([`whole`]), refusing one that
//!   is another command than it is shown, and keeps it whole, as its
//!   record says it: whatever reads what a start's command says of
//!   itself reads it there as before.
//! - At each start of its program the holder runs the words shown
//!   and sets what they leave out in the program's environment
//!   ([`apart`]), where `env` would have set it.
//!
//! Only `env`'s own words are taken out, and only where it is sure
//! `env` reads them: `env` is the command's program, or stands right
//! behind a sprout's guard, and nothing but words that set a
//! variable lies between it and them. A word any other program
//! would read stays where it is, and so does one beside an option
//! of `env`'s, which may empty the environment first.
//!
//! What this leaves as it was. A holder begun by a build from before
//! this holds its command whole among its arguments until its hold
//! ends. One started with the command whole, as a starter from
//! before this starts it, holds those words too, and shows what it
//! starts none. A hold's record and its kept outcome say the command
//! whole, in a folder only the holder's account enters. And whoever
//! asks a start by a command of its own names the words among that
//! command's arguments for as long as it asks.

use std::io::{self, Read, Write};
use std::process::{ChildStdin, Stdio};

use crate::sprout::{FIRST_TEXT, SEED_VARIABLE, guards};

/// What a holder is told where its command is handed to it whole on
/// its standard input, each word ended by a NUL byte, and the words
/// after `--` show it less each word that hands its session
/// something ([`apart`]).
pub const HANDED: &str = "--handed";

/// What opens a holder's refusal of what it was handed, before why.
const NOT_WHOLE: &str =
    "what its standard input handed its holder isn't the whole of the command its arguments show";

/// A command read apart: what an argument list shows of it, and what
/// it hands its session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hands {
    /// The command less each word that hands its session something,
    /// the rest as they stood.
    pub shown: Vec<String>,
    /// Each variable the command hands its session and its value, in
    /// the order it says them, so the last of one said twice stands,
    /// as `env` has it.
    pub handed: Vec<(String, String)>,
}

impl Hands {
    /// Whether the command hands its session anything, so the words
    /// shown are fewer than it holds.
    #[must_use]
    pub fn any(&self) -> bool {
        !self.handed.is_empty()
    }

    /// What a holder shown these words is given as its standard
    /// input: a pipe where the whole is handed to it, and nothing
    /// where the words shown are the whole.
    pub(crate) fn input(&self) -> Stdio {
        if self.any() {
            Stdio::piped()
        } else {
            Stdio::null()
        }
    }
}

/// Where `env`'s own words begin in `command`: past its first word
/// where that is `env`, or past the `env` right behind a guard a
/// sprout's command is known behind ([`guards::passes`]), which runs
/// the words after it as they stand. None where `env` is neither.
fn sets_from(command: &[String]) -> Option<usize> {
    let run = guards::passes(command).unwrap_or(command);
    let (env, _) = run.split_first()?;
    (env == "env").then(|| command.len() - run.len() + 1)
}

/// The variable `word` sets and its value, where it is a word `env`
/// reads as setting one and no shell could read otherwise: a name
/// of letters, digits and underscores that opens with no digit, then
/// `=` and the value.
fn sets(word: &str) -> Option<(&str, &str)> {
    let (name, value) = word.split_once('=')?;
    let named = name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    let opens = name
        .bytes()
        .next()
        .is_some_and(|byte| !byte.is_ascii_digit());
    (named && opens).then_some((name, value))
}

/// Whether `name` is a variable whose value is a session's own
/// words: its first words, or the seed it makes its work from.
fn is_handed(name: &str) -> bool {
    FIRST_TEXT.strip_suffix('=') == Some(name) || name == SEED_VARIABLE
}

/// `command` as one that hands its session nothing: shown whole.
fn whole_shown(command: &[String]) -> Hands {
    Hands {
        shown: command.to_vec(),
        handed: Vec::new(),
    }
}

/// `command` read apart: the words an argument list shows of it, and
/// each variable it hands its session. A word is taken out only
/// where `env` sets one of those by it: in the run of words that set
/// a variable straight after `env`, where `env` is the command's
/// program or stands right behind a sprout's guard, and what that
/// run ends at is no option of `env`'s. Any other command is shown
/// whole and hands nothing.
#[must_use]
pub fn apart(command: &[String]) -> Hands {
    let from = sets_from(command).unwrap_or(command.len());
    let mut hands = Hands {
        shown: command[..from].to_vec(),
        handed: Vec::new(),
    };
    let mut rest = command[from..].iter();
    for word in rest.by_ref() {
        match sets(word) {
            Some((name, value)) if is_handed(name) => {
                hands.handed.push((name.to_owned(), value.to_owned()));
            }
            Some(_) => hands.shown.push(word.clone()),
            // An option of `env`'s, or a word it would read as one
            // once those before it were gone: nothing is taken out.
            None if word.starts_with('-') => return whole_shown(command),
            // The program `env` runs, whose words follow.
            None => {
                hands.shown.push(word.clone());
                break;
            }
        }
    }
    hands.shown.extend(rest.cloned());
    hands
}

/// Hands `whole`, a command, to the holder that reads `input`, each
/// word ended by a NUL byte, and closes it. It is written off the
/// start's path: a holder that never read it would hold a start
/// that waited on the write, where one that says nothing is given
/// up on. A holder that ended before it read has its own end to say.
pub(crate) fn hand(input: Option<ChildStdin>, whole: &[String]) {
    let Some(mut input) = input else {
        return;
    };
    let said: Vec<u8> = whole
        .iter()
        .flat_map(|word| word.bytes().chain([0]))
        .collect();
    std::thread::spawn(move || {
        let _ = input.write_all(&said);
    });
}

/// The whole command a holder shown `shown` is handed on `input`
/// ([`HANDED`]): words, each ended by a NUL byte, that read apart
/// show those very words, so what was handed adds only what the
/// arguments leave out. It is read no further than a record is, and
/// what was cut short there, or by a starter that ended as it
/// wrote, ends on no NUL.
///
/// # Errors
///
/// Where `input` can't be read, ends on a word that isn't ended,
/// holds a word that is no text, or holds another command than
/// `shown` shows, each said as the holder says it to whoever started
/// it.
pub fn whole(shown: &[String], input: impl Read) -> io::Result<Vec<String>> {
    let refused = |why: &dyn std::fmt::Display| {
        io::Error::new(io::ErrorKind::InvalidData, format!("{NOT_WHOLE}: {why}"))
    };
    let mut said = Vec::new();
    let read = input.take(super::RECORD_MOST).read_to_end(&mut said);
    read.map_err(|error| refused(&error))?;
    let Some(words) = said.strip_suffix(&[0]) else {
        return Err(refused(&"its last word isn't ended"));
    };
    let words = words.split(|byte| *byte == 0);
    let words = words.map(|word| std::str::from_utf8(word).map(str::to_owned));
    let command: Vec<String> =
        (words.collect::<Result<_, _>>()).map_err(|_| refused(&"a word of it isn't text"))?;
    if apart(&command).shown != shown {
        return Err(refused(&"its words differ"));
    }
    Ok(command)
}
