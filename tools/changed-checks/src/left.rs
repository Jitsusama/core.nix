//! The checks a change's writers' gate speaks for before its merge,
//! which a run that builds leaves unbuilt.
//!
//! A change to mycelium's crate merges on its writers' gate, which
//! builds the library at the head and runs its tests there
//! (`mycelium/scripts/writers-gate.sh`), and on this program's run,
//! which builds the crate again to run those tests. The list
//! `tools/merge-net/left-to-the-gate.txt` names the checks that do
//! so, and says what building them cost and what they alone show.
//! The gate runs on Intel Linux, so a run for another system leaves
//! none.
//!
//! A run leaves those unbuilt for a change the gate's run speaks for:
//! one that is its commit, moves a path under mycelium/ and none
//! outside it, moves no manifest, lock, build script, toolchain file,
//! cargo configuration, Nix file or file of mycelium/nix/, and adds or removes
//! no line of conditional compilation in the crate's Rust but
//! `#[cfg(test)]`, which the gate and the checks read alike. Each of
//! those can make what a check builds differ from what the gate
//! built, so a change moving one has them built here.
//!
//! The list is read from the change's merge base, so a change can't
//! add a name to the list that judges it. This program reads nothing
//! of the gate, which runs beside it, and of which a lent builder
//! holds no folder: `merge-net ready` holds the gate's pass, and that
//! it built the library (`src/ready/writers.rs` there), and the set
//! laid at each main builds the checks on what merged.
//!
//! A run that builds leaves unbuilt, too, each check main leaves to
//! the net, whatever the change moves (`left/net.rs`).

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

mod net;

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

/// Whether `file` says how the crate is built.
fn builds(file: &str) -> bool {
    let mut parts = file.rsplit('/');
    let name = parts.next().unwrap_or(file);
    BUILDS.contains(&name)
        || file.starts_with(NIX)
        || Path::new(name)
            .extension()
            .is_some_and(|kind| kind == "nix")
        || parts.any(|part| part == CONFIGURED)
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

/// The first of `files`, the paths a change moves, that the gate's
/// run doesn't speak for: one outside the crate's folder, or one
/// that says how the crate is built.
fn unspoken<'a>(files: &[&'a str]) -> Option<&'a str> {
    files
        .iter()
        .copied()
        .find(|file| !file.starts_with(JUDGED) || builds(file))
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
    /// Its run at this commit speaks for them.
    Speaks(String),
}

/// How the gate stands to a change of `files`, that is `commit` where
/// the tree is one, whose lines `diff` gives when asked.
fn weighed(
    files: &[&str],
    commit: Option<&str>,
    diff: impl FnOnce() -> Result<String, String>,
) -> Gate {
    if !files.iter().any(|file| file.starts_with(JUDGED)) {
        return Gate::Unasked;
    }
    let Some(commit) = commit else {
        return Gate::Keeps("the tree holds changes no commit does".to_owned());
    };
    if let Some(file) = unspoken(files) {
        return Gate::Keeps(format!("the change moves {file}"));
    }
    match diff() {
        Ok(diff) => match conditioned(&diff) {
            Some(file) => Gate::Keeps(format!("the change moves a cfg line in {file}")),
            None => Gate::Speaks(commit.get(..12).unwrap_or(commit).to_owned()),
        },
        Err(why) => Gate::Keeps(format!("git couldn't give the change's lines: {why}")),
    }
}

/// `names` as a sentence lists them, and whether they are one or more.
fn listed(names: &[&str]) -> (String, bool) {
    (names.join(", "), names.len() == 1)
}

/// What is said of `names`, checks left to the gate's run at `commit`.
fn said_left(names: &[&str], commit: &str) -> String {
    let (names, one) = listed(names);
    let (spoken, built) = if one {
        ("it", "it is")
    } else {
        ("them", "they are")
    };
    format!(
        "left to the writers' gate: {names}; this change moves only mycelium/, and no \
         manifest, lock, mycelium/nix/ or cfg line, so that gate's run of the library at \
         {commit} speaks for {spoken} before the merge, and {built} built on the merge after it"
    )
}

