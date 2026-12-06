//! Which landings gave Joel something to see, and how many in a row gave
//! him nothing, by who landed them in each repository. On 6 December he
//! asked for a mix of plumbing and things he can see and work with, so no
//! session lands a third change in a row that shows him nothing. The hour
//! counts the longest such run, and `cadence landed` lists each for him.
//!
//! A landing is read from a line on the mesh, `WHO landed REPO#N, …`: the
//! one the mesh says for a session as it merges, or one a session says
//! itself of a merge the mesh said nothing of, as a train's or a queue's.
//! What it gave him follows the words `For the person:`. A line without
//! them, or whose words there are `none` or open `nothing he can see`,
//! gave him nothing. A machine passing on a line said on another opens
//! it with where it was said, in brackets, which is no part of the line
//! (`own_words`): of 118 landing lines on 6 December, 114 opened so, and
//! a reader taking a line's first word as who landed read them as landed
//! by nobody. Here who landed is the word before `landed`, wherever in
//! the line it comes.
//!
//! The mesh's line names who merged. A line a session says itself names
//! whose change it was, as one merging for others says it, so it is taken
//! over the mesh's where a change has both.

use std::collections::BTreeMap;

use super::{Class, Measure, count};
use crate::hour::owing::address;
use crate::mesh::Mesh;

/// The measure's key.
pub const KEY: &str = "landings-nothing-to-see";

/// The most landings in a row that may give him nothing, by his rule.
pub const IN_A_ROW: usize = 2;

/// How far back landings are read, in seconds: a day, since the mesh
/// holds tens of thousands of messages for each and every one is opened.
pub const SINCE: i64 = 86_400;

/// How many changes a run names before counting the rest.
const CHANGES_NAMED: usize = 3;

/// How a line passed on from another machine opens.
const SAID_ON: &str = "[said on ";

/// The words a landing's line says what it gave him after.
const FOR_HIM: &str = "For the person:";

/// How the mesh signs the line it says for a session.
const BY_THE_MESH: &str = "Said by the mesh";

/// One change landed: when its first line was sent, as that message's
/// time says it, who landed it, and what it gave him to see, if anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub at: String,
    pub by: String,
    pub change: String,
    pub gave: Option<String>,
}

/// A note's own words, without where another machine says it was said.
#[must_use]
pub fn own_words(note: &str) -> &str {
    note.strip_prefix(SAID_ON)
        .and_then(|rest| rest.split_once("] "))
        .map_or(note, |(_, said)| said)
}

