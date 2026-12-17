//! code-health reads each repository it's given as one of its refs holds
//! it and writes the day's figures, so `cadence day` holds each against
//! the days before it and a repository getting messier is named at its
//! next read: its long files with no reason, its suppressions, its crowded
//! folders with no reason, its lines of code repeated from elsewhere, the
//! tests its merge net keeps in quarantine, the points its daemons wait on
//! to agree and the lines of its VM tests (measure.rs says how each is
//! counted, attributes.rs how a Rust line turns a lint off); the lints its
//! configs turn off (lints.rs), its files nothing reaches (reached.rs) and
//! its folders that don't say what they hold (notes.rs), as the quality
//! standard has them; its Terraform's files not as `tofu fmt` writes them,
//! what tflint finds, what trivy finds insecure (terraform.rs) and what
//! `tofu validate` refuses or warns of (`terraform_validate.rs`), what of
//! it says nothing of what it is (`terraform_docs.rs`) and what of it
//! nothing tests (`terraform_tests.rs`); what a machine repository still
//! owes core, its modules any machine could use and its paths into
//! core's source (owed.rs); and how long the changes it merged in the
//! last day took from last commit to merge (merges.rs).
//!
//! It writes `<date>.json` in its folder as `{repo: {measure: figure}}`,
//! the form cadence reads, `<date>-named.json` beside it naming the first
//! 200 of what each figure counted, so a figure that rose is traced to its
//! files, and `<date>-files.json` counting all of them by file. A
//! repository it can't read is said and left out, as cadence leaves out
//! any source it can't read; it fails only when it reads none. It answers
//! with each repository's figures and the files it wrote, wrapped to the
//! terminal, or as `code-health.day/1` under `--json`. It writes
//! `hour.json` too, each figure held against the target `--target` gives
//! it, beside the hour before's and its owner (hour.rs), for cadence's
//! hourly read. Run again in a day, the day's files say the last run.
//!
//!     code-health --repo NAME=CHECKOUT... [--ref NAME=REF]...
//!         [--under NAME=FOLDER]... [--target NAME/MEASURE=FIGURE]...
//!         [--owner NAME[/MEASURE|:FOLDER]=OWNER]... [--held-in NAME=FILE]...
//!         [--into FOLDER]
//!
//! A repository is read at `origin/main` unless `--ref` names another, and
//! whole unless `--under` names the folder that's it in a larger one,
//! whose merges are the larger one's, so it isn't timed; `--under` given
//! again names another folder of it, each path then said from the larger
//! one's top. A target or an owner names one of the measures it reads, so
//! a misspelt one is refused rather than left unjudged; an owner of a
//! FOLDER, said from the repository's top as its files are, owns what the
//! hour names in it (options.rs). A repository that holds itself to
//! figures of its own says them in the file `--held-in` names, by its
//! path as its files are said, and is judged by them as the ref read
//! holds them, ahead of the targets its machine gives (own.rs).
//!
//!     code-health stale TREE WAITING
//!
//! holds one measure at a change rather than counting it each hour: it
//! fails naming each comment in the folder TREE that names a path gone
//! (stale.rs), but those the file WAITING lists as `file path`, one a
//! line and once for each mention, and each line listed more often than
//! it's found, so the list only shrinks (tree.rs). The same rule then
//! counts each hour and holds each change.
//!
//!     code-health held TREE MEASURE=FIGURE...
//!
//! holds each measure named at its figure at a change, for a count ruled
//! a ratchet: it fails naming each counted above its figure in the folder
//! TREE, so the change raising it is asked of its author at review, and
//! says each under its figure, so the figure is lowered to keep it
//! (held.rs).
//!
//!     code-health own FILE
//!
//! says the figures the file FILE holds as `--held-in` reads it, so a
//! repository's checks see the hour reads them as its own tools do.
//!
//!     code-health due [FOLDER]
//!
//! says why a read is due, or fails where today's is made: its machine
//! asks it before each of a day's starts, so a day is read once (due.rs).

