//! Which changes run their VM tests before they merge: `must-run.txt`
//! names each area, the paths that are it and the tests it runs. Beside
//! it, which lock changes may leave the lock's area untouched (`lock`),
//! and whether a `needs` that was asked still speaks for a change once
//! main's lists have moved (`heard`, `agree`).

pub mod agree;
mod by_area;
pub mod heard;
pub mod lock;

pub use by_area::ByArea;

use crate::watch::Changed;

/// The areas, as `must-run.txt` holds them, built into the program so it
/// answers the same on any branch it was built from.
const MUST_RUN: &str = include_str!("../../must-run.txt");

/// Where the repository keeps the list, for reading main's.
pub const LIST: &str = "tools/merge-net/must-run.txt";

/// The list this program was built with, as its file held it.
pub fn built_in() -> &'static str {
    MUST_RUN
}

/// An area whose changes run their VM tests before merging.
#[derive(Debug, PartialEq, Eq)]
pub struct Area {
    pub name: String,
    pub paths: Vec<String>,
    pub tests: Vec<String>,
    /// Whether a change to it is also sent through one VM test end to end,
    /// for what runs VM tests, whose change moves none of them.
    pub there: bool,
    /// Whether a change to it owes its tests by the subtests that reach
    /// what it touched, as a test that owns a moved file is owed, rather
    /// than whole: a module's source and the tests that pin what it
    /// does, which a revert mends and whole runs would hold each head for.
    pub subtests: bool,
}

/// The word among an area's tests that sets `there`.
const THERE: &str = "there";

/// The word among an area's tests that sets `subtests`.
const SUBTESTS: &str = "subtests";

/// The areas `must-run.txt` names.
pub fn areas() -> Vec<Area> {
    parse(MUST_RUN).expect("must-run.txt reads as areas, which its own test holds")
}

/// Read areas from lines of `name: path... => test...`, skipping comments
/// and blank lines, or say which line doesn't read. No two share a
/// name, which is how an area is told from another once read.
pub fn parse(text: &str) -> Result<Vec<Area>, String> {
    let areas = lines(text)?;
    let twice = areas.iter().enumerate().find_map(|(at, area)| {
        let earlier = &areas[..at];
        let again = earlier.iter().any(|earlier| earlier.name == area.name);
        again.then(|| area.name.clone())
    });
    match twice {
        Some(name) => Err(format!("an area is named twice: {name}")),
        None => Ok(areas),
    }
}

/// Each line of `text` as its area, or the first that doesn't read.
fn lines(text: &str) -> Result<Vec<Area>, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (name, rest) = line
                .split_once(':')
                .ok_or_else(|| format!("no area named before a colon: {line}"))?;
            let (paths, tests) = rest
                .split_once("=>")
                .ok_or_else(|| format!("no `=>` before its tests: {line}"))?;
            let words = |side: &str| {
                side.split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            };
            let mut tests = words(tests);
            let there = tests.iter().any(|test| test == THERE);
            let subtests = tests.iter().any(|test| test == SUBTESTS);
            tests.retain(|test| test != THERE && test != SUBTESTS);
            let area = Area {
                name: name.trim().to_owned(),
                paths: words(paths),
                tests,
                there,
                subtests,
            };
            // An area owed by subtests has tests to owe them of.
            let sent_through = area.there && !area.subtests;
            if area.paths.is_empty() || (area.tests.is_empty() && !sent_through) {
                return Err(format!("an area needs paths and tests: {line}"));
            }
            Ok(area)
        })
        .collect()
}

/// What a change has to run first: each area it touches, with the files
/// that touch it, the VM tests among `known` the areas name, sorted, and
/// the areas to send through one VM test. With no names known, the tests
/// are the areas' patterns. The tests of an area marked `subtests` are
/// apart, in `subtests`, each owed by the subtests that reach what the
/// change touched; `whole` says whether it touches an area not so
/// marked, or one a test is sent through, of which `needs` says more
/// than the tests. `moved` says whether the tests are only those that
/// moved from main, as `first` finds them where changed-checks could
/// compare: it is kept here, beside the tests it speaks of, so what is
/// said of them can't claim a reading that picked none of them.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Needs {
    pub touched: Vec<(String, Vec<String>)>,
    pub tests: Vec<String>,
    pub there: Vec<String>,
    pub subtests: Vec<String>,
    pub whole: bool,
    pub moved: bool,
}

