//! Whether a review round of ours read a head, or an earlier commit of its
//! change that a clean rebase carried to it, and how an earlier commit is
//! told to be the same change. From 17 to 19 November 240 of 429 reviewed
//! pull requests merged at a head no round had read, a fix pushed after
//! the council going to main unread.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::patch::added_pins;
use super::{critical, pins, seen, under};
use crate::gits::patch_of;
use crate::{candidates, candidates_at, git_at, ready, short};

/// How a change from a base to a head, in a repo, is told from others.
pub type PatchId = fn(&Path, &str, &str) -> Option<String>;

/// Whether a review round of ours read `commit`, or an earlier commit of
/// the same change that a clean rebase carried here (`same_patch`). The
/// earlier commits are looked for among those the rounds read, so a
/// reviewed commit with no pass of its own still counts. Why not, when not.
///
/// Only the rounds of `commit` and of the earlier commits that could be its
/// change have their base asked after, one git each: on 21 November the
/// rounds held about 2,300 bases, and asking after every one held each
/// `ready` past 15 minutes while four ran at once.
///
/// The rounds mirrored from other machines are asked only when this
/// machine's read nothing for the head, so a mirror that's broken or slow
/// never holds back a head reviewed here.
///
/// A head no round read that only pins newer commits of repos our rounds
/// already review needs none of its own (`pins.rs`), and is told so, or
/// why it needs one after all. It's asked after only once the rounds
/// found nothing, for the same reason as the mirrors: its asks go to
/// GitHub and Nix, which may be slow.
pub fn read_by_a_round(commit: &str, main: &str, files: &[String]) -> Result<(), Unread> {
    judged_in_repo(
        Path::new("."),
        (commit, main, files),
        || seen::witnessed(&seen::rounds_folder()),
        || seen::mirrored(&seen::mirrors_folder()),
        &pins::Live,
    )
    .map_err(|unread| {
        under::stood(unread, |read| {
            critical::undecided(&seen::rounds_folder(), read, None).in_doubt()
        })
    })
}

/// A head no round of ours read, as ready takes it.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    /// It merges on its green gate all the same, its round beside it,
    /// since a session of ours wrote all it changes.
    Told(String),
    /// It adds a line pinning code from elsewhere that isn't vouched for
    /// as pinning our merged commits, so it may bring in code nobody of
    /// ours wrote or read, or its change can't be read, or it changes what
    /// judges this, and it waits for a round.
    Held(String),
    /// It would wait as `held` says, but a round read the commit `read`
    /// under it, and what the head pins and judges by merges as that
    /// round read it (`under.rs`): it is `told` so and merges on its
    /// gate where that round left no critical finding undecided, which
    /// [`under::stood`] asks, and waits where it did.
    Under {
        read: String,
        told: String,
        held: String,
    },
}

#[cfg(test)]
impl Unread {
    /// Why no round counts for the head, and for a held one what to do.
    pub fn said(self) -> String {
        match self {
            Self::Told(said) | Self::Held(said) | Self::Under { told: said, .. } => said,
        }
    }
}

/// How ready takes a head the rounds `judged`: one read or [`Unread::Told`]
/// goes on, the second with the line saying it merges on its green gate,
/// since Joel ruled on 2 December that our changes do, with the round
/// beside it rather than before; one [`Unread::Held`] is refused, saying
/// why, and so is an [`Unread::Under`] nobody asked a critical finding
/// after, which `read_by_a_round` does before it comes here.
pub fn beside(judged: Result<(), Unread>) -> Result<Option<String>, String> {
    match judged {
        Ok(()) => Ok(None),
        Err(Unread::Told(said)) => Ok(Some(format!(
            "{said}; it merges on its green gate all the same, and a council (review_ask) at \
             this head runs beside it, its findings the next change"
        ))),
        Err(Unread::Held(said) | Unread::Under { held: said, .. }) => Err(said),
    }
}

