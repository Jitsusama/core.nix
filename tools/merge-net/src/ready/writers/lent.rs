//! A head made again that differs from an earlier head of its change
//! only in mycelium's pages keeps what that head passed.
//!
//! A writers' gate's pass is one head's, and so is a changed-checks
//! run that git can't carry to the head's own tree (`gits.rs`). On 16
//! December 2026 #13380 was gated three times for it: main rewrote
//! the row above its own in `mycelium/RETRIES.md`, git merged the two
//! only with a conflict in that table, and the head made again on
//! main, its row laid by hand, owed the gate's forty minutes and its
//! second step anew, with no line of its own moved.
//!
//! So an earlier head lends its passes where git's merge of it with
//! the new head's base on main, made from its own base there,
//! conflicts in pages alone and differs from the new head's tree in
//! pages alone. Which files are pages is `which`'s to say, the one
//! list the road's words read too: `PROTOCOL.md`, `RETRIES.md`, what
//! `protocol/` and `retries/` hold, and a folder's note while no Rust
//! takes one in for the compiler. Every other file of the new head is
//! then, byte for byte, what merging the earlier head would have made
//! of it, which `ready` lets merge on that head's passes today.
//!
//! What no pass read is the pages as the new head has them. The
//! checks that read pages are built at what the head lands as
//! ([`with`]), so a head is lent nothing on a machine that builds
//! none of them. A head that differs from the merge in nothing is
//! lent the passes too, and nothing more is built for it.
//!
//! The gate's lender is a log in the folder the head's ask names:
//! any `gate-EIGHT.log` there that is a pass of its own head's by
//! every hold the gate has (`writers.rs`). A head whose own log is
//! there is judged by it alone, so a run of its own that failed is
//! never passed over for another head's. The gate that ran for the
//! lender is the one that would run for the head only while main has
//! moved nothing the gate is made of between their two bases: its
//! scripts, mycelium's Nix and the list of checks left to it. Where
//! it has, the log lends nothing. A head that was lent a gate leaves
//! no log, so no lend rests on another. The second step's lender is
//! found as an earlier commit of a change is (`earlier/mod.rs`), by
//! its subject and the id of its lines, and what main has moved
//! since its base is weighed as it is for any such commit.
//!
//! A yes on a pass its head never earned says so: which head lent
//! it, by which log, and each page that differs, in what the head is
//! told, in the line of the yes ([`beside`]) and in the status
//! written at GitHub ([`stamped`]). A head refused for want of its
//! gate is told of each pass in the folder that lends it nothing,
//! with the file that is no page.
//!
//! One change more finds its second step, whose id is another: a
//! head made again once main took the change's own lines out of a
//! folder's note. On 17 December 2026 a head stood ready to take
//! every file's row out of the notes of mycelium's tests, and each
//! open head that held a row in one would clash with it once. Such
//! a head made again holds the note as main does,
//! so its change lacks the lines the earlier head's had in it. The
//! two are read as one change where their ids are one once each
//! note the earlier head's change holds is left out of both, and
//! the head's own change holds no line of any note ([`unnoted`]):
//! what lands of each is then main's, byte for byte. It is lent by
//! the same merge, and its yes names each note left out.
//!
//! A head whose own change is the notes keeps its second step by the
//! same reading, its own side kept: made again, each note its change
//! holds is the earlier head's, byte for byte, it holds no other,
//! and the two trees are apart in notes alone. What that drops is
//! each row main added to such a note since, so each is said, a line
//! a row ([`dropped`]), for whoever lands it to tell the row's
//! writer: a row dropped unsaid is the one harm the case can do.
//!
//! Where a note is apart or left out, the tree's rules are built
//! with the pages' checks ([`NOTES`]) and nothing of cargo is: the
//! tests that read the source would be a build of the crate at every
//! such ask, where `ready` builds no crate, and the notes that land
//! are main's own, which those tests passed over there. So the yes
//! says they were not run, and which run they run in.
//!
//! Not lent: a head whose own lines in a page differ from the earlier
//! head's finds no second step, since its id is another, and nor
//! does one that adds a line to a note; and nothing here reads the
//! runs the road leaves to a writer (`which/mod.rs`).

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use super::super::which;
use crate::state::short;

