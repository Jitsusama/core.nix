//! What is asked of the quests a node holds, by the words after
//! `hyphae`, and how each is read and printed. `mycelium hyphae` alone
//! was a usage error, though a person types it to read their quests,
//! as `mycelium cells` alone lists the cells: so the group alone lists
//! them, and `mycelium hyphae list` is the same said in full, taking
//! what it takes. `mycelium hyphae list`
//! printed every quest a node ever held, a row each in the order of
//! their ids, with no head and at any width: on 16 December 2026 that
//! was 2,784 rows on the machine a person types it at, 2,199 of them
//! concluded or retired, and the longest 162 characters at a terminal
//! of 156. So at a terminal a person reads a table, set
//! to its width: the quests that haven't ended, the one changed last
//! at its end, where a long answer leaves the eye, and the rest
//! counted in a closing line that says how to list them, each status
//! and priority in the word the hypha tool says for the record's
//! ([`hyphae::said`]). Into a pipe, and with `-o json`, it prints what
//! it always has, byte for byte and in the record's words, since a
//! program reads it. The cases are `tests/hyphae_listed.rs`'s.

use std::io::{self, IsTerminal as _, Write as _};
use std::path::Path;

use clap::Subcommand;
use mycelium::hyphae::{self, Through};
use serde_json::Value;
use terminal_kit::Align;
use terminal_kit::layout::joined;

use super::tabled::{self, Person};
use super::{Output, print_line};

/// What is asked of the quests, by the words after `hyphae`: the list
/// of them where no command follows.
#[derive(clap::Args)]
#[command(args_conflicts_with_subcommands = true)]
pub(super) struct HyphaeAsked {
    #[command(subcommand)]
    act: Option<HyphaeAct>,
    #[command(flatten)]
    listed: Listed,
}

/// Which of the quests are listed, and how they are printed.
#[derive(clap::Args)]
pub(super) struct Listed {
    /// The quest's id the page begins after
    #[arg(long)]
    after: Option<String>,
    /// At a terminal, list the autolysed and the regressed too; a
    /// pipe gets every row
    #[arg(long)]
    all: bool,
    #[command(flatten)]
    output: Output,
}

/// What is read of the quests a node holds.
#[derive(Subcommand)]
pub(super) enum HyphaeAct {
    /// Lists the quests the node holds, a page at a time.
    ///
    /// As `mycelium hyphae` alone does. At a terminal, a table of those
    /// neither autolysed nor regressed, the one changed last at its
    /// end, and the rest counted under it, each status and priority in
    /// the hypha tool's words; a pipe gets every row, in the order of
    /// their ids, in the record's own words (concluded, retired).
    #[command(after_help = "Example:\n  mycelium hyphae list --after QEST-20261116-KESTRL")]
    List(Listed),
    /// Shows a quest, one document of it, or what it leaves open.
    #[command(after_help = "Example:\n  mycelium hyphae show QEST-20261116-KESTRL --open")]
    Show {
        /// The quest's id, as `list` says it
        id: String,
        /// The document, by the name the quest's record lists
        document: Option<String>,
        /// Say what the quest leaves open: each document's stage and
        /// unticked items, its Summary and who works on it
        #[arg(long, conflicts_with = "document")]
        open: bool,
        #[command(flatten)]
        output: Output,
    },
}

/// Lists the quests a node holds, or shows one quest or prints one
/// document of it, as `asked` says, the list where it names no
/// command ([`mycelium::hyphae`]): asked of the
/// node at `socket`, or of the worker socket `worker`, which a session
/// on a worker machine was told and held in this realm asks instead. Asked for
/// JSON, the node's answer is printed as it gave it. The list is a
/// table at a terminal ([`for_a_person`]) and every row into a pipe.
/// A document goes whole into a pipe, and to a terminal with what
/// would steer it escaped; one a worker machine's node read from
/// another machine is said on stderr to be that machine's copy, where
/// no pipe of it takes the line.
pub(super) fn hyphae(socket: &Path, worker: Option<&Path>, asked: HyphaeAsked) -> io::Result<()> {
    let through = worker.map_or(Through::Node(socket), Through::Worker);
    match asked.act.unwrap_or(HyphaeAct::List(asked.listed)) {
        HyphaeAct::List(Listed { after, all, output }) => {
            let page = hyphae::list(through, after.as_deref())?;
            if output.json() {
                return print_line(&page);
            }
            let listed =
                for_a_person(&page, all).unwrap_or_else(|| hyphae::listed(&page, after.as_deref()));
            write!(io::stdout().lock(), "{listed}")
        }
        HyphaeAct::Show {
            id,
            open: true,
            output,
            ..
        } => {
            let answer = hyphae::show(through, &id, Some(mycelium::wire::OPEN))?;
            if output.json() {
                return print_line(&answer);
            }
            let view = Some(mycelium::wire::OPEN);
            let opened = hyphae::shown(&answer, view).map_err(io::Error::other)?;
            write!(io::stdout().lock(), "{opened}")
        }
        HyphaeAct::Show {
            id,
            document,
            output,
            ..
        } => {
            let answer = hyphae::show(through, &id, document.as_deref())?;
            if output.json() {
                return print_line(&answer);
            }
            let shown = hyphae::shown(&answer, document.as_deref()).map_err(io::Error::other)?;
            if let (Some(name), Some(from)) = (&document, hyphae::read_from(&answer)) {
                tell!("{name} of {id} was read from {from}");
            }
            if document.is_some() && io::stdout().is_terminal() {
                return write!(io::stdout().lock(), "{}", hyphae::for_a_terminal(&shown));
            }
            write!(io::stdout().lock(), "{shown}")
        }
    }
}

