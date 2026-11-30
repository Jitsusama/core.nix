//! Lines to Joel that name whose word they carry. On 25 November the
//! orchestrator gave him a time a fix would go live that nobody running
//! the switch had given, and put decisions to him that the cell concerned
//! should have put. So each line it gives him with a live or switch time,
//! each thing it asks of him, and each item the morning note puts to him
//! must cite a message from another cell, or it counts here.
//!
//! The orchestrator cites a reply's line in `cited.jsonl` before giving
//! it, naming the owner, the message's short id and a few of the line's
//! words; the morning note's items end in a comment naming the owner and
//! the message. A message cited counts only when that owner sent it, and
//! a time only when that message says it. Which cell owns a piece of work
//! is the orchestrator's to say, so only a switch time is held to one
//! cell: the one running the switches.
//!
//! Long because reading a line's times, its halves of the day, its asks
//! and the needs it heads is one reading of the orchestrator's words that
//! the counts share, each part leaning on the others' sentences, points
//! and plain text; split apart they would drift, as a time read one way
//! and judged another.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Class, DAY, Measure, count, seconds, short};
use crate::mesh::{Mesh, Sent};

pub mod answered;

/// The key the count of lines citing no owner takes.
pub const KEY: &str = "lines-uncited";

/// Who writes the lines to Joel when the hour names no orchestrator.
const WRITER: &str = "WCJQSG";

/// Who runs the switches, whose word every switch time carries, and who
/// writes their record.
pub const SWITCHES: &str = "16V6F4";

/// Who answers for the measure when cadence can't read it.
const KEEPER: &str = crate::KEEPER;

/// How long the hour looks back over what the writer said. A line said
/// can't be taken back, so it counts for a day rather than leaving the
/// card the next hour as if something had been fixed.
const SAID_SINCE: i64 = DAY;

/// How long before now a message cited may have been sent and still back
/// a line.
const CITES_LAST: i64 = 2 * DAY;

/// Under this many bytes, the stretch of a log left to search for where
/// the day starts is read through instead.
const SEARCH_LEAST: u64 = 1 << 16;

/// How many lines past a point in a log are tried for a time.
const PROBED: usize = 8;

/// What the measure counts, as the card says it.
const SAYS: &str = "lines to Joel in the last day, and items the morning note puts to him, \
                    citing no other cell's word";

/// The words that make a line with a clock time in it a live or switch
/// time; those naming a switch open `switch`.
const TIMED: [&str; 6] = [
    "live",
    "rides",
    "switch",
    "switched",
    "switches",
    "switching",
];

/// The words before a clock time that make it when something was said,
/// as "what I said at 04:45": a time that tells when, not a live or switch
/// time any citation must back (WCJQSG's question of 29 Nov).
const SAYINGS: [&str; 6] = [
    "said at ",
    "wrote at ",
    "sent at ",
    "asked at ",
    "told you at ",
    "posted at ",
];

/// What a line says when the points listed under it need Joel.
const NEEDED: [&str; 5] = [
    "need you",
    "needs you",
    "need joel",
    "needs joel",
    "needed from you",
];

/// The openings of a sentence asking Joel to do something or to decide.
const ASKING: [&str; 12] = [
    "please ",
    "could you ",
    "can you ",
    "would you ",
    "will you ",
    "should i ",
    "shall i ",
    "do you want",
    "want me to",
    "which do you",
    "ok to ",
    "okay to ",
];

/// One message the writer gave Joel, and when, in seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub at: i64,
    pub text: String,
}

/// One line of `cited.jsonl`: when it was written, whose word it cites,
/// the message's short id and words of the line it backs.
struct Cite {
    at: i64,
    owner: String,
    msgid: String,
    item: String,
}

/// The measure, from the logs of every session the hour's orchestrator
/// has gone by over the day before `now`, the mission's `cited.jsonl`
/// and today's morning note, named for `today`, with the mesh under
/// `state_home` saying who sent each message cited and what it said.
/// Whatever can't be read leaves it unjudged, saying why, rather than
/// reading no lines as none uncited; a line of `cited.jsonl` that can't
/// be read backs nothing instead, and the card says so. The questions
/// among those lines another cell had already answered follow it, read
/// from the same lines.
#[must_use]
pub fn read(state_home: &Path, now: i64, today: &str, orchestrator: Option<&str>) -> Vec<Measure> {
    let writer = orchestrator.unwrap_or(WRITER);
    agent_folder()
        .ok_or_else(|| "no home here to find pi's logs under".to_owned())
        .and_then(|agent| gathered(state_home, &agent.join("sessions"), now, today, writer))
        .map_or_else(
            |why| vec![unread(&why), answered::unread(&why)],
            |(cited, questions)| vec![cited.unwrap_or_else(|why| unread(&why)), questions],
        )
}

