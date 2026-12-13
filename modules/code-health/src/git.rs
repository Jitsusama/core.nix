//! A repository's files as one of its refs holds them, read through git
//! from a checkout already on the machine, so what's measured is what was
//! merged, never a working tree's edits, and nothing is fetched.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::thread;

use crate::measure::{self, File};
use crate::merges::Merged;

/// As `files` reads them, across the folders `unders` names of a larger
/// repository, each path then from its top, so two folders' files stay
/// apart; across one, or none (the whole), as `files` reads it.
pub fn files_in(
    checkout: &str,
    reference: &str,
    unders: &[String],
) -> Result<(Vec<String>, Vec<File>), String> {
    match unders {
        [] => files(checkout, reference, ""),
        [under] => files(checkout, reference, under),
        unders => {
            let mut paths = Vec::new();
            let mut read = Vec::new();
            for (under, root) in unders.iter().zip(roots(unders)) {
                let top = |path: String| format!("{root}/{path}");
                let (inside, texts) = files(checkout, reference, under)?;
                paths.extend(inside.into_iter().map(top));
                read.extend(texts.into_iter().map(|file| File {
                    path: top(file.path),
                    text: file.text,
                }));
            }
            Ok((paths, read))
        }
    }
}

/// The folders `files_in`'s paths across `unders` start from, whose
/// parents it didn't read; none across one folder or none, whose paths
/// start from the folder read.
pub fn roots(unders: &[String]) -> Vec<String> {
    match unders {
        [] | [_] => Vec::new(),
        unders => unders
            .iter()
            .map(|under| under.trim_end_matches('/').to_owned())
            .collect(),
    }
}

/// Every file's path at `reference` under `under`, from the folder read,
/// and the text of each a measure reads (`measure::is_read`).
pub fn files(
    checkout: &str,
    reference: &str,
    under: &str,
) -> Result<(Vec<String>, Vec<File>), String> {
    let prefix = if under.is_empty() {
        String::new()
    } else {
        format!("{}/", under.trim_end_matches('/'))
    };
    let mut listing = vec!["ls-tree", "-r", "-z", "--full-tree", reference];
    if !prefix.is_empty() {
        listing.extend(["--", prefix.as_str()]);
    }
    let listed = git(checkout, &listing, None)?;
    let mut paths = Vec::new();
    let mut read = Vec::new();
    for entry in listed.split(|byte| *byte == 0) {
        // "<mode> <type> <object>\t<path>"; links and submodules aren't
        // files of this repository's own.
        let entry = String::from_utf8_lossy(entry);
        let Some((about, path)) = entry.split_once('\t') else {
            continue;
        };
        if !about.starts_with("100") {
            continue;
        }
        let Some(inside) = path.strip_prefix(prefix.as_str()) else {
            continue;
        };
        paths.push(inside.to_owned());
        if measure::is_read(inside) {
            let object = about.rsplit(' ').next().unwrap_or_default();
            read.push((inside.to_owned(), object.to_owned()));
        }
    }
    let mut asked = String::new();
    for (_, object) in &read {
        asked.push_str(object);
        asked.push('\n');
    }
    let answered = git(checkout, &["cat-file", "--batch"], Some(asked.into_bytes()))?;
    let texts = batch(&answered)?;
    if texts.len() != read.len() {
        return Err(format!(
            "git gave {} of the {} files asked for",
            texts.len(),
            read.len()
        ));
    }
    let files = read
        .into_iter()
        .zip(texts)
        .map(|((path, _), text)| File { path, text })
        .collect();
    Ok((paths, files))
}

/// Each change merged into `reference`'s own line since `since`, in Unix
/// seconds, or, when some but fewer than `fewest` did, its newest `fewest`
/// since `back`: each merge on its first-parent line, and when the last
/// commit it brought in was made (see `made_last`). A line nothing merged
/// into since `since` gives none, so one gone quiet is no longer judged
/// by its old merges. A change merged by a squash or a
/// fast-forward leaves no merge, so it isn't counted. Each is titled by its
/// body's first line, where a pull request's merge keeps the request's
/// title, or by its subject when the body is empty; one whose title would
/// speak of a merge is titled by a change it brought (see `titled`).
///
/// Git stops at the first commit on the line committed before `since`,
/// rather than passing over it, so a commit dated a day back that was
/// pushed onto the line hides each merge beneath it from the day's read
/// (seen in a run of git 2.56 on 6 December). Reading past one means
/// walking the line to its end each hour, so it is left; core's line
/// is merged into by a train that dates each merge as it makes it.
pub fn merged(
    checkout: &str,
    reference: &str,
    since: i64,
    back: i64,
    fewest: usize,
) -> Result<Vec<Merged>, String> {
    let lately = merges(checkout, reference, since, None)?;
    if lately.is_empty() || lately.len() >= fewest {
        return Ok(lately);
    }
    // A wider read that fails fails the whole, so it's told and no figure
    // of the day's few merges stands in unsaid.
    merges(checkout, reference, back, Some(fewest))
}

