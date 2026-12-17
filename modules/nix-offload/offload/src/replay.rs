//! `there --changed` checking a change on a main a lent builder keeps
//! evaluated, when neither keeps its own base. From 13:40 to 17:40 on 12
//! November, 100 of 211 runs evaluated their base, a median 397 s each, and
//! took 1,156 s against 812 s for the rest; 81 of those bases had merged
//! under 6 minutes before, while keep-main takes 11 to keep one. So the
//! change is replayed, commit by commit, onto the newest main a builder
//! keeps, and that is what runs: the same patch on a base whose checks need
//! no evaluating. `merge-net ready` takes its pass for the change as it
//! takes any earlier pass of it, by its subjects, its files and its patch
//! id, where main has moved none of its files since.
//!
//! A change isn't replayed when main moved, between the two bases, a file
//! beside the change's in a folder it touches, or one that reaches every
//! check, since the pass could then say something of the change it
//! wouldn't say on its own base; nor when it holds a merge, or a commit
//! doesn't apply cleanly. Going back, a move in a crate the change's
//! crates read, or are read by, is beside it too, as ready counts it
//! (modules/crate-reach), since ready refuses a pass over one; and so is
//! a module main listed, or took off its list, that a line of the change
//! names, since the older main lists it otherwise. A file the
//! change touches itself is enough applied cleanly onto a newer main, and onto an older one when ready
//! reads its lines apart: 49 of main's 200 merges before 18:30 on 12
//! November moved the checks' descriptions, then one table, which most
//! changes touched too; each is a file of its own now, at the top's
//! second level, so another check's description is never beside a
//! change's. It then runs on its own base, as it would have.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate_reach::Crates;

use crate::archived::Apart;
use crate::there;

/// What a lent builder is asked, to list what its changed-checks keeps:
/// each base's checks as `<base>-<system>.json`, then each tree's as
/// `trees/<tree>-<system>.json`. A builder keeping no tree yet still lists
/// its bases.
pub const LISTING: &str = "d=\"${XDG_CACHE_HOME:-$HOME/.cache}/changed-checks\"; ls \"$d\" && \
     { ls \"$d/trees\" 2>/dev/null | sed 's|^|trees/|'; true; }";

/// How far back along main a kept base is looked for. keep-main keeps a
/// head every 11 minutes or so, and main merges about one a minute at its
/// busiest, so a kept one is never this far back while it runs.
const LOOKS_BACK: &str = "300";

/// Files whose move on main reaches every check. The lists of modules
/// flake.nix reads from beside it are none of them: until 17 December
/// they were lines of flake.nix, and a module listed on main sent each
/// gate after it to evaluating every check until a main past it was
/// kept. A check reads a list only where what it builds reads that
/// output, so a list main moved refuses no replay by being moved: a
/// file at the top is beside the change only where the change moved it
/// too, and then its lines are read apart (`APART`). Going back, the
/// change is so checked on a main from before the module was listed,
/// as one cut from that main would be; one that names the module is
/// not (`names_a_listing`). The `lib` outputs, lines of flake.nix until
/// that day too, are read from a file beside it as the lists are, and
/// held as they are: an output is its name and what it gives, as a
/// module's line is. Every check reads that file, the checks' names
/// being read through `self.lib`, and it is still none of these: an
/// output main gave changes nothing that a change which doesn't name
/// it builds.
const EVERYWHERE: [&str; 3] = ["flake.nix", "flake.lock", "checks.nix"];

/// Files `merge-net ready` reads line by line, besides each folder's
/// `checks.nix`, so a change to one stands apart from main's: the lists
/// of modules among them, which most changes adding a module touch,
/// and the `lib` outputs, which each change adding one does.
const APART: [&str; 6] = [
    "darwin-modules.nix",
    "examples/laptop.nix",
    "home-modules.nix",
    "lib-outputs.nix",
    "modules/quickshell/checks/imports.nix",
    "nixos-modules.nix",
];