/// The names a line pins code from elsewhere by setting, beside any name
/// ending in `Hash`, as `narHash`, `vendorHash`, `cargoHash` and
/// `outputHash` do. A pure flake evaluation and the build sandbox fetch
/// outside code only through a locked input or a fixed-output hash, so a
/// head bringing any in adds one of these: a flake's `url`, a lock's `rev`
/// and `narHash`, a fetcher's `url`, `rev`, `tag` and `hash`, a crate's
/// `checksum` or a package lock's `integrity`. On 2
/// December a council found that matching only flake.lock, flake.nix and
/// Cargo.lock by name let an inline pin in any other .nix file (the
/// kernel's tarball, the microcode, a `fetchFromGitHub`) merge unread.
const PIN_NAMES: [&str; 9] = [
    "hash",
    "sha256",
    "sha512",
    "rev",
    "tag",
    "url",
    "urls",
    "checksum",
    "integrity",
];

/// A package lock's `resolved`, a pin only quoted, as JSON writes it, or with a
/// string opening its value, as a lock written out in Nix has: on 12 December a
/// Nix binding of that name, a function of two lock files, held its head.
const LOCK_PIN: &str = "resolved";

/// Whether `line` sets a pin: a [`PIN_NAMES`] name, [`LOCK_PIN`] or one ending
/// in `Hash`, as the last part of a key given a value with `=`, or quoted and
/// given one with `:`, as JSON does. A key is read at the line's start and
/// after each `{`, `;` or `,`, so `src = fetchurl { url = …; }` on one
/// line and a lock written on one line are read, but Rust's `let url =`
/// isn't taken for one.
pub(super) fn sets_a_pin(line: &str) -> bool {
    std::iter::once(line)
        .chain(
            line.match_indices(['{', ';', ','])
                .map(|(at, _)| &line[at + 1..]),
        )
        .any(|from| {
            let from = from.trim_start();
            let (key, rest, quoted) = if let Some(inner) = from.strip_prefix('"') {
                let Some((key, rest)) = inner.split_once('"') else {
                    return false;
                };
                (key, rest, true)
            } else {
                let end = from
                    .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
                    .unwrap_or(from.len());
                (&from[..end], &from[end..], false)
            };
            let rest = rest.trim_start();
            let given = (rest.starts_with('=') && !rest.starts_with("=="))
                || (quoted && rest.starts_with(':'));
            let name = key.rsplit('.').next().unwrap_or(key);
            let named = PIN_NAMES.contains(&name) || name.ends_with("Hash");
            let value = rest.trim_start_matches('=').trim_start();
            let text = quoted || value.starts_with(['"', '\'']);
            given && !name.is_empty() && (named || (text && name == LOCK_PIN))
        })
}

/// The kinds of file a line of which sets a pin only where it names a
/// fetcher, by the ending of the name as written: source in Rust, QML,
/// JavaScript, TypeScript and Python. A pin is a line a fetcher or a
/// lock reads, and these are written for neither: `self.url = url;`
/// is a line of any of them. On 9 December a stand-in's JSON answer in
/// a Rust test, a string holding `"url": "https://…"`, read as a pin
/// and held its head for a round that had no outside code in it to
/// read, while the same line stood on main in another test.
///
/// Programs here do hand Nix an expression to evaluate, written as a
/// string of their own, so a line of source that sets a pin's key and
/// holds the word `fetch`, as `fetchurl`, `fetchTree` and
/// `fetchFromGitHub` do, is still read. What a writer loses is known:
/// a fetcher's arguments written a line apart from its name go
/// unread, and Nix can read any file's text, so a pin hidden in one of
/// these would too, beside the Nix that reads it out by a form no key
/// here reads either.
const SOURCE: [&str; 6] = ["rs", "qml", "js", "mjs", "ts", "py"];

/// Whether `file` is source of a [`SOURCE`] kind. Git ends a name
/// that holds a space with a tab, which is no part of it; a name git
/// quotes ends in the quote, and is taken as no source.
fn is_source(file: &str) -> bool {
    let file = file.strip_suffix('\t').unwrap_or(file);
    let kind = Path::new(file).extension().and_then(|kind| kind.to_str());
    kind.is_some_and(|kind| SOURCE.contains(&kind))
}

