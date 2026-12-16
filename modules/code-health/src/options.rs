//! What code-health is asked to read: the repositories its flags name,
//! each with its ref, folders, targets, the days they were set, notes,
//! owners and the file it holds its own figures in, and the folder its
//! files go into, refused whole when a flag names what no repository or
//! measure is.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::hour;

/// The flags it takes, each with a value.
const FLAGS: [&str; 9] = [
    "--repo",
    "--ref",
    "--under",
    "--held-in",
    "--target",
    "--set-on",
    "--note",
    "--owner",
    "--into",
];

/// Every measure it reads (measure.rs, merges.rs, and main.rs's stray
/// owners).
pub const MEASURES: [&str; 26] = [
    "crowded-folders",
    "daemons-waiting",
    "duplicated-lines",
    "edit-to-merge",
    "files-per-change",
    "folders-without-notes",
    "lints-off",
    "long-files",
    "module-lines-for-core",
    "modules-for-core",
    "names-held",
    "paths-into-core",
    "quarantined-tests",
    "shared-files",
    "stale-paths",
    hour::STRAY_OWNERS,
    "suppressions",
    "tf-invalid",
    "tf-undocumented",
    "tf-unformatted",
    "tf-untested",
    "tf-warnings",
    "tflint-findings",
    "trivy-findings",
    "unreached-files",
    "vm-test-lines",
];

/// A repository to read: where its checkout is, which ref, which folder
/// of it, the file it holds its own figures in (own.rs), by its path as
/// its files are said, and what its machine judges it by.
#[derive(Debug, Default, PartialEq)]
pub struct Repo {
    pub checkout: String,
    pub reference: String,
    pub under: Vec<String>,
    pub held_in: Option<String>,
    pub judged: hour::Judged,
}

/// The repositories asked for, by name, and the folder to write into.
pub fn parse(arguments: &[String]) -> Result<(BTreeMap<String, Repo>, Option<PathBuf>), String> {
    let mut repos: BTreeMap<String, Repo> = BTreeMap::new();
    let mut refs = BTreeMap::new();
    let mut unders = BTreeMap::new();
    let mut held_in = BTreeMap::new();
    let mut targets = Vec::new();
    let mut set_on = Vec::new();
    let mut notes = Vec::new();
    let mut owners = Vec::new();
    let mut into = None;
    let mut given = arguments.iter();
    while let Some(flag) = given.next() {
        if !FLAGS.contains(&flag.as_str()) {
            return Err(format!(
                "no flag called {flag}; the flags are {}",
                FLAGS.join(", ")
            ));
        }
        let value = given
            .next()
            .ok_or_else(|| format!("{flag} wants a value"))?;
        if flag == "--into" {
            into = Some(PathBuf::from(value));
            continue;
        }
        let (name, said) = value
            .split_once('=')
            .ok_or_else(|| format!("{flag} wants NAME=VALUE, not {value}"))?;
        let (name, said) = (name.to_owned(), said.to_owned());
        match flag.as_str() {
            "--repo" => {
                let repo = Repo {
                    checkout: said,
                    reference: "origin/main".to_owned(),
                    ..Repo::default()
                };
                if repos.insert(name.clone(), repo).is_some() {
                    return Err(format!("{name} is named twice"));
                }
            }
            "--ref" => {
                refs.insert(name, said);
            }
            "--under" => {
                // An empty folder is the whole repository, as none is.
                let folders: &mut Vec<String> = unders.entry(name).or_default();
                if !said.is_empty() {
                    folders.push(said);
                }
            }
            "--held-in" => {
                held_in.insert(name, said);
            }
            "--target" => {
                let figure = said
                    .parse::<f64>()
                    .map_err(|_| format!("--target {name} wants a figure, not {said}"))?;
                targets.push((name, figure));
            }
            "--set-on" => {
                let day = jiff::civil::Date::strptime("%Y-%m-%d", &said).map_err(|_| {
                    format!("--set-on {name} wants a day as YYYY-MM-DD, not {said}")
                })?;
                set_on.push((name, day));
            }
            "--note" => {
                notes.push((name, said));
            }
            "--owner" => {
                owners.push((name, said));
            }
            _ => unreachable!("FLAGS names every flag but --into, taken above"),
        }
    }
    read_at(&mut repos, refs, unders, held_in)?;
    for (named, figure) in targets {
        let (name, measure) = measured(&named, "--target")?;
        let measure = measure.ok_or_else(|| format!("--target wants NAME/MEASURE, not {named}"))?;
        judged(&mut repos, name, "--target")?
            .targets
            .insert(measure.to_owned(), figure);
    }
    give_days(&mut repos, set_on)?;
    for (named, note) in notes {
        let (name, measure) = measured(&named, "--note")?;
        let measure = measure.ok_or_else(|| format!("--note wants NAME/MEASURE, not {named}"))?;
        judged(&mut repos, name, "--note")?
            .notes
            .insert(measure.to_owned(), note);
    }
    give_owners(&mut repos, owners)?;
    if repos.is_empty() {
        return Err("no --repo given".to_owned());
    }
    Ok((repos, into))
}

