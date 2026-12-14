//! Where work can begin on this machine, each by the name a person says
//! it by: every repository checked out under `~/src`, the tree of each
//! bare repository just below home that has its trunk checked out, and
//! every zone a checkout's manifest names, checked out or not. The
//! launcher's folder list and a sprout's `--in` read the same places, so
//! a name found in one is begun in by the other.
//!
//! On 24 November 2026 the person asked to start work in a checkout's
//! zone by its name. The list offered only folders, none of them the
//! zone, and a sprout from home with no folder named was refused with
//! nothing begun.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::sprout::Disk;

/// Where a checkout names its zones: one JSON object whose keys are each
/// zone's path from the checkout's top, as `//<path>`.
pub const MANIFEST: &str = ".meta/manifest.json";

/// The most of a manifest read, in bytes; one past it names no zones.
pub const MANIFEST_MOST: u64 = 8 << 20;

/// The trunks a bare repository's tree may have checked out, in the order
/// they are looked for.
const TRUNKS: [&str; 2] = ["refs/heads/main", "refs/heads/master"];

/// What a place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A repository's checkout.
    Checkout,
    /// A zone a checkout's manifest names.
    Zone,
}

/// A place work can begin in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// Its folder, whole.
    pub folder: PathBuf,
    /// Its name as a person says it: `~/src/<repo>` for a checkout in
    /// home, `//<path>` for a zone.
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// Whether it isn't checked out, as a zone of a partial checkout may
    /// not be.
    pub out: bool,
    /// The command that checks it out, where it isn't.
    #[serde(default, rename = "checkOut", skip_serializing_if = "Option::is_none")]
    pub check_out: Option<String>,
    /// The repository a checkout fetches from, as `<host>/<owner>/<repo>`
    /// ([`crate::sprout::origin_said`]), never its origin's own words;
    /// none for a zone, or where its origin doesn't read so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

/// Every place on `disk` under `home`: each checkout, then the zones its
/// manifest names, sorted by name within each checkout.
///
/// Each checkout's origin is read as it is listed, one after another, so
/// a listing starts one process a checkout and never several at once;
/// none is kept.
#[must_use]
pub fn on(home: &Path, disk: &impl Disk) -> Vec<Place> {
    let mut places = Vec::new();
    for checkout in checkouts(home, disk) {
        places.push(Place {
            name: named(&checkout, home),
            origin: (disk.origin(&checkout).as_deref()).and_then(crate::sprout::origin_said),
            folder: checkout.clone(),
            kind: Kind::Checkout,
            out: false,
            check_out: None,
        });
        places.extend(zones(&checkout, disk));
    }
    places
}

/// Each checkout work can begin in: those under `~/src`, as
/// `<repo>` or `<host>/<owner>/<repo>`, and the trunk's tree of each bare
/// repository at `~/<name>` or `~/<name>/<name>`, hidden folders passed
/// over, each once.
pub(crate) fn checkouts(home: &Path, disk: &impl Disk) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for top in disk.folders(&home.join("src")) {
        if disk.is_checkout(&top) {
            found.push(top);
            continue;
        }
        // Not a checkout, so a host, holding its owners' repositories.
        for owner in disk.folders(&top) {
            found.extend(
                disk.folders(&owner)
                    .into_iter()
                    .filter(|repository| disk.is_checkout(repository)),
            );
        }
    }
    for top in disk.folders(home).into_iter().filter(|top| !hidden(top)) {
        let below = disk.folders(&top);
        let bare = std::iter::once(top)
            .chain(below.into_iter().filter(|one| !hidden(one)))
            .filter(|one| disk.is_bare(one));
        found.extend(bare.filter_map(|repository| disk.trunk(&repository)));
    }
    found.sort();
    found.dedup();
    found
}

fn hidden(folder: &Path) -> bool {
    folder
        .file_name()
        .and_then(|name| name.to_str())
        .is_none_or(|name| name.starts_with('.'))
}

