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
fn searched(within: &Path, commit: &str) -> std::io::Result<Output> {
    asking(within, commit).output()
}

/// How the search is asked, whatever its asker's git config says.
/// Colour puts an escape between a manifest's name and what follows
/// it, and a pattern type of fixed strings matches no line: each
/// gave a quiet answer naming no crate. `-z` ends each name with a
/// NUL and leaves it as it is, so one holding a colon or a line end
/// is still one name.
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

/// What an asker's environment may name that `-C` doesn't outrank:
/// another repository, as a hook's does, or a way of reading
/// pathspecs under which the one given here matches no manifest.
/// The search is handed none of them.
const UNHEEDED: [&str; 8] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// Git as `searched` asks it, of the folder `within` at `commit`,
/// which sits where git reads no option, whatever it is named.
fn asking(within: &Path, commit: &str) -> Command {
    let mut git = Command::new("git");
    for named in UNHEEDED {
        git.env_remove(named);
    }
    git.arg("-C")
        .arg(within)
        .args(SHAPED)
        .args(ASKED)
        .args(["--end-of-options", commit, "--", ":(top)*Cargo.toml"])
        .stdin(Stdio::null());
    git
}

/// Each match in `grep`, as `git grep -n -z` gives it: `COMMIT:FILE`,
/// a NUL, `LINE`, a NUL, and `TEXT` to the line's end. The file as
/// named, and the text. Read in that order and not line by line, as
/// only the NUL ends a file's name.
fn matches(grep: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut rest = grep;
    std::iter::from_fn(move || {
        let (named, after) = rest.split_once('\0')?;
        let (_, after) = after.split_once('\0')?;
        let (text, after) = after.split_once('\n').unwrap_or((after, ""));
        rest = after;
        Some((named, text))
    })
}

impl Crates {
    /// The crates at `commit` of the git tree the folder `within` is
    /// in, or none when git can't say.
    #[must_use]
    pub fn at(within: &Path, commit: &str) -> Self {
        searched(within, commit)
            .map(|grep| Self::of(&String::from_utf8_lossy(&grep.stdout)))
            .unwrap_or_default()
    }

    /// The crates at `commit` of the git tree the folder `within` is
    /// in, for a reader that must not take a tree git couldn't read
    /// for one with no crates: the train keeps a merge on main by
    /// what these say stands apart.
    ///
    /// # Errors
    ///
    /// Where git couldn't be run, or its search ended otherwise than
    /// one that read every manifest does: 0, or 1 where none matched,
    /// and no word of complaint. A manifest git couldn't read ends
    /// the search 1 too, as no match does, and only its complaint
    /// tells the two apart. Why is git's own words, or how the
    /// search ended where it said none.
    pub fn read(within: &Path, commit: &str) -> Result<Self, String> {
        let grep = searched(within, commit).map_err(|error| {
            format!("git couldn't be run to read the crates at {commit}: {error}")
        })?;
        Self::answered(commit, grep.status.code(), &grep.stdout, &grep.stderr)
    }

    /// The crates a search at `commit` gave, where it `ended` as one
    /// that read every manifest does and left no `complaint`: what
    /// it `said`, read as `of` reads it. A search that says it
    /// matched, in words that name no manifest, answered in a shape
    /// this can't read, which is no tree without crates.
    fn answered(
        commit: &str,
        ended: Option<i32>,
        said: &[u8],
        complaint: &[u8],
    ) -> Result<Self, String> {
        let complaint = String::from_utf8_lossy(complaint);
        let (crates, manifests) = Self::read_of(&String::from_utf8_lossy(said));
        let why = match ended {
            _ if !complaint.trim().is_empty() => complaint.trim().to_owned(),
            Some(0) if manifests == 0 => {
                "its search says it matched, and what it said names no manifest".to_owned()
            }
            Some(0 | 1) => return Ok(crates),
            Some(code) => format!("its search ended {code} and said nothing of why"),
            None => "a signal ended its search, which said nothing of why".to_owned(),
        };
        Err(format!("git couldn't read the crates at {commit}: {why}"))
    }

