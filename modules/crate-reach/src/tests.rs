//! The cases of crate-reach: what reads what, and how git is asked.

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

/// Have git do `words` in the case's tree at `top`, heeding no
/// config but the tree's own, and no repository its environment
/// names: a hook exports one, `-C` doesn't outrank it, and a
/// case run under one would commit there, not in its own tree.
fn git(top: &Path, words: &[&str]) {
    let mut git = Command::new("git");
    for named in UNHEEDED.split(' ') {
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
    let top = Tree(std::env::temp_dir().join(folder));
    let _ = fs::remove_dir_all(&top.0);
    for (file, holds) in files {
        let path = top.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, holds).unwrap();
    }
    let steps: [&[&str]; 3] = [
        &["init", "--quiet"],
        &["add", "--all"],
        &["commit", "--quiet", "--message", "one"],
    ];
    for words in steps {
        git(&top.0, words);
    }
    top
}

/// Crates and what each reads, as `Crates` keeps them.
fn reading(crates: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    crates
        .iter()
        .map(|(folder, reads)| ((*folder).to_owned(), owned(reads)))
        .collect()
}

/// What `read` and `at` each give of the tree asked from `from`,
/// where either gives other crates than `wanted`.
fn misread(from: &Path, wanted: &[(&str, &[&str])]) -> Option<String> {
    misread_at(from, "HEAD", wanted)
}

/// As `misread`, of the tree at `commit`.
fn misread_at(from: &Path, commit: &str, wanted: &[(&str, &[&str])]) -> Option<String> {
    let wanted = reading(wanted);
    let read = Crates::read(from, commit).map(|crates| crates.reads);
    let at = Crates::at(from, commit).reads;
    (read.as_ref() != Ok(&wanted) || at != wanted).then(|| format!("read {read:?}, at {at:?}"))
}

/// The crates of the trees most cases make: b reads a.
const B_READS_A: &[(&str, &[&str])] = &[("a", &[]), ("b", &["a"])];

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
    for below in ["", "b", "b/src"] {
        assert_eq!(
            misread(&top.0.join(below), B_READS_A),
            None,
            "asked from {below:?} below the top, the tree's crates weren't each read \
             by its folder from the top"
        );
    }
}

// The search ran under whatever git config its asker had, and a
// few settings turn a tree full of crates into a quiet answer
// that names none: colour puts an escape between a manifest's
// name and what follows it, and a pattern type of fixed strings
// matches nothing. Each read as a tree with no crates, with no
// complaint, so every pair of changes stood apart by crate. A
// column, which `grep.column` adds, moved nothing this reads,
// so no row here could show the word that turns it off.
#[test]
fn a_tree_gives_every_crate_whatever_its_askers_git_config_says() {
    let top = tree("config", &[("a/Cargo.toml", A), ("b/Cargo.toml", B)]);
    let rows = [
        ("color.ui", "always"),
        ("color.grep", "always"),
        ("grep.patternType", "fixed"),
    ];
    for (key, value) in rows {
        git(&top.0, &["config", key, value]);
        assert_eq!(
            misread(&top.0, B_READS_A),
            None,
            "with {key} set to {value}, the tree's crates weren't each read"
        );
        git(&top.0, &["config", "--unset", key]);
    }
}

// Git names each manifest from the top as it is, and what it
// said was cut at colons and line ends. So a crate in a folder
// named with a colon was kept by what follows the colon, a name
// no file of it is under, and it stood apart from everything;
// a folder named with a line end was read as two lines of git's
// answer. Only the byte git ends a name with ends one. A
// commit may be named with a colon too, as by its message, so
// the name is cut by the commit asked and not at a colon. And
// a file whose name only ends as a manifest's does is none.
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
    for commit in ["HEAD", ":/one"] {
        assert_eq!(
            misread_at(
                &top.0,
                commit,
                &[("a:b", &[]), ("c\nd", &[]), ("e", &["a:b"])]
            ),
            None,
            "at {commit:?}, a crate in a folder named with a colon or a line end wasn't \
             read by its folder"
        );
    }
}

