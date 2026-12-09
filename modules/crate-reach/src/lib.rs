//! Which Rust crates read which, by their manifests' path dependencies,
//! so the gate counts what main moved in a crate a branch's crate reads,
//! or one that reads it, as shared, though neither side changed the
//! other's files. A crate builds as one, so two files of the same crate
//! are shared too.
//!
//! On 12 November #3572 changed daemon-serve after its gate ran, while
//! main gained secret-asks's use of it, and #3613 changed slack's daemon
//! after its gate ran, while main moved daemon-serve, which slack reads.
//! Both merged with no run of their own, as main had moved none of their
//! files, and main stopped compiling.
//!
//! It's a library both `merge-net ready` and `nix-offload there
//! --changed`'s replay read, so a change is replayed onto an older main
//! only where ready would take its pass. On 16 November the replay judged
//! by folder alone: it put a change to modules/programs, which reads
//! modules/repos, back onto a main before 17 repos files moved, and ready
//! refused each pass, about 12 minutes a run, until a kept main held them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// Each crate, by its folder, and the crates it reads.
#[derive(Debug, Default)]
pub struct Crates {
    reads: BTreeMap<String, BTreeSet<String>>,
}

/// What `git grep` is asked for in every manifest: the line every crate
/// has, and each path it names.
const ASKED: [&str; 4] = ["-e", r"^\[package\]", "-e", r#"path *= *""#];

/// What git's search of every manifest at `commit` gave, of the git
/// tree the folder `within` is in, or why git couldn't be run. The
/// whole tree is searched and each manifest named from its top,
/// wherever in it `within` is: a search from that folder down names
/// each manifest from there, so the crate there loses its name and
/// every other goes unseen. Each manifest is read as text whatever
/// bytes it holds, as git says of one it takes for binary only that
/// it matched.
fn searched(within: &Path, commit: &str) -> Result<Output, String> {
    // Git takes a word that starts with a dash for an option
    // wherever it stands, and one such has it search the files on
    // disk. The word that ends options would hold it there, but
    // not every git's search knows that word.
    if commit.starts_with('-') {
        return Err("a word that starts with a dash names no commit to git".to_owned());
    }
    asking(Command::new("git"), within, commit)
        .output()
        .map_err(|error| format!("git couldn't be run: {error}"))
}

/// How the search is asked, whatever its asker's git config says.
/// Colour puts an escape between a manifest's name and what follows
/// it, and a pattern type of fixed strings matches no line: each
/// gave a quiet answer naming no crate. `-z` ends each name with a
/// NUL and leaves it as it is, so one holding a colon or a line end
/// is still one name. No column and no submodule are belt and
/// braces: neither setting moved anything this reads.
const SHAPED: [&str; 9] = [
    "grep",
    "-n",
    "-z",
    "--full-name",
    "--text",
    "--no-color",
    "-G",
    "--no-column",
    "--no-recurse-submodules",
];

/// What an asker's environment may name that `-C` doesn't outrank,
/// none of which the search is handed. The names git itself says
/// tell where a repository is and what it holds, as `git rev-parse
/// --local-env-vars` lists them: a hook carries them, an alias and
/// a worktree too, and with one of a pair gone the other names a
/// repository nobody set. And the two ways of reading pathspecs
/// under which the one given here matches other files: the search
/// says its own pathspec's magic, which outranks the rest. They
/// are words of one line, a space between each.
const UNHEEDED: &str = "GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_COMMON_DIR GIT_CONFIG \
    GIT_CONFIG_COUNT GIT_CONFIG_PARAMETERS GIT_DIR GIT_GRAFT_FILE GIT_IMPLICIT_WORK_TREE \
    GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_PREFIX GIT_REPLACE_REF_BASE GIT_SHALLOW_FILE \
    GIT_WORK_TREE GIT_ICASE_PATHSPECS GIT_LITERAL_PATHSPECS";

/// What the search is told whatever its asker's environment says:
/// to read no object in another's place, as a replace ref has it
/// do, and to fetch none its tree lacks, which would run the
/// transport that tree's config names.
const TOLD: [(&str, &str); 2] = [("GIT_NO_REPLACE_OBJECTS", "1"), ("GIT_NO_LAZY_FETCH", "1")];

/// Every manifest, from the tree's top, and no file whose name
/// only ends as a manifest's does.
const MANIFESTS: &str = ":(top,glob)**/Cargo.toml";

/// `git` as `searched` asks it, of the folder `within` at `commit`.
fn asking(mut git: Command, within: &Path, commit: &str) -> Command {
    for named in UNHEEDED.split(' ') {
        git.env_remove(named);
    }
    git.envs(TOLD)
        .arg("-C")
        .arg(within)
        .args(SHAPED)
        .args(ASKED)
        .args([commit, "--", MANIFESTS])
        .stdin(Stdio::null());
    git
}

/// Each match in `grep`, as `git grep -n -z` gives it: `COMMIT:FILE`,
/// a NUL, `LINE`, a NUL, and `TEXT` to the line's end. The file as
/// named, the line and the text. Read in that order and not line
/// by line, as only the NUL ends a file's name. A match reads whole
/// to its line's end, which git gives every one. What is left once
/// no match reads whole is given last, as a file named by all of
/// it on no line: dropped, the matches before it vouched for a
/// stretch nobody read.
fn matches(grep: &str) -> impl Iterator<Item = (&str, &str, &str)> {
    let mut rest = grep;
    std::iter::from_fn(move || {
        let left = std::mem::take(&mut rest);
        let whole = left.split_once('\0').and_then(|(named, after)| {
            let (line, after) = after.split_once('\0')?;
            let (text, after) = after.split_once('\n')?;
            Some(((named, line, text), after))
        });
        let Some((read, after)) = whole else {
            return (!left.is_empty()).then_some((left, "", ""));
        };
        rest = after;
        Some(read)
    })
}

/// The folder of the manifest a match names, `named` as git gives
/// it, `COMMIT:FILE`, on the line `line`. None where the line is no
/// number, the file no manifest, or the name doesn't begin with the
/// `commit` asked: it is cut by that commit and not at a colon, as
/// a commit may be named with one and so may a folder. With no
/// commit given, it ends at the first colon.
fn folder_of<'a>(named: &'a str, line: &str, commit: Option<&str>) -> Option<&'a str> {
    let file = match commit {
        Some(commit) => named.strip_prefix(commit)?.strip_prefix(':')?,
        None => named.split_once(':').map_or(named, |(_, file)| file),
    };
    let numbered = !line.is_empty() && line.bytes().all(|byte| byte.is_ascii_digit());
    file.strip_suffix("Cargo.toml")
        .filter(|folder| numbered && (folder.is_empty() || folder.ends_with('/')))
        .map(|folder| folder.trim_end_matches('/'))
}