/// Say which areas `files` touch, and which of `known`'s VM tests they run.
/// Given the VM tests whose derivation moved from main as `known`, only
/// those run, since the rest would give main's result.
pub fn needs(areas: &[Area], files: &[String], known: Option<&[String]>) -> Needs {
    let mut found = Needs::default();
    let mut whole: Vec<&str> = Vec::new();
    let mut reaching: Vec<&str> = Vec::new();
    for area in areas {
        let hit: Vec<String> = files
            .iter()
            .filter(|file| area.paths.iter().any(|path| matches(path, file)))
            .cloned()
            .collect();
        if hit.is_empty() {
            continue;
        }
        found.touched.push((area.name.clone(), hit));
        if area.there {
            found.there.push(area.name.clone());
        }
        found.whole |= area.there || !area.subtests;
        let named = if area.subtests {
            &mut reaching
        } else {
            &mut whole
        };
        named.extend(area.tests.iter().map(String::as_str));
    }
    found.tests = among(known, &whole);
    found.subtests = among(known, &reaching);
    found
}

/// The names among `known` that one of `patterns` matches, or the
/// patterns themselves with no names known, sorted, each once.
fn among(known: Option<&[String]>, patterns: &[&str]) -> Vec<String> {
    let mut tests: Vec<String> = match known {
        Some(names) => names
            .iter()
            .filter(|name| patterns.iter().any(|pattern| matches(pattern, name)))
            .cloned()
            .collect(),
        None => patterns.iter().map(|&pattern| pattern.to_owned()).collect(),
    };
    tests.sort();
    tests.dedup();
    tests
}

/// What a change touching `files` runs first, given `said`, what
/// `changed-checks --name-only` printed for it, when it could compare: the
/// VM tests the areas name whose derivation moved from main, or broke.
/// Without it, every VM test in `known` the areas name runs. Each other
/// check that moved touches the areas as `check:` and its name, as the
/// example laptop's initrd does.
pub fn first(
    areas: &[Area],
    files: &[String],
    said: Option<&str>,
    known: Option<&[String]>,
) -> Needs {
    let mut touching = files.to_vec();
    if let Some(said) = said {
        touching.extend(
            Changed::parse(said)
                .moved
                .into_iter()
                .filter(|name| !name.starts_with("vm-"))
                .map(|name| format!("{CHECK}{name}")),
        );
    }
    let moved = said.map(moved);
    let mut found = needs(areas, &touching, moved.as_deref().or(known));
    found.moved = moved.is_some();
    found
}

/// How an area's path names a check that moved rather than a file.
pub(crate) const CHECK: &str = "check:";

/// How an area's path names a flake input whose lock moved alone, let
/// through by `lock-after.txt`, rather than a file.
const LOCK_OF: &str = "lock:";

/// What a lock moving `input` alone touches the areas as: until
/// 4 December a lock let through touched nothing, and a mycelium bump
/// that redrew the window a person types in merged with the one VM test
/// that says so left for the net, which failed it six runs of six.
pub fn lock_of(input: &str) -> String {
    format!("{LOCK_OF}{input}")
}

/// What `changed-checks` is asked to say moved from `base`. Sent to a
/// builder, as `nix-offload there --run` sets `elsewhere`, it compares
/// there, since that machine's nix-offload sends nothing on: on 11 November
/// `merge-net needs` run on a builder couldn't compare, and named all 31
/// VM tests of a change that moved none.
pub fn changed_checks_asks<'a>(base: &'a str, system: &'a str) -> Vec<&'a str> {
    asked_of_changed_checks(
        base,
        system,
        std::env::var_os("WORK_RUNS_ELSEWHERE").is_some(),
    )
}

fn asked_of_changed_checks<'a>(base: &'a str, system: &'a str, elsewhere: bool) -> Vec<&'a str> {
    let mut asked = vec!["--base", base, "--name-only", "--system", system];
    if elsewhere {
        asked.push("--here");
    }
    asked
}

