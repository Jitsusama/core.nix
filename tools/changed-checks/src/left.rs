//! The checks a change's writers' gate speaks for before its merge,
//! which a run that builds leaves unbuilt.
//!
//! A change to mycelium's crate merges on its writers' gate, which
//! builds the library at the head and runs its tests there, but for
//! a head that moves nothing compiled, whose tests it leaves to the
//! run on the merge (`mycelium/scripts/writers-gate.sh`,
//! `writers-gate-left.sh` beside it), and on this program's run,
//! which builds the crate again to run those tests. The list
//! `tools/merge-net/left-to-the-gate.txt` names the checks that do
//! so, and says what building them cost and what they alone show.
//! The gate runs on Intel Linux, so a run for another system leaves
//! none.
//!
//! A run leaves those unbuilt for a change the gate's run speaks for:
//! one that is its commit, moves a path under mycelium/, none of them
//! a manifest, lock, build script, toolchain file, cargo
//! configuration, Nix file or file of mycelium/nix/, and adds or removes
//! no line of conditional compilation in the crate's Rust but
//! `#[cfg(test)]`, which the gate and the checks read alike. Each of
//! those can make what a check builds differ from what the gate
//! built, so a change moving one has them built here. A path the
//! change moves outside mycelium/ keeps a listed check built here
//! only where it reaches what that check's evaluation read
//! (`left/reach.rs`): no other path can move its derivation.
//!
//! The list is read from the change's merge base, so a change can't
//! add a name to the list that judges it. This program reads nothing
//! of the gate, which runs beside it, and of which a lent builder
//! holds no folder: `merge-net ready` holds the gate's pass, and that
//! it built the library (`src/ready/writers.rs` there), and the set
//! laid at the newest main that moved the crate builds the checks on
//! what merged.
//!
//! A run that builds leaves unbuilt, too, each check main leaves to
//! the net, whatever the change moves (`left/net.rs`), and, where the
//! gate doesn't speak for it, each check main leaves to the merge's
//! own tree with its twin built here (`left/merge.rs`).

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use crate::checks::Derivations;
use crate::reads::touched::LOCK;

mod merge;
mod net;
mod reach;

/// The system the writers' gate builds for.
const GATED: &str = "x86_64-linux";

/// The list of the checks left, as the tree keeps it.
const LIST: &str = "tools/merge-net/left-to-the-gate.txt";

/// The folder whose changes the writers' gate judges.
const JUDGED: &str = "mycelium/";

/// The crate's own Nix, which says how each check builds it.
const NIX: &str = "mycelium/nix/";

/// A file of any of these names says how the crate is built.
const BUILDS: [&str; 5] = [
    "Cargo.toml",
    "Cargo.lock",
    "build.rs",
    "rust-toolchain",
    "rust-toolchain.toml",
];

/// A folder of this name holds cargo's configuration.
const CONFIGURED: &str = ".cargo";

/// What a line of conditional compilation holds.
const CONDITIONS: [&str; 3] = ["cfg(", "cfg!(", "cfg_attr("];

/// The one such line the gate and every check read alike.
const TESTS_ALONE: &str = "#[cfg(test)]";

/// The crate's Rust, as git is asked for its lines.
const RUST: &str = ":(glob)mycelium/**/*.rs";

/// The checks a list of `text` names: a line each, with blank lines
/// and those opening `#` passed over.
pub fn named(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Whether `file` is a Nix file, by its name.
fn nix(file: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|kind| kind == "nix")
}

/// Whether `file` says how the crate is built.
fn builds(file: &str) -> bool {
    let mut parts = file.rsplit('/');
    let name = parts.next().unwrap_or(file);
    BUILDS.contains(&name)
        || file.starts_with(NIX)
        || nix(file)
        || parts.any(|part| part == CONFIGURED)
}

/// Whether `file` can part an optimised or a static build of the
/// crate's tests from a debug one: the flake's lock, or one that
/// says how the crate is built, a Nix file outside the crate's
/// folder aside, which says so of every build alike.
fn parts(file: &str) -> bool {
    file == LOCK || (builds(file) && (file.starts_with(JUDGED) || !nix(file)))
}

/// The list `path` names at `base` in the repository at `root`, where
/// git reads one. What git says of a base that holds none, as each
/// before the list is, is kept off this run's standard error.
pub fn list_at(root: &str, base: &str, path: &str) -> Option<String> {
    let list = format!("{base}:{path}");
    let read = Command::new("git")
        .args(["-C", root, "cat-file", "blob", &list])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    read.status
        .success()
        .then(|| String::from_utf8_lossy(&read.stdout).into_owned())
}