/// The statuses of a quest that has ended, as a record says them
/// today and as it will once its words are the mycelium's.
const ENDED: [&str; 4] = ["concluded", "retired", "autolysed", "regressed"];

/// The heads of a quest's row: what a pipe's row says, and before its
/// title when the newest of its documents changed.
const HEADS: [&str; 5] = ["id", "status", "priority", "changed", "title"];

/// Which of those go first where the terminal is too narrow for them
/// all, by place: when it changed, its priority, then its status. Its
/// title, the last, is the one cut at a word.
const GIVE_WAY: [usize; 3] = [3, 2, 1];

/// `count` as a figure, its thousands parted by a comma.
fn figure(count: usize) -> String {
    let digits = count.to_string();
    let mut said = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            said.push(',');
        }
        said.push(digit);
    }
    said
}

/// When the newest of a `record`'s documents changed, as a person
/// reads a moment at `now`, and nothing where its node couldn't say.
fn changed(record: &Value, now: &jiff::Zoned) -> String {
    let heard = record["heard"].as_i64().filter(|heard| *heard > 0);
    heard
        .and_then(|heard| jiff::Timestamp::from_millisecond(heard).ok())
        .map_or_else(String::new, |at| tabled::moment(&at.to_string(), now))
}

/// The rows of a table of quests and how many were left out of it:
/// of each of `records` its `words`, which close on its status, its
/// priority and its title, the first two in the words the hypha tool
/// says for them, with when it changed set before its title; those
/// that have ended, by the record's own word, left out
/// and counted unless `all` are asked; and the one changed last at
/// the end, those changed at one moment in the order of their ids.
fn set<'a>(
    records: impl Iterator<Item = &'a Value>,
    words: impl Iterator<Item = Vec<String>>,
    all: bool,
    now: &jiff::Zoned,
) -> (Vec<Vec<String>>, usize) {
    let mut left_out = 0;
    let mut kept: Vec<(i64, &str, Vec<String>)> = Vec::new();
    for (record, mut words) in records.zip(words) {
        let ended = (record["status"].as_str()).is_some_and(|status| ENDED.contains(&status));
        if ended && !all {
            left_out += 1;
            continue;
        }
        let title = words.len().saturating_sub(1);
        for (back, field) in [(2, "status"), (1, "priority")] {
            if let Some(word) = title.checked_sub(back).and_then(|at| words.get_mut(at)) {
                *word = hyphae::said(field, word).to_owned();
            }
        }
        words.insert(title, changed(record, now));
        let heard = record["heard"].as_i64().unwrap_or(0);
        kept.push((heard, record["id"].as_str().unwrap_or_default(), words));
    }
    kept.sort_by(|one, other| (one.0, one.1).cmp(&(other.0, other.1)));
    let rows = kept.into_iter().map(|(_, _, words)| words).collect();
    (rows, left_out)
}

/// A `page` of quests ([`hyphae::list`]) as a person reads it at a
/// terminal: a table of those that haven't ended, or with `all` of
/// every one, under its heads, the one changed last at its end; where
/// the node holds more, how many and how to ask on; the quests a
/// worker's node read from other machines in a table of their own,
/// each row opening with its machine; and in a closing line how many
/// were left out and how they are listed. Each word is what a pipe's
/// row says ([`hyphae::rows`]), but a status and a priority, said as
/// the hypha tool says them. None where no person reads stdout, or
/// the page lists no quest, which one sentence says to either reader.
fn for_a_person(page: &Value, all: bool) -> Option<String> {
    let person = Person::reading()?;
    let (own, far) = hyphae::rows(page);
    if own.is_empty() && far.is_empty() {
        return None;
    }
    let each = |field: &str| page[field].as_array().map_or(&[][..], Vec::as_slice);
    let now = jiff::Zoned::now();
    let mut blocks = Vec::new();

    let words = own.into_iter().map(Vec::from);
    let (rows, mut left_out) = set(each("records").iter(), words, all, &now);
    if !rows.is_empty() {
        let columns = HEADS.map(|head| (head, column(head)));
        blocks.push(person.table(&columns, &rows, &GIVE_WAY));
    }
    blocks.extend(hyphae::more(page).map(|more| person.voice(&more)));

    let records = each("elsewhere").iter().map(|read| &read["record"]);
    let words = far.into_iter().map(Vec::from);
    let (rows, more_left_out) = set(records, words, all, &now);
    left_out += more_left_out;
    if !rows.is_empty() {
        let mut columns = vec![("machine", Align::Left)];
        columns.extend(HEADS.map(|head| (head, column(head))));
        let mut read = person.voice(hyphae::READ_ELSEWHERE);
        read.extend(person.table(&columns, &rows, &GIVE_WAY.map(|at| at + 1)));
        blocks.push(read);
    }
    if left_out > 0 {
        let said = format!(
            "{} more {} or {}: mycelium hyphae list --all",
            figure(left_out),
            hyphae::said("status", "concluded"),
            hyphae::said("status", "retired")
        );
        blocks.push(person.voice(&said));
    }
    Some(joined(blocks))
}

/// How the column under `head` is set: a moment flush right, so the
/// hour of one stands over the hour of the next, and words left.
fn column(head: &str) -> Align {
    if head == "changed" {
        Align::Right
    } else {
        Align::Left
    }
}
