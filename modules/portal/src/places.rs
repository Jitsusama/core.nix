//! Where new work can begin, for the line that asks him where: what
//! he has typed of a place so far is completed against the places
//! the node lists (`mycelium places`: each checkout under `~/src` as
//! `~/src/REPO`, each zone a checkout's manifest names as `//PATH`)
//! and, once a place is named and a `/` follows, against the folders
//! of that repository's trunk, read from git and never from the
//! disk's own tree (Joel, 10 December 2026, of a `:Sprout` that
//! needs a place: "it should support completion against repos i have
//! and against their main branch paths").
//!
//! A candidate is a whole answer, which replaces all he typed: a
//! place's name, or that name with a folder's path on. What the node
//! is then given for it is another matter (`Places::said`), since
//! its `--in` takes a zone by its name but a checkout only by its
//! folder, a name such as `~/src/core.nix` being no path until a
//! shell has read its `~` (mycelium's `place_named` in src/sprout.rs
//! and `folder_named` in src/main.rs).
//!
//! Only what the node lists completes. A zone of a checkout that
//! isn't under `~/src` is no place of its list, so `//areas/…` of
//! such a one finds nothing here but the zones the node does list
//! that end as it ends (alike.rs), and a folder outside every place
//! finds nothing: each goes to the node as he typed it.
//!
//! No command is run here but through what the caller hands in, so
//! the list is read on a thread of the caller's and a case runs
//! neither `mycelium` nor `git`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::Value;
use terminal_kit::layout::one_line;

use crate::cells::Asks;
use crate::shell::{self, Unanswered};

mod alike;
mod kept;

pub use kept::Kept;

/// The node's own command, as Joel's machines have it on their path.
const MYCELIUM: &str = "mycelium";

const GIT: &str = "git";

/// The answer that asks for work with no repository (Joel,
/// 2026-12-10: "it is possible that I will something need to sprout
/// something with no repo associated with it"): no place of the
/// node's list, and offered after every one of them. It is the
/// node's own word for it (mycelium's `NONE` in src/sprout.rs) and
/// goes to it as it is: the node begins such work in a folder of its
/// own, made on whichever machine takes it. Until 11 December 2026
/// the portal named a folder of this machine's instead, which the
/// node keeps on the machine it was asked on, against the cloud
/// machine the same start asks for (sprout.rs).
pub const NOWHERE: &str = "none";

/// Whether an answer asks for work with no repository, whatever its
/// case.
pub fn unhoused(answer: &str) -> bool {
    answer.trim().eq_ignore_ascii_case(NOWHERE)
}

/// How long the node has to list its places: it reads each
/// checkout's manifest to do so, and is asked off the keys' thread.
const LISTS: Duration = Duration::from_secs(5);

/// How long git has to list one folder's folders, finding the trunk
/// among it: this is asked at a key, and a slow disk gives no
/// candidates rather than a key that hangs.
const FOLDERS: Duration = Duration::from_millis(300);

/// The refs a repository's trunk is looked for among, as git matches
/// them: a main or a master, a remote's or its own. The remote is
/// whichever it has, since not every one is named `origin`.
const TRUNKS: [&str; 4] = [
    "refs/remotes/*/main",
    "refs/heads/main",
    "refs/remotes/*/master",
    "refs/heads/master",
];

/// A command asked for what it prints.
#[derive(Debug)]
pub struct Ask<'a> {
    pub program: &'a str,
    /// The words after its name.
    pub words: &'a [String],
    /// The folder it is run from, where that matters.
    pub from: Option<&'a Path>,
    /// How long it has to answer.
    pub within: Duration,
}

/// What runs a command and gives what it printed, or why it gave
/// nothing, in words fit for the line.
pub type Runs = Box<dyn Fn(&Ask<'_>) -> Result<String, String> + Send>;

/// A place the node lists.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    /// Its name as a person says it: `~/src/REPO` or `//PATH`.
    name: String,
    /// Its folder, whole.
    folder: PathBuf,
    /// Whether it is a zone, which the node takes by its name.
    zone: bool,
    /// Whether it isn't checked out, as a zone may not be.
    out: bool,
}

/// The places work can begin in, as the node listed them once.
pub struct Places {
    known: Vec<Place>,
    /// His home, which a `~` he types stands for.
    home: Option<PathBuf>,
    runs: Runs,
}