/// The measure unjudged, saying `why` it can't be read.
#[must_use]
pub fn unread(why: &str) -> Measure {
    Measure {
        says: format!("{SAYS} (unread: {why})"),
        target: None,
        owner: KEEPER.to_owned(),
        ..judged(KEY, SAYS, Vec::new(), KEEPER)
    }
}

/// The measures as [`read`] gathers them for `writer`, with pi's session
/// logs under `logs`, or why neither can be read: this one, or why it
/// can't be, beside questions-answered, which reads none of its
/// citations (#7485's fourth round, F98).
fn gathered(
    state_home: &Path,
    logs: &Path,
    now: i64,
    today: &str,
    writer: &str,
) -> Result<(Result<Measure, String>, Measure), String> {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    if !mesh.root.join("mesh-workflow/messages").is_dir() {
        return Err("no mesh messages folder here".to_owned());
    }
    let newest = mesh
        .presence(writer)
        .map(|presence| presence.session)
        .ok_or_else(|| format!("no session here goes by {writer}"))?;
    let sessions: BTreeSet<String> = mesh
        .all()
        .into_iter()
        .filter(|p| p.addresses.iter().any(|a| a == writer))
        .map(|p| p.session)
        .filter(|session| !session.is_empty())
        .collect();
    let found = logs_of(logs, &sessions);
    if !found.iter().any(|(session, _)| *session == newest) {
        return Err(format!("no log of {writer}'s session {newest}"));
    }
    let mut said = Vec::new();
    for (_, log) in &found {
        let read = said_in(log, now - SAID_SINCE, now)
            .map_err(|err| format!("{writer}'s log {} can't be read: {err}", log.display()))?;
        said.extend(read);
    }
    said.sort_by_key(|s| s.at);
    let heard = answered::heard(&mesh, &said, now - SAID_SINCE - answered::ANSWERED_WITHIN);
    let questions = answered::answered(&said, &heard, writer);
    let mission = state_home.join("mission");
    let cited = (|| {
        let cited = absent_as_none(&mission.join("cited.jsonl"))?;
        let note = absent_as_none(&mission.join(format!("morning-{today}.md")))?;
        let ids = cited_ids(&cited, &note)?;
        let senders = mesh.senders((now - CITES_LAST) * 1000, &ids)?;
        uncited(&said, &note, &cited, &senders, writer)
    })();
    Ok((cited, questions))
}

/// The file at `path`, or nothing where none is written yet, which cites
/// nothing; one there that can't be read is said why.
fn absent_as_none(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(format!("{} can't be read: {err}", path.display())),
    }
}

/// Where pi keeps its sessions' logs, as the pis here run.
pub fn agent_folder() -> Option<PathBuf> {
    env::var_os("PI_CODING_AGENT_DIR")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".pi/agent")))
}

/// Every log under `logs` of one of `sessions`, with its session, from a
/// folder for each working directory holding a log for each session it
/// ran, named `<started>_<session>.jsonl`; a session resumed elsewhere
/// has a log in each.
fn logs_of(logs: &Path, sessions: &BTreeSet<String>) -> Vec<(String, PathBuf)> {
    fs::read_dir(logs)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|folder| fs::read_dir(folder.path()).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|log| {
            let name = log.file_name().to_str()?.to_owned();
            let session = name.strip_suffix(".jsonl")?.rsplit_once('_')?.1;
            sessions
                .contains(session)
                .then(|| (session.to_owned(), log.path()))
        })
        .collect()
}