// A tree with no crate is one the search matches nothing in,
// and it reads as no crates, not as a tree git couldn't read.
// The search took in every file whose name ends as a
// manifest's does, so a tree whose one such file was no
// manifest was refused, in words that blamed git.
#[test]
fn a_tree_with_no_manifest_reads_as_no_crates() {
    let trees: [(&str, &str); 2] = [("none", "README"), ("alike", "e/NotCargo.toml")];
    for (name, file) in trees {
        assert_eq!(
            misread(&tree(name, &[(file, A)]).0, &[]),
            None,
            "a tree whose one file is {file} wasn't read as one with no crates"
        );
    }
}

// A hook's environment names a repository, and git heeds it
// over the folder `-C` names. So do an alias's and a
// worktree's, by more names than one, and others make git read
// the pathspec another way or swap one object for another. The
// search is handed none of them: asked under each, it reads its
// own folder's tree. Each row here misread, or was refused,
// while the search heeded it.
#[test]
fn a_tree_gives_its_own_crates_whatever_its_askers_environment_names() {
    let files: [(&str, &[u8]); 3] = [
        ("a/Cargo.toml", A),
        ("b/Cargo.toml", B),
        ("c/cargo.toml", A),
    ];
    let (top, other) = (
        tree("named-here", &files),
        tree("named-there", &[("z/Cargo.toml", A)]),
    );
    let there = |inside: &str| other.0.join(".git").join(inside).display().to_string();
    let rows = [
        ("GIT_DIR", there("")),
        ("GIT_COMMON_DIR", there("")),
        ("GIT_OBJECT_DIRECTORY", there("objects")),
        ("GIT_ALTERNATE_OBJECT_DIRECTORIES", there("no-such-folder")),
        ("GIT_LITERAL_PATHSPECS", "1".to_owned()),
        ("GIT_ICASE_PATHSPECS", "1".to_owned()),
    ];
    for (name, value) in rows {
        let mut git = Command::new("git");
        git.env(name, &value);
        let said = asking(git, &top.0, "HEAD").output().unwrap();
        let read = Crates::answered("HEAD", said.status.code(), &said.stdout, &said.stderr);
        assert_eq!(
            read.map(|crates| crates.reads),
            Ok(reading(B_READS_A)),
            "asked with {name} set to {value}, the search didn't read its own folder's tree"
        );
    }
    // An object git is told to read in another's place: the
    // commit before, replaced by the one that took b away.
    let steps: [&[&str]; 3] = [
        &["rm", "--quiet", "-r", "b"],
        &["commit", "--quiet", "--message", "two"],
        &["replace", "HEAD~1", "HEAD"],
    ];
    for words in steps {
        git(&top.0, words);
    }
    assert_eq!(
        misread_at(&top.0, "HEAD~1", B_READS_A),
        None,
        "a commit git was told to read another in place of wasn't read as itself"
    );
}

// Which names an environment may carry that say where a
// repository is, is git's to say, and it does. A name a newer
// git adds fails this until the search is handed none of it.
#[test]
fn the_search_heeds_no_name_git_says_is_a_repositorys() {
    let said = Command::new("git")
        .args(["rev-parse", "--local-env-vars"])
        .output()
        .unwrap();
    let names = String::from_utf8_lossy(&said.stdout);
    let heeded: Vec<&str> = names
        .lines()
        .filter(|name| UNHEEDED.split(' ').all(|unheeded| unheeded != *name))
        .filter(|name| *name != "GIT_NO_REPLACE_OBJECTS")
        .collect();
    assert!(
        names.contains("GIT_DIR") && heeded.is_empty(),
        "git names {heeded:?} as a repository's own, which the search would heed, or it \
         named none at all: {names:?}"
    );
}