impl Places {
    /// The node's places, asked of the node the window reads its
    /// cells from. It runs `mycelium`, so it is called off the keys'
    /// thread.
    ///
    /// # Errors
    ///
    /// Why no places were read, in words for the line.
    pub fn here(asks: Asks) -> Result<Self, String> {
        Self::read(asks, std::env::home_dir(), Box::new(ran))
    }

    /// As `here`, with `home` for his and every command run by
    /// `runs`.
    ///
    /// # Errors
    ///
    /// Why no places were read, in words for the line.
    pub fn read(asks: Asks, home: Option<PathBuf>, runs: Runs) -> Result<Self, String> {
        let socket = asks.socket.map(|socket| ["--socket", socket]);
        let realm = asks.realm.map(|realm| ["--realm", realm]);
        let named = socket.into_iter().chain(realm).flatten();
        let words: Vec<String> = named
            .chain(["places", "-o", "json"])
            .map(str::to_owned)
            .collect();
        let listing = Ask {
            program: MYCELIUM,
            words: &words,
            from: None,
            within: LISTS,
        };
        let known = listed(&runs(&listing)?)?;
        Ok(Self { known, home, runs })
    }

    /// The candidates for what he has typed of a place so far, each
    /// a whole answer, the best first: one that is what he typed,
    /// then one that begins with it, then one that only holds it.
    /// Where what he typed is a place's name and a `/`, they are the
    /// folders of its trunk one level down from the last `/`, read
    /// from git; else they are the places, matched by their name or
    /// its last step, and `NOWHERE` where it begins with what he
    /// typed: before them all, since it is what he is typing, and
    /// after them where he typed nothing, so that Tab on an empty
    /// line never writes it.
    ///
    /// # Errors
    ///
    /// Why a place's folders couldn't be read, in words for the
    /// line. That nothing matches is no error, and gives none.
    pub fn complete(&self, typed: &str) -> Result<Vec<String>, String> {
        let typed = typed.trim_start();
        if let Some((place, Some(below))) = self.at(typed) {
            return self.folders(place, below);
        }
        let mut named = self.named(typed);
        if NOWHERE.starts_with(&typed.to_ascii_lowercase()) {
            let before = if typed.is_empty() { named.len() } else { 0 };
            named.insert(before, NOWHERE.to_owned());
        }
        Ok(named)
    }

    /// What the node's `--in` is given for an answer he chose or
    /// typed. A zone goes by its name, as the node finds one. A
    /// checkout goes by its folder, and a folder below a place by
    /// the place's folder with the rest on. A zone that names none
    /// goes as the one zone it is taken for (`meant`). Anything else
    /// is his own to say, a `~` at its start read as his home, since
    /// no shell reads it on the way.
    pub fn said(&self, answer: &str) -> String {
        let answer = answer.trim();
        let whole = |folder: PathBuf| folder.to_string_lossy().into_owned();
        let home = || self.home.as_deref().zip(answer.strip_prefix('~'));
        match self.at(answer) {
            Some((place, below)) => {
                // A path joined with nothing ends in a `/` of its own.
                match (place.zone, below.unwrap_or_default().trim_matches('/')) {
                    (true, "") => place.name.clone(),
                    (false, "") => whole(place.folder.clone()),
                    (_, below) => whole(place.folder.join(below)),
                }
            }
            None => match home() {
                Some((home, "")) => whole(home.to_owned()),
                Some((home, below)) if below.starts_with('/') => {
                    whole(home.join(below.trim_matches('/')))
                }
                _ => self.meant(answer).unwrap_or_else(|| answer.to_owned()),
            },
        }
    }

    /// The zone that `answer`, a zone's name that names no place and
    /// lies below none, is taken for, where one alone ends as it
    /// does in two steps or more (alike.rs).
    pub fn meant(&self, answer: &str) -> Option<String> {
        let answer = answer.trim();
        let names = self.known.iter().map(|place| place.name.as_str());
        let unnamed = self.at(answer).is_none();
        let meant = unnamed.then(|| alike::meant(names, answer));
        meant.flatten().map(str::to_owned)
    }