/// Each `--ref`, `--under` and `--held-in` given, by the repository it
/// names, to that repository: where it's read, and the file read there
/// for what it holds itself at. One naming no repository is refused.
fn read_at(
    repos: &mut BTreeMap<String, Repo>,
    refs: BTreeMap<String, String>,
    unders: BTreeMap<String, Vec<String>>,
    held_in: BTreeMap<String, String>,
) -> Result<(), String> {
    for (name, reference) in refs {
        let repo = repos
            .get_mut(&name)
            .ok_or_else(|| format!("--ref names {name}, which no --repo does"))?;
        repo.reference = reference;
    }
    for (name, under) in unders {
        let repo = repos
            .get_mut(&name)
            .ok_or_else(|| format!("--under names {name}, which no --repo does"))?;
        repo.under = under;
    }
    for (name, path) in held_in {
        let repo = repos
            .get_mut(&name)
            .ok_or_else(|| format!("--held-in names {name}, which no --repo does"))?;
        repo.held_in = Some(path);
    }
    Ok(())
}

/// Each `--set-on` given, `NAME/MEASURE=DAY`, to the target it names; a
/// day with no target to hold from is refused, as a typo would be lost
/// unsaid.
fn give_days(
    repos: &mut BTreeMap<String, Repo>,
    days: Vec<(String, jiff::civil::Date)>,
) -> Result<(), String> {
    for (named, day) in days {
        let (name, measure) = measured(&named, "--set-on")?;
        let measure = measure.ok_or_else(|| format!("--set-on wants NAME/MEASURE, not {named}"))?;
        let judged = judged(repos, name, "--set-on")?;
        if !judged.targets.contains_key(measure) {
            return Err(format!("--set-on names {named}, which no --target does"));
        }
        judged.set_on.insert(measure.to_owned(), day);
    }
    Ok(())
}

/// Each `--owner` given, `NAME:FOLDER=WHO`, `NAME/MEASURE=WHO` or
/// `NAME=WHO`, to the repository it names: a folder's, a measure's or the
/// whole repository's.
fn give_owners(
    repos: &mut BTreeMap<String, Repo>,
    owners: Vec<(String, String)>,
) -> Result<(), String> {
    for (named, owner) in owners {
        if let Some((name, folder)) = named.split_once(':') {
            let folder = folder.trim_end_matches('/').to_owned();
            judged(repos, name, "--owner")?
                .folders
                .insert(folder, owner);
            continue;
        }
        let (name, measure) = measured(&named, "--owner")?;
        let judged = judged(repos, name, "--owner")?;
        match measure {
            Some(measure) => {
                judged.owners.insert(measure.to_owned(), owner);
            }
            None => judged.owner = Some(owner),
        }
    }
    Ok(())
}

/// A `NAME/MEASURE` split, or a bare `NAME`, its measure one it reads.
fn measured<'a>(named: &'a str, flag: &str) -> Result<(&'a str, Option<&'a str>), String> {
    match named.split_once('/') {
        Some((name, measure)) if MEASURES.contains(&measure) => Ok((name, Some(measure))),
        Some((_, measure)) => Err(format!(
            "{flag} names {measure}, which isn't a measure; the measures are {}",
            MEASURES.join(", ")
        )),
        None => Ok((named, None)),
    }
}