mod attributes;
mod due;
mod git;
mod held;
mod hour;
mod lints;
mod measure;
mod merges;
mod notes;
mod opening;
mod options;
mod owed;
mod own;
mod reached;
mod stale;
mod terraform;
mod terraform_docs;
mod terraform_tests;
mod terraform_validate;
mod tree;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jiff::{Timestamp, Zoned};
use serde_json::json;
use terminal_kit::{Context, Exit, Failure, Help, Pen, Room, layout};

/// Each measure of the merges `repo` is timed by, as of now and as git
/// gives its merges (see `merges::put`). The error says which of them
/// it left out.
fn put_merges(health: &mut measure::Health, repo: &options::Repo) -> Result<(), String> {
    let now = Timestamp::now().as_second();
    merges::put(health, now, |since, back, fewest| {
        git::merged(&repo.checkout, &repo.reference, since, back, fewest)
    })
}

/// How a figure is said to a person, by its measure: those of the day's
/// merges are medians, and one of them is minutes.
fn figure_said(measure: &str, figure: f64) -> String {
    match measure {
        "edit-to-merge" => format!("{figure} min, the median"),
        "files-per-change" => format!("{figure}, the median"),
        _ => format!("{figure}"),
    }
}

fn help() -> Help {
    Help::new(
        "code-health",
        "writes the day's figures of how messy each repository is",
    )
    .example(
        "code-health --repo core=~/src/core.nix",
        "reads core at origin/main, for cadence",
    )
    .example(
        "code-health --repo zone=~/world --ref zone=main --under zone=home/me",
        "reads one folder of a larger repository",
    )
    .example(
        "code-health stale ~/src/core.nix waiting.txt",
        "fails on a comment naming a path that's gone, but those waiting",
    )
    .example(
        "code-health held tracked/ duplicated-lines=10761",
        "fails on a count above its figure, over a copy of the tracked files",
    )
    .example("code-health due", "says whether a read is due")
    .option(
        "--repo NAME=CHECKOUT",
        "a repository to read, by the name cadence says",
    )
    .option("--ref NAME=REF", "the ref it's read at; origin/main")
    .option(
        "--under NAME=FOLDER",
        "the folder that's it in a larger one",
    )
    .option(
        "--target NAME/MEASURE=FIGURE",
        "the most a measure should be, for the hour's file",
    )
    .option(
        "--held-in NAME=FILE",
        "the file of it that says the figures it holds itself at",
    )
    .option("--set-on NAME/MEASURE=DAY", "the day a target was set")
    .option("--note NAME/MEASURE=WORDS", "why a target is what it is")
    .option(
        "--owner NAME[/MEASURE|:FOLDER]=OWNER",
        "who owns a repository, one measure of it, or a folder",
    )
    .option(
        "--into FOLDER",
        "where the day's files go; ~/.local/state/code-health",
    )
    .exit(
        Exit::Failed,
        "the day's files couldn't be written; due: today's read is made",
    )
    .exit(Exit::NotFound, "no repository could be read")
    .exit(
        Exit::Refused,
        "stale: a comment names what's gone, or the list what's back; \
         held: a count is above its figure; own: the file's figures can't be read",
    )
}

/// `code-health held TREE MEASURE=FIGURE...`: each measure counted in
/// `tree` above the figure it's held at said and failed on, and each
/// under it said, so its figure is lowered.
fn held_counts(context: &Context, tree: &str, given: &[String]) -> Result<(), Failure> {
    let given = held::given(given)
        .map_err(|what| Failure::new(Exit::Usage, what).try_this("code-health --help"))?;
    let (paths, files) = tree::files(Path::new(tree))
        .map_err(|what| Failure::new(Exit::NotFound, "the tree couldn't be read").because(what))?;
    let health = measure::measure(&paths, &files, &git::roots(&[]));
    let judged = held::judge(&health.figures, &given)
        .map_err(|what| Failure::new(Exit::Usage, what).try_this("code-health --help"))?;
    let said: Vec<&str> = judged
        .raised
        .iter()
        .chain(&judged.fallen)
        .map(String::as_str)
        .collect();
    if !said.is_empty() {
        // Said as lines, each ended, so a refusal after them starts its own.
        let mut said = said.join("\n");
        said.push('\n');
        context.say(&said).map_err(|error| {
            Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
        })?;
    }
    if judged.raised.is_empty() {
        return Ok(());
    }
    Err(
        Failure::new(Exit::Refused, "a count is above the figure it's held at")
            .because("each is named above"),
    )
}

