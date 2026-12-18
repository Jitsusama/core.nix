//! The yes, written where GitHub shows it.
//!
//! A yes was kept on the asking machine alone (`answers.jsonl`), so
//! nothing GitHub holds told a head `ready` said yes to from one
//! merged with no ask: the pair that reddened main on 7 December
//! landed by a merge no `ready` was asked for (`stands.rs`). So the
//! yes is also written on the head as a commit status, named
//! [`CONTEXT`], with the main read when it was said. A rule on main
//! can then ask for that status before GitHub merges a head.
//!
//! A write that fails takes no yes away: it is said, with why, and
//! the head merges as before wherever no rule asks for the status.
//! Two askers write none: one whose origin isn't the repository
//! merge-net watches, and one who watches a repository that isn't at
//! GitHub, are never sent. One inside the harness's fence writes
//! through its GitHub door, which carries this one status and no
//! other (`modules/pi/github-door/src/judge.rs`), so the words
//! sent here are the ones that door must let by.
//!
//! A later ask that refuses the same head writes a no over the yes
//! GitHub holds on it ([`refused`]), so a rule isn't met by a head
//! `ready` has since refused. The ask reads what GitHub holds before
//! it weighs the head ([`yes_stands`]) and says a yes it finds, so
//! that line comes before the answer and never after the refusal,
//! whose last line is the one a caller keeps. It writes only over a
//! yes, so a head never said yes to gains no mark for being refused,
//! and only where the ask judged the head: one that learnt nothing
//! of it (`stands.rs`, `unjudged`) leaves the yes.
//!
//! A later ask of the same head reads back the main its yes names
//! too, and lets that yes stand with nothing weighed again where
//! main has since moved no path of the head's but pages
//! (`pull/still.rs`). It takes the status at its word, which the third
//! point below says any login that may push can write.
//!
//! What the status doesn't say:
//!
//! - That the yes still holds. A main that moved after it leaves it
//!   written, as does a refusal whose no couldn't be written, one
//!   said where no status is sent from, and one that came of a yes
//!   said after this ask read the status.
//! - That a no was a judgement of the head as it would merge. A
//!   draft that is held, or a step of the head's own not yet done,
//!   is refused and written as a no too. Asking again once it passes
//!   writes the yes back.
//! - That `ready` wrote it. GitHub takes it from any login that may
//!   push, so whoever can ask `ready` can write it with no ask. The
//!   net writes it on each head it lands itself (`watch/vouched.rs`).
//! - What was weighed. A yes that built nothing at the merge, as a
//!   Mac's does, is written in the same words.
//! - Anything past the hundred newest statuses of the commit: a yes
//!   under that many others is read as none.
//!
//! Long because its cases sit beside it: they hold the very words
//! GitHub and the harness's door are sent, through functions kept to
//! this file, and its folder holds as many entries as one may, so a
//! file of their own has nowhere to go.

use crate::pulls;
use crate::state::short;
use crate::watch::vouched;

/// The name the status is written under.
pub const CONTEXT: &str = "merge-net/ready";

/// How long GitHub is given for each call, in seconds. A yes is said
/// and kept before its write, and its asker's merge waits on the
/// ask's end, which `stands.rs` keeps short. Each ask that weighs a
/// head also reads the head's statuses first, and one that refuses a
/// head holding a yes writes once more, so an ask may wait this long
/// twice on a GitHub that doesn't answer.
const WITHIN: u32 = 20;

/// What a status says before the main its answer was said at, which
/// a later ask reads back ([`mained`], `pull/still.rs`).
const AT: &str = ", with main at ";