/// The checks that read mycelium's pages, built at what a head lands
/// as where a page of its own differs from the merge it is lent by.
const PAGES: [&str; 3] = [
    "mycelium-says-its-pages",
    "mycelium-protocol-reads-as-one",
    "mycelium-markdown-is-clean",
];

/// The check that reads each folder's note, built with [`PAGES`]
/// where a note differs or was left out of a change's id.
const NOTES: &str = "mycelium-tree-keeps-its-rules";

/// The check of mycelium's counts, built as well where a head keeps
/// its own side of a note.
const COUNTS: &str = "mycelium-counts-only-fall";

/// How many names a list says before it counts the rest.
const NAMED: usize = 8;

/// What a yes says of the tests no check here runs, where a note is
/// apart or left out.
const UNREAD: &str = "; the tests that read mycelium's source, its notes among it, were not \
                      run on the tree this head lands as: they run in the run its writer \
                      lays on main once it lands";

/// The shape of the diff a change's id is read from here, which is
/// a pass's (`gits.rs`).
const SHAPE: [&str; 4] = [
    "--unified=0",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
];

/// How many of a folder's logs are read for a lender, newest first: a
/// folder two heads ran into holds two, and each costs a merge.
const LOGS: usize = 8;

/// What the writers' gate is made of: the folders of its scripts and
/// of mycelium's Nix, and the list of checks left to it.
const GATE: [&str; 3] = ["mycelium/scripts", "mycelium/nix", super::LEFT];

/// The most letters GitHub keeps of a status's description.
pub(in crate::ready) const DESCRIBED: usize = 140;

/// A pass this ask read for a head that never earned it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lent {
    /// The gate's log it was read from, or none where it is the
    /// second step's.
    log: Option<String>,
    /// The head that earned it, by its whole name.
    lender: String,
    /// The pages in which the head asked of differs from git's merge
    /// of the lender with its base on main.
    pages: Vec<String>,
    /// The notes left out of both changes to read them as one.
    notes: Vec<String>,
    /// Whether the head asked of keeps its own side of each note
    /// left out: the lender's, where it would else hold each as its
    /// base on main does.
    own: bool,
    /// Each row main added to a note left out that the head's own
    /// side drops, as the note and the row.
    rows: Vec<(String, String)>,
}

thread_local! {
    /// Each pass this ask read as lent.
    static LENT: RefCell<Vec<Lent>> = const { RefCell::new(Vec::new()) };
}

/// `page`, named from mycelium's folder.
fn within(page: &str) -> &str {
    page.strip_prefix("mycelium/").unwrap_or(page)
}

/// `pages`, each named from mycelium's folder: the first [`NAMED`],
/// and how many more there are.
fn named(pages: &[String]) -> String {
    let said: Vec<&str> = pages.iter().take(NAMED).map(|page| within(page)).collect();
    match pages.len().saturating_sub(NAMED) {
        0 => said.join(", "),
        more => format!("{} and {more} more", said.join(", ")),
    }
}

impl Lent {
    /// How far the head asked of is from the merge that lends.
    fn apart(&self) -> String {
        if self.pages.is_empty() {
            "in nothing".to_owned()
        } else {
            format!(
                "only in the pages {}",
                super::super::plainly(&named(&self.pages))
            )
        }
    }

    /// What was lent, and by which head.
    fn what(&self) -> String {
        match &self.log {
            Some(log) => format!(
                "the writers' gate that passed at {}, by {}",
                short(&self.lender),
                super::super::plainly(log)
            ),
            None if self.notes.is_empty() => {
                format!("the changed-checks run at {}", short(&self.lender))
            }
            None => format!(
                "the changed-checks run at {}, whose change is this head's once the notes \
                 {} are left out of both, {}",
                short(&self.lender),
                super::super::plainly(&named(&self.notes)),
                self.side()
            ),
        }
    }