/// The VM tests `said`, what `changed-checks --name-only` printed, names as
/// moved from main or broken.
pub fn moved(said: &str) -> Vec<String> {
    let changed = Changed::parse(said);
    let mut moved = changed.vm_tests();
    moved.extend(
        changed
            .broken
            .into_iter()
            .filter(|name| name.starts_with("vm-")),
    );
    moved
}

/// A test as `needs` names it: alone, or, when `list` (main's quarantine
/// list) holds it, saying it still runs but its failure blocks nothing,
/// with each owner's subtests where its entries name them.
pub fn named(test: &str, list: &serde_json::Value) -> String {
    let held: Vec<&serde_json::Value> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["test"].as_str() == Some(test))
        .collect();
    let why = |entry: &serde_json::Value| {
        let reason = entry["reason"].as_str().unwrap_or("no reason given");
        let owner = entry["owner_pr"]
            .as_u64()
            .map_or_else(String::new, |pr| format!("{pr} owns it"));
        (reason.to_owned(), owner)
    };
    let subtests = |entry: &serde_json::Value| -> Vec<String> {
        entry["subtests"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|subtest| subtest.as_str().map(str::to_owned))
            .collect()
    };
    if held.is_empty() {
        return test.to_owned();
    }
    if let Some(whole) = held.iter().find(|entry| subtests(entry).is_empty()) {
        let (reason, owner) = why(whole);
        let owner = if owner.is_empty() {
            owner
        } else {
            format!("; #{owner}")
        };
        return format!(
            "{test}  (quarantined on main: {reason}{owner}; it runs, but its failure blocks \
             nothing)"
        );
    }
    let each: Vec<String> = held
        .iter()
        .map(|entry| {
            let (reason, owner) = why(entry);
            let owner = if owner.is_empty() {
                owner
            } else {
                format!(", #{owner}")
            };
            format!("{}, {reason}{owner}", subtests(entry).join(", "))
        })
        .collect();
    format!(
        "{test}  (quarantined on main: {}; it runs, but a failure in those alone blocks nothing)",
        each.join("; ")
    )
}