/// Whether `change` is a change as a landing line names it, a repository
/// and a number such as `core.nix#5540`, and nothing a sender could slip
/// onto the card besides.
pub(super) fn a_change(change: &str) -> bool {
    change.split_once('#').is_some_and(|(repo, number)| {
        !repo.is_empty()
            && repo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// One landing as a line says it.
struct Said<'a> {
    by: &'a str,
    change: &'a str,
    gave: Option<String>,
    /// Whether the mesh said the line, for a session as it merged.
    mesh: bool,
}

/// Each landing `note` says: wherever an address is followed by `landed`
/// and a change, through to the next, so a train's line says each of its
/// riders.
fn said(text: &str) -> Vec<Said<'_>> {
    let opens: Vec<(usize, &str, &str)> = text
        .match_indices(" landed ")
        .filter_map(|(at, word)| {
            let by = text[..at].rsplit(char::is_whitespace).next()?;
            let change = text[at + word.len()..]
                .split_whitespace()
                .next()?
                .trim_end_matches([',', '.']);
            (address(by) && a_change(change)).then_some((at, by, change))
        })
        .collect();
    opens
        .iter()
        .enumerate()
        .map(|(nth, &(at, by, change))| {
            let end = opens.get(nth + 1).map_or(text.len(), |next| next.0);
            let line = &text[at..end];
            Said {
                by,
                change,
                gave: gave(line),
                mesh: line.contains(BY_THE_MESH),
            }
        })
        .collect()
}

/// What a landing's `line` says it gave him: the words after
/// `For the person:`, those inside quotes where they're quoted, else up
/// to the line's link or the mesh's signature. None where the line has
/// no such words, or they say none.
fn gave(line: &str) -> Option<String> {
    let after = line.split_once(FOR_HIM)?.1.trim_start();
    let told = after.strip_prefix('"').map_or_else(
        || {
            let end = [" https://", " http://", BY_THE_MESH]
                .iter()
                .filter_map(|stop| after.find(stop))
                .min()
                .unwrap_or(after.len());
            &after[..end]
        },
        |quoted| quoted.split_once('"').map_or(quoted, |(inside, _)| inside),
    );
    let words = told.trim().trim_end_matches('.').trim_end();
    let plain = words.to_lowercase();
    let nothing = words.is_empty() || plain == "none" || plain.starts_with("nothing he can see");
    (!nothing).then(|| words.to_owned())
}

/// What the lines of one change say between them.
#[derive(Default)]
struct Lines {
    at: String,
    mesh: Option<String>,
    own: Option<String>,
    gave: Option<String>,
}

/// The changes landed, each once, oldest first, from the mesh's messages
/// given as each one's time and text: a change is landed when its first
/// line was sent, by whom a session's own line says, else the mesh's,
/// and gave him what the first line to say anything says.
#[must_use]
pub fn landings<'a>(notes: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<Landing> {
    let mut read: BTreeMap<String, Lines> = BTreeMap::new();
    for (at, text) in notes {
        for one in said(text) {
            let kept = read.entry(one.change.to_owned()).or_default();
            if kept.at.is_empty() || at < kept.at.as_str() {
                at.clone_into(&mut kept.at);
            }
            let by = if one.mesh {
                &mut kept.mesh
            } else {
                &mut kept.own
            };
            by.get_or_insert_with(|| one.by.to_owned());
            if kept.gave.is_none() {
                kept.gave = one.gave;
            }
        }
    }
    let mut landings: Vec<Landing> = read
        .into_iter()
        .filter_map(|(change, lines)| {
            Some(Landing {
                at: lines.at,
                by: lines.own.or(lines.mesh)?,
                change,
                gave: lines.gave,
            })
        })
        .collect();
    landings.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.change.cmp(&b.change)));
    landings
}

/// The changes landed in the `SINCE` before `now`, in seconds, from the
/// mesh's messages of then, each let go as it's read unless it speaks of
/// a landing.
#[must_use]
pub fn read(mesh: &Mesh, now: i64) -> Vec<Landing> {
    let notes = mesh.sent_since_kept((now - SINCE) * 1000, |m| m.text.contains(" landed "));
    landings(notes.iter().map(|m| (m.at.as_str(), m.text.as_str())))
}

/// A change's repository, the part of its name before the number.
#[must_use]
pub fn repository(change: &str) -> &str {
    change.split_once('#').map_or(change, |(repo, _)| repo)
}

/// What one session landed in one repository since the last that gave
/// him something to see, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub by: String,
    pub repository: String,
    pub changes: Vec<String>,
}

impl Run {
    /// Its first few changes by number, newest first, the rest counted.
    #[must_use]
    pub fn named(&self) -> String {
        let numbered = |change: &String| {
            let number = change.rsplit('#').next().unwrap_or(change);
            format!("#{number}")
        };
        let named: Vec<String> = self
            .changes
            .iter()
            .take(CHANGES_NAMED)
            .map(numbered)
            .collect();
        match self.changes.len().saturating_sub(CHANGES_NAMED) {
            0 => named.join(", "),
            rest => format!("{} and {rest} more", named.join(", ")),
        }
    }

    /// The run as the card names it: its length, whose it is, and its
    /// changes.
    fn line(&self) -> String {
        format!(
            "{} in a row by {} in {}: {}",
            self.changes.len(),
            self.by,
            self.repository,
            self.named()
        )
    }
}

/// Each session's run in each repository, the longest first, from
/// `landings` in the order they landed. One whose newest landing gave
/// him something has a run of none.
#[must_use]
pub fn runs(landings: &[Landing]) -> Vec<Run> {
    let mut streams: BTreeMap<(&str, &str), Vec<&Landing>> = BTreeMap::new();
    for landing in landings {
        streams
            .entry((repository(&landing.change), landing.by.as_str()))
            .or_default()
            .push(landing);
    }
    let mut runs: Vec<Run> = streams
        .into_iter()
        .map(|((repository, by), landed)| Run {
            by: by.to_owned(),
            repository: repository.to_owned(),
            changes: landed
                .iter()
                .rev()
                .take_while(|landing| landing.gave.is_none())
                .map(|landing| landing.change.clone())
                .collect(),
        })
        .collect();
    // Sorting is stable, so runs of one length stay by repository and session.
    runs.sort_by_key(|run| std::cmp::Reverse(run.changes.len()));
    runs
}