impl Crates {
    /// The crates at `commit` of the git tree the folder `within` is
    /// in, or none when git can't say.
    #[must_use]
    pub fn at(within: &Path, commit: &str) -> Self {
        searched(within, commit)
            .map(|grep| Self::read_of(&String::from_utf8_lossy(&grep.stdout), Some(commit)).0)
            .unwrap_or_default()
    }

    /// The crates at `commit` of the git tree the folder `within` is
    /// in, for a reader that must not take a tree git couldn't read
    /// for one with no crates: the train keeps a merge on main by
    /// what these say stands apart.
    ///
    /// # Errors
    ///
    /// Where `commit` is a word git takes for an option, git
    /// couldn't be run, or its search ended otherwise than one that
    /// read every manifest does: 0, or 1 where none matched, and no
    /// word of complaint. A manifest git couldn't read ends the
    /// search 1 too, as no match does, and only its complaint tells
    /// the two apart. Why is git's own words, or how the search
    /// ended where it said none.
    pub fn read(within: &Path, commit: &str) -> Result<Self, String> {
        let grep = searched(within, commit)
            .map_err(|why| format!("git couldn't read the crates at {commit}: {why}"))?;
        Self::answered(commit, grep.status.code(), &grep.stdout, &grep.stderr)
    }

    /// The crates a search at `commit` gave, where it `ended` as one
    /// that read every manifest does and left no `complaint`: what
    /// it `said`, each match naming a manifest at that commit. One
    /// that names none, or a search that says it matched in words
    /// that hold no match, answered in a shape this can't read,
    /// which is no tree without crates.
    fn answered(
        commit: &str,
        ended: Option<i32>,
        said: &[u8],
        complaint: &[u8],
    ) -> Result<Self, String> {
        let complaint = String::from_utf8_lossy(complaint);
        let (crates, manifests, odd) = Self::read_of(&String::from_utf8_lossy(said), Some(commit));
        let why = match (ended, odd) {
            _ if !complaint.trim().is_empty() => complaint.trim().to_owned(),
            (_, Some(odd)) => {
                format!("its search named {odd:?}, which is no manifest's at that commit")
            }
            (Some(0), None) if manifests == 0 => {
                "its search says it matched, and what it said names no manifest".to_owned()
            }
            (Some(0 | 1), None) => return Ok(crates),
            (Some(code), None) => format!("its search ended {code} and said nothing of why"),
            (None, None) => "a signal ended its search, which said nothing of why".to_owned(),
        };
        Err(format!("git couldn't read the crates at {commit}: {why}"))
    }

    /// The crates `grep` says, its matches as `git grep -n -z` gives
    /// them: `COMMIT:FILE`, a NUL, `LINE`, a NUL, and `TEXT`. A path
    /// naming no crate's folder, such as a binary's source, is no
    /// crate read.
    #[must_use]
    pub fn of(grep: &str) -> Self {
        Self::read_of(grep, None).0
    }