/// The first of `files`, the paths a change moves, that is the
/// crate's and says how it is built, which the gate's run doesn't
/// speak for.
fn unspoken<'a>(files: &[&'a str]) -> Option<&'a str> {
    files
        .iter()
        .copied()
        .find(|file| file.starts_with(JUDGED) && builds(file))
}

/// Whether `line`, one a change adds or removes, is of conditional
/// compilation other than for tests alone.
fn conditions(line: &str) -> bool {
    line.trim() != TESTS_ALONE && CONDITIONS.iter().any(|word| line.contains(word))
}

/// The file a header `line` of a diff names after `opens`, where it
/// names one: git writes `/dev/null` for the side a file isn't on.
fn headed<'a>(line: &'a str, opens: &str) -> Option<&'a str> {
    let named = line.strip_prefix(opens)?;
    (named != "/dev/null").then(|| named.get(2..).unwrap_or(named))
}

/// The first file of `diff`, git's of a change with no line of
/// context, in which the change adds or removes a line of conditional
/// compilation. A line opening `---` or `+++` is a header only before
/// a file's first hunk, and a removed or added line after it.
fn conditioned(diff: &str) -> Option<&str> {
    let (mut file, mut heading) = ("", false);
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            heading = true;
        } else if line.starts_with("@@") {
            heading = false;
        } else if heading {
            let named = headed(line, "--- ").or_else(|| headed(line, "+++ "));
            file = named.unwrap_or(file);
        } else if line.starts_with(['+', '-']) && conditions(line.get(1..).unwrap_or_default()) {
            return Some(file);
        }
    }
    None
}

/// How the writers' gate stands to a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    /// It judges none of it: the change moves nothing under mycelium/.
    Unasked,
    /// Its run doesn't speak for the listed checks, and why.
    Keeps(String),
    /// Its run at this commit speaks for the crate's lines, and so
    /// for each listed check nothing else the change moves reaches.
    Speaks(String),
}

/// How a change stands to the checks the lists name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weighed {
    /// How the writers' gate stands to it.
    gate: Gate,
    /// Why each check left to the merge's own tree is built here all
    /// the same, where it is.
    whole: Option<String>,
}

/// How a change of `files` stands, that is `commit` where the tree is
/// one, whose lines `diff` gives when asked.
fn weighed(
    files: &[&str],
    commit: Option<&str>,
    diff: impl FnOnce() -> Result<String, String>,
) -> Weighed {
    let asked = files.iter().any(|file| file.starts_with(JUDGED));
    let Some(commit) = commit else {
        let why = "the tree holds changes no commit does".to_owned();
        let gate = if asked {
            Gate::Keeps(why.clone())
        } else {
            Gate::Unasked
        };
        return Weighed {
            gate,
            whole: Some(why),
        };
    };
    let moves = |file: &str| format!("the change moves {file}");
    let parted = files
        .iter()
        .copied()
        .find(|file| parts(file) || *file == merge::LIST)
        .map(moves);
    if !asked {
        return Weighed {
            gate: Gate::Unasked,
            whole: parted,
        };
    }
    if let Some(file) = unspoken(files) {
        return Weighed {
            gate: Gate::Keeps(moves(file)),
            whole: parted,
        };
    }
    let kept = match diff() {
        Ok(diff) => conditioned(&diff).map(|file| format!("the change moves a cfg line in {file}")),
        Err(why) => Some(format!("git couldn't give the change's lines: {why}")),
    };
    let speaks = Gate::Speaks(commit.get(..12).unwrap_or(commit).to_owned());
    Weighed {
        gate: kept.clone().map_or(speaks, Gate::Keeps),
        whole: parted.or(kept),
    }
}

/// `names` as a sentence lists them, and whether they are one or more.
fn listed(names: &[&str]) -> (String, bool) {
    (names.join(", "), names.len() == 1)
}