    /// How the head asked of holds the notes left out.
    fn side(&self) -> String {
        if !self.own {
            return "each of which this head holds as its base on main does".to_owned();
        }
        let (rows, said) = match self.rows.len() {
            0 => ("no row".to_owned(), ""),
            1 => ("1 row".to_owned(), ", said above"),
            many => (format!("{many} rows"), ", each said above"),
        };
        format!(
            "this head's own side kept in each, which drops {rows} origin's main added to \
             them since{said}"
        )
    }

    /// Each row the head's own side of a note drops, a line a row.
    fn drops(&self) -> Vec<String> {
        let line = |(note, row): &(String, String)| {
            format!(
                "{} keeps this head's own side, which drops a row origin's main added \
                 since {} was cut: {}",
                super::super::plainly(within(note)),
                short(&self.lender),
                super::super::plainly(row)
            )
        };
        self.rows.iter().map(line).collect()
    }

    /// What the line of a yes says of it: what was lent, and how
    /// far apart the two are. A note left out is called no page.
    fn said(&self) -> String {
        if self.notes.is_empty() {
            return format!("{}, {} apart", self.what(), self.apart());
        }
        let apart = if self.pages.is_empty() {
            "in nothing".to_owned()
        } else {
            format!("only in {}", super::super::plainly(&named(&self.pages)))
        };
        format!("{}; the two are apart {apart}", self.what())
    }

    /// The checks built for it at what the head lands as.
    fn checks(&self) -> Vec<&'static str> {
        let counted = self.own.then_some(COUNTS);
        checks(&self.pages, &self.notes)
            .into_iter()
            .chain(counted)
            .collect()
    }

    /// Whether a folder's note is among what it was lent across.
    fn noted(&self) -> bool {
        !self.notes.is_empty() || self.pages.iter().any(|page| which::note(page))
    }
}

/// Keep `lent` as read by this ask, once.
fn keep(lent: Lent) {
    LENT.with_borrow_mut(|kept| {
        if !kept.contains(&lent) {
            kept.push(lent);
        }
    });
}

/// The tree git merges `lender` with `branched` as, from `base`, in
/// the repository at `repo`, and each file it merges only with a
/// conflict: the tree holds git's marks in such a file.
fn merged(
    repo: &Path,
    (base, lender): (&str, &str),
    branched: &str,
) -> Result<(String, Vec<String>), String> {
    let from = format!("--merge-base={base}");
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["merge-tree", "--write-tree", "-z", "--name-only"])
        .args(["--no-messages", from.as_str(), branched, lender])
        .output()
        .map_err(|error| format!("git couldn't be run: {error}"))?;
    if !matches!(ran.status.code(), Some(0 | 1)) {
        return Err(String::from_utf8_lossy(&ran.stderr).trim().to_owned());
    }
    let said = String::from_utf8_lossy(&ran.stdout);
    let mut words = said.split('\0');
    let tree = words.next().unwrap_or_default().trim().to_owned();
    let clashed = words
        .take_while(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    Ok((tree, clashed))
}