/// `code-health stale TREE WAITING`: each comment in `tree` naming a path
/// that's gone, but those `waiting` lists, said and failed on, as is each
/// line of `waiting` listed more often than it's found.
fn stale_held(context: &Context, tree: &str, waiting: &str) -> Result<(), Failure> {
    let (paths, files) = tree::files(Path::new(tree))
        .map_err(|what| Failure::new(Exit::NotFound, "the tree couldn't be read").because(what))?;
    let listed = fs::read_to_string(waiting).map_err(|why| {
        Failure::new(Exit::NotFound, "the waiting list couldn't be read")
            .because(format!("{waiting}: {why}"))
    })?;
    let listed: Vec<String> = listed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    let (new, gone) = tree::held(&stale::stale(&paths, &files), &listed);
    let mut said = Vec::new();
    if !new.is_empty() {
        said.push("These comments name what isn't there; name where it is now:".to_owned());
        said.extend(new.iter().map(|named| format!("  {named}")));
    }
    if !gone.is_empty() {
        said.push("These wait on less now; list each as often as it's found:".to_owned());
        said.extend(gone.iter().map(|line| format!("  {line}")));
    }
    if said.is_empty() {
        return Ok(());
    }
    // Said as lines, each ended, so the refusal after them starts its own.
    let mut said = said.join("\n");
    said.push('\n');
    context.say(&said).map_err(|error| {
        Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
    })?;
    Err(
        Failure::new(Exit::Refused, "a comment or the waiting list is stale")
            .because("each is named above"),
    )
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), run)
}

/// The folders a repository's owners are given that hold no file read,
/// each warned of, since what they should own goes to another.
fn stray_owners(
    context: &Context,
    name: &str,
    repo: &options::Repo,
    paths: &[String],
) -> Vec<String> {
    let read = match repo.under.as_slice() {
        [] => repo.reference.clone(),
        [under] => format!(
            "{} under {under} (whose folders count from inside it)",
            repo.reference
        ),
        unders => format!(
            "{} under {} (whose folders count from the repository's top)",
            repo.reference,
            unders.join(", ")
        ),
    };
    let stray = hour::astray(&repo.judged.folders, paths);
    for folder in &stray {
        let said = format!(
            "{name}'s owner of {folder:?} owns nothing: no file read at {read} is given to \
             it, so what it should own goes to the owner of a folder above it, else the \
             measure's or {name}'s"
        );
        let _ = context.tell("caution", "warning", &said);
    }
    stray.into_iter().map(str::to_owned).collect()
}

/// What each of `repos` is judged by, held to its own figures in `theirs`
/// where it gave them (own.rs), each it couldn't be held to warned of.
fn judged_by(
    context: &Context,
    repos: BTreeMap<String, options::Repo>,
    theirs: &BTreeMap<String, Result<own::Own, String>>,
) -> BTreeMap<String, hour::Judged> {
    let (judged, cautions) = own::judged(repos, theirs);
    for said in cautions {
        let _ = context.tell("caution", "warning", &said);
    }
    judged
}

/// What a mode run over one change's tree says, `stale` or `held`, or
/// over a file of a repository's own figures, `own`; `None` when the
/// words given name none of them, so they're the hourly read's.
fn change_mode(context: &Context) -> Option<Result<(), Failure>> {
    match context.args.as_slice() {
        [mode, tree, waiting] if mode == "stale" => Some(stale_held(context, tree, waiting)),
        [mode, tree, given @ ..] if mode == "held" => Some(held_counts(context, tree, given)),
        [mode, file] if mode == "own" => Some(own::said(context, file)),
        [mode] if mode == "due" => Some(due::said(context, &state())),
        [mode, folder] if mode == "due" => Some(due::said(context, Path::new(folder))),
        _ => None,
    }
}