/// What the repository a flag names is judged by.
fn judged<'a>(
    repos: &'a mut BTreeMap<String, Repo>,
    name: &str,
    flag: &str,
) -> Result<&'a mut hour::Judged, String> {
    repos
        .get_mut(name)
        .map(|repo| &mut repo.judged)
        .ok_or_else(|| format!("{flag} names {name}, which no --repo does"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure;

    fn said(words: &str) -> Vec<String> {
        words.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn a_ref_and_folder_go_to_the_repo_they_name() {
        let (repos, into) = parse(&said(
            "--repo core=/src/core --repo zone=/world --ref zone=main --under zone=home/me \
             --held-in core=rules/held.nix --into /out",
        ))
        .expect("good arguments were refused");
        assert_eq!(
            repos["zone"],
            Repo {
                checkout: "/world".to_owned(),
                reference: "main".to_owned(),
                under: vec!["home/me".to_owned()],
                held_in: None,
                judged: hour::Judged::default(),
            },
            "a repository's ref or folder was lost"
        );
        assert_eq!(
            repos["core"].reference, "origin/main",
            "a repository given no ref wasn't read at origin's main"
        );
        assert_eq!(
            repos["core"].held_in.as_deref(),
            Some("rules/held.nix"),
            "the file a repository holds its own figures in was lost"
        );
        assert_eq!(into, Some(PathBuf::from("/out")), "--into was lost");
    }

    #[test]
    fn a_ref_for_no_repo_is_refused() {
        assert!(
            parse(&said("--repo core=/src/core --ref other=main")).is_err(),
            "a ref naming no repository was taken"
        );
        assert!(
            parse(&said("--repo core=/src/core --held-in other=held.nix")).is_err(),
            "a file of its own figures naming no repository was taken"
        );
        assert!(
            parse(&said("--into /out")).is_err(),
            "no repository was taken"
        );
    }

    #[test]
    fn a_target_and_owner_go_to_the_measure_they_name() {
        let (repos, _) = parse(&said(
            "--repo core=/src/core --target core/long-files=96 --owner core=someone \
             --owner core/suppressions=another",
        ))
        .expect("good targets were refused");
        let judged = &repos["core"].judged;
        assert_eq!(
            judged.targets,
            BTreeMap::from([("long-files".to_owned(), 96.0)]),
            "a target was lost"
        );
        assert_eq!(
            (
                judged.owner.as_deref(),
                judged.owners.get("suppressions").map(String::as_str)
            ),
            (Some("someone"), Some("another")),
            "a repository's or a measure's owner was lost"
        );
    }

    #[test]
    fn the_day_a_target_was_set_goes_to_its_measure() {
        let (repos, _) = parse(&said(
            "--repo core=/src/core --target core/suppressions=564 \
             --set-on core/suppressions=2026-11-30",
        ))
        .expect("a good day was refused");
        assert_eq!(
            repos["core"].judged.set_on,
            BTreeMap::from([("suppressions".to_owned(), jiff::civil::date(2026, 11, 30))]),
            "the day a target was set was lost"
        );
    }

    #[test]
    fn a_note_goes_to_the_measure_it_names_whole() {
        let given = [
            "--repo",
            "core=/src/core",
            "--note",
            "core/suppressions=held at 564 = the count of 30 November",
        ]
        .map(str::to_owned);
        let (repos, _) = parse(&given).expect("a good note was refused");
        assert_eq!(
            repos["core"].judged.notes,
            BTreeMap::from([(
                "suppressions".to_owned(),
                "held at 564 = the count of 30 November".to_owned()
            )]),
            "a note was lost or cut at its own ="
        );
    }

    #[test]
    fn a_folders_owner_goes_to_its_repository() {
        let (repos, _) = parse(&said(
            "--repo core=/src/core --owner core:modules/net/=someone \
             --owner core:modules/net/switch=another",
        ))
        .expect("good folder owners were refused");
        assert_eq!(
            repos["core"].judged.folders,
            BTreeMap::from([
                ("modules/net".to_owned(), "someone".to_owned()),
                ("modules/net/switch".to_owned(), "another".to_owned()),
            ]),
            "a folder's owner was lost"
        );
    }

    #[test]
    fn every_measure_read_can_be_given_a_target() {
        let quarantine = measure::File {
            path: "quarantine.json".to_owned(),
            text: "{}".to_owned(),
        };
        let health = measure::measure(&[], &[quarantine], &[]);
        // The measures a tree is read for only where it keeps what they
        // count, which this one doesn't, are each held to as well.
        for measure in health.figures.keys().chain(&measure::COUNTED) {
            assert!(MEASURES.contains(measure), "{measure} isn't in MEASURES");
        }
    }

    #[test]
    fn a_target_for_no_measure_or_repo_is_refused() {
        for given in [
            "--repo core=/src/core --target core/long-file=96",
            "--repo core=/src/core --target other/long-files=96",
            "--repo core=/src/core --target core=96",
            "--repo core=/src/core --target core/long-files=many",
            "--repo core=/src/core --owner other=someone",
            "--repo core=/src/core --note core=why",
            "--repo core=/src/core --note core/long-file=why",
            "--repo core=/src/core --note other/long-files=why",
            "--repo core=/src/core --set-on core/long-files=2026-11-30",
            "--repo core=/src/core --target core/long-files=96 --set-on core/long-files=30-11-2026",
            "--repo core=/src/core --target core/long-files=96 --set-on core=2026-11-30",
        ] {
            assert!(parse(&said(given)).is_err(), "{given} was taken");
        }
    }

    #[test]
    fn an_unknown_flag_is_named_before_its_value_is_read() {
        let refused = parse(&said("--rep core")).expect_err("an unknown flag was taken");
        assert!(
            refused.starts_with("no flag called --rep"),
            "the unknown flag wasn't named: {refused}"
        );
    }
}