/// The files flake.nix reads from beside it, the lists of modules and
/// the `lib` outputs, each with the output it gives.
const BESIDE_THE_FLAKE: [(&str, &str); 4] = [
    ("darwin-modules.nix", "darwinModules"),
    ("home-modules.nix", "homeModules"),
    ("lib-outputs.nix", "lib"),
    ("nixos-modules.nix", "nixosModules"),
];

/// A module main listed, or took off its list, between `onto` and `base`
/// in a list among `moved`, which a line the change to `commit` adds
/// names, as `homeModules.zsh` or, as the lists hand one module to
/// another, `inherit (self.homeModules) zsh;` written on one line; or
/// a `lib` output main gave or took away there, as `lib.clippy`, whose
/// name may end its line where what it gives is long.
/// Replayed back onto `onto`, such a change
/// is checked where the module isn't listed as its own base lists it,
/// and fails or passes for that alone. Until 17 December a list was
/// lines of flake.nix, so any listing sent the change to its own base.
/// `git` answers in a repository apart from the tree's own, and a diff
/// it can't give is said with the file and the commits it was of: a
/// clone made without its files' contents can give none, and the reason
/// has to say which lines went unread (council on pull 13765, F72).
fn names_a_listing(
    git: impl Fn(&[&str]) -> Option<String>,
    moved: &[String],
    (onto, base, commit): (&str, &str, &str),
) -> Result<Option<String>, String> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let lines = |from: &str, to: &str, file: Option<&str>| {
        // The patch is read as text, so no program or colour a config
        // names may make it, and nothing may have a list told as
        // binary, with no lines. The repository apart reads none of the
        // tree's config or attributes; these hold whatever answers.
        let mut asked = vec!["diff", "--no-ext-diff", "--no-textconv", "--no-color"];
        // Nor is a folder with a repository of its own entered: told
        // `diff.submodule=diff`, a second git makes its patch inside it,
        // by that repository's config. Until 17 December this also said
        // `--ignore-submodules=all`, which didn't keep git out where the
        // repository took a file's place and, with this word said, no
        // case could miss (councils on pulls 13765 and 14057).
        asked.extend(["--submodule=short", "--text", "--no-renames"]);
        asked.extend(["--unified=0", from, to]);
        asked.extend(file.into_iter().flat_map(|file| ["--", file]));
        git(&asked).ok_or_else(|| {
            // Nothing here fetches what a clone lacks; the same diff by
            // hand does (git 2.56.1, 17 December), so the reason gives it:
            // with the file named from the top, since typed in a folder
            // below it a bare name matches nothing and fetches nothing,
            // and with no program a config names, since it's typed in
            // the tree (council on pull 14057, F24 and F30).
            let (what, of) = match file {
                Some(file) => (format!("of {file} that moved"), format!(" -- :/{file}")),
                None => ("the change adds,".to_owned(), String::new()),
            };
            format!(
                "git couldn't read the lines {what} from {from} to {to}; where the clone \
                 was made without its files' contents, `git diff --no-ext-diff \
                 --no-textconv {from} {to}{of}` by hand fetches them"
            )
        })
    };
    let mut listed = Vec::new();
    for (file, output) in BESIDE_THE_FLAKE {
        if !moved.iter().any(|moved| moved == file) {
            continue;
        }
        let list = lines(onto, base, Some(file))?;
        listed.extend(
            moved_lines(&list)
                .into_iter()
                .filter_map(|line| line.strip_prefix(['+', '-']))
                .map(str::trim)
                .filter_map(|line| {
                    let opens = line.split_once(" = ").map(|(name, _)| name);
                    opens.or_else(|| line.strip_suffix(" ="))
                })
                .filter(|name| !name.is_empty() && name.chars().all(is_name))
                .map(|name| (output, name.to_owned())),
        );
    }
    if listed.is_empty() {
        return Ok(None);
    }
    let change = lines(base, commit, None)?;
    let added: Vec<&str> = moved_lines(&change)
        .into_iter()
        .filter(|line| line.starts_with('+'))
        .collect();
    // A name ends where a character a name can't hold follows, so
    // `homeModules.guide` isn't named where only `guide-stick` is.
    let names = |line: &str, name: &str| {
        line.match_indices(name)
            .any(|(at, _)| !line[at + name.len()..].starts_with(is_name))
    };
    // `inherit (self.homeModules) one two;` hands each word up to the `;`.
    let inherits = |line: &str, output: &str, name: &str| {
        let from = format!("{output})");
        line.match_indices(&from).any(|(at, _)| {
            let handed = line[at + from.len()..]
                .split(';')
                .next()
                .unwrap_or_default();
            handed.split_whitespace().any(|word| word == name)
        })
    };
    Ok(listed.into_iter().find_map(|(output, name)| {
        let dotted = format!("{output}.{name}");
        added
            .iter()
            .any(|line| names(line, &dotted) || inherits(line, output, &name))
            .then_some(dotted)
    }))
}