/// Whether `line`, one of `file`'s, sets a pin there: as
/// [`sets_a_pin`] reads it, and in source only where it names a
/// fetcher too.
pub(super) fn pins_in_file(file: &str, line: &str) -> bool {
    sets_a_pin(line) && (!is_source(file) || line.contains("fetch"))
}

/// Whether `file` is one that pins outside code whatever its lines say:
/// a flake.lock deleted, or one losing a node, re-locks at the build, and
/// a flake.nix or Cargo.lock can name a source by a form no key reads, as
/// a crate's `source = "git+…?rev=…"` does. So a head touching one is
/// held by its name, as before lines were read, beside the lines read.
pub(super) fn pins_by_name(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    [pins::LOCK, "flake.nix", "Cargo.lock"].contains(&name)
}

/// The first line `commit` adds from its base on `main`, in the repo at
/// `repo`, that sets a pin, with its file, or nothing; why not, when git
/// can't read the change, which is taken as a pin, since what can't be
/// read can't be vouched for ([`added_pins`]). A head that meets main at
/// more than one commit is judged by what it lands before it comes
/// here ([`under::crossed`]), and would wait if it did.
fn added_pin(repo: &Path, commit: &str, main: &str) -> Result<Option<String>, String> {
    let base = under::base(repo, main, commit)?;
    let first = added_pins(repo, &base, commit)?.into_iter().next();
    Ok(first.map(|(file, line)| format!("{file}: {line}")))
}

/// The files that judge whether a head needs a round, which a head of its
/// own could otherwise widen unread: the pins it vouches for, the
/// matcher that holds the rest, and the ids the matcher tells two
/// commits to be one change by, and what lets a round of a commit under
/// a head stand in for one at it. Beside them, what that standing in
/// rests on: the reading of a patch's pin lines, of the rounds kept
/// here and of their findings. A head changing one waits for a round
/// at itself, which gives its writer that nothing deciding whether a
/// pin was read changes unread. The trees a pass is carried by are
/// asked in the same file as the ids and judge no round.
pub(super) const THE_GATE: [&str; 7] = [
    "tools/merge-net/src/earlier/critical.rs",
    "tools/merge-net/src/earlier/patch.rs",
    "tools/merge-net/src/earlier/pins.rs",
    "tools/merge-net/src/earlier/same.rs",
    "tools/merge-net/src/earlier/seen.rs",
    "tools/merge-net/src/earlier/under.rs",
    "tools/merge-net/src/gits.rs",
];

/// [`judged_in_repo`], told as what it says.
#[cfg(test)]
fn read_in_repo(
    repo: &Path,
    head: (&str, &str, &[String]),
    rounds: impl FnOnce() -> Result<HashSet<seen::Read>, String>,
    mirrors: impl FnOnce() -> seen::Mirrored,
    asks: &impl pins::Asks,
) -> Result<(), String> {
    judged_in_repo(repo, head, rounds, mirrors, asks).map_err(Unread::said)
}