    /// The crates `grep` says, its matches as `git grep -n -z` gives
    /// them: `COMMIT:FILE`, a NUL, `LINE`, a NUL, and `TEXT`. A path
    /// naming no crate's folder, such as a binary's source, is no
    /// crate read.
    #[must_use]
    pub fn of(grep: &str) -> Self {
        Self::read_of(grep).0
    }

    /// As `of`, with how many of the matches named a manifest.
    fn read_of(grep: &str) -> (Self, usize) {
        let mut named = Vec::new();
        let mut manifests = 0;
        let mut reads: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (file, text) in matches(grep) {
            // The commit ends at the first colon: no caller names
            // one by a word that holds a colon, and a folder may.
            let file = file.split_once(':').map_or(file, |(_, file)| file);
            let Some(folder) = file
                .strip_suffix("Cargo.toml")
                .filter(|folder| folder.is_empty() || folder.ends_with('/'))
            else {
                continue;
            };
            manifests += 1;
            let folder = folder.trim_end_matches('/');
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
        (Self { reads }, manifests)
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
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    /// A git tree of a case's own, by its top: gone when this goes,
    /// so a case that fails leaves nothing behind.
    struct Tree(PathBuf);

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// What an asker's environment may name a repository by. A hook
    /// exports them, and `-C` outranks none: a case run under one
    /// would commit into that repository, not its own tree.
    const ELSEWHERE: [&str; 4] = [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
    ];

    /// Have git do `words` in the case's tree at `top`, heeding no
    /// config but the tree's own.
    fn git(top: &Path, words: &[&str]) {
        let mut git = Command::new("git");
        for named in ELSEWHERE {
            git.env_remove(named);
        }
        let ran = git
            .arg("-C")
            .arg(top)
            .args(["-c", "user.name=crate-reach", "-c", "commit.gpgsign=false"])
            .args(["-c", "user.email=crate-reach@example.invalid"])
            .args(["-c", "init.defaultBranch=main"])
            .args(words)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .unwrap();
        assert!(
            ran.status.success(),
            "git {words:?} failed in the case's own tree: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
    }

    /// A git tree of its own under the temp folder, `files` and what
    /// each holds in its one commit.
    fn tree(name: &str, files: &[(&str, &[u8])]) -> Tree {
        let folder = format!("crate-reach-{name}-{}", std::process::id());
        let top = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&top);
        for (file, holds) in files {
            let path = top.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, holds).unwrap();
        }
        let steps: [&[&str]; 3] = [
            &["init", "--quiet"],
            &["add", "--all"],
            &["commit", "--quiet", "--message", "one"],
        ];
        for words in steps {
            git(&top, words);
        }
        Tree(top)
    }

    /// Crates and what each reads, as `Crates` keeps them.
    fn reading(crates: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
        let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        crates
            .iter()
            .map(|(folder, reads)| ((*folder).to_owned(), owned(reads)))
            .collect()
    }

    const A: &[u8] = b"[package]\nname = \"a\"\n";
    const B: &[u8] = b"[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\n";

    // `ready` judges from whatever folder it was asked in. A search
    // from there down names each manifest from that folder: the
    // crate there loses its name, every crate beside it goes unseen,
    // and the answer is a tree with no crates, with no complaint. A
    // change that shares a crate with a rider then merged beside the
    // run, where the landing, which judges from the top, would have
    // refused it.
    #[test]
    fn a_tree_asked_from_a_folder_below_its_top_gives_every_crate() {
        let files: [(&str, &[u8]); 3] = [
            ("a/Cargo.toml", A),
            ("b/Cargo.toml", B),
            ("b/src/lib.rs", b""),
        ];
        let top = tree("below", &files);
        let wanted = reading(&[("a", &[]), ("b", &["a"])]);
        for below in ["", "b", "b/src"] {
            let from = top.0.join(below);
            let read = Crates::read(&from, "HEAD").map(|crates| crates.reads);
            let at = Crates::at(&from, "HEAD").reads;
            assert!(
                read.as_ref() == Ok(&wanted) && at == wanted,
                "asked from {below:?} below the top, the tree's crates weren't each read \
                 by its folder from the top: read {read:?}, at {at:?}"
            );
        }
    }

    // The search ran under whatever git config its asker had, and a
    // few settings turn a tree full of crates into a quiet answer
    // that names none: colour puts an escape between a manifest's
    // name and what follows it, and a pattern type of fixed strings
    // matches nothing. Each read as a tree with no crates, with no
    // complaint, so every pair of changes stood apart by crate.
    #[test]
    fn a_tree_gives_every_crate_whatever_its_askers_git_config_says() {
        let top = tree("config", &[("a/Cargo.toml", A), ("b/Cargo.toml", B)]);
        let wanted = reading(&[("a", &[]), ("b", &["a"])]);
        let rows = [
            ("color.ui", "always"),
            ("color.grep", "always"),
            ("grep.patternType", "fixed"),
            ("grep.column", "true"),
        ];
        for (key, value) in rows {
            git(&top.0, &["config", key, value]);
            let read = Crates::read(&top.0, "HEAD").map(|crates| crates.reads);
            let at = Crates::at(&top.0, "HEAD").reads;
            assert!(
                read.as_ref() == Ok(&wanted) && at == wanted,
                "with {key} set to {value}, the tree's crates weren't each read: read \
                 {read:?}, at {at:?}"
            );
            git(&top.0, &["config", "--unset", key]);
        }
    }

    // Git names each manifest from the top as it is, and what it
    // said was cut at colons and line ends. So a crate in a folder
    // named with a colon was kept by what follows the colon, a name
    // no file of it is under, and it stood apart from everything;
    // a folder named with a line end was read as two lines of git's
    // answer. Only the byte git ends a name with ends one. And a
    // file whose name only ends as a manifest's does is none: the
    // search takes it in, and it names no crate's folder.
    #[test]
    fn a_folder_named_with_a_colon_or_a_line_end_is_still_its_crate() {
        let reads = b"[package]\nname = \"e\"\n[dependencies]\nab = { path = \"../a:b\" }\n";
        let files: [(&str, &[u8]); 4] = [
            ("a:b/Cargo.toml", A),
            ("c\nd/Cargo.toml", A),
            ("e/Cargo.toml", reads),
            ("e/NotCargo.toml", A),
        ];
        let top = tree("named", &files);
        let read = Crates::read(&top.0, "HEAD").map(|crates| crates.reads);
        assert_eq!(
            read,
            Ok(reading(&[("a:b", &[]), ("c\nd", &[]), ("e", &["a:b"])])),
            "a crate in a folder named with a colon or a line end wasn't read by its folder"
        );
    }

    // What the cases above can't reach, as no case may set this
    // process's environment: a repository or a way of reading
    // pathspecs that the asker's environment names. `-C` outranks
    // neither, so a search asked under a hook read the hook's
    // repository, and one asked with pathspecs taken literally
    // matched no manifest and said so quietly. And the commit sits
    // where git reads no option, whatever it is named.
    #[test]
    fn the_search_is_asked_one_way_and_heeds_no_repository_its_environment_names() {
        let git = asking(Path::new("/tree"), "abc");
        let words: Vec<String> = git
            .get_args()
            .map(|word| word.to_string_lossy().into_owned())
            .collect();
        let wanted = [
            "-C",
            "/tree",
            "grep",
            "-n",
            "-z",
            "--full-name",
            "--text",
            "--no-color",
            "-G",
            "--no-column",
            "--no-recurse-submodules",
            "-e",
            r"^\[package\]",
            "-e",
            r#"path *= *""#,
            "--end-of-options",
            "abc",
            "--",
            ":(top)*Cargo.toml",
        ];
        assert_eq!(
            words, wanted,
            "the search wasn't asked as it is meant to be"
        );
        let unheeded: BTreeSet<String> = git
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        let wanted: BTreeSet<String> = [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_OBJECT_DIRECTORY",
            "GIT_LITERAL_PATHSPECS",
            "GIT_GLOB_PATHSPECS",
            "GIT_NOGLOB_PATHSPECS",
            "GIT_ICASE_PATHSPECS",
        ]
        .map(str::to_owned)
        .into();
        assert_eq!(
            unheeded, wanted,
            "the search heeds a repository or a reading of pathspecs its environment names"
        );
    }

    // Git says of a file it takes for binary only that it matched,
    // so a manifest holding a byte git reads so was no crate, and
    // what reads it read nothing: the two stood apart.
    #[test]
    fn a_manifest_git_takes_for_binary_is_still_a_crate() {
        let odd = b"# \0 a byte git takes for binary\n[package]\nname = \"a\"\n";
        let files: [(&str, &[u8]); 2] = [("a/Cargo.toml", odd), ("b/Cargo.toml", B)];
        let top = tree("binary", &files);
        let read = Crates::read(&top.0, "HEAD").map(|crates| crates.reads);
        assert_eq!(
            read,
            Ok(reading(&[("a", &[]), ("b", &["a"])])),
            "a manifest git takes for binary wasn't read as a crate"
        );
        // The byte above is one no manifest that builds holds. What
        // a tree does hold is an attribute: git asks a path's diff
        // driver before it reads a byte, so one line marks every
        // manifest binary.
        let marks = b"Cargo.toml -diff\n";
        let files: [(&str, &[u8]); 3] = [
            (".gitattributes", marks),
            ("a/Cargo.toml", A),
            ("b/Cargo.toml", B),
        ];
        let top = tree("marked", &files);
        let read = Crates::read(&top.0, "HEAD").map(|crates| crates.reads);
        assert_eq!(
            read,
            Ok(reading(&[("a", &[]), ("b", &["a"])])),
            "a manifest an attribute marks as binary wasn't read as a crate"
        );
    }

    /// How a search ended, what it said, what it complained of, and
    /// what its refusal says of why, or nothing where it is a
    /// reading.
    type Search<'a> = (Option<i32>, &'a [u8], &'a [u8], Option<&'a str>);