/// What the writer said in the session log at `log` after `from` and by
/// `to`, each assistant message's text. Only lines naming the assistant
/// are parsed, since the log holds far more than what it said, and the
/// reading starts near `from`. An assistant entry with no time to read,
/// or a line holding the assistant's words that isn't whole before the
/// log's last, leaves the log unread, unless the next message with a
/// time is from by `from`: messages are written in time order, so the
/// torn one was too, and a log torn by a crash and then resumed is unread
/// for a day at most, not for good. Only a message dates it, since a
/// session's header or an entry carried from another log may hold an
/// older time than the line before it.
fn said_in(log: &Path, from: i64, to: i64) -> io::Result<Vec<Said>> {
    let mut file = File::open(log)?;
    let start = start_of(&mut file, from)?;
    file.seek(SeekFrom::Start(start))?;
    let mut reader = BufReader::new(file);
    let mut line = Vec::new();
    if start > 0 {
        reader.read_until(b'\n', &mut line)?;
    }
    let mut said = Vec::new();
    // A torn line, and whether lines with no time to read came after it.
    let (mut torn, mut after) = (false, false);
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let text = String::from_utf8_lossy(&line);
        if torn {
            let next = serde_json::from_str::<Value>(&text).ok();
            let message = next.filter(|entry| entry["type"] == "message");
            match message.and_then(|entry| seconds(&entry["timestamp"])) {
                Some(at) if at <= from => (torn, after) = (false, false),
                Some(_) => {
                    return Err(io::Error::other("a line of the assistant's isn't whole"));
                }
                None => {
                    after |= !text.trim().is_empty();
                    continue;
                }
            }
        }
        if !text.contains("\"assistant\"") {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<Value>(&text) else {
            torn = true;
            continue;
        };
        if entry["type"] != "message" || entry["message"]["role"] != "assistant" {
            continue;
        }
        let at = seconds(&entry["timestamp"])
            .ok_or_else(|| io::Error::other("an assistant entry has no time to read"))?;
        if at <= from || at > to {
            continue;
        }
        let words: Vec<&str> = entry["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|block| block["type"] == "text")
            .filter_map(|block| block["text"].as_str())
            .collect();
        said.push(Said {
            at,
            text: words.join("\n"),
        });
    }
    // Only the log's last line may still be being written; a torn one
    // with more after it, none of which dates it, is torn within the day.
    if torn && after {
        return Err(io::Error::other("a line of the assistant's isn't whole"));
    }
    Ok(said)
}

/// Where to start reading the log at `file` for what was said after
/// `from`: a point whose next whole line is an entry at or before it, or
/// the log's start, found by halving, as a log's entries are in time
/// order and a session's log grows for weeks. A point with no time near
/// it is searched before, so nothing after `from` is passed over.
fn start_of(file: &mut File, from: i64) -> io::Result<u64> {
    let (mut low, mut high) = (0, file.metadata()?.len());
    while high - low > SEARCH_LEAST {
        let mid = low + (high - low) / 2;
        if time_after(file, mid)?.is_some_and(|at| at <= from) {
            low = mid;
        } else {
            high = mid;
        }
    }
    Ok(low)
}

/// The time of the first whole line after `offset` in `file` that has
/// one, among the next few.
fn time_after(file: &mut File, offset: u64) -> io::Result<Option<i64>> {
    file.seek(SeekFrom::Start(offset))?;
    let mut reader = BufReader::new(&mut *file);
    let mut line = Vec::new();
    reader.read_until(b'\n', &mut line)?;
    for _ in 0..PROBED {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        let at = serde_json::from_slice::<Value>(&line)
            .ok()
            .and_then(|entry| seconds(&entry["timestamp"]));
        if at.is_some() {
            return Ok(at);
        }
    }
    Ok(None)
}

/// The short ids of every message cited in `cited` and the morning note
/// `note`, so the mesh opens only those, or why the note can't be read.
pub fn cited_ids(cited: &str, note: &str) -> Result<BTreeSet<String>, String> {
    let from_cites = cites(cited).0.into_iter().map(|cite| cite.msgid);
    let from_note = for_you(note)?
        .into_iter()
        .filter_map(|item| owner_comment(&item).map(|(_, id)| id.to_owned()));
    Ok(from_cites.chain(from_note).collect())
}

/// Each line in `said` that gives a live or switch time, or asks Joel to
/// do something, with no citation before it backing it, and each item
/// the morning note `note` puts to him with no owner's message named,
/// by the citations in `cited` and the messages cited by short id,
/// `senders`. A citation backs a line only from a cell other than
/// `writer` whose message it names, a time only when that message says
/// it, and a switch time only from the cell running the switches. A
/// sentence both giving a time and asking counts once.
pub fn uncited(
    said: &[Said],
    note: &str,
    cited: &str,
    senders: &BTreeMap<String, Sent>,
    writer: &str,
) -> Result<Measure, String> {
    let (all, unreadable) = cites(cited);
    let backing: Vec<Cite> = all
        .into_iter()
        .filter(|cite| backed(cite, senders, writer))
        .collect();
    let mut behind = Vec::new();
    for message in said {
        let before: Vec<&Cite> = backing.iter().filter(|c| c.at <= message.at).collect();
        let timed = timed_uncited(&message.text, &before, senders);
        let counted: Vec<&str> = timed.iter().map(|(sentence, _)| *sentence).collect();
        let asked = asks_uncited(&message.text, &before, &counted);
        behind.extend(
            timed
                .into_iter()
                .map(|(_, line)| format!("{line} · {writer}")),
        );
        behind.extend(asked.into_iter().map(|line| format!("{line} · {writer}")));
    }
    behind.extend(noted_uncited(note, senders, writer)?);
    let mut measure = judged(KEY, SAYS, behind, writer);
    if let Some((first, why)) = unreadable.first() {
        let count = unreadable.len();
        let lines = if count == 1 { "line" } else { "lines" };
        measure.says = format!(
            "{SAYS} ({count} {lines} of cited.jsonl can't be read, backing nothing; the first, \
             line {first}, {why})"
        );
    }
    Ok(measure)
}

/// A measure of lines to Joel judged under `key`, saying `says`, with
/// `behind` its lines, `writer` answering: this one's and the questions
/// already answered (`answered`) alike, each counting toward none.
fn judged(key: &str, says: &str, behind: Vec<String>, writer: &str) -> Measure {
    Measure {
        key: key.to_owned(),
        class: Class::Cells,
        says: says.to_owned(),
        now: count(behind.len()),
        target: Some(0.0),
        owner: writer.to_owned(),
        behind,
    }
}

/// The citations in `cited`, each a line with its time, owner, message
/// and words, and the number of each line that can't be read, with what
/// it lacks. One that can't is left out, backing nothing, rather than
/// leaving every hour after it unjudged: the file only grows, so one bad
/// line would otherwise take the measure off the card for good. What it
/// lacks is said, since a line any JSON reader reads may still give its
/// time with no zone or a field as no text.
fn cites(cited: &str) -> (Vec<Cite>, Vec<(usize, &'static str)>) {
    let text = |line: &Value, key: &'static str| {
        line[key].as_str().map(str::to_owned).ok_or(match key {
            "owner" => "its owner not text",
            "msgid" => "its msgid not text",
            _ => "its item not text",
        })
    };
    let read = |line: &Value| -> Result<Cite, &'static str> {
        Ok(Cite {
            at: seconds(&line["ts"]).ok_or("its ts not a time with its zone")?,
            owner: text(line, "owner")?,
            msgid: text(line, "msgid")?,
            item: text(line, "item")?.to_lowercase(),
        })
    };
    let (mut all, mut unreadable) = (Vec::new(), Vec::new());
    let numbered = cited.lines().zip(1..);
    for (line, number) in numbered.filter(|(line, _)| !line.trim().is_empty()) {
        match serde_json::from_str::<Value>(line)
            .map_err(|_| "not JSON")
            .and_then(|line| read(&line))
        {
            Ok(cite) => all.push(cite),
            Err(why) => unreadable.push((number, why)),
        }
    }
    (all, unreadable)
}