/// `folder` as a person names it: from `~` where it is in `home`.
fn named(folder: &Path, home: &Path) -> String {
    match folder.strip_prefix(home) {
        Ok(within) => format!("~/{}", within.display()),
        Err(_) => folder.display().to_string(),
    }
}

/// The zones `checkout`'s manifest names, sorted by name; none where it
/// has none, or one that can't be read as an object.
fn zones(checkout: &Path, disk: &impl Disk) -> Vec<Place> {
    let Some(said) = disk.read(&checkout.join(MANIFEST), MANIFEST_MOST) else {
        return Vec::new();
    };
    let Ok(serde_json::Value::Object(manifest)) = serde_json::from_str(&said) else {
        return Vec::new();
    };
    let mut zones: Vec<Place> = manifest
        .keys()
        .filter_map(|name| {
            let path = zone_path(name)?;
            let folder = checkout.join(path);
            let out = !disk.is_folder(&folder);
            Some(Place {
                check_out: out
                    .then(|| format!("git -C {} sparse-checkout add {path}", checkout.display())),
                folder,
                name: name.clone(),
                kind: Kind::Zone,
                out,
                origin: None,
            })
        })
        .collect();
    zones.sort_by(|one, other| one.name.cmp(&other.name));
    zones
}

/// The path from a checkout's top that the zone `name` (`//<path>`) is
/// at, where each step is a plain name, so none walks out of it.
fn zone_path(name: &str) -> Option<&str> {
    let path = name.strip_prefix("//")?;
    (!path.is_empty() && path.split('/').all(is_plain)).then_some(path)
}

fn is_plain(step: &str) -> bool {
    !step.is_empty()
        && !step.chars().all(|c| c == '.')
        && step
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Whether `said` names a place rather than a folder: a zone's path,
/// `//<path>`, or one plain name, such as `reef`.
#[must_use]
pub fn is_name(said: &str) -> bool {
    zone_path(said).is_some() || is_plain(said)
}

/// Why `name` finds no one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unfound {
    /// It names none.
    None,
    /// It names several, each by its whole name, the first few.
    Several(Vec<String>),
}

/// The most places an unfound name lists.
const LISTED_MOST: usize = 8;

/// The one place in `places` that `name` names: a zone by its whole path,
/// `//<path>`, or a zone or checkout by its last step, as `reef` names
/// `//system/reef`. Where the same name is a zone of several checkouts,
/// the first checkout's is meant, as they are sorted.
///
/// # Errors
///
/// Where it names none, or several, saying which.
pub fn found<'a>(places: &'a [Place], name: &str) -> Result<&'a Place, Unfound> {
    let whole = zone_path(name).is_some();
    let mut named = places.iter().filter(|place| {
        if whole {
            place.name == name
        } else {
            place.folder.file_name().and_then(|last| last.to_str()) == Some(name)
        }
    });
    let Some(first) = named.next() else {
        return Err(Unfound::None);
    };
    let others: Vec<&Place> = named.filter(|other| other.name != first.name).collect();
    if others.is_empty() {
        return Ok(first);
    }
    let mut several: Vec<String> = std::iter::once(first)
        .chain(others)
        .map(|place| place.name.clone())
        .collect();
    several.sort_unstable();
    several.dedup();
    several.truncate(LISTED_MOST);
    Err(Unfound::Several(several))
}

/// The place the zone's path `name` names though no manifest in
/// `places` lists it: a path zones lie under, as `//areas/kit` holds
/// `//areas/kit/wren`, or one a folder stands at on `disk` in a
/// checkout that names zones; where exactly one checkout has it, since
/// which of two was meant can't be told. It is a zone in all but its
/// manifest's word, not checked out where no folder stands at it, but
/// that it says no command that checks it out, which only a listing
/// shows. A path in a checkout naming no zone is none: a path from the
/// top names a place only where a manifest names places so.
#[must_use]
pub fn unlisted(places: &[Place], name: &str, disk: &impl Disk) -> Option<Place> {
    let path = zone_path(name)?;
    let under = format!("{name}/");
    let mut held = places
        .iter()
        .filter(|place| place.kind == Kind::Checkout)
        .filter_map(|checkout| {
            let mut zones = places.iter().filter(|zone| {
                zone.kind == Kind::Zone && zone.folder.starts_with(&checkout.folder)
            });
            let folder = checkout.folder.join(path);
            let out = !disk.is_folder(&folder);
            let has = if out {
                zones.any(|zone| zone.name.starts_with(&under))
            } else {
                zones.next().is_some()
            };
            has.then(|| Place {
                check_out: None,
                folder,
                name: name.to_owned(),
                kind: Kind::Zone,
                out,
                origin: None,
            })
        });
    let one = held.next()?;
    held.next().is_none().then_some(one)
}