/// [`read_by_a_round`] of `head`, its commit, main and files, in the repo
/// at `repo`, with this machine's `rounds`, the `mirrors`, and `asks` to
/// put a pin's questions to. Rounds that can't be read are taken as
/// reading nothing, so a pin is still asked after, and a pin turned down
/// is held naming both why the rounds didn't do and why it doesn't.
fn judged_in_repo(
    repo: &Path,
    (commit, main, files): (&str, &str, &[String]),
    rounds: impl FnOnce() -> Result<HashSet<seen::Read>, String>,
    mirrors: impl FnOnce() -> seen::Mirrored,
    asks: &impl pins::Asks,
) -> Result<(), Unread> {
    // Asked before any round is: a round reads the head from one of
    // the commits it meets main at, as git does. What this gives its
    // writer: a pin the head kept over main's, which shows as no
    // change from the other, doesn't merge as read or as ours.
    let crossed = under::crossed(repo, main, commit).map_err(Unread::Held)?;
    // This machine's rounds, kept where they read nothing for the head,
    // for a commit under it that one of them read. A mirror's aren't: it
    // carries no findings, so what its round objected to can't be asked
    // after.
    let asked = RefCell::new(None);
    let read = rounds().and_then(|rounds| {
        here_or_mirrored(rounds, mirrors, |rounds| {
            let read = read_in(
                commit,
                rounds,
                whole_at(repo, main, read_patch_id),
                |witnessed| candidates_at(repo, commit, main, files, witnessed).unwrap_or_default(),
                |read| {
                    let below = stacked_below(rounds);
                    same_or_past_tests(repo, (commit, main, files), read, &below)
                },
            );
            if read.is_err() {
                asked.borrow_mut().get_or_insert_with(|| rounds.clone());
            }
            read
        })
    });
    let Err(unread) = read else {
        return Ok(());
    };
    // It lands nothing that pins or judges, whatever its change reads
    // as from the one commit git would take for its base.
    if crossed {
        return Err(Unread::Told(format!(
            "{unread}; {} meets main at more than one commit and lands nothing that pins \
             or judges",
            short(commit)
        )));
    }
    match pins::ours_alone(repo, commit, main, asks) {
        Some(pins::Pinned::Alone(said)) => {
            eprintln!("merge-net: {said}");
            Ok(())
        }
        Some(pins::Pinned::Declined(why)) => Err(Unread::Held(format!(
            "{unread}; {} moves only flake.lock, but {why}, so it brings in code no session of \
             ours wrote and waits for a round: ask a council (review_ask) at this head, and ask \
             ready again once it's collected",
            short(commit)
        ))),
        None => Err(match unvouched(repo, (commit, main, files), &unread) {
            // Told, not held, so a round under it stands in for nothing:
            // it is named so that its writer isn't told only that none
            // read its change.
            Unread::Told(told) => {
                let rounds = asked.take().unwrap_or_default();
                Unread::Told(match under::told_below(repo, commit, main, &rounds) {
                    Some(below) => format!("{told}; {below}"),
                    None => told,
                })
            }
            Unread::Held(held) => {
                match under::read_under(repo, commit, main, &asked.take().unwrap_or_default()) {
                    Some(read) => Unread::Under {
                        told: format!(
                            "{unread}; a round did read {}, a commit under it, in full, and \
                         each file {} pins or judges by merges as that round read it, so \
                         what it pins was read",
                            short(&read),
                            short(commit)
                        ),
                        held,
                        read,
                    },
                    None => Unread::Held(held),
                }
            }
            under @ Unread::Under { .. } => under,
        }),
    }
}

/// How a head no round read, and no pin of ours alone, is taken, after
/// `unread`. A head adding a line that pins code from elsewhere, in any
/// file (in source, one that names a fetcher too: [`pins_in_file`]),
/// beside other files or where git couldn't read its change,
/// isn't vouched for as ours: a flake.nix moving an input's url with
/// its lock left stale is fetched anew at the build. So what it
/// brings in waits for a round as a declined pin's does, and so
/// does a head changing what judges this.
fn unvouched(repo: &Path, (commit, main, files): (&str, &str, &[String]), unread: &str) -> Unread {
    let ask = "ask a council (review_ask) at this head, and ask ready again once it's \
               collected";
    let at = short(commit);
    if let Some(gate) = files.iter().find(|file| THE_GATE.contains(&file.as_str())) {
        return Unread::Held(format!(
            "{unread}; {at} changes {gate}, which judges whether a head needs a round, \
             so it waits for one: {ask}"
        ));
    }
    match added_pin(repo, commit, main) {
        Ok(None) => match files.iter().find(|file| pins_by_name(file)) {
            Some(pinning) => Unread::Held(format!(
                "{unread}; {at} touches {pinning}, which pins outside code whatever \
                 lines it adds, beside other files, so its pins aren't vouched for as \
                 ours and it waits for a round: {ask}"
            )),
            None => Unread::Told(unread.to_owned()),
        },
        Ok(Some(pin)) => Unread::Held(format!(
            "{unread}; {at} adds a line that pins code from elsewhere ({pin}), so it \
             may bring in code no session of ours wrote and waits for a round: {ask}"
        )),
        Err(why) => Unread::Held(format!(
            "{unread}; {at}'s change couldn't be read ({why}), so what it pins can't be \
             vouched for and it waits for a round: {ask}"
        )),
    }
}