/// Whether `cite` names a message its owner sent, by `senders`, from an
/// owner other than `writer`.
fn backed(cite: &Cite, senders: &BTreeMap<String, Sent>, writer: &str) -> bool {
    !cite.owner.eq_ignore_ascii_case(writer)
        && senders
            .get(&cite.msgid)
            .is_some_and(|sent| sent.from.eq_ignore_ascii_case(&cite.owner))
}

/// Each sentence of `text` giving a live or switch time with a clock
/// time no citation in `cites` backs, with its line: one naming the same
/// clock time whose message, by `senders`, says it too, and for a
/// switch, from the cell running the switches.
fn timed_uncited<'a>(
    text: &'a str,
    cites: &[&Cite],
    senders: &BTreeMap<String, Sent>,
) -> Vec<(&'a str, String)> {
    let mut uncited = Vec::new();
    for sentence in sentences(text) {
        let clocks = clock_times(&unsaid(sentence));
        let said = words(sentence);
        if clocks.is_empty() || !said.iter().any(|w| TIMED.contains(&w.as_str())) {
            continue;
        }
        let switch = said.iter().any(|w| w.starts_with("switch"));
        // The citation and the message it names must give the one time,
        // so a line on the dial isn't backed by a citation of the morning
        // that cites the evening. Only a time to Joel on the dial is
        // widened to its other half: the owner's word gives the half
        // whenever the line names one, so an owner's dial "9:05" never
        // backs a line of "21:05".
        let gives = |cite: &&Cite, clock: &Clock| {
            if switch && !cite.owner.eq_ignore_ascii_case(SWITCHES) {
                return false;
            }
            let quoted = clock_times(&cite.item);
            if !quoted.iter().any(|q| q.is(clock)) {
                return false;
            }
            let Some(told) = senders.get(&cite.msgid) else {
                return false;
            };
            let told = clock_times(&told.text);
            let owner_gives = |t: &Clock| t.is(clock) && (t.hour == clock.hour || clock.dial);
            quoted
                .iter()
                .filter(|q| q.is(clock))
                .any(|q| told.iter().any(|t| owner_gives(t) && t.is(q)))
        };
        if !clocks
            .iter()
            .all(|clock| cites.iter().any(|c| gives(c, clock)))
        {
            let whose = if switch { SWITCHES } else { "its owner" };
            let line = format!(
                "{}, a time with no word cited from {whose}",
                shown(sentence)
            );
            uncited.push((sentence, line));
        }
    }
    uncited
}