/// The pages in which `head`, cut from `branched` on main, differs
/// from git's merge of `lender`, cut from `base` there, with
/// `branched`, in the repository at `repo`: or why `lender` lends it
/// nothing. `builds` says whether this machine builds the checks that
/// read a page.
fn kept(
    repo: &Path,
    (base, lender): (&str, &str),
    (branched, head): (&str, &str),
    builds: bool,
) -> Result<Vec<String>, String> {
    let git = |asked: &[&str]| crate::git_at(repo, asked);
    let merge = format!(
        "git's merge of {} with {}, this head's base on main,",
        short(lender),
        short(branched)
    );
    if git(&["merge-base", "--is-ancestor", base, branched]).is_err() {
        return Err(format!(
            "its base on main, {}, isn't under this head's, {}",
            short(base),
            short(branched)
        ));
    }
    let unmade = |why: String| format!("{merge} couldn't be read: {}", super::super::plainly(&why));
    let (tree, clashed) = merged(repo, (base, lender), branched).map_err(unmade)?;
    let differs = crate::said_at(
        repo,
        &["diff", "--name-only", "-z", "--no-renames", &tree, head],
    )
    .map_err(unmade)?;
    let mut pages: Vec<String> = clashed.clone();
    for file in differs.split('\0').filter(|file| !file.is_empty()) {
        if !pages.iter().any(|known| known == file) {
            pages.push(file.to_owned());
        }
    }
    if let Some(file) = pages
        .iter()
        .find(|file| !which::page(file) && !which::note(file))
    {
        let how = if clashed.contains(file) {
            "is made only with a conflict in"
        } else {
            "differs from this head's tree in"
        };
        return Err(format!(
            "{merge} {how} {}, which is no page of mycelium's",
            super::super::plainly(file)
        ));
    }
    if let Some(note) = pages.iter().find(|file| which::note(file)) {
        let note = super::super::plainly(note);
        match which::taking_a_note(repo, head) {
            Ok(None) => {}
            Ok(Some(rust)) => {
                return Err(format!(
                    "{merge} differs from this head's tree in {note}, a folder's note, and \
                     {} is read to take one in for the compiler",
                    super::super::plainly(&rust)
                ));
            }
            Err(why) => {
                return Err(format!(
                    "{merge} differs from this head's tree in {note}, a folder's note, and \
                     whether any Rust takes one in couldn't be read: {}",
                    super::super::plainly(&why)
                ));
            }
        }
    }
    if !builds && !pages.is_empty() {
        return Err(format!(
            "{merge} differs from this head's tree in the pages {}, and this machine builds \
             none of the checks that read them",
            super::super::plainly(&named(&pages))
        ));
    }
    Ok(pages)
}

/// Why a gate run for a head cut from `base` isn't the one that
/// would run for a head cut from `branched`, in the repository at
/// `repo`: main moved a file the gate is made of between the two, or
/// git couldn't say.
fn regated(repo: &Path, base: &str, branched: &str) -> Result<(), String> {
    let asked = ["diff", "--name-only", "-z", "--no-renames"];
    let between = [base, branched, "--"];
    let asked = [&asked[..], &between[..], &GATE[..]].concat();
    let moved = crate::said_at(repo, &asked).map_err(|why| {
        format!(
            "what main moved of the gate's own between that head's base and this one's \
             couldn't be read: {}",
            super::super::plainly(&why)
        )
    })?;
    match moved.split('\0').find(|file| !file.is_empty()) {
        None => Ok(()),
        Some(file) => Err(format!(
            "main moved {}, which the gate is made of, between that head's base and this \
             one's",
            super::super::plainly(file)
        )),
    }
}

/// Whether `head` is `lender` made again on `main` with nothing but
/// pages apart, in the repository at `repo`, so that what `lender`
/// passed speaks for it: kept, where it is, as the second step lent.
pub fn recut(repo: &Path, main: &str, lender: &str, head: &str) -> bool {
    let builds = super::super::merged::builds_here();
    step(repo, (main, lender, head), (Vec::new(), false), builds).is_some()
}

/// The base on `main` of `lender`, where `head` is it made again
/// there with nothing but pages apart, in the repository at `repo`:
/// kept then as the second step lent, with the `notes` left out to
/// read the two as one change. Where `own` says the head keeps its
/// own side of those, only notes may be apart, and each row that
/// drops is kept to be said. `builds` says whether this machine
/// builds the checks that read a page.
fn step(
    repo: &Path,
    (main, lender, head): (&str, &str, &str),
    (notes, own): (Vec<String>, bool),
    builds: bool,
) -> Option<String> {
    let base_of = |at: &str| crate::git_at(repo, &["merge-base", main, at]).ok();
    let (base, branched) = (base_of(lender)?, base_of(head)?);
    let pages = kept(repo, (&base, lender), (&branched, head), builds).ok()?;
    if own && !pages.iter().all(|page| which::note(page)) {
        return None;
    }
    let rows = if own {
        dropped(repo, (&base, &branched), head, &notes)?
    } else {
        Vec::new()
    };
    keep(Lent {
        log: None,
        lender: lender.to_owned(),
        pages,
        notes,
        own,
        rows,
    });
    Some(base)
}