    /// The place `said` names or lies below, with what follows its
    /// name and a `/`: none where it is the name alone. The longest
    /// name wins, one checkout's name being the start of another's.
    fn at<'a>(&self, said: &'a str) -> Option<(&Place, Option<&'a str>)> {
        let below = |place: &Place| {
            let rest = said.strip_prefix(place.name.as_str())?;
            match rest.strip_prefix('/') {
                Some(below) => Some(Some(below)),
                None => rest.is_empty().then_some(None),
            }
        };
        let held = |place| Some((place, below(place)?));
        let held = self.known.iter().filter_map(held);
        held.max_by_key(|(place, _)| place.name.len())
    }

    /// The places `typed` matches, in the node's order within each
    /// rank, and where it's a zone that matches none, the zones that
    /// end as it ends (alike.rs).
    fn named(&self, typed: &str) -> Vec<String> {
        let mut found: Vec<(u8, &str)> = Vec::new();
        for place in &self.known {
            let last = place.name.rsplit('/').next().unwrap_or_default();
            let ranks = [rank(&place.name, typed), rank(last, typed)];
            if let Some(rank) = ranks.into_iter().flatten().min() {
                found.push((rank, &place.name));
            }
        }
        found.sort_by_key(|(rank, _)| *rank);
        let mut found: Vec<&str> = found.into_iter().map(|(_, name)| name).collect();
        if found.is_empty() {
            // A zone that names none is most likely one misnamed.
            let names = self.known.iter().map(|place| place.name.as_str());
            found = alike::alike(names, typed);
        }
        found.into_iter().map(str::to_owned).collect()
    }

    /// The folders of `place` on its trunk one level down from the
    /// last `/` of `below`, that what follows it matches, each as
    /// the place's name with its path on.
    fn folders(&self, place: &Place, below: &str) -> Result<Vec<String>, String> {
        if place.out {
            let why = "isn't checked out here, so its folders aren't read";
            return Err(format!("{} {why}", place.name));
        }
        let (within, typed) = below.rsplit_once('/').unwrap_or(("", below));
        // A step back out of the place is no folder of its trunk.
        if within.split('/').any(|step| step == "..") {
            return Ok(Vec::new());
        }
        let listed = self.on_trunk(place, within)?;
        let mut found: Vec<(u8, &str)> = Vec::new();
        for path in listed.split('\0').filter(|path| !path.is_empty()) {
            let last = path.rsplit('/').next().unwrap_or_default();
            if let Some(rank) = rank(last, typed) {
                found.push((rank, path));
            }
        }
        found.sort_by_key(|(rank, _)| *rank);
        let whole = |(_, path): (u8, &str)| format!("{}/{path}", place.name);
        Ok(found.into_iter().map(whole).collect())
    }

    /// What git lists of the folders in `within` of `place` on its
    /// repository's trunk: one level, each path from the place's own
    /// folder and ended by a NUL. Git is asked twice, for the trunk
    /// and then for that one folder of it, and the two have the one
    /// time between them. Nothing is fetched for it, so a repository
    /// that holds none of its trunk's trees says so and no key waits
    /// on a network.
    fn on_trunk(&self, place: &Place, within: &str) -> Result<String, String> {
        let since = Instant::now();
        let git = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
            let left = FOLDERS.saturating_sub(since.elapsed());
            let asked = Ask {
                program: GIT,
                words: &words,
                from: Some(&place.folder),
                within: left,
            };
            let said = if left.is_zero() {
                Err(format!(
                    "{GIT} hadn't answered in {} ms",
                    FOLDERS.as_millis()
                ))
            } else {
                (self.runs)(&asked)
            };
            said.map_err(|why| format!("the folders of {} weren't read: {why}", place.name))
        };
        let refs = git(&[&["for-each-ref", "--format=%(refname)"], &TRUNKS[..]].concat())?;
        let Some(trunk) = trunk(&refs) else {
            let why = "has no main or master to read its folders from";
            return Err(format!("{} {why}", place.name));
        };
        let inside = format!("{within}/");
        let mut words = vec![
            "--no-lazy-fetch",
            "ls-tree",
            "-d",
            "--name-only",
            "-z",
            trunk,
        ];
        if !within.is_empty() {
            words.extend(["--", &inside]);
        }
        git(&words)
    }
}

/// The trunk among the `refs` git found, a line each: a main before
/// a master, a remote's before the repository's own, which a
/// checkout may lack or leave behind, and `origin`'s before another
/// remote's.
fn trunk(refs: &str) -> Option<&str> {
    let weight = |named: &&str| {
        let main = named.ends_with("/main");
        let own = named.starts_with("refs/heads/");
        (!main, own, !named.starts_with("refs/remotes/origin/"))
    };
    let refs = refs
        .lines()
        .map(str::trim)
        .filter(|named| !named.is_empty());
    refs.min_by_key(weight)
}