/// Each thing `text` asks Joel to do that none of `cites` backs by two
/// or more words all found in it, leaving out what `counted` already
/// holds: the points listed under a line saying he's needed or that the
/// work is blocked, and each sentence opening with a request or a
/// question for him to decide. Of the points under such a line, only
/// those as shallow as its first are asks, the deeper carrying the one
/// above; and one opening with a label, as "**Scale:** ..." or "Small
/// fixes: ...", is a description unless its label names a decision or an
/// ask, its words after the label ask or give an order, or it asks a
/// question. A point not taken whole still asks by any sentence of it
/// that asks, as a line outside such a list does.
fn asks_uncited(text: &str, cites: &[&Cite], counted: &[&str]) -> Vec<String> {
    let asking = |sentence: &&str| {
        let opening = plain(sentence).to_lowercase();
        ASKING.iter().any(|ask| opening.starts_with(ask))
    };
    let mut asks: Vec<&str> = Vec::new();
    let mut under = false;
    let mut first: Option<usize> = None;
    for line in text.lines() {
        if heads(line) {
            under = true;
            first = None;
        } else if let Some(listed) = point(line) {
            if under {
                let depth = line.len() - line.trim_start().len();
                let shallow = *first.get_or_insert(depth) >= depth;
                let says = listed.contains('?')
                    || labelled(listed).is_none_or(|(label, rest)| {
                        deciding(label) || asking(&rest) || ordering(rest)
                    });
                if shallow && says {
                    asks.push(listed);
                } else {
                    asks.extend(sentences(listed).into_iter().filter(asking));
                }
            } else {
                asks.extend(sentences(listed).into_iter().filter(asking));
            }
        } else {
            under = under && line.trim().is_empty();
            asks.extend(sentences(line).into_iter().filter(asking));
        }
    }
    asks.into_iter()
        .filter(|ask| !counted.iter().any(|sentence| ask.contains(*sentence)))
        .filter(|ask| {
            let said = words(ask);
            !cites.iter().any(|cite| {
                let named = words(&cite.item);
                named.len() >= 2 && named.iter().all(|w| said.contains(w))
            })
        })
        .map(|ask| format!("{}, an ask citing no owner's word", shown(ask)))
        .collect()
}

/// Whether `line` says the points listed under it need Joel, or that the
/// work is blocked. A need denied heads nothing: by "not", "never" or a
/// word ending in "n't" in the two words just before it, as "I don't
/// need you" or "This doesn't really need you", or by "no", "nothing",
/// "none" or "nobody" opening its clause with no "but" after it, as
/// "Nothing here needs you" or "There's nothing that needs you". So
/// "These can't wait and need you" and "Fixes with no owner need you"
/// head their lists, and a denial before a comma, a dash or a "so", as
/// "No rush, but these need you" or "No rush \u{2014} these need you", is
/// another clause's.
fn heads(line: &str) -> bool {
    let said = plain(line).to_lowercase();
    let needed = NEEDED.iter().any(|need| {
        said.match_indices(need).any(|(at, _)| {
            let ends = ['.', ',', ';', ':', '!', '?', '\u{2014}', '\u{2013}'];
            let clause = said[..at].rsplit(ends).next();
            let clause = clause.and_then(|clause| clause.rsplit(" - ").next());
            let clause = clause.and_then(|clause| clause.rsplit(" so ").next());
            !clause.is_some_and(denies)
        })
    });
    needed || said.starts_with("blocked:")
}

/// Whether `clause`, the words of its clause before a need, denies it:
/// a denying word just before the need, or one across a word softening
/// it, as "doesn't really need you", never one about another verb, as
/// "Things I couldn't fix need you".
fn denies(clause: &str) -> bool {
    let words: Vec<&str> = clause.split_whitespace().collect();
    let denying = |word: &&str| {
        word.ends_with("n't") || word.ends_with("n\u{2019}t") || NEGATING.contains(word)
    };
    let negated = match words.as_slice() {
        [.., before, last] => denying(last) || (denying(before) && softening(last)),
        [last] => denying(last),
        [] => false,
    };
    let bare: Vec<&str> = clause
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let opening = bare.iter().position(|word| !OPENING.contains(word));
    let denied = opening.filter(|at| DENIED.contains(&bare[*at]));
    negated || denied.is_some_and(|at| !bare[at..].contains(&"but"))
}

/// The words a clause may open with before the denial that opens it, as
/// "There's nothing" or "Here is nothing".
const OPENING: [&str; 5] = ["there", "s", "is", "are", "here"];

