//! What a quest's documents say is open, read from a document's text
//! for the quest's open view ([`super::Documents`]): its stage, the
//! first line of each item it leaves unticked, and of a README the
//! first paragraph of its Summary. Each is the document's own writing
//! and is said to any cell of the realm, so each is one line, cut
//! short, and none shaped like a token is said: an item or a Summary
//! holding such a shape is dropped whole and before any cut, so no cut
//! leaves part of one.

use std::fs;

use serde_json::Value;

use super::{Missing, Sent, Text, marked_home, shape_of, text_of};
use crate::forage;
use crate::record::{Session, State};
use crate::wire::{Holder, Kept, Open, OpenItem, Opened};

/// The most bytes of items an open view says, each counted with the
/// heading over it: little enough that the view written out, each of
/// its letters escaped, is within what a link answers in one line.
const OPEN_MOST: usize = 96 * 1024;

/// What one item of an open view counts toward [`OPEN_MOST`] past its
/// own letters and its heading's: the words the wire says it in.
const ITEM_COSTS: usize = 64;

/// The most letters said of one item, and of the heading over it.
const LINE_MOST: usize = 160;

/// The most letters said of a README's Summary.
const SUMMARY_MOST: usize = 600;

/// The most sessions an open view names as working on its quest.
const HOLDERS_MOST: usize = 64;

/// The most letters said of a holder's machine.
const NAME_MOST: usize = 64;

/// The sessions `sessions`, each of which works on one quest, as that
/// quest's open view names them, and whether more stood open than the
/// view says, as `more` said before them: those that run still before
/// those ended, then by address, [`HOLDERS_MOST`] at most. Each is its
/// address, its machine cut and on one line, how it stands, since when
/// where that reads as a time, and when its last turn ended where its
/// presence says a time for it: never when it was last heard, which is
/// no word of whether it works. A session writes its own presence, so
/// each time is said as this node reads it and never as it was
/// written, and one whose address is no address
/// ([`forage::is_address`]), or whose machine holds something shaped
/// like a token, isn't named.
pub(super) fn holders(sessions: &[&Session], more: bool) -> (Vec<Holder>, bool) {
    let timed = |said: Option<&str>| {
        said.and_then(|said| said.parse::<jiff::Timestamp>().ok())
            .map(|at| at.to_string())
    };
    let named = |said: &str| plain(said).map(|said| cut(&said, NAME_MOST).0);
    let mut held: Vec<Holder> = (sessions.iter())
        .filter(|session| forage::is_address(&session.address))
        .filter_map(|session| Some((session, named(&session.address)?, named(&session.machine)?)))
        .map(|(session, address, machine)| Holder {
            address,
            machine,
            state: match session.state {
                State::Busy => "busy",
                State::Idle => "idle",
                State::Ended => "ended",
                State::Unreachable => "unreachable",
            }
            .to_owned(),
            since: timed(session.since.as_deref()),
            last_turn: timed(session.presence["usage"]["turns"]["last"]["at"].as_str()),
        })
        .collect();
    held.sort_by(|one, other| {
        let gone = |holder: &Holder| holder.state == "ended";
        (gone(one), &one.address, &one.machine).cmp(&(gone(other), &other.address, &other.machine))
    });
    let past = held.len() > HOLDERS_MOST;
    held.truncate(HOLDERS_MOST);
    (held, more || past)
}

/// `text` on one line as it would be said, or nothing where it holds
/// something shaped like a token, as it was written or as it reads on
/// one line: a mark that turns the line, which one line leaves out,
/// could stand inside a token and hide its shape until it is said.
pub(super) fn plain(text: &str) -> Option<String> {
    let line = forage::one_line(text);
    let shaped = shape_of(text).is_some() || shape_of(&line).is_some();
    (!shaped).then(|| line.trim().to_owned())
}

/// `line`, which is [`plain`], cut to `most` letters, and whether it
/// was cut.
pub(super) fn cut(line: &str, most: usize) -> (String, bool) {
    let said: String = line.chars().take(most).collect();
    let cut = said.len() < line.len();
    (said, cut)
}