    /// As `of`, of matches at the `commit` asked where one is given,
    /// with how many of them named a manifest, and the start of the
    /// first that named none (`folder_of`), which is passed over.
    fn read_of(grep: &str, commit: Option<&str>) -> (Self, usize, Option<String>) {
        let mut named = Vec::new();
        let (mut manifests, mut odd) = (0, None);
        let mut reads: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (file, line, text) in matches(grep) {
            let Some(folder) = folder_of(file, line, commit) else {
                if odd.is_none() {
                    odd = Some(file.chars().take(80).collect());
                }
                continue;
            };
            manifests += 1;
            if folder.is_empty() {
                continue;
            }
            reads.entry(folder.to_owned()).or_default();
            if let Some(path) = path_in(text) {
                named.push((folder.to_owned(), joined(folder, path)));
            }
        }
        for (folder, read) in named {
            if read != folder && reads.contains_key(&read) {
                reads.entry(folder).or_default().insert(read);
            }
        }
        (Self { reads }, manifests, odd)
    }

    /// The files of `main`, what main moved, in a crate one of the
    /// branch's files is in, reads, or is read by, however far.
    /// Markdown is no crate's code, so it's left out on both sides.
    #[must_use]
    pub fn beside(&self, branch: &[String], main: &[String]) -> Vec<String> {
        let changed: BTreeSet<&str> = branch
            .iter()
            .filter_map(|file| self.crate_of(file))
            .collect();
        main.iter()
            .filter(|file| {
                self.crate_of(file).is_some_and(|moved| {
                    changed.iter().any(|own| {
                        *own == moved || self.reaches(own, moved) || self.reaches(moved, own)
                    })
                })
            })
            .cloned()
            .collect()
    }

    /// What [`Self::beside`] gives by these crates, the branch's, by
    /// `mains`, or by the two taken as one tree's, in `main`'s order.
    /// A branch behind main has two trees. A crate main added since
    /// that reads the branch's is in main's alone, a reading the
    /// branch added is in its own alone, and a file can reach another
    /// through one of each. Each tree is asked alone as well, since a
    /// folder one holds as a crate inside another crate parts files
    /// the other tree holds as one crate's.
    #[must_use]
    pub fn beside_in_either(
        &self,
        mains: &Self,
        branch: &[String],
        main: &[String],
    ) -> Vec<String> {
        let mut joined = Self::default();
        for (folder, reads) in self.reads.iter().chain(&mains.reads) {
            let read = joined.reads.entry(folder.clone()).or_default();
            read.extend(reads.iter().cloned());
        }
        let reached: BTreeSet<String> = [self, mains, &joined]
            .into_iter()
            .flat_map(|crates| crates.beside(branch, main))
            .collect();
        main.iter()
            .filter(|file| reached.contains(*file))
            .cloned()
            .collect()
    }

    /// The crate `file` is in, its folder the longest that holds it.
    /// What no crate's build reads, its Markdown and the net's quarantine
    /// list, is in none. The list sits in merge-net's folder, but the net
    /// reads it from main: on 16 November #4983, which took its own test
    /// off the list, ran merge-net's checks again each time merge-net's
    /// code moved on main. Which files are the list is quarantine-list's
    /// to say, as every reader of it goes by.
    fn crate_of(&self, file: &str) -> Option<&str> {
        let markdown = Path::new(file)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("md"));
        if markdown || quarantine_list::holds_list(file) {
            return None;
        }
        self.reads
            .keys()
            .filter(|folder| {
                file.strip_prefix(folder.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
            })
            .max_by_key(|folder| folder.len())
            .map(String::as_str)
    }

    /// Whether `from` reads `to`, itself or through crates it reads.
    fn reaches(&self, from: &str, to: &str) -> bool {
        let mut seen = BTreeSet::new();
        let mut next = vec![from];
        while let Some(at) = next.pop() {
            for read in self.reads.get(at).into_iter().flatten() {
                if read == to {
                    return true;
                }
                if seen.insert(read.as_str()) {
                    next.push(read);
                }
            }
        }
        false
    }
}

/// The path the text of a manifest's line names, `path = "..."`, if
/// it names one.
fn path_in(line: &str) -> Option<&str> {
    let after = &line[line.find("path")? + "path".len()..];
    let quoted = after.trim_start().strip_prefix('=')?.trim_start();
    let inner = quoted.strip_prefix('"')?;
    inner.split_once('"').map(|(path, _)| path)
}

/// `path`, relative to `folder`, from the repository's root.
fn joined(folder: &str, path: &str) -> String {
    let mut parts: Vec<&str> = folder.split('/').collect();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests;