fn run(context: &Context) -> Result<(), Failure> {
    if let Some(said) = change_mode(context) {
        return said;
    }
    let (repos, into) = options::parse(&context.args)
        .map_err(|what| Failure::new(Exit::Usage, what).try_this("code-health --help"))?;
    let into = into.unwrap_or_else(state);
    let mut figures = BTreeMap::new();
    let mut named = BTreeMap::new();
    let mut left_out = BTreeMap::new();
    let mut unread = BTreeMap::new();
    let mut placed = BTreeMap::new();
    let mut theirs = BTreeMap::new();
    for (name, repo) in &repos {
        match git::files_in(&repo.checkout, &repo.reference, &repo.under) {
            Ok((paths, files)) => {
                let stray = stray_owners(context, name, repo, &paths);
                theirs.extend(own::of(repo, &files).map(|own| (name.clone(), own)));
                let roots = git::roots(&repo.under);
                let mut health = measure::measure(&paths, &files, &roots);
                let count = stray.len();
                health.put(hour::STRAY_OWNERS, stray, count);
                put_terraform(&mut health, &paths, &files).unwrap_or_else(|error| {
                    let said = format!("{name}'s Terraform left out: {}", joined(&error));
                    let _ = context.tell("caution", "warning", &said);
                });
                if repo.under.is_empty() {
                    put_merges(&mut health, repo).unwrap_or_else(|error| {
                        let said = format!("{name}'s {}", joined(&error));
                        let _ = context.tell("caution", "warning", &said);
                    });
                }
                figures.insert(name.clone(), health.figures);
                named.insert(name.clone(), health.named);
                placed.insert(name.clone(), health.placed);
                // Each why on one line, as a warning's is, since a tool's
                // own words run to several.
                let whys = health.unread.into_iter();
                let whys: BTreeMap<&str, String> =
                    whys.map(|(measure, why)| (measure, joined(&why))).collect();
                unread.insert(name.clone(), whys);
            }
            Err(error) => {
                let said = format!("{name} left out: {}", joined(&error));
                let _ = context.tell("caution", "warning", &said);
                left_out.insert(name.clone(), error);
            }
        }
    }
    if figures.is_empty() {
        return Err(Failure::new(Exit::NotFound, "no repository could be read")
            .because("each was left out, as its line above says"));
    }
    let now = Zoned::now();
    let date = now.strftime("%Y-%m-%d").to_string();
    write(&into, &date, &figures, &named).map_err(|what| Failure::new(Exit::Failed, what))?;
    let judged = judged_by(context, repos, &theirs);
    let before = fs::read_to_string(into.join("hour.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    let at = now.timestamp().to_string();
    let earlier = earlier_counts(&into, &date);
    let days = newest_days(&into);
    let mut hour = hour::hour(
        &at,
        &figures,
        &named,
        &judged,
        before.as_ref(),
        earlier.as_ref(),
        &days,
    );
    hour::unread(&mut hour, &unread, &judged);
    hour::placed(&mut hour, &placed, &judged);
    let hour = due::noting(hour, &left_out);
    write_whole(&into, "hour.json", &hour).map_err(|what| Failure::new(Exit::Failed, what))?;
    let day = Day {
        date: &date,
        into: &into,
        figures: &figures,
        left_out: &left_out,
    };
    if context.format().is_json() {
        context.answer(&day.json())
    } else {
        context.say(&day.said(&context.out, context.room))
    }
    .map_err(|error| {
        Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
    })
}

/// What a tool said, its lines joined with semicolons, since the kit
/// holds a warning to one line and would otherwise run them together. A
/// line ending in a colon already leads into the next, so only a space
/// follows it.
fn joined(said: &str) -> String {
    let mut out = String::new();
    for line in said.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if !out.is_empty() {
            out.push_str(if out.ends_with(':') { " " } else { "; " });
        }
        out.push_str(line);
    }
    out
}

/// The measures Terraform's tools read, which one of them failing
/// leaves out together.
const BY_TOOLS: [&str; 5] = [
    "tf-unformatted",
    "tflint-findings",
    "trivy-findings",
    "tf-invalid",
    "tf-warnings",
];

/// Each Terraform measure of a repository's files, where it holds any;
/// the tools' reads are left out whole when one of them can't run, and
/// each is then said in `health` as unread, with why, as a merges
/// measure is (see `merges::put`).
fn put_terraform(
    health: &mut measure::Health,
    paths: &[String],
    files: &[measure::File],
) -> Result<(), String> {
    if let Some(undocumented) = terraform_docs::undocumented(files) {
        let count = undocumented.len();
        health.put("tf-undocumented", undocumented, count);
    }
    if let Some(untested) = terraform_tests::untested(paths) {
        let count = untested.len();
        health.put("tf-untested", untested, count);
    }
    if let Some(read) = terraform::read(files) {
        let read = read.inspect_err(|error| {
            for measure in BY_TOOLS {
                health.left(measure, error);
            }
        })?;
        let [unformatted, findings, insecure, invalid, warned] = BY_TOOLS;
        let count = read.unformatted.len();
        health.put(unformatted, read.unformatted, count);
        let count = read.findings.len();
        health.put(findings, read.findings, count);
        let count = read.insecure.len();
        health.put(insecure, read.insecure, count);
        let count = read.invalid.len();
        health.put(invalid, read.invalid, count);
        let count = read.warned.len();
        health.put(warned, read.warned, count);
    }
    Ok(())
}

/// What a day's read found, as it's answered.
struct Day<'a> {
    date: &'a str,
    into: &'a Path,
    figures: &'a BTreeMap<String, BTreeMap<&'static str, f64>>,
    left_out: &'a BTreeMap<String, String>,
}