/// The fence `text` opens with, if it opens with one: its letter, and
/// how many of it.
fn fence(text: &str) -> Option<(char, usize)> {
    let letter = text
        .chars()
        .next()
        .filter(|letter| matches!(letter, '`' | '~'))?;
    let long = text.chars().take_while(|next| *next == letter).count();
    // Backticks that open a fence are followed by none on their line:
    // such a line is code in a line of prose.
    let in_a_line = letter == '`' && text[long..].contains('`');
    (long >= 3 && !in_a_line).then_some((letter, long))
}

/// The heading `line` is, if it is one: how deep, and what it says.
fn heading(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches(' ');
    if line.len() - text.len() > 3 {
        return None;
    }
    let deep = text.chars().take_while(|each| *each == '#').count();
    let said = text[deep..].strip_prefix(' ')?;
    (1..=6).contains(&deep).then_some((deep, said.trim()))
}

/// The body of `text` past its front matter, as its lines numbered
/// from the document's first, and the `stage` its front matter says
/// where that is one plain word.
fn body(text: &str) -> (Option<String>, Vec<(u64, &str)>) {
    let text = text.trim_start_matches('\u{feff}');
    let lines: Vec<&str> = text.lines().collect();
    let numbered = |from: usize| -> Vec<(u64, &str)> {
        (lines.iter().enumerate().skip(from))
            .map(|(at, line)| (u64::try_from(at + 1).unwrap_or(u64::MAX), *line))
            .collect()
    };
    let first = lines.iter().position(|line| !line.trim().is_empty());
    let Some(first) = first.filter(|first| lines[*first].trim_end() == "---") else {
        return (None, numbered(0));
    };
    let closes = (lines.iter().skip(first + 1)).position(|line| line.trim_end() == "---");
    let Some(closes) = closes.map(|closes| first + 1 + closes) else {
        // Front matter that never closes holds the whole document, and
        // none of its lines is an item.
        return (None, Vec::new());
    };
    let mut matter = lines[first..=closes].iter().map(|line| (*line).to_owned());
    let stage = forage::front_matter(&mut matter)
        .remove("stage")
        .filter(|stage| forage::is_quest_id(stage) && shape_of(stage).is_none());
    (stage, numbered(closes + 1))
}

/// The lines of `text` that stand in no fenced block, numbered from
/// the document's first, with the stage its front matter says.
fn unfenced(text: &str) -> (Option<String>, Vec<(u64, &str)>) {
    let (stage, lines) = body(text);
    let mut fenced: Option<(char, usize)> = None;
    let open = |(_, line): &(u64, &str)| {
        let text = line.trim_start_matches(' ');
        match (fenced, fence(text)) {
            (Some((letter, long)), Some((closing, as_long))) => {
                if letter == closing && as_long >= long && text[as_long..].trim().is_empty() {
                    fenced = None;
                }
                false
            }
            (None, Some(opens)) => {
                fenced = Some(opens);
                false
            }
            (Some(_), None) => false,
            (None, None) => true,
        }
    };
    (stage, lines.into_iter().filter(open).collect())
}

/// What the document named `name`, which says `text`, leaves open: its
/// stage, and each item it leaves unticked, a line opening `- [ ]`
/// outside any fenced block: that line alone, cut to [`LINE_MOST`]
/// letters, with the heading it stands under, cut alike, and the line
/// it stands on. An item whose line holds something shaped like a
/// token is dropped whole and counted, and a heading that does is left
/// unsaid.
pub(super) fn opens(name: &str, text: &str) -> Opened {
    let (stage, lines) = unfenced(text);
    let mut opened = Opened {
        name: name.to_owned(),
        stage,
        ..Opened::default()
    };
    let mut over: Option<String> = None;
    for (at, line) in lines {
        if let Some((_, said)) = heading(line) {
            over = plain(said)
                .filter(|said| !said.is_empty())
                .map(|said| cut(&said, LINE_MOST).0);
            continue;
        }
        if !line.trim_start().starts_with("- [ ]") {
            continue;
        }
        let Some(line) = plain(line) else {
            opened.dropped += 1;
            continue;
        };
        let (text, cut_short) = cut(&line, LINE_MOST);
        opened.items.push(OpenItem {
            line: at,
            heading: over.clone(),
            text,
            cut: cut_short,
        });
    }
    opened
}

