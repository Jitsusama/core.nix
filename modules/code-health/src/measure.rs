//! What a repository's files say of its health, read from the files alone
//! so every measure is tested without git: each is a count where more is
//! worse, so cadence holds it against the days before it as it does any.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};

use crate::opening::says_why_long;
use crate::{attributes, lints, notes, owed, reached, stale, terraform};

/// A file of the repository: its path from the folder read, and its text.
pub struct File {
    pub path: String,
    pub text: String,
}

/// A file at `path` holding `text`, for the tests of every measure.
#[cfg(test)]
pub fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_owned(),
        text: text.to_owned(),
    }
}

/// Past this many lines a code file is long, and needs to say why.
pub const LONG: usize = 800;
/// Past this many entries a folder is crowded, and needs to say why.
pub const CROWDED: usize = 40;
/// How many lines in a row, the same in two places, are a duplicate: fewer
/// than eight would count a function's usual opening or a list's tail.
const SAME: usize = 8;
/// How many names each measure's day record keeps, so it stays readable;
/// its counts by file are of every name.
pub const NAMED: usize = 200;
/// The folder of the points of docs/daemons.md each daemon still breaks,
/// as the daemons-agree check keeps it: a README.md and a file for each
/// daemon (tests/rules/waiting.nix).
pub const DAEMONS_WAITING: &str = "tests/rules/daemons-agree-waiting/";
/// The folders of the lines a repository's files may still say that name
/// what builds on it, as its stands-alone checks keep them: in each a
/// README.md and a file for each entry, a file or a folder with the most
/// lines it may say (tests/rules/waiting.nix).
pub const NAMES_HELD: [&str; 4] = [
    "tests/repository/stands-alone-dated-waiting/",
    "tests/repository/stands-alone-holds-bare-waiting/",
    "tests/repository/stands-alone-holds-waiting/",
    "tests/repository/stands-alone-waiting/",
];

/// The files a tool runs by their name alone, so nothing need name them
/// to reach them (reached.rs), and a folder is entered from (notes.rs).
pub const RUN_BY_NAME: &[&str] = &[
    "main.rs",
    "lib.rs",
    "mod.rs",
    "build.rs",
    "flake.nix",
    "default.nix",
    "shell.nix",
    "index.ts",
    "index.js",
    "__init__.py",
];

/// The extensions of the files counted as code.
const CODE: &[&str] = &[
    "bash", "c", "cc", "cjs", "cpp", "go", "h", "js", "lua", "mjs", "nix", "py", "qml", "rb", "rs",
    "sh", "tf", "ts", "tsx",
];

/// A repository's figures, by measure, what each counted, by name, and
/// each measure that couldn't be read this time, with why: a measure
/// with nothing to count is in none of the three, so a reader of the
/// hour can tell one that found nothing from one that couldn't look.
/// A measure of the merges also keeps what places each entry it names
/// with an owner (see `merges::Named`).
#[derive(Debug, Default, PartialEq)]
pub struct Health {
    pub figures: BTreeMap<&'static str, f64>,
    pub named: BTreeMap<&'static str, Vec<String>>,
    pub unread: BTreeMap<&'static str, String>,
    pub placed: BTreeMap<&'static str, Vec<crate::merges::Named>>,
}

impl Health {
    pub fn put(&mut self, measure: &'static str, names: Vec<String>, count: usize) {
        self.figures.insert(measure, figure(count));
        self.named.insert(measure, names);
    }

    /// Says that `measure` couldn't be read, and `why`.
    pub fn left(&mut self, measure: &'static str, why: &str) {
        self.unread.insert(measure, why.to_owned());
    }
}

/// A path's extension, past its last dot, or `""` where it has none.
pub fn extension(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or("", |(_, extension)| extension)
}

/// Whether a path is a code file this reads.
pub fn is_code(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let generated = name.ends_with(".min.js") || path.split('/').any(|part| part == "node_modules");
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    !generated && extension.is_some_and(|extension| CODE.contains(&extension))
}

/// Whether a path's text is read by a measure: code, a folder's note, a
/// quarantine, a lint config, or any file of words or settings that can
/// name another file and so reach it (reached.rs).
pub fn is_read(path: &str) -> bool {
    let mentions = matches!(
        extension(path),
        "md" | "json" | "jsonc" | "toml" | "yaml" | "yml"
    ) && !path.split('/').any(|part| part == "node_modules");
    is_code(path)
        || is_note(path)
        || is_quarantine(path)
        || lints::is_config(path)
        || terraform::is_terraform(path)
        || mentions
}

/// Whether a path is a folder's note, which says why it's crowded.
pub fn is_note(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "README.md" || name == "AGENTS.md"
}