/// Each row main added to one of `notes` from `base` to `branched`
/// that `head` lacks there, in the repository at `repo`, as the note
/// and the row: what a head that keeps its own side of a note drops.
/// None where git can't say, so that no row is dropped unsaid.
fn dropped(
    repo: &Path,
    (base, branched): (&str, &str),
    head: &str,
    notes: &[String],
) -> Option<Vec<(String, String)>> {
    let mut rows = Vec::new();
    for note in notes {
        let exact = format!(":(literal){note}");
        let between = [base, branched, "--", exact.as_str()];
        let asked = [&["diff"][..], &SHAPE[..], &between[..]].concat();
        let moved = crate::said_at(repo, &asked).ok()?;
        let added: Vec<&str> = moved
            .lines()
            .skip_while(|line| !line.starts_with("@@"))
            .filter_map(|line| line.strip_prefix('+'))
            .filter(|row| !row.trim().is_empty())
            .collect();
        if added.is_empty() {
            continue;
        }
        // A note the head took away holds none of them.
        let at = format!("{head}:{note}");
        let there = crate::said_at(repo, &["show", at.as_str()]).unwrap_or_default();
        for row in added {
            if !there.lines().any(|line| line == row) {
                rows.push((note.clone(), row.to_owned()));
            }
        }
    }
    Some(rows)
}

/// `files`, each as a path git reads letter for letter.
fn exact(files: &[String]) -> Vec<String> {
    let literal = |file: &String| format!(":(literal){file}");
    files.iter().map(literal).collect()
}

/// The files that differ from `one` to `other` in the repository at
/// `repo`: of the paths `among`, or of them all where none is named.
fn differing(repo: &Path, one: &str, other: &str, among: &[String]) -> Option<Vec<String>> {
    let asked = ["diff", "--name-only", "-z", "--no-renames"];
    let between = [one, other, "--"];
    let paths: Vec<&str> = among.iter().map(String::as_str).collect();
    let said = crate::said_at(repo, &[&asked[..], &between[..], &paths[..]].concat()).ok()?;
    let files = said.split('\0').filter(|file| !file.is_empty());
    Some(files.map(str::to_owned).collect())
}

/// The files the change from `base` to `head` holds, in the
/// repository at `repo`: the folders' notes among them, and the rest.
fn change_of(repo: &Path, base: &str, head: &str) -> Option<(Vec<String>, Vec<String>)> {
    let files = differing(repo, base, head, &[])?;
    Some(files.into_iter().partition(|file| which::note(file)))
}

/// The id of the lines the change from `base` to `head` holds in
/// `files`, in the repository at `repo`, read as a pass's is.
fn id_in(repo: &Path, base: &str, head: &str, files: &[String]) -> Option<String> {
    let exact = exact(files);
    let paths: Vec<&str> = exact.iter().map(String::as_str).collect();
    crate::gits::patch_of(repo, (base, head), &SHAPE, "--verbatim", &paths)
}

/// The notes the change `lender` holds, cut from `base`, where it
/// and the change `head` holds, cut from `branched`, are one change
/// without their notes, in the repository at `repo`; and whether
/// `head` keeps its own side of them. Either `head`'s own change
/// holds no line of any note, so that what lands of each is main's;
/// or each note it holds is one of `lender`'s, and each of those is
/// at `head` as `lender` has it, byte for byte. None where
/// `lender`'s holds no note, where the ids of the rest differ, or
/// where `head` holds a note neither way.
fn left_out(
    repo: &Path,
    (base, lender): (&str, &str),
    (branched, head): (&str, &str),
) -> Option<(Vec<String>, bool)> {
    let (notes, rest) = change_of(repo, base, lender)?;
    let (touched, others) = change_of(repo, branched, head)?;
    let own = !touched.is_empty();
    let id = |from: &str, at: &str, files: &[String]| id_in(repo, from, at, files);
    let one = match (rest.is_empty(), others.is_empty()) {
        (false, false) => id(base, lender, &rest)? == id(branched, head, &others)?,
        // A change of notes alone is one with another only its own side kept.
        (true, true) => own,
        _ => false,
    };
    if notes.is_empty() || !one {
        return None;
    }
    if own {
        let folded = touched.iter().any(|note| !notes.contains(note));
        if folded || !differing(repo, lender, head, &exact(&notes))?.is_empty() {
            return None;
        }
    }
    Some((notes, own))
}