    // A reader that must not take an unread tree for one with no
    // crates is told so by each sign: a word of complaint, however
    // the search ended, an ending no search that read every manifest
    // has, however quiet, and a search that says it matched in
    // words that name no manifest, as git's answer in a shape this
    // can't read is no tree without crates. The refusal names the
    // commit and says why: git's own words, or how the search ended
    // where it said none, as one a signal ended does.
    #[test]
    fn a_search_that_complained_or_ended_strangely_is_no_reading() {
        let said = b"c:a/Cargo.toml\x001\x00[package]\n";
        let unread = b"warning: a manifest couldn't be read\n";
        let rows: [Search; 8] = [
            (Some(0), said, b"", None),
            (Some(1), b"", b"\n", None),
            (Some(0), said, unread, Some("a manifest couldn't be read")),
            (Some(1), b"", b"fatal: bad object\n", Some("bad object")),
            (Some(2), said, b"", Some("ended 2")),
            (Some(128), b"", b"", Some("ended 128")),
            (None, said, b"", Some("a signal ended")),
            (
                Some(0),
                b"Binary file c:a/Cargo.toml matches\n",
                b"",
                Some("names no manifest"),
            ),
        ];
        for (ended, said, complaint, why) in rows {
            let answered =
                Crates::answered("abc", ended, said, complaint).map(|crates| crates.reads);
            let wanted = why.map(|why| ["git couldn't read the crates at abc: ", why]);
            assert!(
                match (&answered, wanted) {
                    (Ok(crates), None) => crates.len() == usize::from(ended == Some(0)),
                    (Err(told), Some(wanted)) => wanted.iter().all(|words| told.contains(words)),
                    _ => false,
                },
                "a search that ended {ended:?} and complained {:?} was {}: {answered:?}",
                String::from_utf8_lossy(complaint),
                if why.is_some() {
                    "taken as read, or refused in words that don't name the commit and why"
                } else {
                    "refused, or read as other crates than it said"
                }
            );
        }
        // A manifest at the top names no crate's folder, and is
        // still a manifest the search named.
        let top_alone = b"c:Cargo.toml\x001\x00[package]\n";
        let answered = Crates::answered("abc", Some(0), top_alone, b"").map(|crates| crates.reads);
        assert_eq!(
            answered,
            Ok(BTreeMap::new()),
            "a tree whose one manifest is at its top wasn't read as one with no crate folder"
        );
        let top = tree("unread", &[("a/Cargo.toml", A)]);
        let read = Crates::read(&top.0, "no-such-commit");
        assert!(
            matches!(&read, Err(why) if why.contains("no-such-commit")),
            "a commit git can't read was taken for a tree with no crates, or the refusal \
             didn't name it: {read:?}"
        );
        // This holds only that `at` gives none where git printed
        // nothing: what a search printed before it failed, `at`
        // still reads.
        assert!(
            Crates::at(&top.0, "no-such-commit").reads.is_empty(),
            "`at` gave crates for a commit git said nothing of"
        );
    }