/// Each change merged into `reference`'s own line since `since`, the newest
/// `most` of them when given.
fn merges(
    checkout: &str,
    reference: &str,
    since: i64,
    most: Option<usize>,
) -> Result<Vec<Merged>, String> {
    let since = format!("--since=@{since}");
    let most = most.map(|most| format!("--max-count={most}"));
    let format = "--format=%H%x09%ct%x09%P%x09%s%x09%b";
    let mut asked = vec!["log", "-z", "--first-parent", "--merges", &since];
    asked.extend(most.as_deref());
    asked.extend([format, reference, "--"]);
    let log = git(checkout, &asked, None)?;
    let mut merged = Vec::new();
    for record in String::from_utf8_lossy(&log).split('\0') {
        let mut parts = record.splitn(5, '\t');
        let (Some(merge), Some(at), Some(parents), Some(subject), body) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            continue;
        };
        let title = body
            .and_then(|body| body.lines().map(str::trim).find(|line| !line.is_empty()))
            .unwrap_or(subject);
        let mut parents = parents.split(' ');
        let (Some(line_before), Some(brought), Ok(at)) =
            (parents.next(), parents.next(), at.parse::<i64>())
        else {
            continue;
        };
        let range = format!("{line_before}..{brought}");
        let title = titled(checkout, subject, title, &range)?;
        let written = made_last(checkout, &range)?;
        // What the merge brought onto the line it joined, not what that
        // line gained meanwhile. A file it moved is both the path it
        // left and the one it took: read as a rename it would be the
        // new path alone, and a file is judged by its path. So a move
        // is two files of a change's width and a touch of the path it
        // left, which may be named shared though it is gone.
        let files = git(
            checkout,
            &[
                "diff",
                "-z",
                "--name-only",
                "--no-renames",
                line_before,
                merge,
            ],
            None,
        )?;
        let files = String::from_utf8_lossy(&files)
            .split('\0')
            .filter(|file| !file.is_empty())
            .map(str::to_owned)
            .collect();
        if let Some(written) = written {
            merged.push(Merged {
                merge: merge.to_owned(),
                title,
                written,
                landed: at,
                files,
            });
        }
    }
    Ok(merged)
}

/// When the last commit in `range` was made, in Unix seconds: the latest
/// committer time of those that are no merge, and of its merges where
/// it holds nothing else; none where it holds no commit. A rebase or a
/// replay onto the line makes a commit anew and keeps its author's
/// time, so the author's would count a day a commit sat written as a
/// day's wait to merge. A pull that takes the line in before its gate
/// ends in a merge its writer didn't write, which would hide the wait
/// before it, so a merge is passed over.
fn made_last(checkout: &str, range: &str) -> Result<Option<i64>, String> {
    let latest = |merges: &[&str]| -> Result<Option<i64>, String> {
        let asked = [&["log", "--format=%ct"], merges, &[range, "--"]].concat();
        let made = git(checkout, &asked, None)?;
        Ok(String::from_utf8_lossy(&made)
            .lines()
            .filter_map(|time| time.parse::<i64>().ok())
            .max())
    };
    match latest(&["--no-merges"])? {
        None => latest(&[]),
        own => Ok(own),
    }
}

/// How a host's own merge of a pull request opens its subject. Its body
/// then opens with the request's title, its author's words for the
/// change, which are kept whatever they say.
const A_REQUESTS: &str = "Merge pull request #";

/// Whether `title` speaks of a merge: its first word is `merge`, in any
/// case, after a commit's kind where it names one, as `chore(link): `.
/// A kind is one word, so a colon later in a title's own words, as in
/// `Merge main into the pull: keep both readers`, opens no kind.
fn says_a_merge(title: &str) -> bool {
    let words = match title.split_once(": ") {
        Some((kind, words)) if !kind.contains(char::is_whitespace) => words,
        _ => title,
    };
    words
        .split_whitespace()
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("merge"))
}