/// The base on `main` of `lender`, where `head` is its change made
/// again there once main took the change's lines out of a folder's
/// note, in the repository at `repo` ([`left_out`]), with nothing
/// but pages apart: kept then as the second step lent, as [`recut`]
/// keeps one.
pub fn unnoted(repo: &Path, main: &str, lender: &str, head: &str) -> Option<String> {
    let base_of = |at: &str| crate::git_at(repo, &["merge-base", main, at]).ok();
    let (base, branched) = (base_of(lender)?, base_of(head)?);
    let left = left_out(repo, (&base, lender), (&branched, head))?;
    let builds = super::super::merged::builds_here();
    step(repo, (main, lender, head), left, builds)
}

/// Each log in `folder` that names itself for the head its run was
/// laid at, another than `commit`, with that head: the newest first,
/// [`LOGS`] at the most.
fn logs(folder: &Path, commit: &str) -> Vec<(String, String)> {
    let mut found: Vec<(SystemTime, String, String)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let log = fs::read_to_string(entry.path()).ok()?;
            let (head, ..) = super::laid(&log)?;
            let whole = head.len() == 40 && head.bytes().all(|letter| letter.is_ascii_hexdigit());
            let its = name == format!("gate-{}.log", super::eight(head));
            let at = entry.metadata().ok()?.modified().ok()?;
            (whole && its && head != commit).then(|| (at, name, head.to_owned()))
        })
        .collect();
    found.sort_by(|one, other| other.0.cmp(&one.0).then_with(|| one.1.cmp(&other.1)));
    found.truncate(LOGS);
    found
        .into_iter()
        .map(|(_, name, head)| (name, head))
        .collect()
}

/// What `commit`, which has no log of its own in `folder` and so is
/// `owed` its gate, is told where a log there lends it one: `passed`
/// says whether a head's own log is a pass of that head's, and
/// `builds` whether this machine builds the checks that read a page.
/// Where none lends, `owed`, and after it each pass there with why it
/// lends nothing, ending on what is then left to do.
pub(super) fn or(
    repo: &Path,
    (commit, main): (&str, &str),
    folder: &Path,
    owed: String,
    passed: &dyn Fn(&str) -> Result<Option<String>, String>,
    builds: bool,
) -> Result<Option<String>, String> {
    let base_of = |at: &str| crate::git_at(repo, &["merge-base", main, at]);
    let Ok(branched) = base_of(commit) else {
        return Err(owed);
    };
    let mut beyond = Vec::new();
    for (log, lender) in logs(folder, commit) {
        let (Ok(Some(told)), Ok(base)) = (passed(&lender), base_of(&lender)) else {
            continue;
        };
        let apart = regated(repo, &base, &branched)
            .and_then(|()| kept(repo, (&base, &lender), (&branched, commit), builds));
        match apart {
            Ok(pages) => {
                let lent = Lent {
                    log: Some(log),
                    lender,
                    pages,
                    notes: Vec::new(),
                    own: false,
                    rows: Vec::new(),
                };
                let said = format!(
                    "{told}; {} has no run of its own and is lent that one: its tree \
                     differs from git's merge of {} with {}, its own base on main, {}{}",
                    short(commit),
                    short(&lent.lender),
                    short(&branched),
                    lent.apart(),
                    built_for(&lent.checks())
                );
                keep(lent);
                return Ok(Some(said));
            }
            Err(why) => beyond.push(format!(
                "{} there is a pass at {}, which lends this head nothing: {why}",
                super::super::plainly(&log),
                short(&lender)
            )),
        }
    }
    if beyond.is_empty() {
        Err(owed)
    } else {
        Err(format!(
            "{owed}; {}; so lay the gate again, at this head",
            beyond.join("; ")
        ))
    }
}