/// The fewest letters a last step has to be near one that holds it,
/// or that it holds, however many edits apart: a shorter one lies in
/// too many names.
const HELD_FROM: usize = 4;

/// The most edits between two last steps that are near where neither
/// holds the other, each a letter added, dropped or changed.
const EDITS_MOST: usize = 2;

/// The letters under which a last step is short, and near another
/// only one edit from it: two edits make most short names of each
/// other.
const SHORT_UNDER: usize = 5;

/// The places in `places` nearest `name`, which names none of them,
/// each by its whole name, sorted, the first eight. Of a zone's path,
/// those whose names end in the most of its last steps, one at least,
/// as `//system/tools/reef` ends as `//areas/tools/reef` does. Where
/// none ends as it does, and of one plain step, those whose last step
/// is the fewest edits from its own, whatever the case of their
/// letters: two edits at most, one where either has fewer than five
/// letters, and any number where one holds the other and both have
/// four letters at least. Of those, only the ones under the steps it
/// says before its last, where any is. They are named for its asker
/// to pick from, and none is taken for it by this alone.
#[must_use]
pub fn nearest(places: &[Place], name: &str) -> Vec<String> {
    let shared = |place: &Place| ends_alike(&place.name, name);
    let most = match zone_path(name) {
        Some(_) => places.iter().map(shared).max().unwrap_or(0),
        None => 0,
    };
    let mut near: Vec<String> = if most == 0 {
        nearly(places, name)
    } else {
        let ends = places.iter().filter(|place| shared(place) == most);
        ends.map(|place| place.name.clone()).collect()
    };
    near.sort_unstable();
    near.dedup();
    near.truncate(LISTED_MOST);
    near
}

/// The places in `places` whose last step is the fewest edits from
/// the last step of `name`, as [`nearest`] says of them.
fn nearly(places: &[Place], name: &str) -> Vec<String> {
    let last = |said: &str| said.rsplit('/').next().unwrap_or(said).to_ascii_lowercase();
    let asked = last(name);
    let apart = |place: &Place| {
        let step = last(&place.name);
        let short = step.len().min(asked.len());
        let held = short >= HELD_FROM && (step.contains(&asked) || asked.contains(&step));
        let most = if short < SHORT_UNDER {
            EDITS_MOST - 1
        } else {
            EDITS_MOST
        };
        Some(edits(&step, &asked)).filter(|edits| held || *edits <= most)
    };
    let Some(fewest) = places.iter().filter_map(apart).min() else {
        return Vec::new();
    };
    let near = || places.iter().filter(|place| apart(place) == Some(fewest));
    let beside = near().filter(|place| before_last(&place.name) == before_last(name));
    let beside: Vec<String> = beside.map(|place| place.name.clone()).collect();
    if beside.is_empty() {
        near().map(|place| place.name.clone()).collect()
    } else {
        beside
    }
}

/// The steps `said` names before its last, where it names any.
fn before_last(said: &str) -> Option<&str> {
    said.rsplit_once('/').map(|(before, _)| before)
}

/// The fewest letters added, dropped or changed that make `other` of
/// `one`.
fn edits(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let first: Vec<usize> = (0..=other.len()).collect();
    let last = one.chars().enumerate().fold(first, |above, (at, letter)| {
        let mut row = vec![at + 1];
        for ((to, across), up) in other.iter().zip(&above).zip(above.iter().skip(1)) {
            let added = row.last().map_or(0, |left| left + 1);
            let changed = across + usize::from(*to != letter);
            row.push(changed.min(up + 1).min(added));
        }
        row
    });
    last.last().copied().unwrap_or(0)
}