/// Whether a path is a list of tests put aside for failing at random, as
/// a merge net keeps in `quarantine.json`, or in a file for each test in a
/// `quarantine/` folder, so changes to different tests don't meet.
pub fn is_quarantine(path: &str) -> bool {
    let mut parts = path.rsplit('/');
    let name = parts.next().unwrap_or(path);
    name == "quarantine.json"
        || (parts.next() == Some("quarantine")
            && name
                .strip_suffix(".json")
                .is_some_and(|test| !test.is_empty()))
}

/// Every measure `measure` counts, those it leaves out when a repository
/// keeps none of what they count among them, so a count held at a change
/// (held.rs) reads one left out as none rather than refusing it.
pub const COUNTED: [&str; 15] = [
    "long-files",
    "suppressions",
    "crowded-folders",
    "duplicated-lines",
    "quarantined-tests",
    "lints-off",
    "unreached-files",
    "folders-without-notes",
    "stale-paths",
    "vm-test-lines",
    "daemons-waiting",
    "modules-for-core",
    "module-lines-for-core",
    "paths-into-core",
    "names-held",
];

/// Every measure of `files`, given `paths`, every file's path, so a folder
/// is counted by everything in it and not only what's read.
pub fn measure(paths: &[String], files: &[File], roots: &[String]) -> Health {
    let mut health = Health::default();
    let code: Vec<&File> = files.iter().filter(|file| is_code(&file.path)).collect();

    let long: Vec<String> = code
        .iter()
        .filter(|file| file.text.lines().count() > LONG && !says_why_long(&file.text))
        .map(|file| file.path.clone())
        .collect();
    let count = long.len();
    health.put("long-files", long, count);

    let suppressions: Vec<String> = code
        .iter()
        .flat_map(|file| {
            let at = |number: usize| format!("{}:{number}", file.path);
            // Rust is read whole, since what a line opens in decides it.
            if extension(&file.path) == "rs" {
                return attributes::lines_turning_a_lint_off(&file.text)
                    .into_iter()
                    .map(at)
                    .collect::<Vec<_>>();
            }
            file.text
                .lines()
                .enumerate()
                .filter(|(_, line)| suppresses(&file.path, line))
                .map(|(number, _)| at(number + 1))
                .collect()
        })
        .collect();
    let count = suppressions.len();
    health.put("suppressions", suppressions, count);

    let crowded = crowded(paths, files);
    let count = crowded.len();
    health.put("crowded-folders", crowded, count);

    let (lines, places) = duplicated(&code);
    health.put("duplicated-lines", places, lines);

    // A repository keeping no quarantine has no figure for it, rather
    // than a nought that would say its tests were all trusted.
    let lists: Vec<&File> = files
        .iter()
        .filter(|file| is_quarantine(&file.path))
        .collect();
    if !lists.is_empty() {
        // A test listed for two causes is still one test: on 6 December
        // core's list held sixteen tests in seventeen entries, the
        // connection's in two, and was said to be one over its sixteen.
        let mut seen = BTreeSet::new();
        let quarantined: Vec<String> = lists
            .iter()
            .flat_map(|file| quarantined(&file.text))
            .filter(|test| test == UNNAMED || seen.insert(test.clone()))
            .collect();
        let count = quarantined.len();
        health.put("quarantined-tests", quarantined, count);
    }

    let turned_off = lints::turned_off(files);
    let count = turned_off.len();
    health.put("lints-off", turned_off, count);

    let unreached = reached::unreached(paths, files);
    let count = unreached.len();
    health.put("unreached-files", unreached, count);

    let bare = notes::without_notes(paths, files, roots);
    let count = bare.len();
    health.put("folders-without-notes", bare, count);

    let gone = stale::stale(paths, files);
    let count = gone.len();
    health.put("stale-paths", gone, count);

    if let Some((named, lines)) = vm_test_lines(&code) {
        health.put("vm-test-lines", named, lines);
    }

    // Likewise a repository holding no daemons to docs/daemons.md.
    let waiting: Vec<&File> = files
        .iter()
        .filter(|file| file.path.starts_with(DAEMONS_WAITING))
        .collect();
    if !waiting.is_empty() {
        // Only the folder's own .nix files are entries, as waiting.nix reads it.
        let points: Vec<String> = waiting
            .iter()
            .filter(|file| {
                file.path
                    .strip_prefix(DAEMONS_WAITING)
                    .is_some_and(|entry| !entry.contains('/') && extension(entry) == "nix")
            })
            .flat_map(|file| waiting_points(&file.text))
            .collect();
        let count = points.len();
        health.put("daemons-waiting", points, count);
    }

    // Likewise a repository keeping no list of what it owes core.
    for (measure, (named, count)) in owed::figures(files) {
        health.put(measure, named, count);
    }

    // Likewise a repository keeping no list of names it is to stop saying.
    if let Some((named, lines)) = names_held(files) {
        health.put("names-held", named, lines);
    }
    health
}