/// What a merge of `subject` is titled, `title` being its body's first
/// line or that subject: `title`, unless it speaks of a merge and no
/// host wrote it for a request, and then the subject of the newest
/// commit in `range`, what the merge brought, that is no merge itself.
/// A train that merges a pull writes the pull's last commit under its
/// own subject, and a pull's last commit is often its merge of the line
/// it joins: so named, mycelium's widest pulls of 6 December read as
/// merges of main, and their owner took the files counted for main's
/// own (KP0L6A, that day). Where every commit brought is a merge, the
/// title stands.
fn titled(checkout: &str, subject: &str, title: &str, range: &str) -> Result<String, String> {
    if subject.starts_with(A_REQUESTS) || !says_a_merge(title) {
        return Ok(title.to_owned());
    }
    let newest = git(
        checkout,
        &[
            "log",
            "--no-merges",
            "--max-count=1",
            "--format=%s",
            range,
            "--",
        ],
        None,
    )?;
    let newest = String::from_utf8_lossy(&newest).trim().to_owned();
    Ok(if newest.is_empty() {
        title.to_owned()
    } else {
        newest
    })
}

/// Each object's text from `git cat-file --batch`'s answer: a line of
/// "<object> <type> <size>", that many bytes, then a newline.
fn batch(answered: &[u8]) -> Result<Vec<String>, String> {
    let mut texts = Vec::new();
    let mut rest = answered;
    while !rest.is_empty() {
        let end = rest
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or("git's answer ended inside a header")?;
        let header = String::from_utf8_lossy(&rest[..end]);
        let size: usize = header
            .rsplit(' ')
            .next()
            .and_then(|size| size.parse().ok())
            .ok_or_else(|| format!("git answered oddly: {header}"))?;
        let body = rest
            .get(end + 1..end + 1 + size)
            .ok_or("git's answer ended inside a file")?;
        texts.push(String::from_utf8_lossy(body).into_owned());
        rest = rest.get(end + 2 + size..).unwrap_or_default();
    }
    Ok(texts)
}