impl Day<'_> {
    fn files(&self) -> [PathBuf; 4] {
        [
            self.into.join(format!("{}.json", self.date)),
            self.into.join(format!("{}-named.json", self.date)),
            self.into.join(format!("{}-files.json", self.date)),
            self.into.join("hour.json"),
        ]
    }

    /// The figures for a script, as unrounded as they're written.
    fn json(&self) -> serde_json::Value {
        json!({
            "schema": "code-health.day/1",
            "date": self.date,
            "written": self.files(),
            "figures": self.figures,
            "left_out": self.left_out,
        })
    }

    /// Each repository's figures as facts under its name, a measure's
    /// words parted where its name joins them, and the files written last.
    fn said(&self, pen: &Pen, room: Room) -> String {
        let mut blocks: Vec<Vec<String>> = self
            .figures
            .iter()
            .map(|(repo, figures)| {
                let said: Vec<(String, String)> = figures
                    .iter()
                    .map(|(measure, figure)| {
                        (measure.replace('-', " "), figure_said(measure, *figure))
                    })
                    .collect();
                let facts: Vec<(&str, Option<&str>)> = said
                    .iter()
                    .map(|(label, value)| (label.as_str(), Some(value.as_str())))
                    .collect();
                std::iter::once(pen.title(repo))
                    .chain(
                        layout::facts(&facts, "", pen, room.less(2))
                            .into_iter()
                            .map(|line| format!("  {line}")),
                    )
                    .collect()
            })
            .collect();
        let written = self
            .files()
            .map(|file| file.display().to_string())
            .join(" and ");
        blocks.push(layout::paragraph(
            &format!("Written to {written}."),
            0,
            room.for_prose(),
        ));
        layout::joined(blocks)
    }
}

/// code-health's folder in the account's state.
fn state() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .unwrap_or_default()
        .join("code-health")
}