/// The lines a repository's lists still let name what builds on it, and
/// each place by its lines, most first; none when it keeps no such list.
/// The figure is what its gate lets it say, the sum of every entry, so it
/// falls as an entry is lowered and never by a line taken out alone.
fn names_held(files: &[File]) -> Option<(Vec<String>, usize)> {
    if !files.iter().any(|file| in_names_held(&file.path).is_some()) {
        return None;
    }
    // Only a list's own .nix files are entries, as waiting.nix reads it.
    let mut held: Vec<(usize, String)> = files
        .iter()
        .filter(|file| {
            in_names_held(&file.path)
                .is_some_and(|entry| !entry.contains('/') && extension(entry) == "nix")
        })
        .flat_map(|file| held_lines(&file.text))
        .collect();
    held.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let lines = held.iter().map(|(lines, _)| lines).sum();
    let named = held
        .into_iter()
        .map(|(lines, place)| format!("{place}: {lines} lines"))
        .collect();
    Some((named, lines))
}

/// A path's part below the list of `NAMES_HELD` it lies in, if in any.
fn in_names_held(path: &str) -> Option<&str> {
    NAMES_HELD.iter().find_map(|list| path.strip_prefix(list))
}

/// The lines each place may still say, with the place, from a list's
/// entry: `"place" = 3;`, or `"place" = {` opening a set whose
/// `lines = 3;` says them beside the day they are to be gone by.
fn held_lines(text: &str) -> Vec<(usize, String)> {
    let mut held = Vec::new();
    let mut place: Option<String> = None;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
    {
        let Some((name, value)) = line.split_once(" = ") else {
            continue;
        };
        let name = name.trim_start_matches(['{', ' ']);
        let lines = value
            .split(';')
            .next()
            .and_then(|count| count.trim().parse().ok());
        match (name.strip_prefix('"'), lines) {
            (Some(quoted), Some(lines)) => {
                held.push((lines, quoted.trim_end_matches('"').to_owned()));
            }
            (Some(quoted), None) => place = Some(quoted.trim_end_matches('"').to_owned()),
            (None, Some(lines)) if name == "lines" => {
                held.extend(place.take().map(|place| (lines, place)));
            }
            _ => {}
        }
    }
    held
}

/// The lines of a repository's VM tests, less blanks and comments, and each
/// test by its lines, most first; none when it keeps no VM tests, rather
/// than a nought that would say it keeps them cheap. A VM test is the
/// dearest level a test can be at, so a case moved down to a unit test, as
/// the quality standard's rule 6 has it, shows here as fewer lines.
fn vm_test_lines(code: &[&File]) -> Option<(Vec<String>, usize)> {
    let mut tests: Vec<(usize, &str)> = code
        .iter()
        .filter(|file| file.path.ends_with("vm-test.py"))
        .map(|file| {
            let lines = file
                .text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .count();
            (lines, file.path.as_str())
        })
        .collect();
    if tests.is_empty() {
        return None;
    }
    tests.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let total = tests.iter().map(|(lines, _)| lines).sum();
    let named = tests
        .into_iter()
        .map(|(lines, path)| format!("{path}: {lines} lines"))
        .collect();
    Some((named, total))
}

/// The points each daemon waits on, as `daemon: point`, from a list of
/// `daemon = [ "point" ... ];` entries, one or several lines each, in a
/// set of its own or of them all.
fn waiting_points(text: &str) -> Vec<String> {
    let mut points = Vec::new();
    let mut daemon: Option<String> = None;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
    {
        let rest = match line.split_once(" = [") {
            Some((name, rest)) => {
                let name = name.trim_start_matches(['{', ' ']);
                daemon = Some(name.trim_matches('"').to_owned());
                rest
            }
            None => line,
        };
        if let Some(name) = &daemon {
            let quoted = rest.split('"').skip(1).step_by(2);
            points.extend(quoted.map(|point| format!("{name}: {point}")));
        }
        if rest.contains(']') {
            daemon = None;
        }
    }
    points
}

/// What an entry of a quarantine list that names no test is counted as,
/// each one a test of its own.
const UNNAMED: &str = "unnamed";

/// The tests a quarantine list's entries name, one for each entry: a
/// list of entries, each naming its test. An entry with no name still
/// counts, as `UNNAMED`.
fn quarantined(text: &str) -> Vec<String> {
    let entries: Vec<serde_json::Value> = serde_json::from_str(text).unwrap_or_default();
    entries
        .iter()
        .map(|entry| {
            entry
                .get("test")
                .and_then(serde_json::Value::as_str)
                .unwrap_or(UNNAMED)
                .to_owned()
        })
        .collect()
}