/// The checks built at what a head lands as for the `pages` it is
/// apart in and the `notes` left out of its change's id.
fn checks(pages: &[String], notes: &[String]) -> Vec<&'static str> {
    if pages.is_empty() && notes.is_empty() {
        return Vec::new();
    }
    let reads = !notes.is_empty() || pages.iter().any(|page| which::note(page));
    PAGES.into_iter().chain(reads.then_some(NOTES)).collect()
}

/// What a head is told of the `checks` built for the pages it is
/// apart in, where any are.
fn built_for(checks: &[&str]) -> String {
    if checks.is_empty() {
        String::new()
    } else {
        format!(
            ", which no pass read, so {} are built at what it lands as",
            checks.join(", ")
        )
    }
}

/// `also`, the checks built at what a head lands as, and with them
/// those that read the pages a pass was lent across. The passes kept
/// are settled here first: a second step is lent only by one of
/// `passes`, the commits whose runs this ask stands on.
pub fn with(passes: &[&str], also: &[String]) -> Vec<String> {
    LENT.with_borrow_mut(|kept| {
        kept.retain(|lent| lent.log.is_some() || passes.contains(&lent.lender.as_str()));
        let mut built = also.to_vec();
        for check in kept.iter().flat_map(Lent::checks) {
            if !built.iter().any(|known| known == check) {
                built.push(check.to_owned());
            }
        }
        built
    })
}

/// `said`, the line of a yes, and after it each pass the head was
/// lent and what its writer does next: nothing more where it earned
/// each itself. Each row the head's own side of a note drops is
/// said first, a line a row.
pub fn beside(said: &str) -> String {
    LENT.with_borrow(|kept| {
        for row in kept.iter().flat_map(Lent::drops) {
            eprintln!("merge-net: {row}");
        }
        let lent: Vec<String> = kept.iter().map(Lent::said).collect();
        let unread = if kept.iter().any(Lent::noted) {
            UNREAD
        } else {
            ""
        };
        if lent.is_empty() {
            said.to_owned()
        } else {
            format!(
                "{said}; lent to it, a head made again, from git's merge of an earlier one \
                 with its base on main: {}{unread}; it merges as it stands, and made again \
                 with any other file apart it lays its gate and its second step again",
                lent.join("; and ")
            )
        }
    })
}

/// What a yes's status says after its own words of each pass lent,
/// in `room` letters where that can be: the lender, the gate's log
/// and the pages apart, or how many where their names don't fit or
/// hold a mark GitHub's door refuses (`stamped.rs`), or the lender
/// alone where that doesn't fit either. Nothing where none was lent.
pub(in crate::ready) fn stamped(room: usize) -> String {
    LENT.with_borrow(|kept| {
        let Some(first) = kept.first() else {
            return String::new();
        };
        let mut what: Vec<&str> = kept.iter().filter_map(|lent| lent.log.as_deref()).collect();
        if kept.iter().any(|lent| lent.log.is_none()) {
            what.push("step two");
        }
        let mut pages: Vec<String> = Vec::new();
        for lent in kept {
            for page in lent.pages.iter().chain(&lent.notes) {
                if !pages.contains(page) {
                    pages.push(page.clone());
                }
            }
        }
        let lender = format!(", lent by {}", short(&first.lender));
        let opens = format!("{lender}: {}; apart in ", what.join(", "));
        let names = if pages.is_empty() {
            "nothing".to_owned()
        } else {
            super::super::plainly(&named(&pages))
        };
        let count = match pages.len() {
            1 => "1 page".to_owned(),
            many => format!("{many} pages"),
        };
        let said = [format!("{opens}{names}"), format!("{opens}{count}")];
        let fits = |words: &&String| words.chars().count() <= room && !words.contains(['&', '=']);
        said.iter().find(fits).cloned().unwrap_or(lender)
    })
}

#[cfg(test)]
mod tests;