/// Whether `ask` finds the head read among this machine's `rounds`, or,
/// only when it doesn't, among them and those `mirrors` reads. A refusal
/// says which mirrors were asked and which couldn't be.
fn here_or_mirrored(
    mut rounds: HashSet<seen::Read>,
    mirrors: impl FnOnce() -> seen::Mirrored,
    mut ask: impl FnMut(&HashSet<seen::Read>) -> Result<(), String>,
) -> Result<(), String> {
    let Err(unread) = ask(&rounds) else {
        return Ok(());
    };
    let mirrored = mirrors();
    // No mirrored round means nothing new to find the head among, so the
    // head isn't asked after again, only told with why.
    if mirrored.rounds.is_subset(&rounds) {
        return Err(seen::unread_with_mirrors(unread, &mirrored));
    }
    rounds.extend(mirrored.rounds.iter().cloned());
    ask(&rounds).map_err(|why| seen::unread_with_mirrors(why, &mirrored))
}

/// Whether `rounds` read `commit` in full, or an earlier commit of its
/// change: `could_be`, given every commit the rounds read, sorted, names
/// those that might be its change, and `same` keeps those of the ones read
/// in full that are. A range round's commit and base are put to `whole`
/// only for the rounds of `commit` and of what `could_be` names, which
/// keeps the gits to a few.
fn read_in(
    commit: &str,
    rounds: &HashSet<seen::Read>,
    mut whole: impl FnMut(&str, &str) -> bool,
    could_be: impl FnOnce(&[String]) -> Vec<String>,
    same: impl FnOnce(Vec<String>) -> Vec<String>,
) -> Result<(), String> {
    let mut full = |among: &HashSet<&str>| {
        let of_them = rounds
            .iter()
            .filter(|read| among.contains(read.commit.as_str()));
        in_full(of_them, &mut whole)
    };
    if !full(&HashSet::from([commit])).is_empty() {
        return Ok(());
    }
    let mut witnessed: Vec<String> = rounds
        .iter()
        .map(|read| read.commit.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    witnessed.sort();
    let could_be = could_be(&witnessed);
    let mut read: Vec<String> = full(&could_be.iter().map(String::as_str).collect())
        .into_iter()
        .collect();
    read.sort();
    if same(read).is_empty() {
        // A range round that read the head itself, from a base off main
        // that read less than its whole change, is told apart from no
        // round at all: asking the same range again reads from the same
        // base. A rebased head, read by no round itself, is left to
        // `seen::unread`, since what could be its change was searched
        // above.
        let mut bases: Vec<String> = rounds
            .iter()
            .filter(|read| read.commit == commit)
            .map(|read| seen::base_named(read.from.as_deref().unwrap_or_default()))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        bases.sort();
        Err(if bases.is_empty() {
            seen::unread(short(commit))
        } else {
            seen::read_from_no_base(short(commit), &bases.join(", "))
        })
    } else {
        Ok(())
    }
}

/// The commits of `rounds` read in full: each a change's round read, and
/// each a range's that `whole` finds read its commit's whole change from
/// its base, so a round over only a head's newest commit doesn't stand for
/// the commits under it.
pub(super) fn in_full<'a>(
    rounds: impl Iterator<Item = &'a seen::Read>,
    whole: &mut impl FnMut(&str, &str) -> bool,
) -> HashSet<String> {
    rounds
        .filter(|read| {
            read.from
                .as_deref()
                .is_none_or(|base| whole(&read.commit, base))
        })
        .map(|read| read.commit.clone())
        .collect()
}