// What no case here can show by running git: the words that
// are belt and braces, as no column and no submodule are, and
// that a missing object is never fetched, which would run the
// transport a tree's config names. These hold only that the
// search is asked so. That no object is read in another's
// place is shown by running, above, and is told beside it.
#[test]
fn the_search_is_asked_one_way_and_told_to_fetch_and_replace_nothing() {
    let git = asking(Command::new("git"), Path::new("/tree"), "abc");
    let words: Vec<String> = git
        .get_args()
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let wanted = [
        "-C /tree grep -n -z --full-name --text --no-color -G --no-column",
        r#"--no-recurse-submodules -e ^\[package\] -e path *= *" abc"#,
        "-- :(top,glob)**/Cargo.toml",
    ];
    assert_eq!(
        words.join(" "),
        wanted.join(" "),
        "the search wasn't asked as it is meant to be"
    );
    let told: BTreeSet<String> = git
        .get_envs()
        .filter_map(|(name, value)| Some((name.to_str()?, value?.to_str()?)))
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    assert_eq!(
        told.into_iter().collect::<Vec<_>>().join(" "),
        "GIT_NO_LAZY_FETCH=1 GIT_NO_REPLACE_OBJECTS=1",
        "the search may fetch an object its tree lacks, or read one in another's place"
    );
}

// Git says of a file it takes for binary only that it matched,
// so a manifest holding a byte git reads so was no crate, and
// what reads it read nothing: the two stood apart.
#[test]
fn a_manifest_git_takes_for_binary_is_still_a_crate() {
    let odd = b"# \0 a byte git takes for binary\n[package]\nname = \"a\"\n";
    // That byte is one no manifest that builds holds. What a
    // tree does hold is an attribute: git asks a path's diff
    // driver before it reads a byte, so one line marks every
    // manifest binary.
    let marks = b"Cargo.toml -diff\n";
    let trees: [(&str, &[u8], &[u8]); 2] = [("binary", b"", odd), ("marked", marks, A)];
    for (name, attributes, a) in trees {
        let files: [(&str, &[u8]); 3] = [
            (".gitattributes", attributes),
            ("a/Cargo.toml", a),
            ("b/Cargo.toml", B),
        ];
        assert_eq!(
            misread(&tree(name, &files).0, B_READS_A),
            None,
            "a manifest git takes for binary, {name}, wasn't read as a crate"
        );
    }
}

// One match that reads vouches for no other. Each must name a
// manifest at the commit asked, on a line that is a number: a
// stretch this can't read, joined to the next match's name, read
// as a crate of that name and lost the two it held. And one after
// the last match that reads was dropped unread, where no NUL
// follows it or only one does, so the matches before it vouched for
// it. So each row here, with a match that reads after it or before
// it, is no reading: a line with no NUL, another commit's name, one
// this commit's only begins, a line that is a word or nothing, two
// files named nearly as a manifest is, and a match cut short after
// its name or in its line's number.
#[test]
fn a_match_that_names_no_manifest_at_the_commit_asked_is_no_reading() {
    let odd = [
        "Binary file abc:a/Cargo.toml matches\n",
        "c:a/Cargo.toml\x001\x00[package]\n",
        "abcd:a/Cargo.toml\x001\x00[package]\n",
        "abc:a/Cargo.toml\x00one\x00[package]\n",
        "abc:a/Cargo.toml\x00\x00[package]\n",
        "abc:a/cargo.toml\x001\x00[package]\n",
        "abc:e/NotCargo.toml\x001\x00[package]\n",
        "abc:a/Cargo.toml\x00",
        "abc:a/Cargo.toml\x005",
    ];
    let reads = "abc:b/Cargo.toml\x001\x00[package]\n";
    for odd in odd {
        for said in [format!("{odd}{reads}"), format!("{reads}{odd}")] {
            let answered = Crates::answered("abc", Some(0), said.as_bytes(), b"");
            let told = answered.err().unwrap_or_default();
            assert!(
                told.contains("crates at abc: ")
                    && told.contains("is no manifest's at that commit"),
                "a search that said {said:?}, whose match {odd:?} names no manifest at \
                 the commit asked, was taken as read, or refused in words that don't say \
                 so: {told:?}"
            );
        }
    }
}

