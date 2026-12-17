//! What keeps updates from running until an asker lets them: a pause,
//! which refuses the follower's asks while a person's still update, and
//! holds on commits, which refuse any head of main or of a followed input
//! that holds one, whoever asks. Both are kept in root's
//! state, so neither a switch, which starts an account's stopped units
//! again, nor a reboot undoes them; only `resume` or `lift` does.
//!
//! On 10 November an account's follower was stopped at 14:12 to keep the
//! machine where it was. A switch at 14:15 reloaded the account's service
//! manager, which started it again, and at 18:38 it built a head holding
//! a change a person had said not to switch to, held back only because
//! someone was at the machine.

use crate::config::Config;
use crate::follows::{self, Followed};
use crate::git::{self, Repo};
use crate::hosted;
use crate::read;
use crate::run::Failure;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// The asks that pause updates and let them run again.
pub const PAUSE: &str = "pause";
pub const RESUME: &str = "resume";

/// The asks that hold a commit back and let it through again, each
/// followed by the commit.
pub const HOLD: &str = "hold";
pub const LIFT: &str = "lift";

/// The ask that only says what holds now, changing nothing. The follower
/// asks it before it looks ahead, since the state a pause is kept in is
/// root's alone and a switch starts it again knowing none: on a machine
/// that builds elsewhere, paused while each switch went by a person's
/// ask, every switch started a follower that had a whole system built
/// elsewhere, at main's heads, for an ask the pause would refuse.
pub const HOLDS: &str = "holds";

/// What holds updates back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    /// When updates were paused and by whom, if they are.
    #[serde(default)]
    pub paused: Option<By>,
    /// The commits no update may switch to a head holding.
    #[serde(default)]
    pub commits: Vec<Hold>,
}

/// Who asked, by uid, and when, in seconds since 1970.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct By {
    pub uid: u32,
    pub at: u64,
}

/// A commit held back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    pub commit: String,
    pub by: By,
}

fn file(config: &Config) -> PathBuf {
    config.state.join("held.json")
}

/// Who a held file that couldn't be parsed is paused by: nobody, at 1970.
pub(crate) const UNPARSED: By = By { uid: 0, at: 0 };

/// What holds updates back now. No file holds nothing back, as when
/// nothing was ever held, but one that can't be read or parsed pauses,
/// since it was written to hold something.
pub fn read(config: &Config) -> Held {
    read_as(fs::read_to_string(file(config)))
}