/// How well `name` matches what he `typed`, whatever its case: 0
/// where it is it, 1 where it begins with it, 2 where it holds it,
/// none where it doesn't. A zone named whole is among thousands
/// that begin as it does (2026-12-11: "i was flying blinkd").
fn rank(name: &str, typed: &str) -> Option<u8> {
    let (name, typed) = (name.to_ascii_lowercase(), typed.to_ascii_lowercase());
    match name.find(&typed)? {
        0 if name.len() == typed.len() => Some(0),
        0 => Some(1),
        _ => Some(2),
    }
}

/// The places the node's answer lists: the last line it wrote that
/// is JSON, as the command answers `-o json`.
fn listed(answered: &str) -> Result<Vec<Place>, String> {
    let read = |line: &str| serde_json::from_str::<Value>(line).ok();
    let Some(said) = answered.lines().rev().find_map(read) else {
        return Err(format!(
            "{MYCELIUM} places answered nothing that can be read"
        ));
    };
    if let Some(why) = said["Err"].as_str() {
        return Err(one_line(why).into_owned());
    }
    let Some(places) = said["Ok"]["Places"].as_array() else {
        return Err(format!("{MYCELIUM} places answered no places"));
    };
    let place = |place: &Value| {
        Some(Place {
            name: place["name"].as_str()?.to_owned(),
            folder: PathBuf::from(place["folder"].as_str()?),
            zone: place["kind"] == "zone",
            out: place["out"] == true,
        })
    };
    Ok(places.iter().filter_map(place).collect())
}

