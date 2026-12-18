//! What a node answered the hyphae command, drawn for a person: the
//! index a page at a time, one quest, one document of it, a cell's
//! view, and what a quest leaves open. Each word of another's is
//! escaped, so nothing drawn steers a terminal.

use std::fmt::Write as _;

use serde_json::Value;

use crate::declared::controls_escaped;
use crate::forage::is_quest_id;
use crate::wire::View;

/// A word of a record as a person reads it: escaped, so nothing in it
/// steers a terminal, and `-` where the record says none.
fn word(said: &Value) -> String {
    said.as_str()
        .map_or_else(|| "-".to_owned(), controls_escaped)
}

/// The machine `answer` says a quest was read from ([`super::show`]), where
/// a worker's node had it of another machine and not of its own
/// index: that machine's name as the node knows it, which is another
/// machine's word still and is escaped by whoever prints it.
#[must_use]
pub fn read_from(answer: &Value) -> Option<&str> {
    answer["from"].as_str()
}

/// Whose copy `answer` was read from, where it says it is one: read
/// of the machine `from`, or of what this one kept, since the
/// machine the worker hangs from gave no answer. It says when the
/// newest of the copy changed there, or that nothing says, so nobody
/// reads a copy as the quest whole and as it stands. None where the
/// answer names no machine that gave no answer. Each word is a
/// node's and is escaped.
fn copied(answer: &Value, from: &str) -> Option<String> {
    let asked = answer["asked"].as_str()?;
    let as_of = answer["asOf"].as_str().unwrap_or("unknown");
    Some(format!(
        "{}'s copy of it (newest change there: {}), since {} gave no answer",
        controls_escaped(from),
        controls_escaped(as_of),
        controls_escaped(asked)
    ))
}

/// What is said beside the document `name` of `quest`, where a
/// worker's node had it of another machine and not of its own index
/// ([`read_from`]): which machine, and where it is a copy that it is
/// one and as of when ([`copied`]), on one line, for whoever reads
/// the document, whose text is the document's alone.
#[must_use]
pub fn document_read_from(answer: &Value, name: &str, quest: &str) -> Option<String> {
    let from = read_from(answer)?;
    let whose = copied(answer, from).unwrap_or_else(|| controls_escaped(from));
    Some(format!("{name} of {quest} was read from {whose}"))
}

/// The words quests are listed by, in the order of a row.
const LISTED: [&str; 4] = ["id", "status", "priority", "title"];

/// The most characters drawn of each of those words where a quest
/// was read from another machine: the id and the title at what a
/// node's own index holds each to, and the status and priority at
/// this command's own, tighter 32, where an index says a word of up
/// to 64 whole. Such a record is that machine's, bounded only in
/// all, and a row is as wide as the widest word of any, so one long
/// word would bury every row beside it. The machine's name is not
/// cut.
const FAR_LISTED: [usize; 4] = [64, 32, 32, 120];

/// Writes `rows` to `drawn` a line each, every word but a row's last
/// as wide as the widest in its column, measured once.
fn columns<const N: usize>(drawn: &mut String, rows: &[[String; N]]) {
    let mut widest = [0; N];
    for row in rows {
        for (wide, word) in widest.iter_mut().zip(row) {
            *wide = (*wide).max(word.chars().count());
        }
    }
    for row in rows {
        for (column, (word, wide)) in row.iter().zip(widest).enumerate() {
            let _ = if column + 1 < N {
                write!(drawn, "{word:wide$}  ")
            } else {
                writeln!(drawn, "{word}")
            };
        }
    }
}

/// What is said over the quests a worker's node read from other
/// machines.
pub const READ_ELSEWHERE: &str = "Read from other machines, each as it was last read:";