// A last match cut within its name reads as a manifest's name
// whole, so only its line, which is none, tells it from a match.
// One cut within its text lacks only the line's end git gives
// every match, and may have lost the path it named. Before a match
// that reads neither can be told from a longer name or text, and
// git's answer is cut only at its end.
#[test]
fn a_last_match_cut_within_its_name_or_its_text_is_no_reading() {
    for cut in [
        "abc:a/Cargo.toml",
        "abc:a/Cargo.toml\x005\x00b = { path = \"../b",
    ] {
        let said = format!("abc:b/Cargo.toml\x001\x00[package]\n{cut}");
        let answered = Crates::answered("abc", Some(0), said.as_bytes(), b"");
        let told = answered.err().unwrap_or_default();
        assert!(
            told.contains("crates at abc: ") && told.contains("is no manifest's at that commit"),
            "a search whose last match was cut to {cut:?} was taken as read, or refused \
             in words that don't say so: {told:?}"
        );
    }
}

/// How a search ended, what it said, what it complained of, and
/// what its refusal says of why, or nothing where it is a
/// reading.
type Search<'a> = (Option<i32>, &'a [u8], &'a [u8], Option<&'a str>);

// A reader that must not take an unread tree for one with no
// crates is told so by each sign: a word of complaint, however
// the search ended, an ending no search that read every manifest
// has, however quiet, and a search that says it matched in
// words that name no manifest, or in none at all, as git's answer
// in a shape this can't read is no tree without crates. The
// refusal names the commit and says why: git's own words, or how
// the search ended where it said none, as one a signal ended does.
#[test]
fn a_search_that_complained_or_ended_strangely_is_no_reading() {
    let said = b"abc:a/Cargo.toml\x001\x00[package]\n";
    let unread = b"warning: a manifest couldn't be read\n";
    let rows: [Search; 9] = [
        (Some(0), said, b"", None),
        (Some(1), b"", b"\n", None),
        (Some(0), said, unread, Some("a manifest couldn't be read")),
        (Some(1), b"", b"fatal: bad object\n", Some("bad object")),
        (Some(2), said, b"", Some("ended 2")),
        (Some(128), b"", b"", Some("ended 128")),
        (None, said, b"", Some("a signal ended")),
        (
            Some(0),
            b"Binary file abc:a/Cargo.toml matches\n",
            b"",
            Some("is no manifest's at that commit"),
        ),
        (Some(0), b"", b"", Some("names no manifest")),
    ];
    for (ended, said, complaint, why) in rows {
        let answered = Crates::answered("abc", ended, said, complaint).map(|crates| crates.reads);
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
    let top_alone = b"abc:Cargo.toml\x001\x00[package]\n";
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
    // Git takes a word that starts with a dash for an option
    // wherever it stands, and this one has it search the files
    // on disk: a reading, of no commit. Such a word never reaches
    // git: what it said then names no commit, and is refused for
    // that, but another option's answer need not be.
    let read = Crates::read(&top.0, "--untracked").map(|crates| crates.reads);
    assert!(
        matches!(&read, Err(why) if why.contains("--untracked: a word that starts with a dash"))
            && Crates::at(&top.0, "--untracked").reads.is_empty(),
        "a word git takes for an option was read as a commit, or handed to git: {read:?}"
    );
}

/// Manifests as `git grep` says them at a commit: slack reads
/// daemon-serve, secret-asks reads it too, and sun reads nothing.
const GREP: &str = "abc:modules/daemon-serve/Cargo.toml\x001\x00[package]\n\
    abc:modules/slack/Cargo.toml\x001\x00[package]\n\
    abc:modules/slack/Cargo.toml\x0012\x00daemon-serve = { path = \"../daemon-serve\" }\n\
    abc:modules/slack/Cargo.toml\x0020\x00path = \"src/main.rs\"\n\
    abc:modules/quickshell/asks/Cargo.toml\x001\x00[package]\n\
    abc:modules/quickshell/asks/Cargo.toml\x009\x00\
    daemon-serve = { path = \"../../daemon-serve\" }\n\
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
    let grep = "c:a/Cargo.toml\x001\x00[package]\n\
        c:a/Cargo.toml\x005\x00b = { path = \"../b\" }\n\
        c:b/Cargo.toml\x001\x00[package]\n\
        c:b/Cargo.toml\x005\x00c = { path = \"../c\" }\n\
        c:c/Cargo.toml\x001\x00[package]\n";
    assert_eq!(
        Crates::of(grep).beside(&files(&["a/src/main.rs"]), &files(&["c/src/lib.rs"])),
        files(&["c/src/lib.rs"]),
        "a crate read through another wasn't reached"
    );
}