/// The words that deny a need said just after them.
const NEGATING: [&str; 2] = ["not", "never"];

/// Whether `word` softens a need rather than naming another verb, as
/// "really" or "strictly" does, so a denial before it denies the need.
fn softening(word: &str) -> bool {
    SOFTENING.contains(&word)
}

/// The words softening a need, named one by one rather than as any word
/// ending in "ly", which "apply" and "reply" do too, so a list of what
/// couldn't be applied isn't read as denied (#7485's sixth round, F166).
const SOFTENING: [&str; 14] = [
    "even",
    "yet",
    "still",
    "quite",
    "ever",
    "really",
    "actually",
    "strictly",
    "truly",
    "necessarily",
    "currently",
    "urgently",
    "immediately",
    "personally",
];

/// The words that deny a need said after them in a clause they open.
const DENIED: [&str; 4] = ["no", "nothing", "none", "nobody"];

/// A point's words after its label, as "**Scale:** the views ..." or
/// "Small fixes: no stuck text ..." gives what follows; none when it
/// opens with no label. A plain label is at most `LABEL_WORDS` words
/// opening with a capital, its colon followed by a space, so a point
/// opening with a time, as "12:00 suits", has none.
fn labelled(listed: &str) -> Option<(&str, &str)> {
    let listed = listed.trim_start();
    if let Some(rest) = listed.strip_prefix("**") {
        let (label, after) = rest.split_once("**")?;
        return (label.ends_with(':') || after.starts_with(':'))
            .then(|| (label, after.trim_start_matches(':').trim_start()));
    }
    let (label, after) = listed.split_once(": ")?;
    let words: Vec<&str> = label.split(' ').collect();
    let named = words.len() <= LABEL_WORDS
        && label.starts_with(|c: char| c.is_uppercase())
        && words
            .iter()
            .all(|word| !word.is_empty() && word.chars().all(char::is_alphabetic));
    named.then(|| (label, after.trim_start()))
}

/// Whether `label` names a decision for Joel, as "Decision" or "Your
/// call", so the point under it asks one.
fn deciding(label: &str) -> bool {
    let label = label.trim_end_matches(':').trim().to_lowercase();
    DECIDING.iter().any(|word| label.contains(word)) || ASKING_LABELS.contains(&label.as_str())
}

/// The labels naming an ask for Joel, matched whole, so "Tasks" is none.
const ASKING_LABELS: [&str; 8] = [
    "ask",
    "the ask",
    "action",
    "action needed",
    "next step",
    "to do",
    "todo",
    "merge",
];

/// Whether `rest`, a point's words after its label, opens with an order
/// to Joel, as "Next step: approve the Chrome flag".
fn ordering(rest: &str) -> bool {
    let rest = plain(rest).to_lowercase();
    ORDERS.iter().any(|order| rest.starts_with(order))
}

/// The openings of an order after a label.
const ORDERS: [&str; 8] = [
    "approve ", "merge ", "decide ", "choose ", "pick ", "confirm ", "sign ", "turn ",
];

/// The words of a label naming a decision.
const DECIDING: [&str; 6] = [
    "decide",
    "decision",
    "choose",
    "choice",
    "your call",
    "approv",
];

/// The most words a plain label runs to, as "The local web pages".
const LABEL_WORDS: usize = 4;

/// Each item the morning note `note` puts to Joel with no message from a
/// cell other than `writer` named, by `senders`, or why the note can't be
/// read.
fn noted_uncited(
    note: &str,
    senders: &BTreeMap<String, Sent>,
    writer: &str,
) -> Result<Vec<String>, String> {
    let mut uncited = Vec::new();
    for item in for_you(note)? {
        let named = owner_comment(&item).is_some_and(|(owner, id)| {
            !owner.eq_ignore_ascii_case(writer)
                && senders
                    .get(id)
                    .is_some_and(|sent| sent.from.eq_ignore_ascii_case(owner))
        });
        if !named {
            let words = item.split("<!--").next().unwrap_or_default();
            uncited.push(format!(
                "for you this morning: {}, naming no owner's message · {writer}",
                shown(words)
            ));
        }
    }
    Ok(uncited)
}