/// What a sprout into the place `name`, which names none here, is
/// told: the places `near` it ([`nearest`]) to pick from, said as
/// ending as it does where they do and as the nearest where they are
/// near by their last step alone; or that none is near. It ends on
/// names and never on a command: its asker may be a person at a
/// window, who is handed nothing to run.
#[must_use]
pub fn none_named(name: &str, near: &[String]) -> String {
    let none = format!("no checkout or zone here is named {name}");
    let ends = |one: &String| ends_alike(one, name) > 0;
    match near {
        [] => format!("{none}, and none here is named near it"),
        [one] => format!("{none}: the nearest is {one}"),
        several if several.iter().any(ends) => format!(
            "{none}, and several end as it does, so say which: {}",
            several.join(", ")
        ),
        several => format!(
            "{none}; the nearest are {}, so say which",
            several.join(", ")
        ),
    }
}

/// How many of their last steps the place named `place` and the zone's
/// path `name` share, counted from the end: two for `//areas/tools/reef`
/// and `//system/tools/reef`, one for `~/src/reef` and `//areas/reef`.
#[must_use]
pub fn ends_alike(place: &str, name: &str) -> usize {
    let place = place.trim_start_matches('/');
    let name = name.trim_start_matches('/');
    place
        .rsplit('/')
        .zip(name.rsplit('/'))
        .take_while(|(one, other)| one == other)
        .count()
}

/// The folder a link into `checkout` begins in: the deepest zone the
/// path after its `tree/<ref>/` or `blob/<ref>/` lies in, where that zone
/// is checked out; the checkout itself otherwise.
#[must_use]
pub fn zone_of_link(places: &[Place], checkout: &Path, after_repository: &[&str]) -> PathBuf {
    let path = match after_repository {
        ["tree" | "blob", _, rest @ ..] if !rest.is_empty() => rest,
        _ => return checkout.to_owned(),
    };
    let wanted = checkout.join(path.join("/"));
    places
        .iter()
        .filter(|place| place.kind == Kind::Zone && !place.out)
        .filter(|place| place.folder.starts_with(checkout) && wanted.starts_with(&place.folder))
        .max_by_key(|place| place.folder.components().count())
        .map_or_else(|| checkout.to_owned(), |zone| zone.folder.clone())
}