    /// Manifests as `git grep` says them at a commit: slack reads
    /// daemon-serve, secret-asks reads it too, and sun reads nothing.
    const GREP: &str = "abc:modules/daemon-serve/Cargo.toml\x001\x00[package]\n\
        abc:modules/slack/Cargo.toml\x001\x00[package]\n\
        abc:modules/slack/Cargo.toml\x0012\x00daemon-serve = { path = \"../daemon-serve\" }\n\
        abc:modules/slack/Cargo.toml\x0020\x00path = \"src/main.rs\"\n\
        abc:modules/quickshell/asks/Cargo.toml\x001\x00[package]\n\
        abc:modules/quickshell/asks/Cargo.toml\x009\x00daemon-serve = { path = \"../../daemon-serve\" }\n\
        abc:modules/sun/Cargo.toml\x001\x00[package]\n";

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn what_main_moved_in_a_crate_the_branchs_reads_is_shared() {
        let crates = Crates::of(GREP);
        assert_eq!(
            crates.beside(
                &files(&["modules/slack/src/daemon.rs"]),
                &files(&[
                    "modules/daemon-serve/src/serve.rs",
                    "modules/sun/src/lib.rs"
                ])
            ),
            files(&["modules/daemon-serve/src/serve.rs"]),
            "a crate slack reads moved on main, or one it doesn't read was counted"
        );
    }