/// The items the morning note `note` lists under its line opening "For
/// you", each with the lines indented past it that carry it on, its own
/// points among them, until a line that is neither; or why it can't be
/// read, when a note is written with no such line, so a note in another
/// shape is never read as putting nothing to Joel. Words on that line
/// after its last colon lead into the list, as a line of their own would.
fn for_you(note: &str) -> Result<Vec<String>, String> {
    let mut lines = note.lines();
    let opens = |line: &str| {
        let line = plain(line).to_lowercase();
        let rest = line.strip_prefix("for you")?;
        (!rest.starts_with(char::is_alphanumeric)).then(|| {
            rest.rsplit_once(':')
                .is_none_or(|(_, after)| after.trim_matches(['*', '_', ' ']).is_empty())
        })
    };
    let Some(bare) = lines.by_ref().find_map(opens) else {
        return if note.trim().is_empty() {
            Ok(Vec::new())
        } else {
            Err("the morning note has no line opening \"For you\"".to_owned())
        };
    };
    let mut items: Vec<String> = Vec::new();
    let mut first: Option<usize> = None;
    let mut led = !bare;
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let depth = line.len() - line.trim_start().len();
        let carried = first.is_some_and(|first| depth > first);
        if !carried && let Some(item) = point(line) {
            first.get_or_insert(depth);
            items.push(item.to_owned());
        } else if carried && let Some(last) = items.last_mut() {
            last.push(' ');
            last.push_str(line.trim());
        } else if first.is_none() && !led && !heading(line) {
            // One line of words leading into the list, as "Two calls
            // today:"; a second is the next part's, as "Overnight:".
            led = true;
        } else if first.is_none() && !led && bold(line) {
            // A line in bold may lead into the list, as "**Two calls
            // today:**", or open the next part, as "**Overnight:**";
            // the two read alike, so neither is read as nothing for him.
            return Err(
                "the morning note's \"For you\" opens on a bold line that can't be told \
                 from the next part"
                    .to_owned(),
            );
        } else {
            break;
        }
    }
    if items.is_empty() && led {
        return Err("the morning note's \"For you\" holds words but no list".to_owned());
    }
    Ok(items)
}

/// Whether `line` opens the note's next part: a heading, or a line opening
/// in bold, as "**For you:**" does.
fn heading(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with('#') || bold(line)
}

/// Whether `line` opens in bold.
fn bold(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("**") || line.starts_with("__")
}

/// The owner and message the last comment in an item names, as
/// `<!-- owner: CELL id -->`.
fn owner_comment(item: &str) -> Option<(&str, &str)> {
    item.rmatch_indices("<!--").find_map(|(at, _)| {
        let (named, _) = item[at + 4..].split_once("-->")?;
        let mut parts = named.trim().strip_prefix("owner:")?.split_whitespace();
        let found = (parts.next()?, parts.next()?);
        parts.next().is_none().then_some(found)
    })
}

/// A list item's words, if `line` is one: opening `- `, `* ` or `+ `, or
/// a number and `. ` or `) `.
fn point(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let marked = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("+ "));
    if marked.is_some() {
        return marked;
    }
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() == line.len() {
        return None;
    }
    rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))
}

/// `text` without the marks a heading or bold puts around it.
fn plain(text: &str) -> &str {
    text.trim()
        .trim_start_matches(['#', ' '])
        .trim_matches(['*', '_'])
        .trim()
}

/// A sentence or item as the card shows it: its opening words, with no
/// bold and no stop after them.
fn shown(said: &str) -> String {
    short(plain(said).trim_end_matches(['.', '?', '!', ':']))
}

/// The sentences of `text`, by its lines and the stops ending them, a
/// stop ending one only before a space or the line's end, so a name such
/// as `core.nix` stays whole. The stop after a half of the day, as in
/// "p.m." or "pm.", closes the half alone before a word in lower case
/// or a digit, and ends its sentence before anything else: a capital, or
/// the bold, quote or bracket an ask may open with.
pub(super) fn sentences(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for line in text.lines() {
        let mut start = 0;
        let mut chars = line.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let next_is_space = chars.peek().is_none_or(|(_, next)| next.is_whitespace());
            if !matches!(c, '.' | '?' | '!') || !next_is_space {
                continue;
            }
            let runs_on = c == '.' && ends_half(&line[..at]) && {
                let next = line[at + 1..].trim_start().chars().next();
                next.is_some_and(|next| next.is_lowercase() || next.is_ascii_digit())
            };
            if !runs_on {
                found.push(line[start..=at].trim());
                start = at + 1;
            }
        }
        found.push(line[start..].trim());
    }
    found.retain(|sentence| !sentence.is_empty());
    found
}

/// Whether `before` ends in a half of the day as a stop would close it:
/// "a.m" or "p.m", or "am" or "pm" alone or straight after a time's
/// digits, in either case. Only its last word is read, so a line of
/// many stops costs no more than its length.
fn ends_half(before: &str) -> bool {
    let word = before
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if word.ends_with("a.m") || word.ends_with("p.m") {
        return true;
    }
    let Some(lead) = word.strip_suffix("am").or_else(|| word.strip_suffix("pm")) else {
        return false;
    };
    lead.is_empty() || lead.ends_with(|c: char| c.is_ascii_digit())
}