/// Whether a note says `words` anywhere, its lines joined and each word
/// whole, as core's every-long-file-says-why reads a folder's reason, so
/// a folder that rule passes isn't counted crowded here.
fn mentions(file: &File, words: &str) -> bool {
    let joined = file.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let word = |c: char| c.is_alphanumeric() || c == '_';
    joined.match_indices(words).any(|(at, _)| {
        let before = joined[..at].chars().next_back();
        let after = joined[at + words.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

/// Whether a line of a code file turns a linter off, by its language's
/// own way of saying so, so a string naming one in other code isn't one.
/// Rust's are read apart, by `attributes`.
fn suppresses(path: &str, line: &str) -> bool {
    let extension = path.rsplit_once('.').map_or("", |(_, extension)| extension);
    // A mark is a comment's only where no quote before it is left open.
    let comment = |mark: &str, markers: &[&str]| {
        line.match_indices(mark).any(|(at, _)| {
            let before = &line[..at];
            let quoted = ['"', '\'']
                .iter()
                .any(|quote| before.matches(*quote).count() % 2 == 1);
            let said = line[at + mark.len()..].trim_start();
            !quoted && markers.iter().any(|marker| said.starts_with(marker))
        })
    };
    match extension {
        "py" => comment(
            "#",
            &["noqa", "type: ignore", "pyright: ignore", "pylint: disable"],
        ),
        "sh" | "bash" => comment("#", &["shellcheck disable"]),
        "qml" => comment("//", &["qmllint disable"]),
        "js" | "mjs" | "cjs" | "ts" | "tsx" => comment(
            "//",
            &[
                "biome-ignore",
                "eslint-disable",
                "@ts-ignore",
                "@ts-expect-error",
                "@ts-nocheck",
            ],
        ),
        "nix" => comment("#", &["deadnix: skip"]),
        // Terraform comments start with either mark, and trivy still reads
        // tfsec's older form.
        "tf" => {
            let markers = ["tflint-ignore", "trivy:ignore", "tfsec:ignore"];
            comment("#", &markers) || comment("//", &markers)
        }
        _ => false,
    }
}

/// Each folder holding more than `CROWDED` entries whose note doesn't say
/// why, the files and folders right in it counted alike.
fn crowded(paths: &[String], files: &[File]) -> Vec<String> {
    let mut entries: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for path in paths {
        let mut rest = path.as_str();
        while let Some((folder, _)) = rest.rsplit_once('/') {
            let entry = &path[..rest.len()];
            entries.entry(folder).or_default().insert(entry);
            rest = folder;
        }
        entries.entry("").or_default().insert(&path[..rest.len()]);
    }
    let reasoned: BTreeSet<&str> = files
        .iter()
        .filter(|file| is_note(&file.path) && mentions(file, "Many entries because"))
        .map(|file| file.path.rsplit_once('/').map_or("", |(folder, _)| folder))
        .collect();
    entries
        .into_iter()
        .filter(|(folder, inside)| inside.len() > CROWDED && !reasoned.contains(folder))
        .map(|(folder, _)| {
            if folder.is_empty() {
                ".".to_owned()
            } else {
                folder.to_owned()
            }
        })
        .collect()
}

/// The lines of code that repeat `SAME` or more lines found earlier, in
/// the same file or another, and where each run of them begins. Blank
/// lines and lines of punctuation alone are passed over, so a run of
/// closing braces is no duplicate.
fn duplicated(code: &[&File]) -> (usize, Vec<String>) {
    let mut first: HashMap<u64, (usize, usize)> = HashMap::new();
    let mut repeated: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut places = Vec::new();
    for (index, file) in code.iter().enumerate() {
        let kept: Vec<(usize, &str)> = file
            .text
            .lines()
            .enumerate()
            .map(|(number, line)| (number, line.trim()))
            .filter(|(_, line)| line.chars().filter(|c| c.is_alphanumeric()).count() >= 3)
            .collect();
        let mut run_ends = 0;
        for start in 0..kept.len().saturating_sub(SAME - 1) {
            let window = &kept[start..start + SAME];
            let mut hasher = DefaultHasher::new();
            for (_, line) in window {
                line.hash(&mut hasher);
            }
            let key = hasher.finish();
            match first.get(&key) {
                Some(&(at, line)) if (at, line) != (index, window[0].0) => {
                    if start >= run_ends {
                        places.push(format!(
                            "{}:{} repeats {}:{}",
                            file.path,
                            window[0].0 + 1,
                            code[at].path,
                            line + 1
                        ));
                    }
                    repeated.extend(window.iter().map(|(number, _)| (index, *number)));
                    run_ends = start + SAME;
                }
                Some(_) => {}
                None => {
                    first.insert(key, (index, window[0].0));
                }
            }
        }
    }
    (repeated.len(), places)
}

/// A count as a figure; no repository holds four billion of anything.
fn figure(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests;