/// Run git in a checkout, giving it `input` on its standard input from a
/// thread of its own, so a long answer can't stall it while it's asked.
/// What git says on stderr is kept for its failure, read on a thread of
/// its own too, rather than spilt through the answer.
fn git(checkout: &str, arguments: &[&str], input: Option<Vec<u8>>) -> Result<Vec<u8>, String> {
    let failed = |error: &dyn std::fmt::Display| format!("git in {checkout}: {error}");
    let mut child = Command::new("git")
        .arg("-C")
        .arg(checkout)
        .args(arguments)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(&error))?;
    let complaint = child.stderr.take().map(|mut stderr| {
        thread::spawn(move || {
            let mut said = String::new();
            let _ = stderr.read_to_string(&mut said);
            said
        })
    });
    let writing = input
        .zip(child.stdin.take())
        .map(|(input, mut stdin)| thread::spawn(move || stdin.write_all(&input)));
    let mut out = Vec::new();
    if let Some(mut stdout) = child.stdout.take() {
        stdout
            .read_to_end(&mut out)
            .map_err(|error| failed(&error))?;
    }
    if let Some(writing) = writing {
        writing
            .join()
            .map_err(|_| failed(&"its input's writer panicked"))?
            .map_err(|error| failed(&error))?;
    }
    let status = child.wait().map_err(|error| failed(&error))?;
    let complaint = complaint
        .and_then(|reading| reading.join().ok())
        .unwrap_or_default();
    if !status.success() {
        let command = arguments.first().copied().unwrap_or_default();
        let said = complaint
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .map_or_else(|| status.to_string(), |line| line.trim().to_owned());
        return Err(failed(&format!("{command} failed: {said}")));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_answer_is_split_by_its_sizes() {
        let answered = b"aaa blob 3\none\nbbb blob 0\n\nccc blob 4\nt\nwo\n";
        assert_eq!(
            batch(answered).expect("a whole answer wasn't read"),
            ["one", "", "t\nwo"],
            "a file's text was cut at a newline inside it, or an empty one lost"
        );
    }

    mod timed;

    /// When the test's repository starts, as a real date, since git reads
    /// `--since=@` only as a time once it is a date's size.
    const START: i64 = 1_700_000_000;

    /// Run git in `folder` `at` seconds after `START`, as the test's own
    /// author, reading no configuration of the machine's.
    fn commit_at(folder: &std::path::Path, at: i64, arguments: &[&str]) {
        commit_between(folder, at, at, arguments);
    }

    /// Run git in `folder` as `commit_at` does, its commit authored
    /// `authored` seconds after `START` and committed `committed` after
    /// it, as a rebase leaves one: written then, made anew later.
    fn commit_between(folder: &std::path::Path, authored: i64, committed: i64, arguments: &[&str]) {
        let authored = format!("@{} +0000", START + authored);
        let committed = format!("@{} +0000", START + committed);
        let status = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Ada")
            .env("GIT_AUTHOR_EMAIL", "ada@example.com")
            .env("GIT_COMMITTER_NAME", "Ada")
            .env("GIT_COMMITTER_EMAIL", "ada@example.com")
            .env("GIT_AUTHOR_DATE", &authored)
            .env("GIT_COMMITTER_DATE", &committed)
            .stdout(Stdio::null())
            .status()
            .expect("git couldn't be started");
        assert!(status.success(), "git {arguments:?} failed");
    }

    #[test]
    fn several_folders_are_read_each_from_the_top() {
        let folder = tempfile::tempdir().expect("no folder for the repository");
        let path = folder.path();
        for (file, text) in [
            ("a/x/main.tf", "a\n"),
            ("b/main.tf", "b\n"),
            ("c/no.tf", "c\n"),
        ] {
            let file = path.join(file);
            let parent = file.parent().expect("a file with no folder");
            std::fs::create_dir_all(parent).expect("a folder wasn't made");
            std::fs::write(file, text).expect("a file wasn't written");
        }
        commit_at(path, 0, &["init", "-q", "-b", "main"]);
        commit_at(path, 0, &["add", "."]);
        commit_at(path, 0, &["commit", "-q", "-m", "start"]);
        let checkout = path.to_str().expect("the folder's path isn't text");
        let unders = ["a/".to_owned(), "b".to_owned()];
        let (paths, files) = files_in(checkout, "main", &unders).expect("they weren't read");
        assert_eq!(
            paths,
            ["a/x/main.tf", "b/main.tf"],
            "a folder's paths were wrong"
        );
        let texts: Vec<(&str, &str)> = files
            .iter()
            .map(|file| (file.path.as_str(), file.text.as_str()))
            .collect();
        assert_eq!(texts, [("a/x/main.tf", "a\n"), ("b/main.tf", "b\n")]);
        let (one, _) = files_in(checkout, "main", &unders[1..]).expect("it wasn't read");
        assert_eq!(one, ["main.tf"], "one folder's paths weren't its own");
        assert_eq!(
            roots(&unders),
            ["a", "b"],
            "the roots weren't the folders read"
        );
        assert!(roots(&unders[1..]).is_empty(), "one folder read had a root");
    }

    #[test]
    fn a_merge_is_timed_from_the_last_commit_it_brought_in() {
        let folder = tempfile::tempdir().expect("no folder for the repository");
        let path = folder.path();
        let empty = ["commit", "-q", "--allow-empty", "-m"];
        commit_at(path, 1_000, &["init", "-q", "-b", "main"]);
        // The read under test runs with the machine's own configuration,
        // so the repository says renames are found: a machine set to find
        // none would give a moved file's two paths whatever was asked.
        commit_at(path, 1_000, &["config", "diff.renames", "true"]);
        std::fs::write(path.join("moved.rs"), "fn moved() {}\n").expect("no file to move");
        commit_at(path, 1_000, &["add", "moved.rs"]);
        commit_at(path, 1_000, &[empty.as_slice(), &["start"]].concat());
        commit_at(path, 2_000, &["checkout", "-q", "-b", "change"]);
        commit_at(path, 2_000, &[empty.as_slice(), &["first edit"]].concat());
        std::fs::write(path.join("notes.md"), "an edit\n").expect("the edit wasn't written");
        commit_at(path, 2_600, &["add", "notes.md"]);
        commit_at(path, 2_600, &["mv", "moved.rs", "kept.rs"]);
        commit_at(path, 2_600, &["commit", "-q", "-m", "second edit"]);
        commit_at(path, 3_000, &["checkout", "-q", "main"]);
        std::fs::write(path.join("other.md"), "meanwhile\n").expect("main's edit wasn't written");
        commit_at(path, 3_000, &["add", "other.md"]);
        commit_at(path, 3_000, &["commit", "-q", "-m", "meanwhile"]);
        commit_at(
            path,
            5_600,
            &[
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "Merge pull request #1 from change",
                "-m",
                "Show the change",
                "change",
            ],
        );
        let checkout = path.to_str().expect("the folder's path isn't text");
        let timed = merged(checkout, "main", START + 1_500, 0, 0).expect("the merges weren't read");
        assert_eq!(timed.len(), 1, "not one merge: {timed:?}");
        assert_eq!(
            (
                timed[0].title.as_str(),
                timed[0].written - START,
                timed[0].landed - START
            ),
            ("Show the change", 2_600, 5_600),
            "the merge wasn't timed from the last commit it brought, or titled by its body"
        );
        assert_eq!(
            timed[0].files,
            ["kept.rs", "moved.rs", "notes.md"],
            "the merge's files weren't what it brought, without main's meanwhile, a moved \
             file's two paths among them"
        );
        let later = merged(checkout, "main", START + 6_000, 0, 0).expect("the merges weren't read");
        assert!(
            later.is_empty(),
            "a merge before the day was read: {later:?}"
        );
    }

    #[test]
    fn a_merge_whose_title_speaks_of_a_merge_is_titled_by_a_change_it_brought() {
        let folder = tempfile::tempdir().expect("no folder for the repository");
        let path = folder.path();
        let empty = ["commit", "-q", "--allow-empty", "-m"];
        let merge = ["merge", "-q", "--no-ff", "-m"];
        commit_at(path, 1_000, &["init", "-q", "-b", "main"]);
        commit_at(path, 1_000, &[empty.as_slice(), &["start"]].concat());
        // A pull whose last commit takes main in, as a train then writes
        // under its own subject.
        commit_at(path, 2_000, &["checkout", "-q", "-b", "pull"]);
        commit_at(path, 2_000, &[empty.as_slice(), &["first edit"]].concat());
        commit_at(path, 2_100, &[empty.as_slice(), &["second edit"]].concat());
        commit_at(path, 2_200, &["checkout", "-q", "main"]);
        commit_at(path, 2_200, &[empty.as_slice(), &["meanwhile"]].concat());
        commit_at(path, 2_300, &["checkout", "-q", "pull"]);
        let taken = "chore(pull): merge main into the pull";
        commit_at(path, 2_300, &[merge.as_slice(), &[taken, "main"]].concat());
        commit_at(path, 2_400, &["checkout", "-q", "main"]);
        let train = ["Merge 0a1b2c3d on the merge train", "-m", taken, "pull"];
        commit_at(path, 2_400, &[merge.as_slice(), &train].concat());
        // One that brought only a merge, and a request a host merged
        // whose author titled it with the word.
        commit_at(path, 3_000, &["checkout", "-q", "-b", "only", "pull"]);
        commit_at(path, 3_000, &["checkout", "-q", "main"]);
        commit_at(
            path,
            3_000,
            &[empty.as_slice(), &["meanwhile again"]].concat(),
        );
        commit_at(path, 3_100, &["checkout", "-q", "only"]);
        commit_at(
            path,
            3_100,
            &[merge.as_slice(), &["Merge main", "main"]].concat(),
        );
        commit_at(path, 3_200, &["checkout", "-q", "main"]);
        commit_at(
            path,
            3_200,
            &[merge.as_slice(), &["Merge only", "only"]].concat(),
        );
        commit_at(path, 4_000, &["checkout", "-q", "-b", "asked"]);
        commit_at(path, 4_000, &[empty.as_slice(), &["an edit"]].concat());
        commit_at(path, 4_100, &["checkout", "-q", "main"]);
        let hosts = [
            "Merge pull request #7 from asked",
            "-m",
            "Merge Two Readers",
            "asked",
        ];
        commit_at(path, 4_100, &[merge.as_slice(), &hosts].concat());
        // A train's merge whose body titles the pull in its author's
        // words, which stand over its newest commit's.
        commit_at(path, 5_000, &["checkout", "-q", "-b", "worded"]);
        commit_at(path, 5_000, &[empty.as_slice(), &["a last touch"]].concat());
        commit_at(path, 5_100, &["checkout", "-q", "main"]);
        let worded = [
            "Merge 4e5f6a7b on the merge train",
            "-m",
            "Readers Say Their Source",
            "worded",
        ];
        commit_at(path, 5_100, &[merge.as_slice(), &worded].concat());
        let checkout = path.to_str().expect("the folder's path isn't text");
        let titles: Vec<String> = merged(checkout, "main", START + 1_500, 0, 0)
            .expect("the merges weren't read")
            .into_iter()
            .map(|one| one.title)
            .collect();
        assert_eq!(
            titles,
            [
                "Readers Say Their Source",
                "Merge Two Readers",
                "Merge only",
                "second edit"
            ],
            "a train's merge of a pull that ends in a merge of main wasn't titled by the \
             newest change it brought, one that brought only a merge lost its title, or a \
             request's own title or a train's that speaks of no merge was passed over"
        );
    }

    #[test]
    fn a_title_speaks_of_a_merge_by_its_first_word_after_its_kind_in_any_case() {
        let read: Vec<bool> = [
            "Merge main into the pull",
            "merge main",
            "MERGE main",
            "chore(pull): Merge main into the pull",
            "Merged readers say their source",
            "A merge is titled by what it brought",
            "fix(merges): a title is cut at a word",
            "",
            "Merge main into the pull: keep both readers",
        ]
        .into_iter()
        .map(says_a_merge)
        .collect();
        assert_eq!(
            read,
            [true, true, true, true, false, false, false, false, true],
            "a title was read as speaking of a merge, or not, wrongly: the word first in \
             three cases and after a kind, then a longer word, the word later on, a kind \
             naming merges, no title, and the word first with a colon later on"
        );
    }

    #[test]
    fn a_quiet_day_reads_its_newest_merges_since_its_floor() {
        let folder = tempfile::tempdir().expect("no folder for the repository");
        let path = folder.path();
        let empty = ["commit", "-q", "--allow-empty", "-m"];
        commit_at(path, 1_000, &["init", "-q", "-b", "main"]);
        commit_at(path, 1_000, &[empty.as_slice(), &["start"]].concat());
        commit_at(path, 1_500, &[empty.as_slice(), &["no merge"]].concat());
        for (at, name) in [
            (2_000, "one"),
            (3_000, "two"),
            (4_000, "three"),
            (5_000, "four"),
        ] {
            commit_at(path, at, &["checkout", "-q", "-b", name]);
            commit_at(path, at, &[empty.as_slice(), &[name]].concat());
            commit_at(path, at, &["checkout", "-q", "main"]);
            commit_at(path, at, &["merge", "-q", "--no-ff", "-m", name, name]);
        }
        commit_at(path, 5_200, &[empty.as_slice(), &["pushed"]].concat());
        let checkout = path.to_str().expect("the folder's path isn't text");
        let read = |since: i64, back: i64, fewest| -> Vec<String> {
            merged(checkout, "main", START + since, START + back, fewest)
                .expect("the merges weren't read")
                .into_iter()
                .map(|one| one.title)
                .collect()
        };
        assert_eq!(
            read(4_500, 0, 3),
            ["four", "three", "two"],
            "a day of one merge wasn't read as the newest three, and merges alone"
        );
        assert_eq!(
            read(4_500, 3_500, 3),
            ["four", "three"],
            "a quiet day was read past its floor"
        );
        assert!(
            read(5_500, 0, 3).is_empty(),
            "a day with no merge was judged by older ones"
        );
        assert_eq!(
            read(2_500, 0, 2),
            ["four", "three", "two"],
            "a day of more merges than asked wasn't read whole, as before"
        );
        assert_eq!(
            read(2_500, 3_500, 3),
            ["four", "three", "two"],
            "a day of exactly as many merges as asked was widened"
        );
        let older = git(checkout, &["rev-parse", "two^{commit}"], None)
            .expect("an older merge's commit wasn't named");
        let older = String::from_utf8_lossy(&older).trim().to_owned();
        let (folder_of, file) = older.split_at(2);
        std::fs::remove_file(path.join(".git/objects").join(folder_of).join(file))
            .expect("an older merge's commit wasn't taken away");
        assert!(
            merged(checkout, "main", START + 4_500, START, 1).is_ok(),
            "the day's own merge couldn't be read without the older one's commit"
        );
        assert!(
            merged(checkout, "main", START + 4_500, START, 3).is_err(),
            "a wider read that failed didn't fail the read"
        );
    }

    #[test]
    fn a_cut_answer_is_refused() {
        assert!(
            batch(b"aaa blob 9\nshort\n").is_err(),
            "an answer shorter than its size was taken whole"
        );
    }

    #[test]
    fn a_failed_git_says_what_git_said() {
        let refused = git("/nonexistent", &["ls-tree", "HEAD"], None)
            .expect_err("git ran in a folder that isn't there");
        assert!(
            refused.starts_with("git in /nonexistent: ls-tree failed: fatal:"),
            "git's own words weren't kept: {refused}"
        );
    }
}