/// The words of a `page`'s rows ([`listed`]): of each quest the node
/// holds its id, status, priority and title, in the page's order, and
/// of each a worker's node read from another machine, that machine
/// and then the same four. Those are another machine's words, as its
/// name is to this command, so each is escaped as a record's are, and
/// each word of the record is cut where it runs long
/// ([`FAR_LISTED`]); one the page says in no such shape is a row of
/// `-`.
#[must_use]
pub fn rows(page: &Value) -> (Vec<[String; 4]>, Vec<[String; 5]>) {
    let records = page["records"].as_array().map_or(&[][..], Vec::as_slice);
    let rows: Vec<[String; 4]> = records
        .iter()
        .map(|record| LISTED.map(|field| word(&record[field])))
        .collect();
    let elsewhere = page["elsewhere"].as_array();
    let read: Vec<[String; 5]> = elsewhere
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .map(|read| {
            let mut most = FAR_LISTED.into_iter();
            let [id, status, priority, title] = LISTED.map(|field| {
                let (said, most) = (word(&read["record"][field]), most.next().unwrap_or(0));
                match said.char_indices().nth(most) {
                    Some((cut, _)) => format!("{}...", &said[..cut]),
                    None => said,
                }
            });
            [word(&read["from"]), id, status, priority, title]
        })
        .collect();
    (rows, read)
}

/// How many quests the node holds past a `page` and how to ask on,
/// which is said only from an id that is one; none where it holds no
/// more.
#[must_use]
pub fn more(page: &Value) -> Option<String> {
    let more = page["more"].as_u64().filter(|more| *more > 0)?;
    let records = page["records"].as_array().map_or(&[][..], Vec::as_slice);
    let last = records.last().and_then(|record| record["id"].as_str());
    Some(match last.filter(|id| is_quest_id(id)) {
        Some(id) => format!("{more} more: mycelium hyphae list --after {id}"),
        None => format!("{more} more"),
    })
}

/// The words for why a worker's node refused a read for want of a
/// copy, by the word its page says each by; a why this build has no
/// words for is said as the page gives it.
const NO_COPY: [(&str, &str); 5] = [
    ("askAgain", "told to ask again"),
    ("askedLately", "none asked again so soon"),
    ("noneAsked", "none to ask"),
    ("noneHeld", "none asked held it"),
    ("noneKept", "none kept here"),
];

/// The sum of `counts`, an object of a count by each name, and what
/// it is made of in brackets, each name said as `words` says it:
/// nothing after a sum that is made of none.
fn summed(counts: &Value, words: impl Fn(&str) -> String) -> (u64, String) {
    let each = counts.as_object().into_iter().flatten();
    let each = each.filter_map(|(name, count)| Some((words(name), count.as_u64()?)));
    let (mut sum, mut made_of) = (0_u64, Vec::new());
    for (name, count) in each {
        sum = sum.saturating_add(count);
        made_of.push(format!("{name} {count}"));
    }
    if made_of.is_empty() {
        return (sum, String::new());
    }
    (sum, format!(" ({})", made_of.join(", ")))
}

/// What a `page` says its node counted of what it read from a copy,
/// the machine it hangs from having given no answer: how many and
/// from which machines, and how many it refused for want of one and
/// why, in one line. A node that keeps its count past its own end
/// says since when, and counts each record, document and view; one
/// that says no time counts open views alone, since it began. None
/// where the page counts none, as a node from before the count says
/// none. Each name is the node's word and is escaped.
#[must_use]
pub fn copies(page: &Value) -> Option<String> {
    let (read, from) = summed(&page["copies"]["read"], controls_escaped);
    let (refused, why) = summed(&page["copies"]["refused"], |why| {
        let known = NO_COPY.iter().find(|(said, _)| *said == why);
        known.map_or_else(|| controls_escaped(why), |(_, words)| (*words).to_owned())
    });
    let counted = page["copies"]["since"].as_str().map_or_else(
        || "Open views since the node began".to_owned(),
        |since| format!("Reads since {}", controls_escaped(since)),
    );
    (read > 0 || refused > 0).then(|| {
        format!("{counted}: {read} read from a copy{from}, {refused} refused for want of one{why}")
    })
}

/// What is said of a `page` that lists no quest, from after the
/// quest `after` where one was named.
fn none_listed(after: Option<&str>) -> String {
    after.map_or_else(
        || "The node lists no hypha.\n".to_owned(),
        |after| {
            format!(
                "The node lists no hypha after {}.\n",
                controls_escaped(after)
            )
        },
    )
}