/// The Summary of the README that says `text`: the first paragraph
/// under its first heading of the second depth that says Summary,
/// whatever sign stands before the word, on one line and cut to
/// [`SUMMARY_MOST`] letters. None where it has none, where it says
/// nothing before the next heading, and where the paragraph holds
/// something shaped like a token.
pub(super) fn summary(text: &str) -> Option<String> {
    let (_, lines) = unfenced(text);
    let names_it = |said: &str| {
        let word: String = said.chars().filter(|each| each.is_alphanumeric()).collect();
        word.eq_ignore_ascii_case("summary")
    };
    let titles = |line: &str| heading(line).is_some_and(|(deep, said)| deep == 2 && names_it(said));
    let paragraph = (lines.iter().map(|(_, line)| *line))
        .skip_while(|line| !titles(line))
        .skip(1)
        .skip_while(|line| line.trim().is_empty())
        .take_while(|line| !line.trim().is_empty() && heading(line).is_none())
        .collect::<Vec<_>>()
        .join(" ");
    let paragraph = plain(&paragraph).filter(|said| !said.is_empty())?;
    Some(cut(&paragraph, SUMMARY_MOST).0)
}

/// The open view of the quest whose `folder` and `readme` were opened
/// ([`super::opened`]) and whose hypha the index held as `record`: what each
/// document the record names leaves open ([`opens`]), but its
/// journey, and its README's Summary ([`summary`]). Every
/// document read is one the record names, read as one asked for by
/// name is ([`text_of`]): one that is too long or holds something
/// shaped like a token says nothing and why, and one that went since
/// the record was read, or isn't text, isn't named. A quest that keeps
/// its documents home has none of them opened, and the record that
/// rides with its view says which quest it is and no more
/// ([`Open::keeps_home`]). Past [`OPEN_MOST`]
/// bytes of items no more are said, the document they stood in counts
/// them, no document after it is read, and the view says there is
/// more. It says so too where the record names fewer documents than
/// the quest holds, and where one it names couldn't be read, which
/// fails no view: the rest is said. The sessions that hold the quest
/// are the node's to say ([`crate::node::Shared::hypha`]).
pub(super) fn view(
    folder: &fs::File,
    readme: fs::File,
    mut record: Value,
) -> Result<Sent, Missing> {
    let mut view = Open::default();
    if marked_home(readme)? {
        view.home = true;
        // A record of a quest kept home goes only to an end the quest
        // was given, and a view goes to any: what its README says of
        // it stays home with its documents, its title first, since
        // the title of such a quest may itself be the matter.
        view.keeps_home(&mut record);
        return Ok(Sent::Open(record, Box::new(view)));
    }
    let names: Vec<String> = (record["documents"].as_array().into_iter().flatten())
        .filter_map(|document| document["name"].as_str())
        .filter(|name| *name != "JOURNEY.md")
        .map(str::to_owned)
        .collect();
    let mut left = OPEN_MOST;
    let mut unsaid = record["more"].as_u64().is_some_and(|more| more > 0);
    for name in names {
        if view.more {
            break;
        }
        let kept = |kept| Opened {
            name: name.clone(),
            kept: Some(kept),
            ..Opened::default()
        };
        let mut opened = match text_of(folder, &name) {
            Ok(Text::Said(text)) => {
                if name == "README.md" {
                    view.summary = summary(&text);
                }
                opens(&name, &text)
            }
            Ok(Text::Long) => kept(Kept::Long),
            Ok(Text::Token(_)) => kept(Kept::Token),
            // One gone since the look, one that isn't text and one
            // the store wouldn't give fail no view, which says only
            // that more stands open than it says.
            Err(_) => {
                unsaid = true;
                continue;
            }
        };
        let mut said = 0;
        for item in &opened.items {
            let costs = item.text.len() + item.heading.as_ref().map_or(0, String::len);
            let Some(rest) = left.checked_sub(costs + ITEM_COSTS) else {
                view.more = true;
                break;
            };
            (left, said) = (rest, said + 1);
        }
        let unsaid = opened.items.split_off(said);
        opened.dropped += u64::try_from(unsaid.len()).unwrap_or(u64::MAX);
        view.documents.push(opened);
    }
    view.more |= unsaid;
    Ok(Sent::Open(record, Box::new(view)))
}