/// The tree of the bare repository `porcelain` lists, as `git worktree
/// list --porcelain` says them, that has a trunk checked out, `main`
/// before `master`.
#[must_use]
pub fn trunk_of(porcelain: &str) -> Option<PathBuf> {
    let trees: Vec<(&str, Option<&str>)> = porcelain
        .split("\n\n")
        .filter_map(|tree| {
            let mut lines = tree.lines();
            let folder = lines.next()?.strip_prefix("worktree ")?;
            let branch = lines.find_map(|line| line.strip_prefix("branch "));
            Some((folder, branch))
        })
        .collect();
    TRUNKS.iter().find_map(|trunk| {
        trees
            .iter()
            .find(|(_, branch)| *branch == Some(*trunk))
            .map(|(folder, _)| PathBuf::from(folder))
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::sprout::tests::Held;

    const HOME: &str = "/home/kestrel";
    const BASIN: &str = "/home/kestrel/basin/trees/root/src";
    const CHECKS_OUT_WREN: &str =
        "git -C /home/kestrel/basin/trees/root/src sparse-checkout add areas/tools/wren";

    /// A home holding `~/src/skiff`, `~/src/example.org/owner/tern` and
    /// a bare repository at `~/basin/git` whose trunk's tree is `BASIN`,
    /// naming the zones `//system/reef` (checked out), `//areas/reef`
    /// and `//areas/tools/wren` (not).
    pub(crate) fn home() -> Held {
        Held::of(
            &[
                "/home/kestrel/src",
                "/home/kestrel/src/skiff",
                "/home/kestrel/src/example.org",
                "/home/kestrel/src/example.org/owner",
                "/home/kestrel/src/example.org/owner/tern",
                "/home/kestrel/basin",
                "/home/kestrel/basin/git",
                "/home/kestrel/.cache",
                "/home/kestrel/.cache/hidden",
                BASIN,
                "/home/kestrel/basin/trees/root/src/system",
                "/home/kestrel/basin/trees/root/src/system/reef",
            ],
            &[
                "/home/kestrel/src/skiff",
                "/home/kestrel/src/example.org/owner/tern",
                BASIN,
            ],
        )
        .bare("/home/kestrel/basin/git", BASIN)
        .bare("/home/kestrel/.cache/hidden", "/home/kestrel/elsewhere")
        .holding(
            "/home/kestrel/basin/trees/root/src/.meta/manifest.json",
            r#"{"//system/reef": {"id": "W-1"}, "//areas/reef": {"id": "W-2"},
                "//areas/tools/wren": {}, "//../etc": {}, "not a zone": {}}"#,
        )
    }

    fn names(places: &[Place]) -> Vec<&str> {
        places.iter().map(|place| place.name.as_str()).collect()
    }

    #[test]
    fn every_checkout_and_every_zone_its_manifest_names_is_a_place() {
        let places = on(Path::new(HOME), &home());
        assert_eq!(
            names(&places),
            [
                "~/basin/trees/root/src",
                "//areas/reef",
                "//areas/tools/wren",
                "//system/reef",
                "~/src/example.org/owner/tern",
                "~/src/skiff",
            ],
            "a hidden folder's bare repository and a path walking out aren't"
        );
        let reef = &places[3];
        assert_eq!(reef.folder, Path::new(BASIN).join("system/reef"));
        assert_eq!(
            (reef.kind, reef.out, &reef.check_out),
            (Kind::Zone, false, &None)
        );
        let wren = &places[2];
        assert!(wren.out, "a zone not checked out says so");
        assert_eq!(
            wren.check_out.as_deref(),
            Some(CHECKS_OUT_WREN),
            "with the command that checks it out"
        );
    }

    #[test]
    fn a_place_is_written_as_the_launcher_reads_it() {
        let places = on(Path::new(HOME), &home());
        assert_eq!(
            serde_json::to_value(&places[2]).expect("it writes"),
            serde_json::json!({
                "folder": "/home/kestrel/basin/trees/root/src/areas/tools/wren",
                "name": "//areas/tools/wren",
                "kind": "zone",
                "out": true,
                "checkOut": CHECKS_OUT_WREN,
            })
        );
        assert_eq!(
            serde_json::to_value(&places[5]).expect("it writes"),
            serde_json::json!({
                "folder": "/home/kestrel/src/skiff",
                "name": "~/src/skiff",
                "kind": "checkout",
                "out": false,
            })
        );
    }

    fn origin_listed(origin: &str) -> serde_json::Value {
        let disk = Held::default().fetching("/home/kestrel/src/skiff", origin);
        let places = on(Path::new(HOME), &disk);
        serde_json::to_value(&places[0]).expect("it writes")["origin"].clone()
    }

    // A place said no repository its checkout fetches from, so a surface
    // given a repository could find its checkout only by guessing from
    // a folder's last step.
    #[test]
    fn a_checkout_says_the_host_owner_and_name_it_fetches_from() {
        for (origin, said) in [
            (
                "https://example.org/owner/skiff.git",
                "example.org/owner/skiff",
            ),
            ("git@Example.org:Owner/Skiff.git", "example.org/owner/skiff"),
            (
                "ssh://git@example.org:22/group/owner/skiff/",
                "example.org/group/owner/skiff",
            ),
        ] {
            assert_eq!(origin_listed(origin), serde_json::json!(said), "{origin}");
        }
        let long = format!("https://example.org/owner/{}", "s".repeat(600));
        for origin in [
            "https://example.org/owner/skiff?token=hunter2",
            "https://example.org:22x/owner/skiff",
            "/srv/repos/skiff",
            "https://example.org/owner/sk iff",
            long.as_str(),
        ] {
            assert_eq!(origin_listed(origin), serde_json::Value::Null, "{origin}");
        }
    }

    // A remote's URL may hold a name and a token before its host, and a
    // listing is read by surfaces and written to logs, so a place never
    // says an origin's own words.
    #[test]
    fn a_checkout_says_neither_the_name_nor_the_secret_its_origin_holds() {
        let said = origin_listed("https://kestrel:hunter2@example.org/owner/skiff.git");
        assert_eq!(said, serde_json::json!("example.org/owner/skiff"));
        let written = serde_json::to_string(&on(
            Path::new(HOME),
            &Held::default().fetching(
                "/home/kestrel/src/skiff",
                "https://kestrel:hunter2@example.org/owner/skiff.git",
            ),
        ))
        .expect("it writes");
        assert!(!written.contains("hunter2"), "{written}");
        assert!(!written.contains("kestrel:"), "{written}");
    }

    #[test]
    fn a_name_finds_a_zone_by_its_path_or_its_last_step() {
        let places = on(Path::new(HOME), &home());
        let folder = |name| found(&places, name).map(|place| place.folder.clone());
        assert_eq!(
            folder("//system/reef"),
            Ok(Path::new(BASIN).join("system/reef"))
        );
        assert_eq!(
            folder("wren"),
            Ok(Path::new(BASIN).join("areas/tools/wren"))
        );
        assert_eq!(
            folder("skiff"),
            Ok(PathBuf::from("/home/kestrel/src/skiff"))
        );
        assert_eq!(
            folder("reef"),
            Err(Unfound::Several(vec![
                "//areas/reef".to_owned(),
                "//system/reef".to_owned()
            ])),
            "a last step two zones share names neither"
        );
        assert_eq!(folder("//system/gone"), Err(Unfound::None));
        assert_eq!(folder("gone"), Err(Unfound::None));
    }

    #[test]
    fn a_name_is_a_zones_path_or_one_plain_step() {
        for name in ["//system/reef", "reef", "estuary-pi", "v2.1"] {
            assert!(is_name(name), "{name}");
        }
        for not in [
            "src/skiff",
            "/home/kestrel",
            "//",
            "//../etc",
            "..",
            ".",
            "~/src",
            "",
        ] {
            assert!(!is_name(not), "{not}");
        }
    }

    #[test]
    fn a_link_into_a_checkout_begins_in_the_deepest_zone_it_lies_in() {
        let places = on(Path::new(HOME), &home());
        let basin = Path::new(BASIN);
        assert_eq!(
            zone_of_link(&places, basin, &["tree", "main", "system", "reef", "src"]),
            basin.join("system/reef")
        );
        assert_eq!(
            zone_of_link(
                &places,
                basin,
                &["blob", "main", "areas", "tools", "wren", "x.rs"]
            ),
            basin.to_owned(),
            "one in a zone not checked out begins at the top"
        );
        assert_eq!(
            zone_of_link(&places, basin, &["pull", "7"]),
            basin.to_owned(),
            "as does one to no path"
        );
    }

    #[test]
    fn a_bare_repositorys_tree_is_the_one_on_its_trunk() {
        let porcelain = "worktree /home/kestrel/basin/git\nbare\n\n\
                         worktree /home/kestrel/basin/trees/fix/src\nHEAD 1\ndetached\n\n\
                         worktree /home/kestrel/basin/trees/old/src\nHEAD 2\n\
                         branch refs/heads/master\n\n\
                         worktree /home/kestrel/basin/trees/root/src\nHEAD 3\n\
                         branch refs/heads/main\n";
        assert_eq!(
            trunk_of(porcelain),
            Some(PathBuf::from("/home/kestrel/basin/trees/root/src"))
        );
        assert_eq!(
            trunk_of("worktree /a\nbare\n\nworktree /b\nHEAD 1\nbranch refs/heads/fix\n"),
            None
        );
    }
}