/// The lines `patch` adds or takes away, each with its sign. A file's
/// two header lines are told by where they sit, before its first `@@`,
/// and not by how they begin: a line of Nix that opens `++` at the
/// margin, as nixfmt writes a joined list, is added as `+++ …`.
fn moved_lines(patch: &str) -> Vec<&str> {
    let mut within = false;
    patch
        .lines()
        .filter(|line| {
            if line.starts_with("diff --git ") {
                within = false;
            } else if line.starts_with("@@") {
                within = true;
            }
            within && line.starts_with(['+', '-'])
        })
        .collect()
}

/// Whether a move of `file` on main reaches no check of a change that
/// leaves the list's rule as it is. The net's quarantine list, which the
/// net, changed-checks and run-subtests read from main and merge-net's
/// package leaves out of its source, is read by one build alone, the check
/// holding each of its files to the rule, which main's own run passed: on
/// 16 November a move to it sent a gate back to evaluating every check.
fn reaches_none(file: &str) -> bool {
    quarantine_list::holds_list(file)
}

/// Who wrote and committed a commit, and when, given again as they were,
/// so the same change replayed onto the same main is the same commit, and
/// a pass kept for it is found again.
const PEOPLE: [&str; 6] = [
    "GIT_AUTHOR_NAME",
    "GIT_AUTHOR_EMAIL",
    "GIT_AUTHOR_DATE",
    "GIT_COMMITTER_NAME",
    "GIT_COMMITTER_EMAIL",
    "GIT_COMMITTER_DATE",
];

/// A change replayed onto a kept base: the commit that runs, and the base.
#[derive(Debug, PartialEq, Eq)]
pub struct Replayed {
    pub commit: String,
    pub onto: String,
}

/// The bases whose checks for `system` a builder's `listing` keeps.
pub fn kept_in(listing: &str, system: &str) -> HashSet<String> {
    let ending = format!("-{system}.json");
    listing
        .lines()
        .filter_map(|name| name.trim().strip_suffix(&ending))
        .filter(|base| base.len() == 40 && base.chars().all(|c| c.is_ascii_hexdigit()))
        .map(str::to_owned)
        .collect()
}

/// The trees whose checks for `system` a builder's `listing` keeps.
pub fn trees_kept_in(listing: &str, system: &str) -> HashSet<String> {
    let trees = listing
        .lines()
        .filter_map(|name| name.trim().strip_prefix("trees/"))
        .fold(String::new(), |mut trees, name| {
            trees.push_str(name);
            trees.push('\n');
            trees
        });
    kept_in(&trees, system)
}