/// What is said of `names`, checks left to the gate's run at `commit`,
/// where the change moves nothing outside the crate's folder, or was
/// judged from `head` to move nothing there that reaches them.
fn said_left(names: &[&str], commit: &str, head: Option<&str>) -> String {
    let (names, one) = listed(names);
    let (spoken, built, read) = if one {
        ("it", "it is", "it")
    } else {
        ("them", "they are", "they")
    };
    let moved = head.map_or_else(
        || {
            "this change moves only mycelium/, and no manifest, lock, mycelium/nix/ or cfg line"
                .to_owned()
        },
        |head| {
            format!(
                "this change moves no manifest, lock, mycelium/nix/ or cfg line under \
                 mycelium/, and nothing outside it that {read} read at {head}"
            )
        },
    );
    format!(
        "left to the writers' gate: {names}; {moved}, so that gate's run at {commit} speaks \
         for {spoken} before the merge, by the library's tests or, for a head that moves \
         nothing compiled, by leaving them to the merge, and {built} built on the merge after it"
    )
}

/// What is said of `names`, listed checks built here all the same.
fn said_kept(names: &[&str], why: &str) -> String {
    let (names, one) = listed(names);
    let are = if one { "is" } else { "are" };
    format!("{names} {are} built here, not left to the writers' gate, since {why}")
}

/// `kept`, checks each with why it is built here, as runs of checks
/// that follow one another with one why.
fn by_why<'b, 'c>(kept: &'c [(&'b str, String)]) -> Vec<(&'c str, Vec<&'b str>)> {
    let mut runs: Vec<(&str, Vec<&str>)> = Vec::new();
    for (name, why) in kept {
        match runs.last_mut() {
            Some((last, names)) if *last == why.as_str() => names.push(*name),
            _ => runs.push((why.as_str(), vec![*name])),
        }
    }
    runs
}

/// What a run does with the checks the lists name, among those it is
/// to build.
#[derive(Debug, Default, PartialEq, Eq)]
struct Sorted<'b> {
    /// Those left to the writers' gate.
    spoken: Vec<&'b str>,
    /// The commit whose run of the gate speaks for them, where it
    /// speaks for any.
    at: Option<String>,
    /// Those its list names that are built here, each with why.
    kept: Vec<(&'b str, String)>,
    /// Those left to the merge's own tree, each with its twin.
    merged: Vec<(&'b str, String)>,
    /// Those that list names that are built here, each with why.
    whole: Vec<(&'b str, String)>,
}

impl Sorted<'_> {
    /// Whether the run leaves `name` unbuilt.
    fn leaves(&self, name: &str) -> bool {
        self.spoken.contains(&name) || self.merged.iter().any(|(left, _)| *left == name)
    }
}

/// What a run leaves to the writers' gate and to the merge's own
/// tree: the checks each list names at the change's merge base, and
/// how the change stands to them, asked of git once and only where a
/// listed check moved.
pub struct Left<'a> {
    root: &'a str,
    base: &'a str,
    commit: Option<&'a str>,
    names: Vec<String>,
    /// The checks left to the merge's own tree, each with its twin.
    merge: Vec<net::Pair>,
    /// The paths the change moves, and how it stands by them.
    weighed: OnceLock<(Vec<String>, Weighed)>,
    /// What the change moves outside the crate's folder.
    outside: reach::Outside<'a>,
    /// What main leaves to the net, whatever the change moves.
    net: net::Net<'a>,
}

impl<'a> Left<'a> {
    /// What the lists at `base` name, for the change from it to the
    /// tree at `root`, which is `commit` where it is one, in a run of
    /// `system`'s checks, judged from the head `recorded` is of where
    /// a record stands.
    pub fn read(
        root: &'a str,
        base: &'a str,
        commit: Option<&'a str>,
        system: &'a str,
        recorded: Option<&'a (String, Derivations)>,
    ) -> Self {
        // A base with no such file names none, and so does one git
        // can't read, and so does a run for a system the gate builds
        // nothing for: every check is built.
        let names = (system == GATED)
            .then(|| list_at(root, base, LIST))
            .flatten()
            .map(|text| named(&text))
            .unwrap_or_default();
        let head = recorded.map(|(head, _)| head.as_str());
        Self {
            root,
            base,
            commit,
            names,
            merge: merge::read(root, base, system),
            weighed: OnceLock::new(),
            outside: reach::Outside::of(root, system, commit, head),
            net: net::Net::read(root, base, commit),
        }
    }