/// Whether a range round of a commit, from a base, read that commit's
/// whole change, in the repo at `repo`: from a base on `main` that held
/// what the commit pins or judges by as main did where the commit left
/// it ([`under::shown_from`]), or from one
/// whose diff to the commit is, by `id`, the very patch from the commit's
/// base on main. A base off main, as a stacked change's parent left behind
/// once the parent merged, still shows a reviewer the diff that merges; a
/// base partway up the branch shows only the commits above it, which is
/// another patch. Only a base off main costs more gits, a merge base and
/// two patch ids at most, and each answer is kept.
pub(super) fn whole_at<'a>(
    repo: &'a Path,
    main: &'a str,
    id: PatchId,
) -> impl FnMut(&str, &str) -> bool + 'a {
    let mut on_main = on_main_at(repo, main);
    let mut changes: HashMap<String, Option<String>> = HashMap::new();
    let mut known = HashMap::new();
    move |commit: &str, base: &str| {
        // One git would read as an option is no base, nor no commit.
        if [commit, base]
            .iter()
            .any(|one| one.is_empty() || one.starts_with('-'))
        {
            return false;
        }
        *known
            .entry((commit.to_owned(), base.to_owned()))
            .or_insert_with(|| {
                if on_main(base) {
                    return under::shown_from(repo, main, commit, base);
                }
                let change = changes.entry(commit.to_owned()).or_insert_with(|| {
                    let from = git_at(repo, &["merge-base", main, commit]).ok()?;
                    id(repo, &from, commit)
                });
                change.is_some() && *change == id(repo, base, commit)
            })
    }
}

/// Whether a base is on `main`, in the repo at `repo`, one git a base.
fn on_main_at<'a>(repo: &'a Path, main: &'a str) -> impl FnMut(&str) -> bool + 'a {
    let mut known = HashMap::new();
    move |base: &str| {
        *known.entry(base.to_owned()).or_insert_with(|| {
            // One git would read as an option is no base.
            !base.is_empty()
                && !base.starts_with('-')
                && git_at(repo, &["merge-base", "--is-ancestor", base, main]).is_ok()
        })
    }
}

/// The earlier commits of `commit`'s change among `records` touching
/// `files` whose own change, against their base on main, is the same patch
/// as `commit`'s, by `id`.
pub fn same_change(
    commit: &str,
    main: &str,
    files: &[String],
    records: &[String],
    id: PatchId,
) -> Vec<String> {
    let candidates = candidates(commit, main, files, records).unwrap_or_default();
    same_patch(
        Path::new("."),
        commit,
        main,
        candidates,
        &HashMap::new(),
        id,
    )
}

/// The witnesses each stack round of `rounds` read a commit over, by the
/// commit: the change below it in that stack.
fn stacked_below(rounds: &HashSet<seen::Read>) -> HashMap<String, HashSet<String>> {
    let mut below: HashMap<String, HashSet<String>> = HashMap::new();
    for read in rounds {
        if let Some(under) = &read.below {
            below
                .entry(read.commit.clone())
                .or_default()
                .insert(under.clone());
        }
    }
    below
}

/// Those of `candidates`, in the repo at `repo`, whose own change against
/// their base on `main` is the same patch as `commit`'s against its own,
/// by `id`: by `read_patch_id`, a clean rebase of a reviewed commit is one.
/// So is a candidate a stack round read over a witness `below` it whose
/// change from that witness is `commit`'s patch: once the change below
/// merges and the one above is rebased onto main, its base on main holds
/// the lower change's lines too, and only the stack's own reading of it
/// over the lower one is the same patch. One read over a witness still
/// partway below the head, the head's own base holding a change that
/// hasn't merged, is another patch and is refused.
fn same_patch(
    repo: &Path,
    commit: &str,
    main: &str,
    candidates: Vec<String>,
    below: &HashMap<String, HashSet<String>>,
    id: PatchId,
) -> Vec<String> {
    let base_of = |at: &str| git_at(repo, &["merge-base", main, at]).ok();
    let base = base_of(commit).unwrap_or_else(|| main.to_owned());
    let Some(change) = id(repo, &base, commit) else {
        return Vec::new();
    };
    candidates
        .into_iter()
        .filter(|candidate| {
            ready::when_same(
                candidate,
                &change,
                // A commit read while it met main at two commits was
                // read from one of them, and git may name the other:
                // such a commit stands in for nothing, a `needs` answer
                // kept at it (`same_change`) no more than a round.
                |at| under::base(repo, main, at).ok(),
                |base, at| id(repo, base, at),
                |_| Some(()),
            )
            .is_some()
                || below.get(candidate.as_str()).is_some_and(|under| {
                    under
                        .iter()
                        .any(|under| id(repo, under, candidate).as_ref() == Some(&change))
                })
        })
        .collect()
}