/// Whether `text` matches `pattern`, whose `*` stands for any run of
/// characters, a `/` among them.
pub fn matches(pattern: &str, text: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = text.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.len() >= last.len() && rest.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn the_areas_built_in_all_read() {
        let areas = areas();
        assert!(
            areas.iter().any(|area| area.name == "flake.lock"),
            "must-run.txt names no area for the lock"
        );
        assert_eq!(
            areas.iter().find(|area| area.tests.is_empty()),
            None,
            "an area in must-run.txt runs no tests"
        );
    }

    #[test]
    fn a_star_stands_for_any_run_a_slash_among_them() {
        for (pattern, text, matched) in [
            ("modules/kernel/*", "modules/kernel/nixos.nix", true),
            ("hardware/*", "hardware/a/kernel/local.nix", true),
            ("flake.lock", "flake.lock", true),
            ("flake.lock", "flake.nix", false),
            ("vm-boot-*", "vm-boot-asks-in-the-theme", true),
            ("vm-boot-*", "vm-reboot-cannot-hang", false),
            ("tests/plymouth*", "tests/plymouth-vm-test.py", true),
            ("a*b*c", "a-b-c", true),
            ("a*b*c", "a-c-b", false),
            ("ab*ba", "aba", false),
        ] {
            assert_eq!(
                matches(pattern, text),
                matched,
                "whether {pattern} matches {text}"
            );
        }
    }

    #[test]
    fn a_line_without_its_tests_is_refused() {
        parse("boot: modules/plymouth/*").expect_err("a line with no `=>` was read");
        parse("boot: => vm-boot-*").expect_err("a line with no paths was read");
        let twice = parse("boot: a/* => vm-a\nlock: b/* => vm-b\nboot: c/* => vm-c\n");
        assert_eq!(
            twice,
            Err("an area is named twice: boot".to_owned()),
            "two areas of one name were read, though a name is how one is told from another"
        );
        parse("# a comment\n\nboot: a/* => vm-a\n")
            .expect("a comment or a blank line was taken for an area");
    }

    #[test]
    fn a_change_to_the_kernel_names_the_boot_tests_known() {
        let areas = parse("kernel: modules/kernel/* => vm-boot-* vm-reboot-cannot-hang").unwrap();
        let known = words("vm-boot-asks-in-the-theme vm-desktop-looks vm-reboot-cannot-hang");
        let needs = needs(
            &areas,
            &words("modules/kernel/nixos.nix modules/kitty/home.nix"),
            Some(&known),
        );
        assert_eq!(
            needs.touched,
            vec![("kernel".to_owned(), words("modules/kernel/nixos.nix"))]
        );
        assert_eq!(
            needs.tests,
            words("vm-boot-asks-in-the-theme vm-reboot-cannot-hang")
        );
    }

    #[test]
    fn changed_checks_compares_where_needs_was_sent() {
        let asked = asked_of_changed_checks("abc", "x86_64-linux", true);
        assert!(
            asked.contains(&"--here"),
            "sent to a builder, changed-checks wasn't asked to compare there: {asked:?}"
        );
        let asked = asked_of_changed_checks("abc", "x86_64-linux", false);
        assert_eq!(
            asked,
            words("--base abc --name-only --system x86_64-linux"),
            "on the machine, changed-checks was asked to compare here rather than send it"
        );
    }

    #[test]
    fn only_the_tests_that_moved_from_main_run_first() {
        let areas = parse("kernel: modules/kernel/* => vm-boot-* vm-reboot-cannot-hang").unwrap();
        let known = words("vm-boot-a vm-boot-b vm-boot-c vm-reboot-cannot-hang");
        let files = words("modules/kernel/nixos.nix");
        let said = "changed  vm-boot-a\nchanged  formatting\nbroken   vm-boot-c\n";
        let found = first(&areas, &files, Some(said), Some(&known));
        assert_eq!(found.tests, words("vm-boot-a vm-boot-c"));
        let found = first(&areas, &files, Some("changed  formatting\n"), Some(&known));
        assert_eq!(found.touched.len(), 1, "touched, all the same");
        assert!(found.tests.is_empty(), "none moved, so none runs");
        assert!(
            found.moved,
            "what moved was read, and isn't said to have been"
        );
        let found = first(&areas, &files, None, Some(&known));
        assert_eq!(found.tests, known, "with nothing compared, all run");
        // Round 53 on #13909: whether it was read was written beside the
        // call, where `true` passed every case.
        assert!(
            !found.moved,
            "tests nothing compared are said to have moved"
        );
    }

    #[test]
    fn a_change_that_moves_a_machines_initrd_names_the_tests_that_boot_it() {
        // #4513, at a6b6ca22: the kit moved, which hibernate-unlock reads in
        // the initrd, and needs named only the tests owning its daemons.
        let files = words(
            "modules/terminal-kit/src/lib.rs modules/night-shift/src/main.rs \
             modules/network-revive/src/main.rs modules/v4l2loopback/holders/src/main.rs",
        );
        let said = "changed  example-laptop\nchanged  example-laptop-initrd\n\
                    changed  vm-hibernation-comes-back\n\
                    changed  vm-boot-says-it-wakes-from-hibernation\n\
                    changed  vm-loopback-says-who-holds-it\nchanged  vm-desktop-looks\n";
        let found = first(&areas(), &files, Some(said), None);
        assert_eq!(
            found.tests,
            words("vm-boot-says-it-wakes-from-hibernation vm-hibernation-comes-back"),
            "a change that moved the example laptop's initrd didn't name the tests that boot it"
        );
        let said = "changed  example-laptop\nchanged  vm-hibernation-comes-back\n";
        let found = first(&areas(), &files, Some(said), None);
        assert!(
            found.tests.is_empty(),
            "a change that left the initrd as it was named boot tests: {:?}",
            found.tests
        );
    }

    #[test]
    fn a_change_to_what_runs_vm_tests_sends_one_through_it() {
        let offload = areas()
            .into_iter()
            .find(|area| area.name == "nix-offload")
            .unwrap();
        assert!(
            offload.there,
            "a change to nix-offload isn't sent through a VM test"
        );
        assert_eq!(offload.tests, words("vm-*"));
        let needs = needs(
            &[offload],
            &words("modules/nix-offload/offload/src/main.rs"),
            Some(&[]),
        );
        assert_eq!(needs.tests, [] as [std::string::String; 0]);
        assert_eq!(needs.there, words("nix-offload"));
        parse("a: a/* => there").expect("an area whose only test is there was refused");
    }

    #[test]
    fn a_change_to_the_launcher_runs_the_desktops_pace_first() {
        // On 4 December a change to the launcher's own files named no VM
        // test, merged on a green gate, and took stepping into Programs
        // under load from 90 ms to 225: the net said so an hour on, fifty
        // minutes before a switch would have carried it.
        // The area's cases run as two tests, on two machines, and both
        // are named: either alone leaves cases of it unrun.
        let pace = "vm-desktop-keeps-pace vm-desktop-keeps-pace-in-places";
        let known = words(&format!(
            "vm-boot-asks-in-the-theme {pace} vm-desktop-looks"
        ));
        // The shell's own files, what isn't a view among them; a page of
        // each module the test steps into or lists by the hundred, and
        // the `.js` it works its rows out in; the files that set the
        // weights of the slices the test loads; and the test's own files
        // and stand-ins: one for every pattern the area holds, so none
        // can be taken off unseen.
        for file in [
            "modules/quickshell/Launcher.qml",
            "modules/quickshell/launcher/Now.qml",
            "modules/quickshell/Notifications.qml",
            "modules/quickshell/shell.qml",
            "modules/quickshell/launcher/ActForms.js",
            "modules/quickshell/home.nix",
            "modules/chrome/ChromeProgram.qml",
            "modules/chrome/ChromeDownloads.js",
            "modules/inkscape/InkscapeProgram.qml",
            "modules/inkscape/Inkscape.js",
            "modules/neovim/NeovimProgram.qml",
            "modules/neovim/NeovimOpening.js",
            "modules/passwords/Passwords.qml",
            "modules/passwords/Passwords.js",
            "modules/people/People.qml",
            "modules/people/Person.js",
            "modules/reader/ReaderProgram.qml",
            "modules/reader/Reader.js",
            "modules/slices/tiers.nix",
            "modules/slices/nixos.nix",
            "modules/nix-daemon/nixos.nix",
            "tests/desktop/desktop.nix",
            "tests/desktop/desktop_session.py",
            "tests/desktop/desktop-keeps-pace-vm-test.py",
            "tests/desktop/keeps_pace.py",
            "tests/desktop/stand-ins/keyboard.py",
            "tests/desktop/stand-ins/window-storm.py",
        ] {
            let needs = needs(&areas(), &words(file), Some(&known));
            assert_eq!(needs.tests, words(pace), "{file}");
        }
        // What is neither a page of those modules nor its `.js`, what
        // sorts work into the slices rather than weighs them, the test
        // of the pace's own sums, and another desktop test's file name
        // nothing: the run is a whole VM test alone on a machine.
        for file in [
            "modules/chrome/home.nix",
            "modules/inkscape/drawings.sh",
            "modules/neovim/init.lua",
            "modules/passwords/Cargo.toml",
            "modules/reader/home.nix",
            "modules/slices/jobs-sorter/src/oom.rs",
            "modules/nix-daemon/darwin.nix",
            "tests/desktop/keeps-pace-test.py",
            "tests/desktop/desktop-takes-calls-vm-test.py",
        ] {
            let needs = needs(&areas(), &words(file), Some(&known));
            assert_eq!(needs, Needs::default(), "{file}");
        }
    }

    #[test]
    fn a_change_to_the_agents_source_names_the_tests_that_walk_its_rows_by_subtests() {
        // On 16 December #13451 moved the agents daemon's source, named
        // no VM test and merged with none run: the two that walk its
        // rows failed on main for three hours and twelve minutes, until
        // #13599, whose own change to that source named only the one
        // whose file it moved.
        let pinned = words("vm-desktop-launcher-finds-sessions vm-desktop-looks");
        let moved = "changed  agents\nchanged  vm-desktop-captures\n\
                     changed  vm-desktop-launcher-finds-sessions\nchanged  vm-desktop-looks\n\
                     changed  vm-desktop-looks-rows\n";
        let source = "modules/agents/src/cell_page.rs modules/agents/src/lib.rs \
                      modules/agents/src/networks_place.rs modules/agents/src/rested.rs \
                      modules/agents/src/started_by.rs modules/agents/src/watching.rs \
                      modules/daemon-serve/src/serve/demand.rs";
        let beside = "check-descriptions/agents-makes-the-launchers-rows.nix \
                      modules/agents/contract/README.md modules/agents/contract/realm.json \
                      modules/daemon-serve/checks.nix";
        let found = first(
            &areas(),
            &words(&format!("{beside} {source}")),
            Some(moved),
            None,
        );
        assert_eq!(
            found,
            Needs {
                touched: vec![("agents' rows".to_owned(), words(source))],
                subtests: pinned.clone(),
                moved: true,
                ..Needs::default()
            },
            "#13451's paths don't name the two tests by their subtests, and none whole"
        );
        let again = "modules/agents/contract/README.md modules/agents/src/networks_place.rs \
                     tests/desktop/looks/desktop-looks-vm-test.py";
        let found = first(&areas(), &words(again), Some(moved), None);
        assert_eq!(found.subtests, pinned, "#13599's paths don't name both");
        // Only what moved from main is owed, as of any area.
        let found = first(
            &areas(),
            &words(source),
            Some("changed  vm-desktop-looks\n"),
            None,
        );
        assert_eq!(found.subtests, words("vm-desktop-looks"));
        // The daemon is compiled from more than its own source, and a row
        // reworded through its lock or a crate it reads is the same
        // change by another door (the round on #13722). Each pattern of
        // the line is walked alone, so one taken off it is missed (the
        // round on #13843: the serving crate's came off and none failed).
        for compiled in [
            "modules/agents/Cargo.lock",
            "modules/agents/Cargo.toml",
            "modules/agents/src/rested.rs",
            "modules/daemon-serve/Cargo.toml",
            "modules/daemon-serve/src/serve/demand.rs",
            "modules/ready-rows/Cargo.toml",
            "modules/ready-rows/src/fuzzy.rs",
            "modules/system/Cargo.toml",
            "modules/system/src/homes.rs",
            "modules/terminal-kit/Cargo.toml",
            "modules/terminal-kit/src/environment.rs",
        ] {
            let found = first(&areas(), &words(compiled), Some(moved), None);
            assert_eq!(found.subtests, pinned, "{compiled} names neither");
        }
        // A head that moves nothing the daemon is compiled from names
        // neither by this line, whatever of the daemon's else it moves.
        let found = first(
            &areas(),
            &words(&format!("{beside} modules/agents/package.nix")),
            Some(moved),
            None,
        );
        let none = Needs {
            moved: true,
            ..Needs::default()
        };
        assert_eq!(found, none, "what isn't compiled in named a test");
        // What else it is built with is left to the net, as the line says.
        let left = "modules/agents/contract/places.json modules/agents/tests/words.json \
                    modules/quickshell/launcher/words/agents.json \
                    modules/spend-watch/contract/collection/hold-renting.json \
                    modules/theme/glyphs.nix";
        let found = first(&areas(), &words(left), Some(moved), None);
        assert_eq!(
            found.subtests,
            Vec::<String>::new(),
            "a file the line leaves to the net names one"
        );
    }

    #[test]
    fn a_change_to_what_the_daemon_keeps_of_an_ask_names_the_meetings_test_too() {
        // #15398 moved these, was owed the two tests that walk the
        // daemon's rows and not the one whose letters open what a session
        // asks, which failed on main for an hour and fifty-eight minutes.
        let rows = "vm-desktop-launcher-finds-sessions vm-desktop-looks";
        let all = words(
            "vm-desktop-launcher-finds-sessions vm-desktop-launcher-holds-meetings \
             vm-desktop-looks",
        );
        for asked in [
            "modules/agents/src/receipts.rs",
            "modules/agents/src/sources.rs",
            "modules/agents/src/wants.rs",
            "modules/agents/src/wants/kept/answer_held.rs",
        ] {
            let found = needs(&areas(), &words(asked), Some(&all));
            assert_eq!(found.subtests, all, "{asked} doesn't name the three");
            assert!(!found.whole, "{asked} runs one whole");
        }
        // The rest of the daemon's source owes the rows' two alone.
        let found = needs(&areas(), &words("modules/agents/src/rested.rs"), Some(&all));
        assert_eq!(
            found.subtests,
            words(rows),
            "a row's source names the third"
        );
    }

    #[test]
    fn an_area_marked_subtests_owes_its_tests_by_them_and_none_whole() {
        let areas = parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             boot: boot/* => vm-boot-*\n\
             runner: runner/* => vm-looks there subtests\n",
        )
        .unwrap();
        assert_eq!(
            areas
                .iter()
                .map(|area| (area.subtests, area.there, area.tests.len()))
                .collect::<Vec<_>>(),
            [(true, false, 2), (false, false, 1), (true, true, 1)],
            "the word wasn't read as a mark, or was kept among the tests"
        );
        parse("rows: rows/src/* => subtests").expect_err("no test to owe subtests of was read");
        parse("rows: rows/src/* => there subtests").expect_err("no test was read, sent through");
        let known = words("vm-boot-a vm-looks vm-rows");
        let found = needs(&areas, &words("rows/src/a.rs"), Some(&known));
        assert_eq!(
            (found.subtests.clone(), found.tests.clone(), found.whole),
            (words("vm-looks vm-rows"), Vec::new(), false),
            "a module's source ran its tests whole, or owed none by their subtests"
        );
        // Beside an area that runs whole, each is owed its own way, and
        // one sent through a test says so as any other does.
        let found = needs(&areas, &words("boot/a rows/src/a.rs"), Some(&known));
        assert_eq!(
            (
                found.subtests,
                found.tests,
                found.whole,
                found.touched.len()
            ),
            (words("vm-looks vm-rows"), words("vm-boot-a"), true, 2)
        );
        let found = needs(&areas, &words("runner/a"), Some(&known));
        assert_eq!(
            (found.subtests.clone(), found.there.clone(), found.whole),
            (words("vm-looks"), words("runner"), true)
        );
        // With no names known the patterns stand, so the ask is made.
        let found = needs(&areas, &words("rows/src/a.rs"), None);
        assert_eq!(found.subtests, words("vm-looks vm-rows"));
        // Owed with those that own a file of the change, each once.
        assert_eq!(
            found.by_subtests(&words("vm-z vm-looks")),
            words("vm-looks vm-rows vm-z")
        );
    }

    #[test]
    fn a_change_elsewhere_needs_nothing_first() {
        let needs = needs(&areas(), &words("modules/kitty/home.nix"), None);
        assert_eq!(needs, Needs::default());
    }

    #[test]
    fn a_test_main_quarantines_is_named_as_blocking_nothing() {
        let list = serde_json::json!([
            { "test": "vm-boot-a", "reason": "failed then passed at abc", "owner_pr": 7 },
        ]);
        assert_eq!(
            named("vm-boot-a", &list),
            "vm-boot-a  (quarantined on main: failed then passed at abc; #7 owns it; \
             it runs, but its failure blocks nothing)"
        );
        assert_eq!(named("vm-boot-b", &list), "vm-boot-b");
        assert_eq!(named("vm-boot-a", &serde_json::json!(null)), "vm-boot-a");
    }

    #[test]
    fn a_test_two_owners_hold_names_each_with_its_subtests() {
        let list = serde_json::json!([
            { "test": "vm-boot-a", "reason": "r1", "owner_pr": 7, "subtests": ["test_p"] },
            { "test": "vm-boot-a", "reason": "r2", "owner_pr": 8, "subtests": ["test_q"] },
        ]);
        assert_eq!(
            named("vm-boot-a", &list),
            "vm-boot-a  (quarantined on main: test_p, r1, #7 owns it; test_q, r2, #8 owns it; \
             it runs, but a failure in those alone blocks nothing)",
            "the second owner's entry wasn't named"
        );
    }

    #[test]
    fn with_no_names_known_the_patterns_stand() {
        let needs = needs(&areas(), &words("flake.lock"), None);
        assert_eq!(needs.tests, words("vm-*"));
    }
}