    /// The paths the change moves and how it stands by them, by what
    /// git says of it.
    fn weighed(&self) -> &(Vec<String>, Weighed) {
        self.weighed.get_or_init(|| {
            let mut asked = vec!["-C", self.root, "diff", "--no-ext-diff", "--no-renames"];
            let ends: Vec<&str> = [self.base].into_iter().chain(self.commit).collect();
            let mut names = asked.clone();
            names.push("--name-only");
            names.extend(&ends);
            let files = match crate::run("git", &names) {
                Ok(files) => files,
                Err(why) => {
                    let why = format!("git couldn't name what the change moves: {why}");
                    let gate = Gate::Keeps(why.clone());
                    let whole = Some(why);
                    return (Vec::new(), Weighed { gate, whole });
                }
            };
            let weighed = weighed(&files.lines().collect::<Vec<_>>(), self.commit, || {
                asked.extend(["--no-color", "--unified=0"]);
                asked.extend(&ends);
                asked.extend(["--", RUST]);
                crate::run("git", &asked)
            });
            (files.lines().map(str::to_owned).collect(), weighed)
        })
    }

    /// Those of `moved` the gate's list names, in the order given.
    fn listed<'b>(&self, moved: &[&'b str]) -> Vec<&'b str> {
        moved
            .iter()
            .copied()
            .filter(|name| self.names.iter().any(|listed| listed == name))
            .collect()
    }

    /// The twin built in the place of `name`, where main leaves it to
    /// the merge's own tree.
    fn twin(&self, name: &str) -> Option<&str> {
        let pair = self.merge.iter().find(|pair| pair.left == name)?;
        Some(&pair.twin)
    }

    /// What the run does with those of `names`, checks it is to build,
    /// that a list names; nothing where none names one of them, which
    /// asks git nothing.
    fn sorted<'b>(&self, names: &[&'b str]) -> Sorted<'b> {
        let mut sorted = Sorted::default();
        let listed = self.listed(names);
        if listed.is_empty() && !names.iter().any(|name| self.twin(name).is_some()) {
            return sorted;
        }
        let (files, weighed) = self.weighed();
        let speaks = |name: &str| {
            matches!(weighed.gate, Gate::Speaks(_)) && self.names.iter().any(|one| one == name)
        };
        for name in listed {
            match &weighed.gate {
                Gate::Unasked => {}
                Gate::Keeps(why) => sorted.kept.push((name, why.clone())),
                Gate::Speaks(commit) => match self.outside.keeps(name, files) {
                    None => {
                        sorted.spoken.push(name);
                        sorted.at = Some(commit.clone());
                    }
                    Some(why) => sorted.kept.push((name, why)),
                },
            }
        }
        for &name in names {
            let Some(twin) = self.twin(name).filter(|_| !sorted.spoken.contains(&name)) else {
                continue;
            };
            // A twin left to the gate is built by no run before the
            // merge, so the check it stands for is built here.
            let unbuilt = speaks(twin) && self.outside.keeps(twin, files).is_none();
            let why = weighed.whole.clone().or_else(|| {
                unbuilt.then(|| format!("its twin {twin} is left to the writers' gate"))
            });
            match why {
                Some(why) => sorted.whole.push((name, why)),
                None => sorted.merged.push((name, twin.to_owned())),
            }
        }
        sorted
    }

    /// Those of `moved`, checks a comparison names, that are left to
    /// the net, to the gate or to the merge's own tree; none where no
    /// list names one of them, which asks git nothing.
    pub fn of(&self, moved: &[&str]) -> Vec<String> {
        let mut left = self.net.of(moved);
        let rest: Vec<&str> = moved
            .iter()
            .copied()
            .filter(|name| !left.iter().any(|one| one == name))
            .collect();
        let sorted = self.sorted(&rest);
        left.extend(
            rest.iter()
                .filter(|name| sorted.leaves(name))
                .map(|name| (*name).to_owned()),
        );
        left
    }

    /// `targets`, the checks a run is to build, without those left to
    /// the net, to the gate or to the merge's own tree, saying which
    /// are left, or why the listed ones among them are built here.
    pub fn apart(&self, targets: Vec<String>) -> Vec<String> {
        let targets = self.net.apart(targets);
        let names: Vec<&str> = targets.iter().map(String::as_str).collect();
        let sorted = self.sorted(&names);
        for (why, kept) in by_why(&sorted.kept) {
            eprintln!("changed-checks: {}", said_kept(&kept, why));
        }
        if let Some(commit) = &sorted.at {
            let said = said_left(&sorted.spoken, commit, self.outside.head());
            eprintln!("changed-checks: {said}");
        }
        for (name, why) in &sorted.whole {
            eprintln!("changed-checks: {}", net::said_kept(name, why));
        }
        for (name, twin) in &sorted.merged {
            println!("changed-checks: {}", merge::said_left(name, twin));
        }
        let built = targets.iter().filter(|name| !sorted.leaves(name));
        built.cloned().collect()
    }
}

#[cfg(test)]
mod tests;