/// The words of `text`, lower case, of letters and digits.
fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// A clock time, on the 24-hour clock, and whether it was written as
/// one of the 12-hour dial's, from 1 to 12 with no "am" or "pm" and no
/// nought before it, which could be either half of the day; "09:05" is
/// written to the 24-hour clock's two digits, so it is the morning's.
#[derive(Debug, Clone, Copy)]
struct Clock {
    hour: u32,
    minute: u32,
    dial: bool,
}

impl Clock {
    /// Whether two clock times can be the one time: lines to Joel say
    /// "10:45" where the owner said "22:45", but "22:45" is never "10:45"
    /// in the morning, nor "10:45 am" the evening's.
    fn is(self, other: &Self) -> bool {
        let turned = |hour: u32| (hour + 12) % 24;
        self.minute == other.minute
            && (self.hour == other.hour
                || self.dial && other.hour == turned(self.hour)
                || other.dial && self.hour == turned(other.hour))
    }
}

/// `sentence` with each clock time naming when something was said, by
/// `SAYINGS` as whole words, blanked, so only the times it gives are left.
fn unsaid(sentence: &str) -> String {
    let lower = sentence.to_ascii_lowercase();
    let mut bytes = sentence.as_bytes().to_vec();
    for saying in SAYINGS {
        for (at, _) in lower.match_indices(saying) {
            if at > 0 && bytes[at - 1].is_ascii_alphanumeric() {
                continue;
            }
            let from = at + saying.len();
            let to = bytes[from..]
                .iter()
                .position(|b| !b.is_ascii_digit() && *b != b':')
                .map_or(bytes.len(), |n| from + n);
            bytes[from..to].fill(b' ');
        }
    }
    // Only ASCII digits and colons were blanked, so it is still UTF-8.
    String::from_utf8(bytes).unwrap_or_else(|_| sentence.to_owned())
}

/// Each clock time in `text`, as `9:05`, `10:06`, `22:45` or `10:45 pm`,
/// leaving out the seconds of one given to the second, and any hour past
/// 23 or minute past 59, which no clock shows.
fn clock_times(text: &str) -> Vec<Clock> {
    let bytes = text.as_bytes();
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    let mut found = Vec::new();
    for (at, _) in text.match_indices(':') {
        if at == 0 || !digit(at - 1) || !digit(at + 1) || !digit(at + 2) || digit(at + 3) {
            continue;
        }
        let start = if at >= 2 && digit(at - 2) {
            at - 2
        } else {
            at - 1
        };
        let before = start.checked_sub(1).and_then(|b| bytes.get(b));
        if before.is_some_and(|b| b.is_ascii_digit() || *b == b':') {
            continue;
        }
        let (hour, minute) = (&text[start..at], &text[at + 1..at + 3]);
        let (Ok(hour), Ok(minute)) = (hour.parse::<u32>(), minute.parse::<u32>()) else {
            continue;
        };
        if hour > 23 || minute > 59 {
            continue;
        }
        let on_dial = (1..=12).contains(&hour);
        let padded = bytes[start] == b'0';
        found.push(match (on_dial, half(&text[at + 3..])) {
            (true, Some(pm)) => Clock {
                hour: hour % 12 + if pm { 12 } else { 0 },
                minute,
                dial: false,
            },
            _ => Clock {
                hour,
                minute,
                dial: on_dial && !padded,
            },
        });
    }
    found
}

/// Whether what follows a clock time's minutes names the half of the
/// day, past any seconds: `Some(true)` for "pm" or "p.m.", `Some(false)`
/// for "am" or "a.m.", in either case, its last stop or not, and after
/// any space on its line, the narrow one a formatter puts there included,
/// and `None` when it names neither. A word on the next line is that
/// line's. Only the few letters that could name it are read.
fn half(after: &str) -> Option<bool> {
    let seconds = after
        .strip_prefix(':')
        .filter(|s| s.len() >= 2 && s.as_bytes()[..2].iter().all(u8::is_ascii_digit));
    let rest = seconds
        .map_or(after, |s| &s[2..])
        .trim_start_matches(|c: char| c.is_whitespace() && c != '\n' && c != '\r');
    let low = rest
        .chars()
        .take(5)
        .collect::<String>()
        .to_ascii_lowercase();
    let named = [
        ("a.m.", false),
        ("p.m.", true),
        ("a.m", false),
        ("p.m", true),
        ("am", false),
        ("pm", true),
    ];
    named.iter().find_map(|&(word, pm)| {
        let tail = low.strip_prefix(word)?;
        (!tail.starts_with(|c: char| c.is_alphanumeric())).then_some(pm)
    })
}

#[cfg(test)]
mod tests;