/// A tree's crates `a`, `c`, `u` and `z`, with the readings `reads`
/// names as a reader and what it reads.
fn tree_of(reads: &[(&str, &str)]) -> Crates {
    let named = ["a", "c", "u", "z"]
        .iter()
        .map(|name| format!("c:{name}/Cargo.toml\x001\x00[package]\n"));
    let reading = reads.iter().map(|(reader, read)| {
        format!("c:{reader}/Cargo.toml\x005\x00{read} = {{ path = \"../{read}\" }}\n")
    });
    Crates::of(&named.chain(reading).collect::<Vec<_>>().concat())
}

#[test]
fn a_file_reached_through_a_reading_of_each_tree_is_reached_by_the_two() {
    // The branch made `a` read `c`; main added `z`, which reads `a`.
    let (own, mains) = (tree_of(&[("a", "c")]), tree_of(&[("z", "a")]));
    let moved = files(&["u/src/lib.rs", "z/src/lib.rs"]);
    assert_eq!(
        own.beside_in_either(&mains, &files(&["c/src/lib.rs"]), &moved),
        files(&["z/src/lib.rs"]),
        "what main moved in a crate that reads the branch's through a reading of each \
         tree wasn't reached, or a crate neither tree ties to it was"
    );
}

#[test]
fn a_crate_one_tree_holds_inside_anothers_is_reached_by_the_tree_that_holds_them_as_one() {
    let outer = Crates::of("c:o/Cargo.toml\x001\x00[package]\n");
    let parted = Crates::of(
        "c:o/Cargo.toml\x001\x00[package]\n\
         c:o/inner/Cargo.toml\x001\x00[package]\n",
    );
    let (within, moved) = (files(&["o/inner/x.rs"]), files(&["o/y.rs"]));
    assert_eq!(
        outer.beside_in_either(&parted, &within, &moved),
        moved,
        "the branch holds a folder as part of a crate main made a crate of its own, \
         and main's move in the outer one wasn't reached"
    );
    assert_eq!(
        parted.beside_in_either(&outer, &within, &moved),
        moved,
        "main folded into a crate one the branch still holds as its own, and main's \
         move in the outer one wasn't reached"
    );
}

#[test]
fn what_either_tree_reaches_is_named_once_and_in_the_order_main_moved_it() {
    // The branch made `a` read `c`; main added `z`, which reads `a`.
    let (own, mains) = (tree_of(&[("a", "c")]), tree_of(&[("z", "a")]));
    let moved = files(&["z/x.rs", "c/x.rs", "u/x.rs", "a/y.rs"]);
    assert_eq!(
        own.beside_in_either(&mains, &files(&["a/src/lib.rs"]), &moved),
        files(&["z/x.rs", "c/x.rs", "a/y.rs"]),
        "a file two of the askings reach was named twice, one a single asking reaches \
         was left out, or the files came back in another order than main moved them"
    );
}