/// `base` and the commits of main's `theirs` as far back as a kept base is
/// looked for, whichever hold a tree in `trees`, in the git tree `top`:
/// changed-checks keeps a run's checks by its tree too (its `by_tree.rs`),
/// so a builder evaluates none of a commit holding a tree it kept. The
/// train lands each candidate as a commit holding the candidate's tree,
/// which no builder had kept by commit.
pub fn kept_by_tree(
    top: &Path,
    base: &str,
    theirs: &str,
    trees: &HashSet<String>,
) -> HashSet<String> {
    if trees.is_empty() {
        return HashSet::new();
    }
    let git = |arguments: &[&str]| there::git_with(top, arguments, None, &[]);
    let along = git(&[
        "log",
        "--first-parent",
        "-n",
        LOOKS_BACK,
        "--format=%H %T",
        theirs,
    ]);
    let own = git(&["log", "-n", "1", "--format=%H %T", base]);
    along
        .into_iter()
        .chain(own)
        .flat_map(|listed| {
            listed
                .lines()
                .filter_map(|line| line.split_once(' '))
                .filter(|(_, tree)| trees.contains(tree.trim()))
                .map(|(commit, _)| commit.to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Why a change touching `change` can't be checked on a base that differs
/// from its own by `moved`, or none: a file reaching every check moved, or
/// one beside the change's in a folder it touches, unless no build reads
/// it. A file the change
/// touches itself is enough applied cleanly going `forward`, onto a main
/// holding its own base; going back, only one whose lines `merge-net
/// ready` reads apart is, since ready refuses a pass of the rest over it,
/// and no file of a crate `crates` says the change's reach or are reached
/// by, which ready counts as shared however far apart their folders lie.
pub fn refusal(
    moved: &[String],
    change: &[String],
    forward: bool,
    crates: &Crates,
) -> Option<String> {
    if let Some(file) = quarantine_list::judged_anew(change, moved) {
        return Some(format!(
            "{file} holds the quarantine list, and how it's judged moved on the other side, \
             so it's judged again rather than carried"
        ));
    }
    let moved: Vec<String> = moved
        .iter()
        .filter(|file| !reaches_none(file))
        .cloned()
        .collect();
    if let Some(file) = moved
        .iter()
        .find(|file| EVERYWHERE.contains(&file.as_str()))
    {
        return Some(format!("main moved {file}, which every check reads"));
    }
    if !forward && let Some(file) = crates.beside(change, &moved).first() {
        return Some(format!(
            "main moved {file}, in a crate the change's crates read or are read by"
        ));
    }
    let touched: HashSet<&str> = change.iter().map(|file| folder(file)).collect();
    moved
        .iter()
        .filter(|file| touched.contains(folder(file)))
        .find(|file| !(change.contains(*file) && (forward || read_apart(file))))
        .map(|file| format!("main moved {file}, beside what the change touches"))
}

/// Whether `merge-net ready` reads `file`'s lines apart, taking a pass of a
/// change to it over main's own lines in it: a folder's checks, and the
/// lists every module or case is named in.
fn read_apart(file: &str) -> bool {
    APART.contains(&file) || file.ends_with("/checks.nix")
}

/// The folder a file's change stays within: its first two folders, such as
/// `modules/nix-offload`, or the file itself at the top or one below.
fn folder(file: &str) -> &str {
    match file.match_indices('/').nth(1) {
        Some((at, _)) => &file[..at],
        None => file,
    }
}

/// `commit`'s change from `base` replayed onto the newest commit of
/// `theirs` whose checks `kept` holds, in the git tree `top`; none when
/// `base` is kept itself, or is `commit`, as a run keeping main's head
/// asks, since an empty change replayed is only the older head, which
/// would be kept in its place; why not when it can't be. Each commit keeps its
/// author, committer and message, so the same change onto the same base
/// is the same commit each time, and keeps the subjects `ready` finds an
/// earlier pass of it by.
pub fn replayed(
    top: &Path,
    base: &str,
    commit: &str,
    theirs: &str,
    kept: &HashSet<String>,
    scratch: &Path,
) -> Result<Option<Replayed>, String> {
    if kept.contains(base) || base == commit {
        return Ok(None);
    }
    let git = |arguments: &[&str]| there::git_with(top, arguments, None, &[]);
    let onto = git(&["rev-list", "--first-parent", "-n", LOOKS_BACK, theirs])
        .unwrap_or_default()
        .lines()
        .find(|head| kept.contains(*head))
        .map(str::to_owned)
        .ok_or("no lent builder keeps a recent main evaluated")?;
    let change = format!("{base}..{commit}");
    if !git(&["rev-list", "--merges", &change])
        .ok_or("git couldn't list the change's commits")?
        .is_empty()
    {
        return Err("the change holds a merge".to_owned());
    }
    // What moved, and the lines of it, are read in a repository apart,
    // from its top: in the tree's own, a run begun in a folder below the
    // top reads a file's name from there and, told `diff.relative`, names
    // only what moved under it, so a list went unseen and the change
    // went back unrefused (council on pull 14057, F13).
    let apart = Apart::new(top, scratch).map_err(|why| format!("the tree {why}"))?;
    let read = |arguments: &[&str]| apart.said(arguments, &[]).ok();
    let names = |from: &str, to: &str| {
        read(&["diff", "--no-renames", "--name-only", from, to])
            .map(|names| names.lines().map(str::to_owned).collect::<Vec<_>>())
            .ok_or("git couldn't say what moved")
    };
    let forward = git(&["merge-base", "--is-ancestor", base, &onto]).is_some();
    // Only a replay back can miss a move ready counts, so only one asks
    // git which crates read which.
    let crates = if forward {
        Crates::default()
    } else {
        Crates::at(top, commit)
    };
    let moved = names(&onto, base)?;
    if !forward && let Some(name) = names_a_listing(read, &moved, (&onto, base, commit))? {
        return Err(format!(
            "main listed {name}, or took it off its list, and the change names it"
        ));
    }
    if let Some(why) = refusal(&moved, &names(base, commit)?, forward, &crates) {
        return Err(why);
    }
    let commits = git(&["rev-list", "--reverse", &change]).unwrap_or_default();
    let mut parent = onto.clone();
    for each in commits.lines() {
        parent = applied(&apart, each, &parent)?;
    }
    Ok(Some(Replayed {
        commit: parent,
        onto,
    }))
}

/// `commit` applied onto `parent` as a commit of its own, by the same
/// people, at the same times, with the same message. It's merged, read
/// and made in `apart`, never in the tree's own repository, whose config
/// and attributes name programs git would start for each. Only a merge
/// git ends with 1, as it does one whose sides conflict, is said not to
/// apply: any other end is git failing, which a conflict would hide.
fn applied(apart: &Apart, commit: &str, parent: &str) -> Result<String, String> {
    let git = |arguments: &[&str], vars: &[(&str, &str)]| apart.said(arguments, vars).ok();
    let short = commit.get(..12).unwrap_or(commit);
    let merged_base = format!("{commit}^");
    let tree = apart
        .said(
            &[
                "merge-tree",
                "--write-tree",
                "--merge-base",
                &merged_base,
                parent,
                commit,
            ],
            &[],
        )
        .map_err(|code| match code {
            Some(1) => format!("{short} doesn't apply cleanly"),
            Some(code) => format!("git couldn't merge {short}, ending with {code}"),
            None => format!("git couldn't merge {short}, ended by a signal"),
        })?;
    let tree = tree.lines().next().unwrap_or_default().to_owned();
    let said = git(
        &[
            "show",
            "-s",
            "--format=%an%x00%ae%x00%aI%x00%cn%x00%ce%x00%cI",
            commit,
        ],
        &[],
    )
    .ok_or_else(|| format!("{short} couldn't be read"))?;
    let people: Vec<(&str, &str)> = PEOPLE.into_iter().zip(said.split('\0')).collect();
    if people.len() != PEOPLE.len() {
        return Err(format!("{short}'s people couldn't be read"));
    }
    let message = git(&["show", "-s", "--format=%B", commit], &[])
        .ok_or_else(|| format!("{short}'s message couldn't be read"))?;
    let file = apart.file("message");
    fs::write(&file, format!("{message}\n"))
        .map_err(|error| format!("{short}'s message couldn't be kept: {error}"))?;
    git(
        &[
            "commit-tree",
            &tree,
            "-p",
            parent,
            "-F",
            &file.to_string_lossy(),
        ],
        &people,
    )
    .ok_or_else(|| format!("{short} couldn't be committed again"))
}

#[cfg(test)]
mod tests;