/// What `gh` is asked, to write `answer`, a yes or a no, on the
/// commit `full` of the repository `slug`: `read` is where main
/// stood when it was said, where the ask read one. A yes that stands
/// on a pass another head earned says so after it, in what room
/// GitHub's description leaves (`writers/lent.rs`).
fn mark(slug: &str, full: &str, answer: bool, read: Option<&str>) -> Vec<String> {
    let main = read.map_or_else(String::new, |main| format!("{AT}{}", short(main)));
    let (state, said) = if answer {
        ("success", "ready said yes to")
    } else {
        ("failure", "ready has since said no to")
    };
    let described = format!("{said} {}{main}", short(full));
    let lent = if answer {
        let room = super::writers::lent::DESCRIBED.saturating_sub(described.chars().count());
        super::writers::lent::stamped(room)
    } else {
        String::new()
    };
    [
        "api",
        "--method",
        "POST",
        &format!("repos/{slug}/statuses/{full}"),
        "-f",
        &format!("state={state}"),
        "-f",
        &format!("context={CONTEXT}"),
        "-f",
        &format!("description={described}{lent}"),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// [`mark`], of a yes.
fn stamp(slug: &str, full: &str, read: Option<&str>) -> Vec<String> {
    mark(slug, full, true, read)
}

/// What `gh` is asked, to read the statuses GitHub holds on the
/// commit `full` of the repository `slug`: the hundred newest, which
/// GitHub lists newest first ([`stands`] reads its answer).
fn standing(slug: &str, full: &str) -> Vec<String> {
    [
        "api",
        &format!("repos/{slug}/commits/{full}/statuses?per_page=100"),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// What GitHub was read to hold under [`CONTEXT`] on a head.
#[derive(Clone, Debug, PartialEq)]
pub enum Stood {
    /// Never read: no status is sent from this checkout, which
    /// wrote no yes and writes no no.
    Unsent,
    /// A yes, as the newest status under that name, with the main
    /// its words say it was said at, where they name one.
    Yes(Option<String>),
    /// The net's own yes, as the newest status under that name, on
    /// a head it landed (`watch/vouched.rs`): no `ready` weighed
    /// that head, and its words name no main as `ready`'s do.
    Own,
    /// No yes: another answer, or none.
    Nothing,
    /// It couldn't be read, as this says why.
    Unread(String),
}

impl Stood {
    /// Whether GitHub was read to hold a yes, `ready`'s or the
    /// net's own: a rule on main takes either, so a refusal writes
    /// its no over either.
    pub fn yes(&self) -> bool {
        matches!(self, Self::Yes(_) | Self::Own)
    }
}

/// The main the newest status under [`CONTEXT`] in `listed` says its
/// yes was said at, as [`mark`] writes one: twelve to forty letters
/// of a commit's name, with no letter or figure joined after them.
/// None where that status is no yes or its words name no main so.
fn mained(listed: &str) -> Option<String> {
    let statuses: serde_json::Value = serde_json::from_str(listed).ok()?;
    let mut named = statuses.as_array()?.iter();
    let newest = named.find(|status| status["context"] == CONTEXT)?;
    let (_, after) = newest["description"].as_str()?.split_once(AT)?;
    let hex = |letter: &char| letter.is_ascii_digit() || ('a'..='f').contains(letter);
    let main: String = after.chars().take_while(hex).collect();
    let joined = after[main.len()..].starts_with(|next: char| next.is_ascii_alphanumeric());
    let yes = newest["state"] == "success" && !joined && (12..=40).contains(&main.len());
    yes.then_some(main)
}

/// Whether the newest status under [`CONTEXT`] in `listed`, GitHub's
/// answer to [`standing`], is a yes. None under that name is no yes,
/// and so is a list of none, which GitHub gives for a commit it
/// doesn't hold.
fn stands(listed: &str) -> Result<bool, String> {
    let statuses: serde_json::Value = serde_json::from_str(listed).map_err(|error| {
        format!("GitHub's list of the commit's statuses couldn't be read: {error}")
    })?;
    let statuses = statuses
        .as_array()
        .ok_or("GitHub's answer was no list of the commit's statuses")?;
    Ok(statuses
        .iter()
        .find(|status| status["context"] == CONTEXT)
        .is_some_and(|status| status["state"] == "success"))
}

/// What is said before a head is weighed of what GitHub was read to
/// hold on it, as `stood` says that went: nothing where it holds no
/// yes or none was read.
pub fn forewarned(head: &str, stood: &Stood) -> Option<String> {
    let head = short(head);
    match stood {
        Stood::Unsent | Stood::Nothing => None,
        Stood::Yes(_) | Stood::Own => {
            let whose = match stood {
                Stood::Own => {
                    "the net's own yes, written on a head it landed that no ready weighed,"
                }
                _ => "ready's yes",
            };
            Some(format!(
                "GitHub holds {whose} on {head}, as the commit status {CONTEXT}: where \
                 this ask refuses the head a no is written over it, and an ask that \
                 learns nothing of the head leaves it"
            ))
        }
        Stood::Unread(why) => Some(format!(
            "whether GitHub holds a yes on {head}, ready's or the net's own, as the commit \
             status {CONTEXT}, couldn't be read: {why}; one that stands there is left \
             standing whatever this ask answers"
        )),
    }
}

/// What is said of the yes on `head` once GitHub was asked to hold
/// it, as `wrote` says that went.
fn said(head: &str, wrote: Result<(), String>) -> String {
    let head = short(head);
    match wrote {
        Ok(()) => format!("the yes is written on {head} as the commit status {CONTEXT}"),
        Err(why) => format!(
            "the yes couldn't be written on {head} as the commit status {CONTEXT}: {why}; \
             the yes stands without it, and a rule on main that asks for that status \
             would hold the merge"
        ),
    }
}

/// Why no status is written from a checkout whose origin is `slug`
/// by a merge-net that watches `watched`, or nothing where one is: a
/// status is GitHub's, and the yes is of the watched repository.
pub(super) fn elsewhere(slug: &str, watched: &str) -> Option<String> {
    if !watched.contains("github.com") {
        return Some(format!(
            "the repository merge-net watches ({watched}) isn't at GitHub, which alone \
             holds a commit status"
        ));
    }
    (!slug.eq_ignore_ascii_case(&pulls::slug_of(watched)))
        .then(|| format!("origin here is {slug}, not the repository merge-net watches ({watched})"))
}

/// [`written`], from a checkout whose origin is `origin` by a
/// merge-net that watches `watched`, GitHub asked by `gh`.
fn written_by(
    origin: Result<String, String>,
    watched: &str,
    (head, read): (&str, Option<&str>),
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> String {
    let wrote = origin.and_then(|slug| {
        if let Some(why) = elsewhere(&slug, watched) {
            return Err(why);
        }
        let asked = stamp(&slug, head, read);
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        gh(&asked).map(drop)
    });
    said(head, wrote)
}

/// [`yes_stands`], from a checkout whose origin is `origin` by a
/// merge-net that watches `watched`, GitHub asked by `gh`.
fn stands_by(
    origin: Result<String, String>,
    watched: &str,
    head: &str,
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Stood {
    let Ok(slug) = origin else {
        return Stood::Unsent;
    };
    if elsewhere(&slug, watched).is_some() {
        return Stood::Unsent;
    }
    let asked = standing(&slug, head);
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let read = |listed: String| Ok((stands(&listed)?, mained(&listed), vouched::own(&listed)));
    match gh(&asked).and_then(read) {
        Ok((true, None, true)) => Stood::Own,
        Ok((true, main, _)) => Stood::Yes(main),
        Ok((false, ..)) => Stood::Nothing,
        Err(why) => Stood::Unread(why),
    }
}

/// What GitHub holds under [`CONTEXT`] on the commit `head`, by its
/// whole name, read now.
pub fn yes_stands(head: &str) -> Stood {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    stands_by(pulls::origin(), &watched, head, &|asked| {
        pulls::gh_within(WITHIN, asked)
    })
}

/// [`refused`], from a checkout whose origin is `origin` by a
/// merge-net that watches `watched`, GitHub asked by `gh`.
fn refused_by(
    origin: Result<String, String>,
    watched: &str,
    (head, read): (&str, Option<&str>),
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<(), String> {
    let slug = origin?;
    if let Some(why) = elsewhere(&slug, watched) {
        return Err(why);
    }
    let asked = mark(&slug, head, false, read);
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    gh(&asked).map(drop)
}

/// Write a no on the commit `head`, by its whole name, at GitHub,
/// which an ask that read the main `read` has now refused, over the
/// yes [`yes_stands`] found there.
pub fn refused(head: &str, read: Option<&str>) -> Result<(), String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    refused_by(pulls::origin(), &watched, (head, read), &|asked| {
        pulls::gh_within(WITHIN, asked)
    })
}

/// Write the yes on the commit `head`, by its whole name, at GitHub,
/// with the main `read` when it was said where the ask read one, and
/// say how that went.
pub fn written(head: &str, read: Option<&str>) -> String {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    written_by(pulls::origin(), &watched, (head, read), &|asked| {
        pulls::gh_within(WITHIN, asked)
    })
}

/// What is said after a no said of the head at `head`, where the yes
/// GitHub held on it, as `yes` says it did, was left standing all
/// the same as far as the ask knows, and why; a write that gave no
/// answer in time is one GitHub may have taken. Nothing is said
/// where none stood, where origin's main, read by `now`, `holds` the
/// head, whose yes was true, or where `write` wrote the no over it,
/// which the ask said it would before it weighed.
pub fn left_standing(
    head: &str,
    yes: bool,
    now: &dyn Fn() -> Result<String, String>,
    holds: &dyn Fn(&str) -> bool,
    write: &dyn Fn() -> Result<(), String>,
) -> Option<String> {
    if !yes {
        return None;
    }
    let left = |why: &str| {
        format!(
            "the yes GitHub held on {} is left there as far as this ask knows, though \
             it refused the head, since {why}; where it stands, a rule on main that asks \
             for that status would let the merge by",
            short(head)
        )
    };
    match now() {
        Err(why) => Some(left(&format!(
            "origin's main couldn't be read again to tell whether it holds the head: {why}"
        ))),
        Ok(main) if holds(&main) => None,
        Ok(_) => write()
            .err()
            .map(|why| left(&format!("the no couldn't be written: {why}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const MAIN: &str = "fedcba9876543210fedcba9876543210fedcba98";
    const WATCHED: &str = "https://github.com/owner/name";

    /// The harness's GitHub door carries a status of these three
    /// fields and refuses any other, a fourth among them
    /// (`modules/pi/github-door/src/judge/tests.rs` holds the same
    /// words): a field added here is let by there in the same change.
    #[test]
    fn a_yes_is_written_on_the_whole_commit_under_one_name_with_its_main() {
        assert_eq!(
            stamp("owner/name", HEAD, Some(MAIN)),
            [
                "api",
                "--method",
                "POST",
                "repos/owner/name/statuses/0123456789abcdef0123456789abcdef01234567",
                "-f",
                "state=success",
                "-f",
                "context=merge-net/ready",
                "-f",
                "description=ready said yes to 0123456789ab, with main at fedcba987654",
            ],
            "the yes wasn't asked to be written on the commit's whole name, as a pass, \
             under the one name a rule can ask for, or it didn't say its main"
        );
        assert_eq!(
            stamp("owner/name", HEAD, None).last().map(String::as_str),
            Some("description=ready said yes to 0123456789ab"),
            "a yes said with no main read named one all the same, or lost its head"
        );
    }

    #[test]
    fn a_yes_github_wouldnt_hold_is_said_with_why_and_stands() {
        assert_eq!(
            said(HEAD, Ok(())),
            "the yes is written on 0123456789ab as the commit status merge-net/ready",
            "a yes GitHub holds wasn't said as written, by its head and the status's name"
        );
        let refused = said(HEAD, Err("gh api: HTTP 403".to_owned()));
        assert!(
            refused.starts_with("the yes couldn't be written on 0123456789ab")
                && refused.contains(": gh api: HTTP 403; the yes stands without it")
                && refused.ends_with("would hold the merge"),
            "a refused write didn't say its head, why, that the yes stands and what a \
             rule would make of it: {refused}"
        );
    }

    /// What `written_by` says of [`HEAD`] with [`MAIN`] read, from a
    /// checkout whose origin is `origin` by a merge-net watching
    /// `watched`, and each call `gh` was asked, which answers `gh`.
    fn asked_of(
        origin: Result<&str, &str>,
        watched: &str,
        gh: Result<&str, &str>,
    ) -> (String, Vec<Vec<String>>) {
        let asked = RefCell::new(Vec::new());
        let said = written_by(
            origin.map(str::to_owned).map_err(str::to_owned),
            watched,
            (HEAD, Some(MAIN)),
            &|call| {
                asked
                    .borrow_mut()
                    .push(call.iter().map(|&word| word.to_owned()).collect());
                gh.map(str::to_owned).map_err(str::to_owned)
            },
        );
        (said, asked.into_inner())
    }

    #[test]
    fn the_write_is_asked_once_of_the_watched_repository_for_the_head_and_its_main() {
        let (said, asked) = asked_of(Ok("Owner/Name"), WATCHED, Ok(""));
        assert_eq!(
            asked,
            [stamp("Owner/Name", HEAD, Some(MAIN))],
            "a yes from the watched repository's checkout didn't ask GitHub once, for \
             the head it was said of and the main read"
        );
        assert!(
            said.starts_with("the yes is written on 0123456789ab"),
            "a write GitHub took wasn't said as written: {said}"
        );
        let (said, asked) = asked_of(Ok("owner/name"), WATCHED, Err("gh api: HTTP 403"));
        assert!(
            asked.len() == 1 && said.contains(": gh api: HTTP 403; the yes stands"),
            "a write GitHub refused wasn't asked once, or was said without why: {said}"
        );
    }

    /// GitHub's answer for a commit's statuses, as it gave one on 12
    /// December, cut to the fields read and one beside them: each of
    /// `statuses` a name and a state, the newest first.
    fn listed(statuses: &[(&str, &str)]) -> String {
        let statuses: Vec<serde_json::Value> = statuses
            .iter()
            .map(|(context, state)| {
                serde_json::json!({
                    "context": context,
                    "state": state,
                    "description": "ready said yes to 0123456789ab, with main at fedcba987654",
                    "created_at": "2026-12-12T05:17:09Z",
                    "target_url": null,
                })
            })
            .collect();
        serde_json::Value::Array(statuses).to_string()
    }

    #[test]
    fn a_yes_stands_where_the_newest_status_of_readys_name_is_a_success() {
        for (statuses, yes) in [
            (&[("merge-net/ready", "success")][..], true),
            (
                &[("ci/build", "failure"), ("merge-net/ready", "success")],
                true,
            ),
            (
                &[
                    ("merge-net/ready", "failure"),
                    ("merge-net/ready", "success"),
                ],
                false,
            ),
            (
                &[
                    ("merge-net/ready", "success"),
                    ("merge-net/ready", "failure"),
                ],
                true,
            ),
            (&[("merge-net/ready", "pending")], false),
            (
                &[("ci/build", "success"), ("merge-net/ready/2", "success")],
                false,
            ),
            (&[], false),
        ] {
            assert_eq!(
                stands(&listed(statuses)),
                Ok(yes),
                "the newest status under ready's name among {statuses:?}, newest first, \
                 was read as the other answer"
            );
        }
        for answer in ["", "{\"message\": \"Not Found\"}", "[{\"context\": "] {
            assert!(
                stands(answer).is_err_and(|why| why.contains("statuses")),
                "an answer that is no list of statuses was read as one: {answer:?}"
            );
        }
        assert_eq!(
            standing("owner/name", HEAD),
            [
                "api",
                "repos/owner/name/commits/0123456789abcdef0123456789abcdef01234567/statuses?per_page=100",
            ],
            "the head's statuses weren't asked for by its whole name, a hundred at once"
        );
    }

    /// GitHub's answer for a commit whose one status under ready's
    /// name is `state`, in the words `described`.
    fn worded(state: &str, described: &str) -> String {
        let status = serde_json::json!({
            "context": CONTEXT, "state": state, "description": described,
        });
        serde_json::Value::Array(vec![status]).to_string()
    }

    #[test]
    fn a_yes_read_back_names_the_main_it_was_said_at_and_other_words_name_none() {
        const YES: &str = "ready said yes to 0123456789ab";
        let yes = |after: &str| mained(&worded("success", &format!("{YES}{after}")));
        for after in [
            ", with main at fedcba987654",
            ", with main at fedcba987654, on a pass lent by 0a1b2c3d4e5f",
        ] {
            assert_eq!(
                yes(after).as_deref(),
                Some(short(MAIN)),
                "a yes whose words end {after:?} wasn't read as said at the main they name"
            );
        }
        assert_eq!(
            yes(&format!(", with main at {MAIN}")).as_deref(),
            Some(MAIN),
            "a main named whole wasn't read whole"
        );
        for after in [
            "",
            ", with main at ",
            ", with main at fedcba9",
            ", with main at fedcba987654z",
            ", with main at FEDCBA987654",
            ", with main at fedcba9876543210fedcba9876543210fedcba980",
        ] {
            assert_eq!(
                yes(after),
                None,
                "a yes whose words end {after:?} was read as naming a main: none, one too \
                 short or too long for a commit's name, or one with more joined to it"
            );
        }
        let no = "ready has since said no to 0123456789ab, with main at fedcba987654";
        let newer_no = listed(&[
            ("merge-net/ready", "failure"),
            ("merge-net/ready", "success"),
        ]);
        assert_eq!(
            [
                mained(&worded("failure", no)),
                mained(&newer_no),
                mained("[]"),
                mained("{\"message\": \"Not Found\"}"),
            ],
            [None, None, None, None],
            "a no's main, the main of a yes a newer no stands over, or an answer that \
             lists no status of ready's was read as the main a yes was said at"
        );
    }

    /// What GitHub is asked by, in a case.
    type Gh<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

    /// What `call` answers of [`HEAD`] from a checkout whose origin is
    /// `origin`, and each call `gh` was asked, which answers `gh`.
    fn called<T>(
        call: &dyn Fn(Result<String, String>, Gh) -> T,
        origin: Result<&str, &str>,
        gh: Result<&str, &str>,
    ) -> (T, Vec<Vec<String>>) {
        let asked = RefCell::new(Vec::new());
        let answer = call(origin.map(str::to_owned).map_err(str::to_owned), &|call| {
            asked
                .borrow_mut()
                .push(call.iter().map(|&word| word.to_owned()).collect());
            gh.map(str::to_owned).map_err(str::to_owned)
        });
        (answer, asked.into_inner())
    }

    #[test]
    fn what_github_holds_is_read_once_from_the_watched_repositorys_checkout_alone() {
        let read = |watched: &'static str| {
            move |origin: Result<String, String>, gh: &dyn Fn(&[&str]) -> Result<String, String>| {
                stands_by(origin, watched, HEAD, gh)
            }
        };
        let yes = listed(&[("merge-net/ready", "success")]);
        assert_eq!(
            called(&read(WATCHED), Ok("owner/name"), Ok(&yes)),
            (
                Stood::Yes(Some(short(MAIN).to_owned())),
                vec![standing("owner/name", HEAD)]
            ),
            "a yes GitHub holds wasn't read by one call for the head's statuses, or \
             lost the main its words name"
        );
        let own = worded(
            "success",
            "the net's own: merge-net/quarantine-a, made on main fedcba987654",
        );
        let ours = worded(
            "success",
            "ready said yes to a head, the net's own: it isn't",
        );
        assert_eq!(
            [&own, &ours].map(|held| called(&read(WATCHED), Ok("owner/name"), Ok(held)).0),
            [Stood::Own, Stood::Yes(None)],
            "a yes that opens with the net's own words wasn't read as the net's, or one \
             that only holds them was"
        );
        assert!(
            Stood::Own.yes() && Stood::Yes(None).yes() && !Stood::Nothing.yes(),
            "the net's own yes, or ready's, wasn't a yes a no is written over, or no \
             yes at all was"
        );
        let (stood, asked) = called(&read(WATCHED), Ok("owner/name"), Err("gh api: HTTP 502"));
        assert_eq!(
            (stood, asked.len()),
            (Stood::Unread("gh api: HTTP 502".to_owned()), 1),
            "a read GitHub failed wasn't given with why, or was asked again"
        );
        for (origin, watched) in [
            (Ok("fork/name"), WATCHED),
            (Ok("folder/origin"), "/tmp/folder/origin"),
            (Err("no origin"), WATCHED),
        ] {
            assert_eq!(
                called(&read(watched), origin, Ok(&yes)),
                (Stood::Unsent, vec![]),
                "a checkout of origin {origin:?} with {watched} watched, which writes \
                 no status, asked GitHub for one or was told of a yes"
            );
        }
    }

    #[test]
    fn a_yes_github_holds_is_said_before_the_head_is_weighed_and_an_unread_one_too() {
        assert_eq!(
            [
                forewarned(HEAD, &Stood::Nothing),
                forewarned(HEAD, &Stood::Unsent)
            ],
            [None, None],
            "a head GitHub holds no yes on, or one no status is sent for, was spoken \
             of before it was weighed"
        );
        let yes = forewarned(HEAD, &Stood::Yes(None)).unwrap_or_default();
        assert!(
            yes.starts_with("GitHub holds ready's yes on 0123456789ab")
                && yes.contains("a no is written over it")
                && yes.ends_with("learns nothing of the head leaves it"),
            "a yes GitHub holds wasn't said by its head with what a no does to it: {yes}"
        );
        let own = forewarned(HEAD, &Stood::Own).unwrap_or_default();
        assert!(
            own.starts_with(
                "GitHub holds the net's own yes, written on a head it landed that no ready \
                 weighed, on 0123456789ab"
            ) && own.contains("a no is written over it"),
            "the net's own yes was said as ready's, or without what a no does to it: {own}"
        );
        let unread =
            forewarned(HEAD, &Stood::Unread("gh api: HTTP 502".to_owned())).unwrap_or_default();
        assert!(
            unread.starts_with("whether GitHub holds a yes on 0123456789ab, ready's or the")
                && unread.contains("couldn't be read: gh api: HTTP 502; one that stands")
                && unread.ends_with("whatever this ask answers"),
            "a status that couldn't be read wasn't said with why and that a yes there \
             is left: {unread}"
        );
    }

    #[test]
    fn a_no_is_written_once_as_a_failure_under_the_yess_name_with_its_main() {
        let write = |watched: &'static str| {
            move |origin: Result<String, String>, gh: &dyn Fn(&[&str]) -> Result<String, String>| {
                refused_by(origin, watched, (HEAD, Some(MAIN)), gh)
            }
        };
        assert_eq!(
            called(&write(WATCHED), Ok("owner/name"), Ok("")),
            (Ok(()), vec![mark("owner/name", HEAD, false, Some(MAIN))]),
            "a no wasn't written by one call, for the head refused and the main read"
        );
        assert_eq!(
            mark("owner/name", HEAD, false, Some(MAIN))[3..],
            [
                "repos/owner/name/statuses/0123456789abcdef0123456789abcdef01234567",
                "-f",
                "state=failure",
                "-f",
                "context=merge-net/ready",
                "-f",
                "description=ready has since said no to 0123456789ab, with main at fedcba987654",
            ],
            "a no wasn't asked to be written on the whole commit as a failure under \
             the name the yes has, saying its head and main"
        );
        assert_eq!(
            called(&write(WATCHED), Ok("owner/name"), Err("gh api: HTTP 403")),
            (
                Err("gh api: HTTP 403".to_owned()),
                vec![mark("owner/name", HEAD, false, Some(MAIN))]
            ),
            "a no GitHub refused wasn't given with why, or was asked again"
        );
        let (elsewhere, asked) = called(&write(WATCHED), Ok("fork/name"), Ok(""));
        assert!(
            asked.is_empty()
                && elsewhere.is_err_and(|why| why.contains("origin here is fork/name")),
            "a no was written from a checkout of another repository, or that wasn't \
             said as why none was"
        );
    }

    #[test]
    fn no_write_is_asked_from_another_repository_or_of_one_not_at_github() {
        for (origin, watched, why) in [
            (Ok("fork/name"), WATCHED, "origin here is fork/name, not"),
            (Ok("folder/origin"), "/tmp/folder/origin", "isn't at GitHub"),
            (Err("no origin"), WATCHED, ": no origin; "),
        ] {
            let (said, asked) = asked_of(origin, watched, Ok(""));
            assert!(
                asked.is_empty() && said.contains("couldn't be written") && said.contains(why),
                "a yes of origin {origin:?} with {watched} watched asked GitHub \
                 ({asked:?}) or didn't say why none was written: {said}"
            );
        }
    }

    /// What is said after a no of a head GitHub held a yes on or not,
    /// as `yes` says, where
    /// main reads as `main`, holds the head or not as `merged` says,
    /// and the write goes as `wrote`; with how often main was read
    /// and the no written.
    fn after_a_no(
        yes: bool,
        main: Result<&str, &str>,
        merged: bool,
        wrote: Result<(), &str>,
    ) -> (Option<String>, usize, usize) {
        let (reads, writes) = (Cell::new(0), Cell::new(0));
        let said = left_standing(
            "0123456789abcdef",
            yes,
            &|| {
                reads.set(reads.get() + 1);
                main.map(str::to_owned).map_err(str::to_owned)
            },
            &|now| merged && now == "bbbb",
            &|| {
                writes.set(writes.get() + 1);
                wrote.map_err(str::to_owned)
            },
        );
        (said, reads.get(), writes.get())
    }

    #[test]
    fn a_no_is_written_over_a_yes_github_holds_on_a_head_main_doesnt_hold() {
        assert_eq!(
            after_a_no(true, Ok("bbbb"), false, Ok(())),
            (None, 1, 1),
            "a no said of a head GitHub holds a yes on wasn't written once, with main \
             read once more, or was spoken of after the refusal"
        );
        assert_eq!(
            [
                after_a_no(false, Ok("bbbb"), false, Ok(())),
                after_a_no(true, Ok("bbbb"), true, Ok(())),
            ],
            [(None, 0, 0), (None, 1, 0)],
            "a no was written on a head GitHub holds no yes on, or on one origin's \
             main, read again, holds, whose yes was true"
        );
    }

    #[test]
    fn a_yes_left_standing_after_a_no_is_said_with_why() {
        let (said, reads, writes) = after_a_no(true, Err("origin doesn't answer"), false, Ok(()));
        assert!(
            (reads, writes) == (1, 0)
                && said.as_deref().is_some_and(|said| {
                    said.starts_with("the yes GitHub held on 0123456789ab is left there")
                        && said.contains("as far as this ask knows")
                        && said.contains("couldn't be read again")
                        && said.contains(": origin doesn't answer; where it stands, a rule")
                }),
            "a no was written with main unread, which may hold the head, or the yes \
             left wasn't said with why: {said:?}"
        );
        let (said, _, writes) = after_a_no(true, Ok("bbbb"), false, Err("gh api: HTTP 403"));
        assert!(
            writes == 1
                && said.as_deref().is_some_and(|said| {
                    said.contains("the no couldn't be written: gh api: HTTP 403;")
                        && said.ends_with("would let the merge by")
                }),
            "a no GitHub refused wasn't said with why and what a rule would make of \
             the yes left: {said:?}"
        );
    }
}