/// Write the day's figures, the first `NAMED` of each measure's names and
/// how many of all its names each file holds, each through a file beside
/// it, so cadence never reads half of one.
fn write(
    into: &std::path::Path,
    date: &str,
    figures: &impl serde::Serialize,
    named: &BTreeMap<String, BTreeMap<&'static str, Vec<String>>>,
) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", into.display());
    fs::create_dir_all(into).map_err(|error| failed(&error))?;
    let each = |say: &dyn Fn(&[String]) -> serde_json::Value| -> serde_json::Value {
        named
            .iter()
            .map(|(repo, measures)| {
                let measures = measures
                    .iter()
                    .map(|(measure, names)| ((*measure).to_owned(), say(names)));
                (
                    repo.clone(),
                    measures.collect::<serde_json::Map<_, _>>().into(),
                )
            })
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let first = each(&|names| json!(&names[..names.len().min(measure::NAMED)]));
    let counts = each(&|names| json!(hour::per_file(names.iter().map(String::as_str))));
    let say = |value: &serde_json::Value| {
        serde_json::to_string_pretty(value).map_err(|error| failed(&error))
    };
    let figures = serde_json::to_string_pretty(figures).map_err(|error| failed(&error))?;
    for (file, text) in [
        (format!("{date}.json"), figures),
        (format!("{date}-named.json"), say(&first)?),
        (format!("{date}-files.json"), say(&counts)?),
    ] {
        written(into, &file, &text)?;
    }
    Ok(())
}

/// Write one file whole, through a file beside it.
fn write_whole(into: &Path, file: &str, value: &impl serde::Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("{}: {error}", into.display()))?;
    written(into, file, &text)
}

/// The newest day's counts by file in `into` from before `date`, if one
/// is there and reads as JSON.
fn earlier_counts(into: &Path, date: &str) -> Option<serde_json::Value> {
    let newest = fs::read_dir(into)
        .ok()?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|file| {
            file.strip_suffix("-files.json")
                .is_some_and(|day| day < date)
        })
        .max()?;
    let text = fs::read_to_string(into.join(newest)).ok()?;
    serde_json::from_str(&text).ok()
}

/// The newest `hour::DAYS` records of the day's figures, today's among
/// them, oldest first, each with its day; one that can't be read is left
/// out.
fn newest_days(into: &Path) -> Vec<(jiff::civil::Date, serde_json::Value)> {
    let Ok(entries) = fs::read_dir(into) else {
        return Vec::new();
    };
    let mut dated: Vec<(jiff::civil::Date, String)> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter_map(|file| {
            let day = file.strip_suffix(".json")?;
            let day = jiff::civil::Date::strptime("%Y-%m-%d", day).ok()?;
            Some((day, file))
        })
        .collect();
    dated.sort();
    let newest = &dated[dated.len().saturating_sub(hour::DAYS)..];
    newest
        .iter()
        .filter_map(|(day, file)| {
            let record = serde_json::from_str(&fs::read_to_string(into.join(file)).ok()?).ok()?;
            Some((*day, record))
        })
        .collect()
}