/// A `page` of quests ([`super::list`]) from after the quest `after`, as a
/// person reads it through a pipe: a row a quest, its id, status,
/// priority and title, and where the node holds more, how many and
/// how to ask on ([`more`]). Under them come the quests a worker's
/// node read from other machines, where its page says any: a row
/// each, opening with the machine it was last read from ([`rows`]).
/// Last comes what the node counted of views read from a copy
/// ([`copies`]), where its page says any.
#[must_use]
pub fn listed(page: &Value, after: Option<&str>) -> String {
    let (rows, read) = rows(page);
    let copies = copies(page).map_or_else(String::new, |copies| format!("{copies}\n"));
    if rows.is_empty() && read.is_empty() {
        return none_listed(after) + &copies;
    }
    let mut drawn = String::new();
    columns(&mut drawn, &rows);
    if let Some(more) = more(page) {
        let _ = writeln!(drawn, "{more}");
    }
    if !read.is_empty() {
        let _ = writeln!(drawn, "{READ_ELSEWHERE}");
        columns(&mut drawn, &read);
    }
    drawn + &copies
}

/// What a `record` says of whether its node still shares the quest,
/// as a person reads it: `shared yes` where the node keeps a ledger
/// of it and `shared no` where it keeps none. Nothing where the
/// record says neither, as a node from before the word answers, and
/// one whose look couldn't list its ledgers.
fn shared(record: &Value) -> Option<String> {
    let shared = record["shared"].as_bool()?;
    Some(format!("shared {}", if shared { "yes" } else { "no" }))
}