/// Those of `read`, in the repo at `repo`, that are `commit`'s change, or
/// are its change but for test paths alone. A head that moved past its
/// round only by a test case was refused, and its new round cost about
/// $3 and 30 minutes, as #7573 and #7577 did on 29 November, so its
/// tests are taken as the gate's changed checks prove them, not as a
/// reviewer reads them. The commit read and the test paths it let
/// through are said, so the landing can carry them.
fn same_or_past_tests(
    repo: &Path,
    (commit, main, files): (&str, &str, &[String]),
    read: Vec<String>,
    below: &HashMap<String, HashSet<String>>,
) -> Vec<String> {
    let same = same_patch(repo, commit, main, read.clone(), below, read_patch_id);
    if !same.is_empty() {
        return same;
    }
    let past = same_patch(repo, commit, main, read, below, untested_patch_id);
    if let Some(earlier) = past.first() {
        // A tests.rs under a bin folder is a binary Cargo ships, and a
        // list git can't give can't show there is none, so either needs
        // a round.
        let Ok(said) = git_at(repo, &["diff", "--name-only", earlier, commit, "--"]) else {
            return Vec::new();
        };
        let tests = tests_among(repo, (earlier, commit), &said);
        if tests.iter().any(|path| ships(path)) {
            return Vec::new();
        }
        // Across a rebase the diff holds main's moves too, so only the
        // head's own files are named.
        let moved: Vec<String> = tests
            .into_iter()
            .filter(|path| files.is_empty() || files.contains(path))
            .collect();
        eprintln!(
            "merge-net: a round read {}, and {} moved past it only by tests: {}",
            short(earlier),
            short(commit),
            moved.join(", ")
        );
    }
    past
}

/// The paths counted as tests by their names alone, as pathspecs leaving
/// them out of a diff: a `tests.rs`, a `*.test.ts` or a `test_*.py`.
/// A210E4CA's ruling of 29 November also named a `tests` folder and
/// `*_tests.rs`, but core's `lib.*` outputs and the repository's own rules
/// are read from files under `tests/`, and code-health ships a
/// `terraform_tests` module, so both stay code that a round must read.
/// Every `mod tests;` in core is built for tests alone. A `tests` folder
/// that Cargo builds for tests alone counts too, by [`cargo_test`].
/// Each is named from the repository's top: git reads a pathspec from
/// the folder it runs in, so asked below the top these left out only
/// the tests under that folder, and a head past its round by a test
/// elsewhere was sent for a round the same ask at the top spared it.
const NOT_TESTS: [&str; 3] = [
    ":(top,exclude,glob)**/tests.rs",
    ":(top,exclude,glob)**/*.test.ts",
    ":(top,exclude,glob)**/test_*.py",
];

/// Whether `path` is a test path by [`NOT_TESTS`]' rules.
fn is_test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "tests.rs"
        || name.ends_with(".test.ts")
        || (name.starts_with("test_")
            && Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("py")))
}

/// Whether the test path `path` is a binary Cargo builds and ships, as a
/// `tests.rs` under a `bin` folder is.
fn ships(path: &str) -> bool {
    path.starts_with("bin/") || path.contains("/bin/")
}