    #[test]
    fn what_main_moved_in_a_crate_reading_the_branchs_is_shared() {
        let crates = Crates::of(GREP);
        assert_eq!(
            crates.beside(
                &files(&["modules/daemon-serve/src/serve.rs"]),
                &files(&[
                    "modules/quickshell/asks/src/daemon.rs",
                    "modules/daemon-serve/src/asks.rs",
                    "modules/daemon-serve/AGENTS.md",
                ])
            ),
            files(&[
                "modules/quickshell/asks/src/daemon.rs",
                "modules/daemon-serve/src/asks.rs",
            ]),
            "a crate reading daemon-serve, or another file of daemon-serve, wasn't counted"
        );
    }

    #[test]
    fn crates_that_never_read_each_other_stay_apart() {
        let crates = Crates::of(GREP);
        assert!(
            crates
                .beside(
                    &files(&["modules/slack/src/daemon.rs", "docs/testing.md"]),
                    &files(&["modules/quickshell/asks/src/daemon.rs", "flake.nix"])
                )
                .is_empty(),
            "two crates that only read the same third one were counted as shared"
        );
    }

    #[test]
    fn the_quarantine_list_is_no_part_of_the_crate_it_sits_in() {
        let crates = Crates::of("c:tools/merge-net/Cargo.toml\x001\x00[package]\n");
        let list = files(&[
            "tools/merge-net/quarantine.json",
            "tools/merge-net/quarantine/vm-a.json",
        ]);
        let code = files(&["tools/merge-net/src/earlier.rs"]);
        assert!(
            crates.beside(&list, &code).is_empty(),
            "a change to the list alone shared the crate's code moving on main"
        );
        assert!(
            crates.beside(&code, &list).is_empty(),
            "the list moving on main was counted as the crate's code"
        );
    }

    #[test]
    fn a_crate_read_through_another_is_reached() {
        let grep = "c:a/Cargo.toml\x001\x00[package]\nc:a/Cargo.toml\x005\x00b = { path = \"../b\" }\n\
            c:b/Cargo.toml\x001\x00[package]\nc:b/Cargo.toml\x005\x00c = { path = \"../c\" }\n\
            c:c/Cargo.toml\x001\x00[package]\n";
        assert_eq!(
            Crates::of(grep).beside(&files(&["a/src/main.rs"]), &files(&["c/src/lib.rs"])),
            files(&["c/src/lib.rs"]),
            "a crate read through another wasn't reached"
        );
    }
}