pub(crate) fn read_as(read: std::io::Result<String>) -> Held {
    match read {
        Ok(text) => parsed(Some(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => parsed(None),
        // Read as text that won't parse, so it pauses and is told so.
        Err(_) => parsed(Some("")),
    }
}

pub(crate) fn parsed(text: Option<&str>) -> Held {
    match text {
        Some(text) => serde_json::from_str(text).unwrap_or_else(|_| Held {
            paused: Some(UNPARSED),
            commits: Vec::new(),
        }),
        None => Held::default(),
    }
}

fn write(config: &Config, held: &Held) -> Result<(), String> {
    let path = file(config);
    let new = path.with_extension("new");
    let text = serde_json::to_string(held).map_err(|e| e.to_string())?;
    fs::write(&new, text)
        .and_then(|()| fs::rename(&new, &path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Whether `word` is a commit's full id. A short one won't do: the host
/// answers whether a head holds a commit by naming their merge base in
/// full, and a prefix two commits share would hold back the wrong one.
#[must_use]
pub fn is_commit(word: &str) -> bool {
    word.len() == 40 && word.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Changes what's held as `ask` says, for the asker `uid`, and says what
/// holds now; none when `ask` isn't one of these.
pub fn changed(held: &mut Held, ask: &str, uid: u32, at: u64) -> Option<Result<String, String>> {
    let words: Vec<&str> = ask.split_whitespace().collect();
    let said = match words.as_slice() {
        [PAUSE] => {
            held.paused.get_or_insert(By { uid, at });
            Ok(())
        }
        [RESUME] => {
            held.paused = None;
            Ok(())
        }
        [HOLD, commit] if is_commit(commit) => {
            let commit = commit.to_ascii_lowercase();
            if !held.commits.iter().any(|hold| hold.commit == commit) {
                held.commits.push(Hold {
                    commit,
                    by: By { uid, at },
                });
            }
            Ok(())
        }
        [LIFT, commit] => {
            let before = held.commits.len();
            held.commits
                .retain(|hold| !hold.commit.eq_ignore_ascii_case(commit));
            if held.commits.len() == before {
                Err(format!("{commit} wasn't held, so nothing was lifted"))
            } else {
                Ok(())
            }
        }
        [HOLD | LIFT, ..] => Err(format!("`{HOLD}` and `{LIFT}` take one commit's full id")),
        _ => return None,
    };
    // A hold written over a file that couldn't be parsed, as its notice
    // asks, makes its pause the holder's, so the file isn't told as
    // unreadable, with its holds lost, after they were held again. Any
    // other ask leaves it told so, since nothing was held again.
    if said.is_ok() && words.first() == Some(&HOLD) && held.paused == Some(UNPARSED) {
        held.paused = Some(By { uid, at });
    }
    Some(said.map(|()| said_of(held)))
}

/// Takes an ask that changes what's held, keeps the change, and says what
/// holds now; none when the ask isn't one. An asker whose uid couldn't be
/// read changes nothing, since what's held names who asked. `holds` only
/// says what holds, writing nothing.
pub fn ask(config: &Config, ask: &str, uid: Option<u32>) -> Option<Result<String, String>> {
    let path = file(config);
    if ask == HOLDS {
        return Some(Ok(said_of(&read_as(fs::read_to_string(&path)))));
    }
    let kept = over(fs::read_to_string(&path), ask, uid, now())?;
    Some(kept.and_then(|(held, said)| write(config, &held).map(|()| said)))
}

/// What's held once `ask` by `uid` at `at` changes what `read` gave, and
/// what it says holds now; none when `ask` isn't one. A file there that
/// couldn't be read changes nothing, since writing over it would drop
/// what it holds, unread and untold.
pub(crate) fn over(
    read: std::io::Result<String>,
    ask: &str,
    uid: Option<u32>,
    at: u64,
) -> Option<Result<(Held, String), String>> {
    let unread = match &read {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Some(e.to_string()),
        _ => None,
    };
    let mut held = read_as(read);
    let said = changed(&mut held, ask, uid.unwrap_or(u32::MAX), at)?;
    if uid.is_none() {
        return Some(Err(
            "who asked couldn't be told, so nothing changed".to_owned()
        ));
    }
    if let Some(e) = unread {
        return Some(Err(format!(
            "what's held couldn't be read ({e}), so nothing changed"
        )));
    }
    Some(said.map(|said| (held, said)))
}

/// How what holds now begins, after anything the ask stopped, so an
/// asker can tell an ask taken from one refused.
const PAUSED: &str = "updates are paused";
const RUN: &str = "updates run";

/// Whether an answer says what holds now, so the ask was taken.
#[must_use]
pub fn says(why: &str) -> bool {
    why.contains(PAUSED) || why.contains(RUN)
}

/// What holds updates back, in a line.
#[must_use]
pub fn said_of(held: &Held) -> String {
    let paused = match &held.paused {
        Some(by) => format!(
            "{PAUSED} for the follower, since uid {} asked at {}; a person's ask still \
             updates, and `update-to-main {RESUME}` lets the follower's run",
            by.uid, by.at
        ),
        None => RUN.to_owned(),
    };
    if held.commits.is_empty() {
        return format!("{paused}, and no commit is held");
    }
    let commits: Vec<String> = held
        .commits
        .iter()
        .map(|hold| git::short(&hold.commit).to_owned())
        .collect();
    format!(
        "{paused}, and no head holding {} switches",
        commits.join(", ")
    )
}

/// Who paused updates and when, read back from a refusal's words, which
/// `said_of` wrote: the follower runs as the account, and the state the
/// pause is kept in is root's alone, so a refusal, or the answer to
/// `holds`, is all it hears of one.
#[must_use]
pub fn paused_by(why: &str) -> Option<By> {
    let since = why
        .split_once(&format!("{PAUSED} for the follower, since uid "))?
        .1;
    let (uid, rest) = since.split_once(" asked at ")?;
    let at = rest.split(|c: char| !c.is_ascii_digit()).next()?;
    Some(By {
        uid: uid.parse().ok()?,
        at: at.parse().ok()?,
    })
}

/// Why no update the follower alone asked for may run now, if updates
/// are paused.
#[must_use]
pub fn paused(config: &Config) -> Option<String> {
    let held = read(config);
    held.paused.is_some().then(|| said_of(&held))
}

/// Why main at `head`, with `followed`, mustn't be switched to: it, or an
/// input as the build reads it, holds a commit that is held. A hold
/// neither can be seen to hold or not stops it too, since a hold is only
/// ever asked for to keep a change off the machine. `copies` is what this
/// update's judgements so far have fetched, so a later one fetches only
/// for what they didn't.
#[must_use]
pub fn stops(
    config: &Config,
    head: &str,
    followed: &Followed,
    copies: &mut Copies,
) -> Option<String> {
    let holds = read(config).commits;
    if holds.is_empty() {
        return None;
    }
    // Each input is judged at the commit the build reads, its followed one
    // or its lock's pin, so one the lock dropped is neither asked nor
    // fetched: its repository may have gone with it. A lock that can't be
    // read stops every update until it can, and leaves every hold
    // unjudged, so the stop names each and how to let each through, as an
    // untold one does: naming one alone would leave the next to stop the
    // update once it is lifted.
    let built = match follows::built(config, head, followed) {
        Ok(built) => built,
        Err(failure) => {
            let shorts: Vec<&str> = holds.iter().map(|hold| git::short(&hold.commit)).collect();
            let lifts: Vec<String> = holds
                .iter()
                .map(|hold| format!("`update-to-main {LIFT} {}`", hold.commit))
                .collect();
            let (is, lets) = if holds.len() == 1 {
                ("is", "lets it")
            } else {
                ("are", "let them")
            };
            return Some(format!(
                "{} {is} held, and what main at {} builds couldn't be read: {}; {} {lets} through",
                shorts.join(", "),
                git::short(head),
                failure.why,
                lifts.join(" and ")
            ));
        }
    };
    let standing: BTreeSet<String> = holds.iter().map(|hold| hold.commit.clone()).collect();
    holds
        .iter()
        .find_map(|hold| stopped_by(config, head, &built, hold, &standing, copies))
}

/// What one update's judgements of the holds have fetched into each
/// input's copy, so each is fetched at most once however many holds and
/// judgements there are, unless a hold is asked between them: a
/// repository out of reach would otherwise cost each hold, and each
/// judgement, its fetch's tries again.
#[derive(Default)]
pub struct Copies {
    /// Whether each input's copy has the commit the build reads of it,
    /// once fetched for it if it hadn't, or why not: the build waiting for
    /// a grant and main's head may read different ones.
    readied: BTreeMap<(String, String), Result<(), String>>,
    /// The holds standing when each input's main was fetched, or tried: a
    /// hold asked since may name a commit landed there since.
    fetched: BTreeMap<String, BTreeSet<String>>,
}

impl Copies {
    /// Whether the copy of `name` has `commit`, which the build reads,
    /// fetched first when it lacks it: its main, then, for a lock pinning a
    /// commit off its main, that commit by its id.
    fn readied(
        &mut self,
        repo: &Repo,
        name: &str,
        commit: &str,
        standing: &BTreeSet<String>,
    ) -> Result<(), String> {
        let key = (name.to_owned(), commit.to_owned());
        if let Some(readied) = self.readied.get(&key) {
            return readied.clone();
        }
        let readied = if git::has(repo, commit) {
            Ok(())
        } else {
            self.fetched.insert(name.to_owned(), standing.clone());
            git::fetch(repo)
                .and_then(|_| {
                    if git::has(repo, commit) {
                        Ok(())
                    } else {
                        git::fetch_commit(repo, commit)
                    }
                })
                .map_err(|failure| failure.why)
                .and_then(|()| {
                    if git::has(repo, commit) {
                        Ok(())
                    } else {
                        Err(format!(
                            "{} hasn't got {}, which the build reads",
                            repo.called,
                            git::short(commit)
                        ))
                    }
                })
        };
        self.readied.insert(key, readied.clone());
        readied
    }

    /// Fetches the main of `name` once for the holds `standing`, so a commit
    /// landed there since its copy's last fetch is seen to be its own, and
    /// again only once a hold is asked that wasn't then. Its failure is only said in
    /// the journal, since the copy still proves what it builds.
    fn look_again(&mut self, repo: &Repo, name: &str, standing: &BTreeSet<String>) {
        if self
            .fetched
            .get(name)
            .is_some_and(|looked| standing.is_subset(looked))
        {
            return;
        }
        self.fetched.insert(name.to_owned(), standing.clone());
        if let Err(failure) = git::fetch_once(repo) {
            eprintln!(
                "looking for held commits in {} failed, so its copy is judged as it was: {}",
                repo.called, failure.why
            );
        }
    }
}

/// Whether a hold names `commit` of the input `name`, or one it holds, as
/// its copy reads it. Fetches nothing: a copy has a commit it built.
#[must_use]
pub fn keeps_off(config: &Config, name: &str, commit: &str) -> bool {
    let Some(follow) = config.follows.get(name) else {
        return false;
    };
    let repo = Repo::followed(config, name, follow);
    read(config).commits.iter().any(|hold| {
        git::has(&repo, &hold.commit) && git::descends(&repo, &hold.commit, commit).unwrap_or(true)
    })
}

/// Why `hold` stops main at `head`, its inputs at `built`, if it does.
fn stopped_by(
    config: &Config,
    head: &str,
    built: &Followed,
    hold: &Hold,
    standing: &BTreeSet<String>,
    copies: &mut Copies,
) -> Option<String> {
    let main = Repo::main(config);
    // A commit is judged in main and in every input the build reads, and
    // held if any of them builds it: anyone who can push to one repository,
    // signed or not, can put another's commit in it, so no copy having it
    // or lacking it settles whose it is. Each input is judged in its own
    // copy alone, fetched first when it lacks the commit the build reads:
    // its main, then, for a lock pinning a commit off its main, that commit
    // by its id. One holding that commit holds its whole history, so lacking
    // the held one proves the input doesn't build it, and nothing another
    // copy holds spares the fetch. So a repository out of reach fails a hold
    // only when its copy is behind what the build reads of it. A copy that
    // lacks the held commit fetches its main once more, so one landed there
    // since its last fetch is seen to be its own: an input moved only when
    // asked is otherwise never fetched, and a hosted main's 404 for the
    // commit would then leave every update refused as untold. That fetch
    // failing changes nothing, since the copy still proves what it builds,
    // so it is tried once, and each copy is fetched at most once for all
    // the holds (`Copies`).
    let mut unknown = None;
    let mut theirs = false;
    let mut in_followed = false;
    for (name, commit) in built {
        let Some(follow) = config.follows.get(name) else {
            continue;
        };
        let repo = Repo::followed(config, name, follow);
        if let Err(why) = copies.readied(&repo, name, commit, standing) {
            unknown.get_or_insert(why);
            continue;
        }
        if !git::has(&repo, &hold.commit) {
            copies.look_again(&repo, name, standing);
        }
        if git::has(&repo, &hold.commit) {
            theirs = true;
            in_followed |= judged(git::descends(&repo, &hold.commit, commit), &mut unknown);
        }
    }
    // A copy of main reads a commit it lacks as not in main, so it is
    // always asked. Main's host is asked too, since a hosted copy may lack
    // main's latest merges. It answers 404 for a commit it doesn't know, as
    // another repository's is; only that, for a commit an input's copy has,
    // says main doesn't hold it, and only once the same token is shown
    // main's head, since one that can't see the repository is answered 404
    // for every commit. A rate limit or a host that's down leaves it untold.
    let in_main = match &config.hosted {
        Some(hosted) => match hosted::holds(config, hosted, &hold.commit, head) {
            Err(failure) if theirs && read::unknown_to_host(&failure) => false,
            seen => judged(seen, &mut unknown),
        },
        None => judged(git::descends(&main, &hold.commit, head), &mut unknown),
    };
    if in_main || in_followed {
        return Some(format!(
            "{} is held, and main at {} holds it; `update-to-main {LIFT} {}` lets it through",
            git::short(&hold.commit),
            git::short(head),
            hold.commit
        ));
    }
    // A hold that can't be told stops every update until it can, so the
    // stop says how to let it through, as one main holds does.
    unknown.map(|why| {
        format!(
            "{} is held, and whether main at {} holds it couldn't be told: {why}; \
             `update-to-main {LIFT} {}` lets it through",
            git::short(&hold.commit),
            git::short(head),
            hold.commit
        )
    })
}

/// What `seen` says, with a failure kept in `unknown` and read as no.
fn judged(seen: Result<bool, Failure>, unknown: &mut Option<String>) -> bool {
    seen.unwrap_or_else(|failure| {
        unknown.get_or_insert(failure.why);
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_over_a_file_that_wont_parse_keeps_its_pause_as_the_askers() {
        let mut held = parsed(Some("{"));
        let commit = "a".repeat(40);
        changed(&mut held, &format!("hold {commit}"), 1000, 50)
            .expect("hold is an ask")
            .expect("a hold is kept");
        assert_eq!(
            held.paused,
            Some(By { uid: 1000, at: 50 }),
            "a hold made after the file broke left it paused by nobody, still told as unreadable"
        );
        for ask in ["pause", "lift ea720d0500112233445566778899aabbccddeeff"] {
            let mut held = parsed(Some("{"));
            let _said = changed(&mut held, ask, 1000, 50).expect("an ask");
            assert_eq!(
                held.paused,
                Some(UNPARSED),
                "{ask} over a file that broke made its lost holds untold"
            );
        }
    }

    #[test]
    fn a_pause_holds_until_resumed_and_keeps_who_asked_first() {
        let mut held = Held::default();
        let said = changed(&mut held, "pause", 1000, 10).expect("pause is an ask");
        assert!(
            said.expect("a pause is kept")
                .starts_with("updates are paused"),
            "a pause didn't say updates are paused"
        );
        changed(&mut held, "pause", 1001, 20);
        assert_eq!(
            held.paused,
            Some(By { uid: 1000, at: 10 }),
            "a second pause took the first one's place"
        );
        changed(&mut held, "resume", 1001, 30);
        assert_eq!(held.paused, None, "resume left updates paused");
    }

    #[test]
    fn a_refusal_for_a_pause_says_who_paused_and_when() {
        let mut held = Held::default();
        changed(&mut held, "pause", 1000, 1_795_456_620);
        let why = format!("the follower's ask is refused: {}", said_of(&held));
        assert_eq!(
            paused_by(&why),
            Some(By {
                uid: 1000,
                at: 1_795_456_620
            }),
            "a pause's refusal didn't say who paused it and when"
        );
        assert_eq!(
            paused_by(&said_of(&Held::default())),
            None,
            "updates that run read as paused"
        );
        assert_eq!(
            paused_by("a call is on"),
            None,
            "a busy refusal read as a pause"
        );
    }

    #[test]
    fn a_hold_names_one_commit_and_lifts_only_that_one() {
        let mut held = Held::default();
        let a = "21ad4a50a1b2c3d4e5f60718293a4b5c6d7e8f90";
        let b = "ea720d0500112233445566778899aabbccddeeff";
        changed(&mut held, &format!("hold {a}"), 1000, 1);
        changed(&mut held, &format!("hold {b}"), 1000, 2);
        changed(&mut held, &format!("hold {}", a.to_uppercase()), 1000, 3);
        let commits: Vec<&str> = held
            .commits
            .iter()
            .map(|hold| hold.commit.as_str())
            .collect();
        assert_eq!(commits, [a, b], "holds weren't one per commit: {commits:?}");
        changed(&mut held, &format!("lift {b}"), 1000, 4);
        let commits: Vec<&str> = held
            .commits
            .iter()
            .map(|hold| hold.commit.as_str())
            .collect();
        assert_eq!(commits, [a], "lifting one hold lifted another: {commits:?}");
        assert!(
            changed(&mut held, &format!("lift {b}"), 1000, 5).is_some_and(|said| said.is_err()),
            "lifting a commit that wasn't held said nothing of it"
        );
    }

    #[test]
    fn a_hold_without_a_commit_is_refused_and_other_asks_are_not_its() {
        let mut held = Held::default();
        for ask in ["hold", "hold main", "hold ea720d05", "lift"] {
            assert!(
                changed(&mut held, ask, 1000, 1).is_some_and(|said| said.is_err()),
                "{ask:?} wasn't refused"
            );
        }
        assert!(held.commits.is_empty(), "a refused hold held something");
        for ask in ["update", "follow", "stop"] {
            assert!(
                changed(&mut held, ask, 1000, 1).is_none(),
                "{ask:?} was taken as a hold"
            );
        }
    }

    #[test]
    fn a_held_file_that_cant_be_read_as_holds_pauses() {
        assert!(
            parsed(Some("{not json")).paused.is_some(),
            "a broken held file let updates run"
        );
        assert_eq!(parsed(None), Held::default(), "no held file held something");
        assert_eq!(
            read_as(Err(std::io::ErrorKind::NotFound.into())),
            Held::default(),
            "no held file held something"
        );
        assert_eq!(
            read_as(Err(std::io::ErrorKind::PermissionDenied.into())).paused,
            Some(UNPARSED),
            "a held file that couldn't be read let updates run"
        );
        let mut held = Held::default();
        changed(
            &mut held,
            "hold ea720d0500112233445566778899aabbccddeeff",
            1000,
            1,
        );
        let text = serde_json::to_string(&held).expect("holds serialize");
        assert_eq!(
            parsed(Some(&text)),
            held,
            "what was kept didn't read back the same"
        );
    }

    #[test]
    fn an_ask_over_a_held_file_that_couldnt_be_read_changes_nothing() {
        let denied = || Err(std::io::ErrorKind::PermissionDenied.into());
        for ask in [
            "resume",
            "pause",
            "hold ea720d0500112233445566778899aabbccddeeff",
        ] {
            assert!(
                matches!(over(denied(), ask, Some(1000), 1), Some(Err(_))),
                "`{ask}` wrote over a held file that couldn't be read"
            );
        }
        assert!(
            over(denied(), "update", Some(1000), 1).is_none(),
            "an ask that changes nothing held was taken for one"
        );
        let gone = || Err(std::io::ErrorKind::NotFound.into());
        assert!(
            matches!(over(gone(), "pause", Some(1000), 1), Some(Ok((held, _))) if held.paused.is_some()),
            "a pause with no held file yet wasn't kept"
        );
    }
}