/// Runs a command by its own words, through no shell, and gives
/// what it printed where it ended well in its time.
fn ran(ask: &Ask<'_>) -> Result<String, String> {
    let mut command = Command::new(ask.program);
    command.args(ask.words);
    if let Some(from) = ask.from {
        command.current_dir(from);
    }
    let program = ask.program;
    let said = shell::answered(command, ask.within).map_err(|unanswered| match unanswered {
        Unanswered::Unrun(why) => format!("{program} didn't run: {why}"),
        Unanswered::Late => {
            format!("{program} hadn't answered in {} ms", ask.within.as_millis())
        }
    })?;
    if said.status.success() {
        return Ok(String::from_utf8_lossy(&said.stdout).into_owned());
    }
    let erred = String::from_utf8_lossy(&said.stderr);
    let why = erred.lines().find(|line| !line.trim().is_empty());
    let why = why.map(|why| one_line(why).into_owned());
    Err(why.unwrap_or_else(|| format!("{program} failed and said nothing of why")))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;
    use crate::cells::tests::work;

    /// What `mycelium places -o json` answers on a machine with two
    /// checkouts whose names begin alike, and three zones of a third,
    /// one of them within another and one not checked out.
    fn node() -> String {
        let build = "/home/joel/src/reef-build";
        let listed = [
            (
                "~/src/core",
                "/home/joel/src/core".to_owned(),
                "checkout",
                false,
            ),
            (
                "~/src/core.nix",
                "/home/joel/src/core.nix".to_owned(),
                "checkout",
                false,
            ),
            ("~/src/reef-build", build.to_owned(), "checkout", false),
            ("//system", format!("{build}/system"), "zone", false),
            (
                "//system/reef",
                format!("{build}/system/reef"),
                "zone",
                false,
            ),
            (
                "//areas/core/kelp",
                format!("{build}/areas/core/kelp"),
                "zone",
                true,
            ),
        ];
        let places: Vec<Value> = listed
            .iter()
            .map(|(name, folder, kind, out)| {
                json!({"name": name, "folder": folder, "kind": kind, "out": out})
            })
            .collect();
        json!({"Ok": {"Places": places}}).to_string()
    }

    /// Every command the places asked for, as its name, the folder
    /// it was run from and its words.
    pub(super) type Asked = Arc<Mutex<Vec<String>>>;

    /// The places of `node`, with git answering as `git` does for
    /// the words it is run with, and what was asked of either.
    pub(super) fn places(git: fn(&[&str]) -> Result<String, String>) -> (Places, Asked) {
        let asked = Asked::default();
        let heard = Arc::clone(&asked);
        let runs = move |ask: &Ask<'_>| {
            let from = ask.from.map(|from| from.display().to_string());
            let line = format!("{} {:?} {}", ask.program, from, ask.words.join(" "));
            heard.lock().expect("what was asked").push(line);
            assert!(ask.within <= LISTS, "a command had {:?}", ask.within);
            let words: Vec<&str> = ask.words.iter().map(String::as_str).collect();
            match ask.program {
                MYCELIUM => Ok(node()),
                _ => git(&words),
            }
        };
        let home = Some(PathBuf::from("/home/joel"));
        let places = Places::read(work(), home, Box::new(runs)).expect("the places are read");
        (places, asked)
    }

    /// A git that is never to be asked.
    pub(super) fn unasked(words: &[&str]) -> Result<String, String> {
        Err(format!("git was asked to {}", words[0]))
    }

    /// What git is asked for a repository's trunk.
    const REFS: &str = "for-each-ref --format=%(refname) refs/remotes/*/main refs/heads/main \
        refs/remotes/*/master refs/heads/master";

    /// What git is asked for the folders of a trunk, before it.
    const TREE: &str = "--no-lazy-fetch ls-tree -d --name-only -z";

    #[test]
    fn what_he_typed_completes_to_the_places_it_begins_then_those_that_hold_it() {
        let (places, asked) = places(unasked);
        let all = [
            "~/src/core",
            "~/src/core.nix",
            "~/src/reef-build",
            "//system",
            "//system/reef",
            "//areas/core/kelp",
            "none",
        ];
        assert_eq!(
            places.complete("").as_deref(),
            Ok(&all.map(str::to_owned)[..])
        );
        let found = |typed: &str| places.complete(typed).expect("places need no git");
        // A place is found by its last step, whatever came before
        // it, and one that begins with what he typed comes first.
        assert_eq!(
            found("co"),
            ["~/src/core", "~/src/core.nix", "//areas/core/kelp"]
        );
        // One whose last step, or whose name, is what he typed comes
        // before those that only begin with it.
        assert_eq!(found("  REEF"), ["//system/reef", "~/src/reef-build"]);
        assert_eq!(found("//system"), ["//system", "//system/reef"]);
        let held = [
            "~/src/reef-build",
            "//system/reef",
            "~/src/core",
            "~/src/core.nix",
            "//areas/core/kelp",
        ];
        assert_eq!(found("re"), held, "those that begin with it first");
        assert_eq!(found("~/src/core."), ["~/src/core.nix"]);
        let zones = ["//system", "//system/reef", "//areas/core/kelp"];
        assert_eq!(found("//"), zones);
        assert_eq!(found("nix"), ["~/src/core.nix"]);
        // A name whole is still a name being typed: another begins
        // with it.
        assert_eq!(found("~/src/core"), ["~/src/core", "~/src/core.nix"]);
        // A zone of a checkout the node doesn't list, and a folder
        // outside every place, find nothing.
        assert_eq!(found("//areas/tide/pool"), [""; 0]);
        // A zone misnamed finds the zone that ends as it ends, and
        // one named right finds no other for it.
        assert_eq!(found("//areas/reef"), ["//system/reef"]);
        assert_eq!(found("//tide/core/ke"), ["//areas/core/kelp"]);
        assert_eq!(found("//system/reef"), ["//system/reef"]);
        assert_eq!(found("/home/joel/Documents"), [""; 0]);
        // No repository is an answer too, before every place and only
        // where it begins with what he typed, whatever its case, and
        // no other answer is it.
        assert_eq!(found("n"), ["none", "~/src/core.nix"]);
        assert_eq!(found("NO"), ["none"]);
        assert_eq!(found("one"), [""; 0]);
        assert_eq!(found("none/"), [""; 0]);
        assert!(unhoused(" None "), "its case or the room about it told");
        assert!(!unhoused("nones"), "a longer word was read as it");
        assert!(!unhoused("~/none"), "a folder so named was read as it");
        let asked = asked.lock().expect("what was asked");
        assert_eq!(*asked, ["mycelium None --realm work places -o json"]);
    }

    #[test]
    fn a_place_and_a_slash_complete_to_the_folders_of_its_trunk_one_level_down() {
        fn git(words: &[&str]) -> Result<String, String> {
            let words = words.join(" ");
            let tree = format!("{TREE} refs/remotes/origin/main");
            let listed = match words.strip_prefix(&tree) {
                _ if words == REFS => "refs/heads/main\nrefs/remotes/origin/main\n",
                Some("") => ".github\0modules\0tools\0",
                Some(" -- modules/") => "modules/agents\0modules/portal\0modules/re port\0",
                Some(_) => "",
                None => return Err(format!("git was asked {words}")),
            };
            Ok(listed.to_owned())
        }
        let (places, asked) = places(git);
        let found = |typed: &str| places.complete(typed).expect("the folders are read");
        let top = [
            "~/src/core.nix/.github",
            "~/src/core.nix/modules",
            "~/src/core.nix/tools",
        ];
        assert_eq!(found("~/src/core.nix/"), top);
        assert_eq!(
            found("~/src/core.nix/O"),
            ["~/src/core.nix/modules", "~/src/core.nix/tools"]
        );
        let below = [
            "~/src/core.nix/modules/re port",
            "~/src/core.nix/modules/portal",
        ];
        assert_eq!(
            found("~/src/core.nix/modules/R"),
            below,
            "what begins with it first"
        );
        assert_eq!(found("~/src/core.nix/gone/"), [""; 0], "no such folder");
        assert_eq!(found("~/src/core.nix/../core/"), [""; 0], "a step back out");
        let asked = asked.lock().expect("what was asked");
        let git = "git Some(\"/home/joel/src/core.nix\")";
        let tree = format!("{git} {TREE} refs/remotes/origin/main");
        let asked: Vec<&str> = asked.iter().skip(1).map(String::as_str).collect();
        let each = [
            format!("{git} {REFS}"),
            tree.clone(),
            format!("{git} {REFS}"),
            tree.clone(),
            format!("{git} {REFS}"),
            format!("{tree} -- modules/"),
            format!("{git} {REFS}"),
            format!("{tree} -- gone/"),
        ];
        assert_eq!(
            asked, each,
            "its trunk and one level of one folder at a key"
        );
    }

    #[test]
    fn a_repository_s_folders_are_read_from_the_trunk_it_has_or_say_why_not() {
        fn git(words: &[&str]) -> Result<String, String> {
            match words.join(" ") {
                words if words == REFS => Ok("refs/remotes/kestrel/main\n".to_owned()),
                words if words == format!("{TREE} refs/remotes/kestrel/main") => {
                    Ok("docs\0".to_owned())
                }
                words => Err(format!("fatal: git was asked {words}")),
            }
        }
        let trunks = [
            (
                "refs/heads/main\nrefs/remotes/origin/main\n",
                "refs/remotes/origin/main",
            ),
            ("refs/remotes/kestrel/main\n", "refs/remotes/kestrel/main"),
            (
                "refs/remotes/fork/main\nrefs/remotes/origin/main",
                "refs/remotes/origin/main",
            ),
            (
                "refs/heads/main\nrefs/remotes/origin/master\n",
                "refs/heads/main",
            ),
            (
                "refs/heads/master\nrefs/remotes/origin/master\n",
                "refs/remotes/origin/master",
            ),
            ("refs/heads/master\n", "refs/heads/master"),
        ];
        for (refs, read) in trunks {
            assert_eq!(trunk(refs), Some(read), "the trunk among {refs:?}");
        }
        let (hosted, asked) = places(git);
        // A zone's folders are read from its own folder, where git
        // lists what is below it.
        let found = hosted.complete("//system/reef/");
        assert_eq!(found.as_deref(), Ok(&["//system/reef/docs".to_owned()][..]));
        let asked: Vec<String> = asked.lock().expect("what was asked").clone();
        let from = "git Some(\"/home/joel/src/reef-build/system/reef\") ";
        assert!(
            asked[1..].iter().all(|line| line.starts_with(from)),
            "{asked:?}"
        );
        let (none, _) = places(unasked);
        let why = "the folders of ~/src/core weren't read: git was asked to for-each-ref";
        assert_eq!(none.complete("~/src/core/"), Err(why.to_owned()));
        let (bare, _) = places(|words| match words[0] {
            "for-each-ref" => Ok("\n".to_owned()),
            _ => unasked(words),
        });
        let why = "~/src/core has no main or master to read its folders from";
        assert_eq!(bare.complete("~/src/core/"), Err(why.to_owned()));
        // One that isn't checked out has no folder to ask git in.
        let out = "//areas/core/kelp isn't checked out here, so its folders aren't read";
        assert_eq!(none.complete("//areas/core/kelp/"), Err(out.to_owned()));
    }

    #[test]
    fn the_node_is_given_a_zone_by_its_name_and_anything_else_by_its_folder() {
        let (places, _) = places(unasked);
        let said = [
            ("//system/reef", "//system/reef"),
            ("//system/reef/", "//system/reef"),
            (
                "//system/reef/docs",
                "/home/joel/src/reef-build/system/reef/docs",
            ),
            (" ~/src/core.nix ", "/home/joel/src/core.nix"),
            ("~/src/core.nix/", "/home/joel/src/core.nix"),
            (
                "~/src/core.nix/modules/portal/",
                "/home/joel/src/core.nix/modules/portal",
            ),
            ("~/src/core", "/home/joel/src/core"),
            // What is no place of the node's is his own to say.
            ("~/Documents/notes", "/home/joel/Documents/notes"),
            ("~", "/home/joel"),
            ("~kelp/src", "~kelp/src"),
            ("//areas/tide/pool", "//areas/tide/pool"),
            // A zone misnamed goes as the one zone that shares its
            // last two steps, and as typed where only its last does.
            ("//shore/core/kelp", "//areas/core/kelp"),
            (" //Tide/System/Reef ", "//system/reef"),
            ("//shore/reef", "//shore/reef"),
            ("reef", "reef"),
            ("/srv/work", "/srv/work"),
        ];
        for (answer, given) in said {
            assert_eq!(
                places.said(answer),
                given,
                "what --in is given for {answer}"
            );
        }
        // Which zone was taken is said for the line, and nothing is
        // for a zone that names one or lies below one.
        let meant = |answer| places.meant(answer);
        let taken = meant("//shore/core/kelp");
        assert_eq!(taken.as_deref(), Some("//areas/core/kelp"));
        assert_eq!(meant("//system/reef"), None);
        assert_eq!(meant("//system/reef/docs"), None);
        assert_eq!(meant("//shore/reef"), None);
    }

    #[test]
    fn a_node_that_lists_no_places_says_why() {
        let read = |answered: Result<&'static str, &'static str>| {
            let runs = move |_: &Ask<'_>| answered.map(str::to_owned).map_err(str::to_owned);
            Places::read(work(), None, Box::new(runs)).map(|places| places.known.len())
        };
        let refused = r#"{"Err":"not an ask of the worker socket: unknown variant `Places`"}"#;
        let why = "not an ask of the worker socket: unknown variant `Places`";
        assert_eq!(read(Ok(refused)), Err(why.to_owned()));
        let unrun = "mycelium: no node answers at /run/user/1000/mycelium/work.sock";
        assert_eq!(read(Err(unrun)), Err(unrun.to_owned()));
        let nothing = "mycelium places answered nothing that can be read";
        assert_eq!(read(Ok("")), Err(nothing.to_owned()));
        let other = "mycelium places answered no places";
        assert_eq!(read(Ok(r#"{"Ok":{"Sessions":[]}}"#)), Err(other.to_owned()));
        // One that lists none has none, and a place with no name is
        // none of them.
        assert_eq!(read(Ok(r#"{"Ok":{"Places":[{"folder":"/srv"}]}}"#)), Ok(0));
    }

    #[test]
    fn a_command_gives_what_it_printed_or_its_own_first_word_of_why_not() {
        let ask = |script: &str, within: Duration| {
            let words = ["-c".to_owned(), script.to_owned()];
            ran(&Ask {
                program: "sh",
                words: &words,
                from: Some(Path::new("/")),
                within,
            })
        };
        let long = Duration::from_secs(60);
        assert_eq!(ask("pwd; printf 'a\\0b'", long), Ok("/\na\0b".to_owned()));
        let failed = ask(
            "echo; echo 'fatal: no such ref' >&2; echo more >&2; exit 128",
            long,
        );
        assert_eq!(failed, Err("fatal: no such ref".to_owned()));
        let silent = "sh failed and said nothing of why";
        assert_eq!(ask("exit 1", long), Err(silent.to_owned()));
        // One that never answers is ended, and said as late.
        let late = ask("exec sleep 600", Duration::from_millis(1));
        assert_eq!(late, Err("sh hadn't answered in 1 ms".to_owned()));
        let gone = Ask {
            program: "/nowhere/at/all",
            words: &[],
            from: None,
            within: long,
        };
        let why = ran(&gone).expect_err("a command that isn't there");
        assert!(why.starts_with("/nowhere/at/all didn't run: "), "{why}");
    }
}