/// Whether the Rust file `path` is one Cargo builds for tests alone, as
/// the repo at `repo` holds it at both of `commits`: under the `tests`
/// folder beside a crate's `Cargo.toml`, its integration tests, or under
/// the folder of a `tests.rs` inside a crate, that test module's own
/// modules. On 30 November #7736 moved past its round by model-relay's
/// `tests/relay.rs` alone and was refused. A `tests` folder beside neither
/// stays code, as core's rules and the planted crates its checks read are.
/// The marker must stand at both, since a `tests.rs` is a test itself,
/// left out of the patch id, so a head adding one would make the code
/// beside it a test and merge on an older round. And a `tests.rs` counts
/// only below a `Cargo.toml` standing at both, which is code and so read:
/// one that reached main unread, beside core's own `tests/rules`, would
/// otherwise make every later change to those rules a test. Inside a
/// crate its folder is built only through a reviewed `mod tests;`, so it
/// reaches no further than the `tests.rs` itself, already a test.
fn cargo_test(repo: &Path, commits: (&str, &str), path: &str) -> bool {
    let Some((folder, _)) = path
        .strip_suffix(".rs")
        .and_then(|stem| stem.rsplit_once('/'))
    else {
        return false;
    };
    // A file, not a folder of its name, since a folder named `Cargo.toml`
    // would otherwise make the tests folder beside it a crate's.
    let holds = |file: &str| {
        [commits.0, commits.1].iter().all(|commit| {
            git_at(repo, &["cat-file", "-t", &format!("{commit}:{file}")])
                .is_ok_and(|kind| kind.trim() == "blob")
        })
    };
    let parts: Vec<&str> = folder.split('/').collect();
    let within = |depth: usize, name: &str| {
        if depth == 0 {
            name.to_owned()
        } else {
            format!("{}/{name}", parts[..depth].join("/"))
        }
    };
    let in_crate = |depth: usize| (0..=depth).any(|up| holds(&within(up, "Cargo.toml")));
    parts.iter().enumerate().any(|(at, part)| {
        *part == "tests"
            && (holds(&within(at, "Cargo.toml"))
                || (holds(&within(at, "tests.rs")) && in_crate(at)))
    })
}

/// The test paths among the lines of `said`, sorted: those [`is_test`]
/// names, and the Cargo tests the repo at `repo` holds at both of
/// `commits`.
fn tests_among(repo: &Path, commits: (&str, &str), said: &str) -> Vec<String> {
    let mut tests: Vec<String> = said
        .lines()
        .filter(|path| is_test(path) || cargo_test(repo, commits, path))
        .map(str::to_owned)
        .collect();
    tests.sort();
    tests
}

/// [`read_patch_id`] of every path but the tests, so two changes that
/// differ only in their tests are one; a change of tests alone has none.
/// The Cargo tests among the paths it changed are left out by name, since
/// a pathspec can't say whether a crate holds them.
fn untested_patch_id(repo: &Path, base: &str, head: &str) -> Option<String> {
    let said = git_at(repo, &["diff", "--name-only", base, head, "--"]).ok()?;
    let cargo: Vec<String> = said
        .lines()
        .filter(|path| !is_test(path) && cargo_test(repo, (base, head), path))
        .map(|path| format!(":(top,exclude,literal){path}"))
        .collect();
    let mut paths: Vec<&str> = NOT_TESTS.to_vec();
    paths.extend(cargo.iter().map(String::as_str));
    patch_of(repo, (base, head), &READ_SHAPE, "--verbatim", &paths)
}

/// The shape of the diff a review's patch id is read from, as
/// [`read_patch_id`] says.
const READ_SHAPE: [&str; 4] = [
    "--unified=3",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
];

/// The patch id a review carries by, from `base` to `head` in the repo at
/// `repo`: with git's three lines of context, so a block moved within its
/// file is another change, and whitespace kept, since it is code in some
/// languages. A rebase over an edit within three lines of the change asks
/// for a round again, which costs little beside a head merging unread. The
/// diff's shape is named rather than left to git's config, where
/// `diff.context=0` would drop the context the id is read with.
pub(super) fn read_patch_id(repo: &Path, base: &str, head: &str) -> Option<String> {
    // Verbatim ids are stable ones too; git takes only one of the two.
    patch_of(repo, (base, head), &READ_SHAPE, "--verbatim", &[])
}

#[cfg(test)]
mod tests;