/// The longest run of landings that gave him nothing, held to his rule,
/// with each run past it named.
#[must_use]
pub fn in_a_row(landings: &[Landing], owner: &str) -> Measure {
    let runs = runs(landings);
    let longest = runs.first().map_or(0, |run| run.changes.len());
    Measure {
        key: KEY.to_owned(),
        class: Class::Ship,
        says: "landings in a row that gave Joel nothing to see, the most by one session in one \
               repository in the last day"
            .to_owned(),
        now: count(longest),
        target: Some(count(IN_A_ROW)),
        owner: owner.to_owned(),
        behind: runs
            .iter()
            .filter(|run| run.changes.len() > IN_A_ROW)
            .map(Run::line)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line as the mesh says it for `by`, passed on from a room where
    /// `room` says so, with what it gave him where `gave` says so.
    fn mesh(by: &str, change: &str, gave: Option<&str>, room: bool) -> String {
        let opens = if room {
            "[said on a-room-1796419672, a worker machine] "
        } else {
            ""
        };
        let for_him = gave.map_or_else(String::new, |words| format!(" For the person: {words}."));
        format!(
            "{opens}{by} landed {change}, Its Title.{for_him} https://example.test/pull/1 Said \
             by the mesh; feedback to {by}."
        )
    }

    fn landing(at: &str, by: &str, change: &str, gave: Option<&str>) -> Landing {
        Landing {
            at: at.to_owned(),
            by: by.to_owned(),
            change: change.to_owned(),
            gave: gave.map(str::to_owned),
        }
    }

    #[test]
    fn a_line_passed_on_from_another_machine_is_read_as_the_line_it_is() {
        let here = mesh("ABC123", "core.nix#1", None, false);
        let room = mesh(
            "DEF456",
            "core.nix#2",
            Some("The launcher opens sooner"),
            true,
        );
        assert_eq!(
            landings([
                ("2026-12-06T10:00:00.000Z", here.as_str()),
                ("2026-12-06T11:00:00.000Z", room.as_str())
            ]),
            [
                landing("2026-12-06T10:00:00.000Z", "ABC123", "core.nix#1", None),
                landing(
                    "2026-12-06T11:00:00.000Z",
                    "DEF456",
                    "core.nix#2",
                    Some("The launcher opens sooner")
                ),
            ],
            "a line a room's machine passed on wasn't read, or one said here wasn't"
        );
        assert_eq!(
            own_words(&room),
            mesh(
                "DEF456",
                "core.nix#2",
                Some("The launcher opens sooner"),
                false
            ),
            "a passed-on line's own words weren't the line as it was said"
        );
        assert_eq!(
            own_words("[said by nobody] ABC123 landed core.nix#1"),
            "[said by nobody] ABC123 landed core.nix#1",
            "brackets that don't say where a line was said were taken off it"
        );
    }

    #[test]
    fn a_line_gave_him_nothing_without_the_words_or_where_they_say_none() {
        let of = |words: &str| gave(&format!("ABC123 landed core.nix#1, A Title. {words}"));
        assert_eq!(
            [
                of("https://example.test/pull/1 Said by the mesh; feedback to ABC123."),
                of("For the person: none. Said by the mesh; feedback to ABC123."),
                of("For the person: \"nothing he can see\"."),
                of("For the person: Nothing he can see until the next switch. https://e.test"),
                of("For the person:"),
            ],
            [None, None, None, None, None],
            "a line with no words for him, or words saying none, gave him something"
        );
        assert_eq!(
            [
                of("For the person: \"Space n opens the next cell.\" As main 1a2b at 05:16Z."),
                of("For the person: A drawer names only acts it can do. https://e.test/1"),
                of("For the person: The strip shows your time…. Said by the mesh; feedback to X."),
            ],
            [
                Some("Space n opens the next cell".to_owned()),
                Some("A drawer names only acts it can do".to_owned()),
                Some("The strip shows your time…".to_owned()),
            ],
            "what a line gave him wasn't read to its quote's end, its link or its signature"
        );
    }

    #[test]
    fn a_change_is_landed_once_by_whom_a_sessions_own_line_says_and_a_train_says_each_rider() {
        let merged = mesh("GATE01", "core.nix#7", None, true);
        let own = "GATE01 to WRITER: WRITER1 landed core.nix#7, merged at 10:02Z. For the \
                   person: \"A row counts landings he can't see\".";
        let train = "TRAIN1: the ninth train landed at 12:00Z. RIDER01 landed mycelium#3, as \
                     d4c9e144. RIDER02 landed mycelium#4. For the person: \"A room starts in \
                     half the time\". RIDER03 landed mycelium#5. For the person: \"nothing he \
                     can see\".";
        let later = "GATE01: WRITER1 landed core.nix#7 an hour ago.";
        let quoted = "PASSER passes on, word for word: \"OTHER01 landed core.nix#9, A Title.\" \
                      and X landed REPO#N is its shape; ABC123 landed harness #2900 too.";
        let notes = [
            ("2026-12-06T10:02:30.000Z", merged.as_str()),
            ("2026-12-06T10:03:00.000Z", own),
            ("2026-12-06T12:00:10.000Z", train),
            ("2026-12-06T12:30:00.000Z", quoted),
            ("2026-12-06T12:45:00.000Z", later),
        ];
        assert_eq!(
            landings(notes),
            [
                landing(
                    "2026-12-06T10:02:30.000Z",
                    "WRITER1",
                    "core.nix#7",
                    Some("A row counts landings he can't see")
                ),
                landing("2026-12-06T12:00:10.000Z", "RIDER01", "mycelium#3", None),
                landing(
                    "2026-12-06T12:00:10.000Z",
                    "RIDER02",
                    "mycelium#4",
                    Some("A room starts in half the time")
                ),
                landing("2026-12-06T12:00:10.000Z", "RIDER03", "mycelium#5", None),
            ],
            "a change wasn't landed once, when its first line was sent, by whom a session's \
             own line says, with what the first line to say anything gave him; a train's \
             riders weren't each read by their own words; or words that only quote or \
             sketch a landing were read as one"
        );
    }

    #[test]
    fn a_run_counts_back_from_the_newest_to_the_last_that_gave_him_something() {
        let at = |minute: u32| format!("2026-12-06T10:{minute:02}:00.000Z");
        let landed = [
            landing(&at(1), "GATE01", "core.nix#1", None),
            landing(&at(2), "GATE01", "core.nix#2", Some("A page")),
            landing(&at(3), "GATE01", "core.nix#3", None),
            landing(&at(4), "OTHER1", "core.nix#4", None),
            landing(&at(5), "GATE01", "core.nix#5", None),
            landing(&at(6), "GATE01", "harness#6", Some("A key")),
            landing(&at(7), "GATE01", "core.nix#7", None),
            landing(&at(8), "GATE01", "core.nix#8", None),
        ];
        let run = |by: &str, repository: &str, changes: &[&str]| Run {
            by: by.to_owned(),
            repository: repository.to_owned(),
            changes: changes.iter().map(|&change| change.to_owned()).collect(),
        };
        assert_eq!(
            runs(&landed),
            [
                run(
                    "GATE01",
                    "core.nix",
                    &["core.nix#8", "core.nix#7", "core.nix#5", "core.nix#3"]
                ),
                run("OTHER1", "core.nix", &["core.nix#4"]),
                run("GATE01", "harness", &[]),
            ],
            "a run wasn't one session's in one repository, newest first, back to the last \
             that gave him something, or the longest didn't come first"
        );
        let m = in_a_row(&landed, "OWNER");
        assert_eq!(
            (
                m.key.as_str(),
                m.class,
                m.now,
                m.target,
                m.owner.as_str(),
                m.behind
            ),
            (
                KEY,
                Class::Ship,
                4.0,
                Some(2.0),
                "OWNER",
                vec!["4 in a row by GATE01 in core.nix: #8, #7, #5 and 1 more".to_owned()],
            ),
            "the longest run wasn't the figure, held to two, with each run past it named"
        );
        let within = in_a_row(&landed[..5], "OWNER");
        assert_eq!(
            (within.now, within.past().is_some(), within.behind),
            (2.0, false, Vec::new()),
            "a run of two, which his rule lets by, was past its target, or named"
        );
    }
}