/// A quest as its node answered for it ([`super::show`]), as a person reads
/// it: with no `document` named, its id and title, its status,
/// priority and parent where it says them, whether its node still
/// shares it where it says that ([`shared`]), and each document its
/// record names with its size; with one named, that document as it
/// was said, whole and nothing else; and with a view's word where a
/// document's name would stand ([`crate::wire::OPEN`]), what the
/// quest leaves open ([`opened`]). Where a worker's node had it of
/// another machine ([`read_from`]), the first line says so, and that
/// it is a copy and as of when where it is one ([`copied`]), before
/// any word of the record, which is that machine's and could say the
/// same of another.
///
/// # Errors
///
/// When the document named stays on the machine that holds it, saying
/// which and why, and which machine where it was read from another.
pub fn shown(answer: &Value, document: Option<&str>) -> Result<String, String> {
    match document.and_then(View::named) {
        Some(View::Open) => return opened(answer),
        Some(View::Cell | View::Cells) => return celled(answer),
        None => {}
    }
    let record = &answer["record"];
    let quest = word(&record["id"]);
    let whose = read_from(answer).and_then(|from| copied(answer, from));
    let from = read_from(answer).map(controls_escaped);
    if let Some(name) = document {
        let name = controls_escaped(name);
        let said = &answer["document"];
        if let Some(text) = said["Said"].as_str() {
            return Ok(text.to_owned());
        }
        let why = match said["Kept"].as_str() {
            Some("Home") => "its hypha is marked to keep its documents home".to_owned(),
            Some("Token") => "it holds something shaped like a token".to_owned(),
            Some("Long") => "it is longer than an answer may be".to_owned(),
            Some(other) => format!(
                "its node says {}, a reason this build doesn't know",
                controls_escaped(other)
            ),
            None => {
                let read = from.map_or_else(String::new, |from| format!(" as read from {from}"));
                return Err(format!(
                    "the node answered {quest}{read} and nothing of {name}"
                ));
            }
        };
        let holder = from.map_or_else(
            || "the machine that holds it".to_owned(),
            |from| format!("{from}, the machine it was read from"),
        );
        return Err(format!("{name} of {quest} stays on {holder}: {why}"));
    }
    let from = whose.or(from);
    let mut drawn = from.map_or_else(String::new, |from| format!("read from {from}\n"));
    let _ = writeln!(drawn, "{quest}  {}", word(&record["title"]));
    let said: Vec<String> = ["status", "priority", "parent"]
        .iter()
        .filter_map(|field| {
            let value = record[*field].as_str()?;
            Some(format!("{field} {}", controls_escaped(value)))
        })
        .chain(shared(record))
        .collect();
    if !said.is_empty() {
        let _ = writeln!(drawn, "{}", said.join("  "));
    }
    let documents = record["documents"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let names: Vec<String> = documents.iter().map(|named| word(&named["name"])).collect();
    let wide = names.iter().map(|name| name.chars().count()).max();
    let wide = wide.unwrap_or(0);
    for (name, named) in names.iter().zip(documents) {
        let _ = match named["size"].as_u64() {
            Some(size) => writeln!(drawn, "{name:wide$}  {size} bytes"),
            None => writeln!(drawn, "{name}"),
        };
    }
    if let Some(more) = record["more"].as_u64().filter(|more| *more > 0) {
        let _ = writeln!(drawn, "and {more} more documents");
    }
    Ok(drawn)
}

/// How cells stand as a node answered it ([`super::show`], asked with
/// [`crate::wire::CELL`] or [`crate::wire::CELLS`] where a document's
/// name would stand), as a person reads it: whose node says so, then
/// a line a cell, its id, its addresses, its machine, how it stands
/// and since when, when its last turn ended, whether it still holds
/// a process and how much memory that holds resident, and its title.
/// What a node couldn't say is left out, never said as nought. Every
/// word is another machine's, so each is escaped; where a worker's node
/// had it of another machine ([`read_from`]) the first line says so.
///
/// # Errors
///
/// When the answer holds no such view.
fn celled(answer: &Value) -> Result<String, String> {
    let from = read_from(answer).map(controls_escaped);
    let view = &answer["document"]["Cells"];
    if !view.is_object() {
        let read = (from.as_ref()).map_or_else(String::new, |from| format!(" as read from {from}"));
        return Err(format!("the node answered no view of a cell{read}"));
    }
    let mut drawn = from.map_or_else(String::new, |from| format!("read from {from}\n"));
    let _ = writeln!(
        drawn,
        "cells as {}'s node says them",
        word(&view["machine"])
    );
    for cell in view["cells"].as_array().into_iter().flatten() {
        let addresses: Vec<String> = (cell["addresses"].as_array().into_iter().flatten())
            .map(word)
            .collect();
        let timed = |field: &str, said: &str| {
            let at = cell[field].as_str().map(controls_escaped);
            at.map_or_else(String::new, |at| format!("  {said} {at}"))
        };
        let process = match cell["process"].as_bool() {
            Some(true) => "  holds a process",
            Some(false) => "  holds no process",
            None => "",
        };
        let memory = cell["memory"].as_u64().map_or_else(String::new, |bytes| {
            let tenths = bytes.saturating_mul(10) / (1024 * 1024);
            format!("  {}.{} MiB resident", tenths / 10, tenths % 10)
        });
        let title = cell["title"].as_str().map(controls_escaped);
        let title = title.map_or_else(String::new, |title| format!("  {title}"));
        let _ = writeln!(
            drawn,
            "  {}  {}  on {}, {}{}{}{process}{memory}{title}",
            word(&cell["id"]),
            addresses.join(","),
            word(&cell["machine"]),
            word(&cell["state"]),
            timed("since", "since"),
            timed("last_turn", "last turn"),
        );
    }
    if view["more"].as_bool() == Some(true) {
        let _ = writeln!(drawn, "that node holds more cells than one answer says");
    }
    Ok(drawn)
}

/// A quest's open view as its node answered it ([`super::show`], asked with
/// [`crate::wire::OPEN`]), as a person reads it: the quest, its
/// Summary, each document with its stage and each item it leaves
/// unticked by its line and heading, and who works on it. Every word
/// is another machine's or a document's, so each is escaped; where a
/// worker's node had it of another machine ([`read_from`]) the first
/// line says so, since what follows is that machine's word and none
/// of this quest's own.
///
/// # Errors
///
/// When the answer holds no open view, saying why where the node did.
fn opened(answer: &Value) -> Result<String, String> {
    let record = &answer["record"];
    let quest = word(&record["id"]);
    let from = read_from(answer).map(controls_escaped);
    let view = &answer["document"]["Open"];
    if !view.is_object() {
        let read = (from.as_ref()).map_or_else(String::new, |from| format!(" as read from {from}"));
        return Err(match answer["document"]["Kept"].as_str() {
            Some("Long") => {
                format!("{quest}'s open view{read} is longer than an answer may be")
            }
            _ => format!("the node answered {quest}{read} and nothing of its open view"),
        });
    }
    let whose = read_from(answer).and_then(|from| copied(answer, from));
    let mut drawn = match (from, whose) {
        // A copy, read from another machine or from this one where the
        // machine the worker hangs from said nothing: said first, so
        // nobody reads it as the quest whole and as it stands now.
        (Some(from), Some(whose)) => {
            format!("read from {whose}; who works on it is said only as {from} knows\n")
        }
        (Some(from), None) => format!("read from {from}\n"),
        (None, _) => String::new(),
    };
    let _ = writeln!(drawn, "{quest}  {}", word(&record["title"]));
    let said = |field: &&str| {
        Some(format!(
            "{field} {}",
            controls_escaped(record[*field].as_str()?)
        ))
    };
    let said: Vec<String> = ["status", "priority", "parent"]
        .iter()
        .filter_map(said)
        .collect();
    if !said.is_empty() {
        let _ = writeln!(drawn, "{}", said.join("  "));
    }
    if let Some(summary) = view["summary"].as_str() {
        let _ = writeln!(drawn, "summary: {}", controls_escaped(summary));
    }
    if view["home"].as_bool() == Some(true) {
        let _ = writeln!(
            drawn,
            "it keeps its documents home, so none of them is said"
        );
    }
    let each = |field: &str| view[field].as_array().map_or(&[][..], Vec::as_slice);
    for document in each("documents") {
        open_document(&mut drawn, document);
    }
    let holders = each("holders");
    if !holders.is_empty() {
        let _ = writeln!(drawn, "worked on by");
    }
    for holder in holders {
        let timed = |field: &str, said: &str| {
            let at = holder[field].as_str().map(controls_escaped);
            at.map_or_else(String::new, |at| format!("  {said} {at}"))
        };
        let _ = writeln!(
            drawn,
            "  {} on {}, {}{}{}",
            word(&holder["address"]),
            word(&holder["machine"]),
            word(&holder["state"]),
            timed("since", "since"),
            timed("last_turn", "last turn"),
        );
    }
    if view["more"].as_bool() == Some(true) {
        let _ = writeln!(drawn, "more stands open than one answer says");
    }
    Ok(drawn)
}

/// Writes to `drawn` what one `document` of an open view leaves open
/// ([`opened`]): its name and stage, why nothing of it is said where
/// nothing is, each item by its line and heading, and how many more
/// aren't said.
fn open_document(drawn: &mut String, document: &Value) {
    let stage = document["stage"].as_str().map(controls_escaped);
    let stage = stage.map_or_else(String::new, |stage| format!("  ({stage})"));
    let _ = writeln!(drawn, "{}{stage}", word(&document["name"]));
    match document["kept"].as_str() {
        Some("Token") => {
            let _ = writeln!(drawn, "  kept: it holds something shaped like a token");
        }
        Some("Long") => {
            let _ = writeln!(drawn, "  kept: it is longer than an answer may be");
        }
        Some(other) => {
            let other = controls_escaped(other);
            let _ = writeln!(drawn, "  kept: its node says {other}");
        }
        None => {}
    }
    for item in document["items"].as_array().into_iter().flatten() {
        let line = item["line"].as_u64().unwrap_or_default();
        let under = item["heading"].as_str().map(controls_escaped);
        let under = under.map_or_else(String::new, |under| format!("{under}: "));
        let cut = if item["cut"].as_bool() == Some(true) {
            " (cut)"
        } else {
            ""
        };
        let _ = writeln!(drawn, "  {line:>5}  {under}{}{cut}", word(&item["text"]));
    }
    if let Some(dropped) = document["dropped"].as_u64().filter(|dropped| *dropped > 0) {
        let _ = writeln!(drawn, "  and {dropped} more unticked that aren't said");
    }
}

/// `text`, a document, as a terminal is shown it: each line and tab as
/// written, and each other control character, line or paragraph
/// separator and format character escaped, since a document is
/// another's words and a terminal would follow them.
#[must_use]
pub fn for_a_terminal(text: &str) -> String {
    text.chars()
        .map(|c| {
            if matches!(c, '\n' | '\t') || !crate::declared::escaped(c) {
                c.to_string()
            } else {
                c.escape_debug().to_string()
            }
        })
        .collect()
}