/// Put `text` in `file` of `into` at once, so no reader sees half of it.
fn written(into: &Path, file: &str, text: &str) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", into.display());
    let path = into.join(file);
    let writing = into.join(format!(".{file}.new"));
    fs::write(&writing, format!("{text}\n")).map_err(|error| failed(&error))?;
    fs::rename(&writing, &path).map_err(|error| failed(&error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure::NAMED;

    #[test]
    fn a_tools_lines_are_joined_for_a_warning() {
        assert_eq!(
            joined("tofu validate ended 2 in infra:\n\n  Error: bad\nmore\n"),
            "tofu validate ended 2 in infra: Error: bad; more",
            "a tool's lines weren't each kept, joined on one line"
        );
    }

    #[test]
    fn a_merges_figure_says_it_is_a_median() {
        assert_eq!(
            figure_said("edit-to-merge", 40.5),
            "40.5 min, the median",
            "edit to merge should be said in minutes, as a median"
        );
        assert_eq!(
            figure_said("long-files", 98.0),
            "98",
            "a count should be said bare"
        );
    }

    #[test]
    fn the_days_files_hold_the_figures_cadence_reads() {
        let folder = tempfile::tempdir().expect("no folder to write in");
        let figures = BTreeMap::from([("core".to_owned(), BTreeMap::from([("long-files", 3.0)]))]);
        let named = BTreeMap::from([(
            "core".to_owned(),
            BTreeMap::from([("long-files", vec!["a.rs".to_owned()])]),
        )]);
        write(folder.path(), "2026-11-12", &figures, &named).expect("the day wasn't written");
        let written = fs::read_to_string(folder.path().join("2026-11-12.json"))
            .expect("the day's figures weren't written");
        let read: serde_json::Value = serde_json::from_str(&written).expect("not JSON");
        assert_eq!(
            read,
            serde_json::json!({"core": {"long-files": 3.0}}),
            "the figures weren't {{repo: {{measure: figure}}}}"
        );
        assert!(
            folder.path().join("2026-11-12-named.json").exists(),
            "the names weren't written beside the figures"
        );
    }

    #[test]
    fn the_days_names_are_cut_short_and_counted_whole_by_file() {
        let folder = tempfile::tempdir().expect("no folder to write in");
        let figures =
            BTreeMap::from([("core".to_owned(), BTreeMap::from([("suppressions", 0.0)]))]);
        let mut every: Vec<String> = (0..NAMED).map(|line| format!("a.rs:{line}")).collect();
        every.extend(["z.rs:1".to_owned(), "z.rs:2".to_owned()]);
        let named =
            BTreeMap::from([("core".to_owned(), BTreeMap::from([("suppressions", every)]))]);
        write(folder.path(), "2026-11-15", &figures, &named).expect("the day wasn't written");
        let read = |file: &str| -> serde_json::Value {
            let text = fs::read_to_string(folder.path().join(file))
                .unwrap_or_else(|error| panic!("{file} wasn't written: {error}"));
            serde_json::from_str(&text).expect("not JSON")
        };
        assert_eq!(
            read("2026-11-15-named.json")["core"]["suppressions"]
                .as_array()
                .map(Vec::len),
            Some(NAMED),
            "the day's names weren't cut at {NAMED}"
        );
        assert_eq!(
            read("2026-11-15-files.json"),
            json!({"core": {"suppressions": {"a.rs": NAMED, "z.rs": 2}}}),
            "each file's count wasn't of every name, past the cut too"
        );
    }

    #[test]
    fn the_day_before_is_the_newest_record_of_counts_before_today() {
        let folder = tempfile::tempdir().expect("no folder to write in");
        let into = folder.path();
        assert_eq!(
            earlier_counts(into, "2026-11-15"),
            None,
            "an empty folder gave a day before"
        );
        for (date, said) in [
            ("2026-11-12", "12"),
            ("2026-11-14", "14"),
            ("2026-11-15", "15"),
        ] {
            fs::write(
                into.join(format!("{date}-files.json")),
                format!("{{\"d\": {said}}}"),
            )
            .expect("a day's counts weren't written");
        }
        fs::write(into.join("2026-11-13.json"), "{\"d\": 13}").expect("figures weren't written");
        fs::write(into.join("2026-11-14-named.json"), "{\"d\": 0}").expect("names weren't written");
        fs::write(into.join("hour.json"), "{}").expect("the hour wasn't written");
        assert_eq!(
            earlier_counts(into, "2026-11-15"),
            Some(json!({"d": 14})),
            "the day before wasn't the newest record of counts before today"
        );
        fs::write(into.join("2026-11-14-files.json"), "half").expect("it wasn't written");
        assert_eq!(
            earlier_counts(into, "2026-11-15"),
            None,
            "a day before that isn't JSON was read as one"
        );
    }

    #[test]
    fn the_newest_days_are_the_last_week_of_figures_oldest_first() {
        let folder = tempfile::tempdir().expect("no folder to write in");
        let into = folder.path();
        for day in 1..=9 {
            fs::write(
                into.join(format!("2026-11-0{day}.json")),
                format!("{{\"d\": {day}}}"),
            )
            .expect("a day's figures weren't written");
        }
        fs::write(into.join("2026-11-08.json"), "half").expect("it wasn't written");
        fs::write(into.join("2026-11-09-files.json"), "{\"d\": 0}")
            .expect("counts weren't written");
        fs::write(into.join("hour.json"), "{}").expect("the hour wasn't written");
        let days: Vec<_> = newest_days(into)
            .iter()
            .map(|(day, record)| (day.day(), record["d"].clone()))
            .collect();
        assert_eq!(
            days,
            [3, 4, 5, 6, 7, 9].map(|day| (day, json!(day))),
            "the newest week of figures wasn't read, oldest first, each with its own day, \
             without what's unreadable"
        );
    }
}