/// What is said of `names`, listed checks built here all the same.
fn said_kept(names: &[&str], why: &str) -> String {
    let (names, one) = listed(names);
    let are = if one { "is" } else { "are" };
    format!("{names} {are} built here, not left to the writers' gate, since {why}")
}

/// What a run leaves to the writers' gate: the checks its list names
/// at the change's merge base, and how the gate stands to the change,
/// asked of git once and only where a listed check moved.
pub struct Left<'a> {
    root: &'a str,
    base: &'a str,
    commit: Option<&'a str>,
    names: Vec<String>,
    gate: OnceLock<Gate>,
    /// What main leaves to the net, whatever the change moves.
    net: net::Net<'a>,
}

impl<'a> Left<'a> {
    /// What the list at `base` names, for the change from it to the
    /// tree at `root`, which is `commit` where it is one, in a run of
    /// `system`'s checks.
    pub fn read(root: &'a str, base: &'a str, commit: Option<&'a str>, system: &str) -> Self {
        // A base with no such file names none, and so does one git
        // can't read, and so does a run for a system the gate builds
        // nothing for: every check is built.
        let names = (system == GATED)
            .then(|| list_at(root, base, LIST))
            .flatten()
            .map(|text| named(&text))
            .unwrap_or_default();
        Self {
            root,
            base,
            commit,
            names,
            gate: OnceLock::new(),
            net: net::Net::read(root, base, commit),
        }
    }

    /// How the gate stands to the change, by what git says of it.
    fn gate(&self) -> &Gate {
        self.gate.get_or_init(|| {
            let mut asked = vec!["-C", self.root, "diff", "--no-ext-diff", "--no-renames"];
            let ends: Vec<&str> = [self.base].into_iter().chain(self.commit).collect();
            let mut names = asked.clone();
            names.push("--name-only");
            names.extend(&ends);
            let files = match crate::run("git", &names) {
                Ok(files) => files,
                Err(why) => {
                    return Gate::Keeps(format!("git couldn't name what the change moves: {why}"));
                }
            };
            let files: Vec<&str> = files.lines().collect();
            weighed(&files, self.commit, || {
                asked.extend(["--no-color", "--unified=0"]);
                asked.extend(&ends);
                asked.extend(["--", RUST]);
                crate::run("git", &asked)
            })
        })
    }

    /// Those of `moved`, checks a comparison names, that are left to
    /// the net or to the gate; none where neither list names one of
    /// them, which asks git nothing.
    pub fn of(&self, moved: &[&str]) -> Vec<String> {
        let mut left = self.net.of(moved);
        let listed = self.listed(moved);
        if !listed.is_empty() && matches!(self.gate(), Gate::Speaks(_)) {
            left.extend(listed.into_iter().map(str::to_owned));
        }
        left
    }

    /// Those of `moved` the list names, in the order given.
    fn listed<'b>(&self, moved: &[&'b str]) -> Vec<&'b str> {
        moved
            .iter()
            .copied()
            .filter(|name| self.names.iter().any(|listed| listed == name))
            .collect()
    }

    /// `targets`, the checks a run is to build, without those left to
    /// the net or to the gate, saying which are left, or why the
    /// listed ones among them are built here.
    pub fn apart(&self, targets: Vec<String>) -> Vec<String> {
        let targets = self.net.apart(targets);
        let names: Vec<&str> = targets.iter().map(String::as_str).collect();
        let listed = self.listed(&names);
        if listed.is_empty() {
            return targets;
        }
        match self.gate() {
            Gate::Unasked => targets,
            Gate::Keeps(why) => {
                eprintln!("changed-checks: {}", said_kept(&listed, why));
                targets
            }
            Gate::Speaks(commit) => {
                eprintln!("changed-checks: {}", said_left(&listed, commit));
                let left: Vec<String> = listed.into_iter().map(str::to_owned).collect();
                targets
                    .into_iter()
                    .filter(|name| !left.contains(name))
                    .collect()
            }
        }
    }
}

#[cfg(test)]
mod tests;
