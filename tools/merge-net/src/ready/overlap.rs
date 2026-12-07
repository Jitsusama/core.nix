//! What an earlier pass of a head's change named, which `ready` builds
//! again at the merge where main has since moved what that pass read.
//!
//! A pass goes stale where main moves a file the change moved too, one
//! in a crate its crates are in, read or are read by, or one naming a
//! path the change took away. Until 7 December such a head took main
//! in and ran changed-checks again at the head that made: every check
//! named again, main's own evaluated as its base, 16 to 33 minutes for
//! a change to a crate every command reads. Main moved one of those
//! crates inside every such run, and on 7 December one head was
//! refused seven times, each pass stale as it ended. The ruling of 6
//! December that ended the merge train has a writer whose main moved
//! run again only what the overlap can break.
//!
//! The earlier pass built every check the change moves, against a base
//! on main, and what the head lands as differs from what passed there
//! only by main's moves. So each check that pass named is asked of nix
//! at the merge, beside the checks that judge the whole tree
//! (`merged.rs`): one whose derivation main's moves left alone builds
//! nothing, and one they reach is built now. Nothing is taken in and
//! no head is made.
//!
//! It is done only where it weighs what a run at a head that took main
//! in would (`weighs`). The head takes main in, as before, where:
//!
//! - the machine doesn't build its own checks, or kept no pass of its
//!   own. A pass sent to a lent builder, or brought from another
//!   machine, left what it built there, so each check named would be
//!   built here from nothing, beside the person's work.
//! - a gate goes in the tree asked from, or a run of changed-checks
//!   that `ready` started itself at the head, from any tree, goes on,
//!   didn't pass or can't be asked after. A full run speaks for its
//!   head, and nothing narrower is weighed over it.
//! - `needs` wasn't heard, or named a VM test for a head behind main
//!   that the merge builds otherwise than the head does, or that nix
//!   didn't speak for. A VM test passes only as what is merged builds
//!   it, and none is built here. One the merge builds as the very
//!   derivation the head does carries its pass (`carried.rs`), and a
//!   head that holds main is the head merged: `ready` asks for each
//!   one's pass at the head, as of any head (`own.rs`), and what the
//!   earlier pass named is built all the same.
//! - main moved a crate's manifest or lock since the pass. That is how
//!   a crate comes to read another, and a check of one that newly
//!   reads the change's was named by no pass.
//! - a nix file is among those main moved that left the pass stale.
//!   One in a crate the change shares with main is where that crate's
//!   checks are made, renamed and wired to what they read.
//! - the change took a path away. A file main moved since may name it,
//!   read by a check the change never moved, as on #2597.
//! - the run that passed kept no names, or named a check by letters
//!   nix isn't handed as part of a flake's address.
//!
//! Still not built: a check main added since, or one renamed or first
//! made to read the change's files, in a nix file outside the crates
//! the change shares with main. The net runs each
//! after the merge, as it does all of main's, and a head whose files
//! main left alone merges on its pass with the same left unbuilt. Nor
//! is a VM test asked of that main has since made read the change:
//! `needs` named the tests the change moved from its own base, and
//! only those are held to the merge (`carried.rs`). A
//! Mac's comparison isn't run again either: a machine that builds its
//! own checks reaches no Mac, so its gate skipped one, which marks the
//! head for the net as for any other (`own.rs`).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::gated::{Heard, Named};
use crate::state::short;

/// How many of the files main moved are named in what `ready` says.
const NAMED: usize = 3;

/// The file, under the account's config folder, that says the machine
/// builds its own checks: nix-offload's home module declares it, or a
/// hand makes it (docs/delivery.md).
const BUILDS_ITSELF: &str = "nix-offload/builds-itself";

/// Whether this machine builds its own checks, so its store holds what
/// a pass kept here built.
pub fn builds_itself() -> bool {
    use std::env::var_os;
    says_it_builds_itself(var_os("XDG_CONFIG_HOME"), var_os("HOME"))
}

/// [`builds_itself`], by XDG's config folder as `named`, else `.config`
/// under `home`. A folder that isn't absolute says nothing, as
/// nix-offload reads it (`modules/nix-offload/offload/src/gate.rs`):
/// one that isn't is read from wherever `ready` stands, which is a tree
/// a commit can put the file in.
fn says_it_builds_itself(named: Option<OsString>, home: Option<OsString>) -> bool {
    config(named, home).is_some_and(|config| config.join(BUILDS_ITSELF).exists())
}

/// The account's config folder, as [`says_it_builds_itself`] reads it.
fn config(named: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let absolute = |folder: &OsString| Path::new(folder).is_absolute();
    named.filter(absolute).map(PathBuf::from).or_else(|| {
        home.filter(absolute)
            .map(|home| Path::new(&home).join(".config"))
    })
}

/// The checks the runs kept in `record`, nix-offload's for a commit,
/// named and built there for this system at the repository's top, VM
/// tests apart, each once and in the runs' order. They are read from
/// what each run printed, which is kept in one line with the pass
/// itself: the record's own line for each check is written after it,
/// by a write of its own that can fail, and beside those of single
/// checks built at the commit, so a record can hold a pass and only
/// some of its checks' lines.
///
/// A name nix wouldn't read as one refuses the lot, with the name:
/// each is handed to nix as part of a flake's address, and one left
/// out in silence was a check the head merged without.
pub fn named(record: &str, on_main: &dyn Fn(&str) -> bool) -> Result<Vec<String>, String> {
    let plain = |name: &str| {
        name.chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-_".contains(letter))
    };
    let mut named: Vec<String> = Vec::new();
    for line in record.lines() {
        let Ok(line) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(run) = line["run"].as_array().filter(|_| line["dir"].is_null()) else {
            continue;
        };
        let words: Vec<&str> = run.iter().filter_map(Value::as_str).collect();
        // A run against a base off main is no pass, and names only
        // what moved since that base.
        if !super::counts(&words, on_main) {
            continue;
        }
        for printed in line["printed"].as_str().unwrap_or_default().lines() {
            let mut words = printed.split_whitespace();
            if !matches!(words.next(), Some("added" | "changed")) {
                continue;
            }
            let (Some(name), None) = (words.next(), words.next()) else {
                return Err(format!(
                    "the run that passed printed {printed:?}, which names no one check"
                ));
            };
            if name.starts_with("vm-") {
                continue;
            }
            if !plain(name) {
                return Err(format!(
                    "the run that passed named {name:?}, which nix isn't handed as part of a \
                     flake's address"
                ));
            }
            if !named.iter().any(|kept| kept == name) {
                named.push(name.to_owned());
            }
        }
    }
    Ok(named)
}

/// Whether a VM test stands before the merge that no pass `ready`
/// asks for speaks for, of a change whose `needs` was `heard` so: any
/// at all where it wasn't heard or its line keeps no names this
/// program can hold, and one it named where the head is `behind` main,
/// whose pass there saw none of main's moves, unless each is `carried`:
/// built at the merge as the head builds it (`carried.rs`), which is
/// asked only then. A head that holds main is what lands, and `ready`
/// asks for each one's pass at the head either way (`own.rs`).
pub fn owes_vm(heard: Option<&Heard>, behind: bool, carried: &dyn Fn(&Named) -> bool) -> bool {
    let named = heard.and_then(|heard| heard.named.as_ref());
    named.is_none_or(|named| {
        let any = !named.whole.is_empty() || !named.subtests.is_empty();
        behind && any && !carried(named)
    })
}

/// Whether the pass at `commit` of each VM test `named` carries to what
/// it lands on `main` as, saying which way it went.
fn carries(commit: &str, main: &str, named: &Named) -> bool {
    eprintln!(
        "merge-net: asking nix whether each VM test merge-net needs named is built at the \
         merge as it is at {}, here",
        short(commit)
    );
    match super::carried::at_the_merge(commit, main, named) {
        Ok(()) => {
            eprintln!(
                "merge-net: each VM test merge-net needs named is built at the merge as it \
                 is at {}, so its pass there stands",
                short(commit)
            );
            true
        }
        Err(why) => {
            eprintln!("merge-net: {why}");
            false
        }
    }
}

/// What `weighs` is asked of.
pub struct Asked<'a> {
    /// What this machine's nix-offload kept of the commit the change
    /// passed at.
    pub record: &'a str,
    /// Each file main moved since it and that pass parted, or none
    /// where git didn't say.
    pub moved: Option<&'a [String]>,
    /// Each path the change took away, or none where git didn't say.
    pub gone: Option<&'a [String]>,
    /// Whether a VM test stands before the merge (`owes_vm`). Asked
    /// last, of a head nothing else refuses: saying it can take nix
    /// two evaluations.
    pub owes_vm: &'a dyn Fn() -> bool,
    /// Whether the machine builds the checks' system, and its own
    /// checks.
    pub builds: bool,
    /// The files main moved that left the pass stale.
    pub shared: &'a [String],
    /// Whether a run `ready` started at the head speaks for it
    /// (`rerun::speaks`).
    pub full_run: bool,
    /// Whether origin's main holds a base a run was asked against.
    pub on_main: &'a dyn Fn(&str) -> bool,
}

/// The checks to build at the merge for a head whose pass main's moves
/// left stale, or why it takes main in instead, as the module says.
pub fn weighs(asked: &Asked) -> Result<Vec<String>, String> {
    if !asked.builds {
        return Err(
            "this machine doesn't build its own checks, so each would be built here from \
             nothing"
                .to_owned(),
        );
    }
    if asked.full_run {
        return Err(
            "a gate goes in this tree, or a run of changed-checks that merge-net started \
             at this head goes on, didn't pass or can't be asked after, and a full run \
             speaks for its head"
                .to_owned(),
        );
    }
    let (Some(moved), Some(gone)) = (asked.moved, asked.gone) else {
        return Err(
            "git didn't say what main has moved since the pass, or what the change took away"
                .to_owned(),
        );
    };
    let rewires =
        |file: &&String| matches!(file.rsplit('/').next(), Some("Cargo.toml" | "Cargo.lock"));
    if let Some(file) = moved.iter().find(rewires) {
        return Err(format!(
            "main has moved {file} since the pass, and a crate's manifest or lock can make \
             a check read this change that its pass never named"
        ));
    }
    if let Some(file) = asked.shared.iter().find(|file| {
        Path::new(file)
            .extension()
            .is_some_and(|kind| kind == "nix")
    }) {
        return Err(format!(
            "main has moved {file} since the pass, among the files that left it stale, and \
             a nix file there can add, rename or rewire a check its pass never named"
        ));
    }
    if let Some(file) = gone.first() {
        return Err(format!(
            "the change took {file} away, and a file main has moved since may name it, read \
             by a check its pass never named"
        ));
    }
    let named = named(asked.record, asked.on_main)?;
    if named.is_empty() {
        return Err(
            "this machine kept no run that passed there with the names of what it built".to_owned(),
        );
    }
    if (asked.owes_vm)() {
        return Err(
            "merge-net needs wasn't heard, or named a VM test for a head behind main that \
             the merge builds otherwise than the head does, or that nix didn't speak for, \
             and such a VM test passes only at the head merged: ready asks for each one's \
             pass at a head that holds main"
                .to_owned(),
        );
    }
    Ok(named)
}

/// The files `theirs` moved since it and `ours` parted, in the
/// repository at `repo`, or only those it took away where `gone`; none
/// where git didn't say. Three dots ask git for that side alone. The
/// names come as git holds them, a NUL after each: printed a line each,
/// one with a byte past ASCII is quoted and reads as no manifest. A
/// rename is a path taken away and one made.
fn parted(repo: &Path, ours: &str, theirs: &str, gone: bool) -> Option<Vec<String>> {
    let since = format!("{ours}...{theirs}");
    let mut asked = vec!["diff", "--name-only", "--no-renames", "-z"];
    if gone {
        asked.push("--diff-filter=D");
    }
    asked.extend([since.as_str(), "--"]);
    let said = crate::git_at(repo, &asked).ok()?;
    Some(
        said.split('\0')
            .filter(|file| !file.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// The head [`weighs_here`] is asked of: `commit`, `behind` main or on
/// it, whose change passed at `checked`, a pass main's moves in
/// `shared` left stale, and whose `needs` was `heard` so.
pub struct Here<'a> {
    pub commit: &'a str,
    pub checked: &'a str,
    pub main: &'a str,
    pub shared: &'a [String],
    pub heard: Option<&'a Heard>,
    pub behind: bool,
    pub on_main: &'a dyn Fn(&str) -> bool,
}

/// [`weighs`], of the head `asked` says, asking git, nix-offload's
/// record and this machine.
pub fn weighs_here(asked: &Here) -> Result<Vec<String>, String> {
    let Here {
        commit,
        checked,
        main,
        shared,
        heard,
        behind,
        on_main,
    } = *asked;
    let here = Path::new(".");
    let kept = super::record_of(checked);
    // Only what this machine kept: a record that doesn't read names nothing, as none kept does.
    let record = kept.and_then(|file| fs::read_to_string(file).ok());
    let builds = super::merged::builds_here() && builds_itself();
    // Asked of a head behind main too: one a run was started at falls
    // behind as soon as main moves again, and what the run ended as
    // still stands.
    let full_run = crate::rerun::speaks(commit);
    // Nix evaluates the VM tests twice to say it, so `weighs` asks
    // after them last, of a head nothing cheaper refuses.
    let carried = |named: &Named| carries(commit, main, named);
    let owes = || owes_vm(heard, behind, &carried);
    weighs(&Asked {
        record: &record.unwrap_or_default(),
        moved: parted(here, checked, main, false).as_deref(),
        gone: parted(here, main, checked, true).as_deref(),
        owes_vm: &owes,
        builds,
        shared,
        full_run,
        on_main,
    })
}

/// What `ready` says of a head that merges on its pass at `checked`,
/// which main's moves in `shared` left stale, once the `named` checks
/// that pass named are built at what the head lands as. `stands` says
/// where the head stands against main. A check the merge no longer has
/// is passed over (`merged.rs`), so the count is of names, and said so.
pub fn said(stands: &str, checked: &str, shared: &[String], named: usize) -> String {
    let more = match shared.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let moved = shared
        .iter()
        .take(NAMED)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "ready: {stands} and changed-checks built what it named at {}, the same change; \
         origin's main has since moved {moved}{more}, which that run didn't see, and each \
         of the {named} checks it named that the merge still has, VM tests apart, passes \
         at what the head lands as",
        short(checked)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::merged::tests::apart;
    use crate::tests::git_in;

    /// A record's line for a run with these arguments that printed
    /// `printed`.
    fn run(args: &[&str], printed: &str) -> String {
        serde_json::json!({ "dir": null, "printed": printed, "run": args }).to_string()
    }

    const OURS: [&str; 2] = ["--system", "x86_64-linux"];

    /// `files`, each owned.
    fn files(files: &[&str]) -> Vec<String> {
        files.iter().map(|file| (*file).to_owned()).collect()
    }

    /// Whether origin's main holds the base a case's run names.
    fn on_main(base: &str) -> bool {
        base == "on-main"
    }

    #[test]
    fn a_record_names_what_its_runs_printed_for_this_system_once_each() {
        let printed = "KIND     CHECK\nchanged  one\nadded  two-of_them\nchanged  one\n\
                       removed  gone\nbroken  unread and more\nchanged  vm-boots\n";
        let record = [
            run(&OURS, printed),
            // A run against a base on main is a pass; one against a
            // base off it names only what moved since that base.
            run(&["--base", "on-main"], "changed  since-a-base-on-main\n"),
            run(&["--base", "stacked"], "changed  since-a-base-off-main\n"),
            // The record's own lines for checks aren't what a run named.
            r#"{"check":"checks.x86_64-linux.built-alone","dir":null}"#.to_owned(),
            "not a line of the record".to_owned(),
            run(&[], "changed  with-no-system\n"),
            run(&["--system", "aarch64-darwin"], "changed  a-macs\n"),
            run(&["--name-only"], "changed  only-named\n"),
            run(&["--keep-base"], "changed  a-base-kept\n"),
            r#"{"dir":"modules/a","printed":"changed  in-a-folder\n","run":[]}"#.to_owned(),
        ]
        .join("\n");
        assert_eq!(
            named(&record, &on_main),
            Ok(files(&[
                "one",
                "two-of_them",
                "since-a-base-on-main",
                "with-no-system"
            ])),
            "a record's checks were read as other than those its runs named and built at \
             the top for this system, VM tests apart, each once"
        );
    }

    #[test]
    fn a_name_nix_isnt_handed_refuses_the_lot_and_is_said() {
        for odd in ["a#b", "a?rev=c", "a.b", "a+b", "a/b"] {
            let record = run(&OURS, &format!("changed  one\nchanged  {odd}\n"));
            let named = named(&record, &on_main);
            assert!(
                named.as_ref().is_err_and(|said| said.contains(odd)),
                "a pass that named {odd} was read as naming what nix is handed: {named:?}"
            );
        }
        // A line that names more than one word names no one check.
        for odd in ["changed  three words\n", "added\n"] {
            let named = named(&run(&OURS, &format!("changed  one\n{odd}")), &on_main);
            assert!(
                named
                    .as_ref()
                    .is_err_and(|said| said.contains("names no one check")),
                "a pass that printed {odd:?} was read as naming its checks: {named:?}"
            );
        }
    }

    /// What `weighs` is asked of a head it weighs at the merge.
    fn weighed<'a>(record: &'a str, moved: &'a [String]) -> Asked<'a> {
        Asked {
            record,
            moved: Some(moved),
            gone: Some(&[]),
            owes_vm: &|| false,
            builds: true,
            shared: &[],
            full_run: false,
            on_main: &on_main,
        }
    }

    /// What the row `name` is asked of a VM test owed: its own answer
    /// where it is the row that owes one, and a failed case otherwise.
    /// It is asked after last, since nix may be asked to say it: no
    /// head refused for anything else pays that.
    fn unless_owed<'a>(name: &str, asked: &Asked<'a>) -> &'a dyn Fn() -> bool {
        match name {
            "a VM test owed" => asked.owes_vm,
            _ => &|| panic!("a VM test was asked after of a head refused anyway"),
        }
    }

    #[test]
    fn a_stale_pass_is_weighed_at_the_merge_only_where_that_weighs_what_a_run_would() {
        let record = run(&OURS, "changed  one\n");
        let plain = files(&["tools/a/src/main.rs", "docs/Cargo.toml.md"]);
        assert_eq!(
            weighs(&weighed(&record, &plain)),
            Ok(vec!["one".to_owned()]),
            "a stale pass that names its checks, on a machine that builds them, with no VM \
             test owed, no manifest moved and no path taken away, wasn't weighed at the merge"
        );
        let (no_names, odd) = (run(&OURS, "KIND     CHECK\n"), run(&OURS, "changed  a.b\n"));
        let (manifest, lock) = (files(&["a", "tools/b/Cargo.toml"]), files(&["Cargo.lock"]));
        let taken = files(&["tools/a/run.sh"]);
        let refused = [
            (
                "a machine that doesn't build its own checks",
                Asked {
                    builds: false,
                    ..weighed(&record, &plain)
                },
                "this machine doesn't build its own checks",
            ),
            (
                "a VM test owed",
                Asked {
                    owes_vm: &|| true,
                    ..weighed(&record, &plain)
                },
                "a VM test passes only at the head merged",
            ),
            (
                "what main moved unsaid",
                Asked {
                    moved: None,
                    ..weighed(&record, &plain)
                },
                "git didn't say what main has moved",
            ),
            (
                "what the change took away unsaid",
                Asked {
                    gone: None,
                    ..weighed(&record, &plain)
                },
                "git didn't say what main has moved",
            ),
            (
                "a manifest main moved",
                weighed(&record, &manifest),
                "main has moved tools/b/Cargo.toml since the pass",
            ),
            (
                "a lock main moved",
                weighed(&record, &lock),
                "main has moved Cargo.lock since the pass",
            ),
            (
                "a path the change took away",
                Asked {
                    gone: Some(&taken),
                    ..weighed(&record, &plain)
                },
                "the change took tools/a/run.sh away",
            ),
            (
                "a pass that kept no names",
                weighed(&no_names, &plain),
                "kept no run that passed there with the names",
            ),
            (
                "a name nix isn't handed",
                weighed(&odd, &plain),
                "which nix isn't handed",
            ),
        ];
        for (name, asked, why) in refused {
            let owes_vm = unless_owed(name, &asked);
            let weighs = weighs(&Asked { owes_vm, ..asked });
            assert!(
                weighs.as_ref().is_err_and(|said| said.contains(why)),
                "{name} was weighed at the merge, or not said so: {weighs:?}"
            );
        }
    }

    #[test]
    fn a_full_run_at_the_head_or_a_nix_file_that_left_the_pass_stale_takes_main_in() {
        let record = run(&OURS, "changed  one\n");
        let plain = files(&["tools/a/src/main.rs"]);
        let (wired, unwired) = (
            files(&["tools/a/src/main.rs", "tools/a/checks.nix"]),
            files(&["tools/a/src/main.rs", "tools/a/checks.nix.md", "nix"]),
        );
        assert_eq!(
            weighs(&Asked {
                shared: &unwired,
                ..weighed(&record, &plain)
            }),
            Ok(vec!["one".to_owned()]),
            "a stale pass was sent to take main in for a file that isn't a nix file"
        );
        let refused = [
            (
                "a head whose own full run speaks",
                Asked {
                    full_run: true,
                    ..weighed(&record, &plain)
                },
                "a full run speaks for its head",
            ),
            (
                "a nix file among those that left the pass stale",
                Asked {
                    shared: &wired,
                    ..weighed(&record, &plain)
                },
                "main has moved tools/a/checks.nix since the pass",
            ),
        ];
        for (name, asked, why) in refused {
            let owes_vm = unless_owed(name, &asked);
            let weighs = weighs(&Asked { owes_vm, ..asked });
            assert!(
                weighs.as_ref().is_err_and(|said| said.contains(why)),
                "{name} was weighed at the merge, or not said so: {weighs:?}"
            );
        }
    }

    #[test]
    fn git_says_what_each_side_moved_and_took_away_since_they_parted() {
        let (repo, main, _) = apart("parted", ("m", "main's\n"), ("h", "the head's\n"));
        // The head also moves a file both began with to another name,
        // which takes its path away, and adds one under a folder git
        // would quote.
        git_in(&repo, &["mv", "first", "second"]);
        fs::create_dir_all(repo.join("caf\u{e9}")).unwrap();
        fs::write(repo.join("caf\u{e9}/Cargo.toml"), "").unwrap();
        git_in(&repo, &["add", "-A"]);
        git_in(&repo, &["commit", "-qm", "gone"]);
        let head = git_in(&repo, &["rev-parse", "HEAD"]);
        let asked = (
            parted(&repo, &head, &main, false),
            parted(&repo, &main, &head, false),
            parted(&repo, &main, &head, true),
            parted(&repo, &head, &main, true),
            parted(&repo, &"0".repeat(40), &main, false),
        );
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            asked,
            (
                Some(files(&["m"])),
                Some(files(&["caf\u{e9}/Cargo.toml", "first", "h", "second"])),
                Some(files(&["first"])),
                Some(Vec::new()),
                None
            ),
            "what main moved, what the head moved and took away, and a commit git lacks \
             weren't told apart"
        );
    }

    #[test]
    fn a_machine_builds_its_own_checks_where_an_absolute_config_folder_says_so() {
        let root = std::env::temp_dir().join(format!("merge-net-itself-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (xdg, home) = (root.join("xdg"), root.join("home"));
        for config in [xdg.clone(), home.join(".config")] {
            fs::create_dir_all(config.join("nix-offload")).unwrap();
            fs::write(config.join(BUILDS_ITSELF), "").unwrap();
        }
        // A folder that is there, and holds no such file.
        fs::create_dir_all(root.join("empty")).unwrap();
        let folder = |path: &Path| Some(path.as_os_str().to_owned());
        let said =
            |named: Option<OsString>, home: Option<OsString>| says_it_builds_itself(named, home);
        let asked = [
            said(folder(&xdg), None),
            said(None, folder(&home)),
            // One that isn't absolute says nothing, and the home is asked.
            said(Some(OsString::new()), folder(&home)),
            said(Some("xdg".into()), None),
            said(None, Some("home".into())),
            said(folder(&root.join("empty")), folder(&home)),
            said(None, None),
        ];
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            asked,
            [true, true, true, false, false, false, false],
            "whether the machine builds its own checks was misread from its config folder"
        );
        // One that isn't absolute is read from wherever `ready`
        // stands, so it names no folder, whatever stands there.
        assert_eq!(
            (
                config(Some("xdg".into()), None),
                config(None, Some("home".into())),
                config(Some("xdg".into()), folder(&home)),
            ),
            (None, None, Some(home.join(".config"))),
            "a config folder that isn't absolute was read, or kept the home from being asked"
        );
    }

    #[test]
    fn a_vm_test_stands_before_the_merge_unless_needs_was_heard_to_name_none() {
        let heard = |named: Option<Named>| Heard {
            head: "h".to_owned(),
            named,
        };
        let names = |whole: &[&str], subtests: &[&str]| Named {
            whole: files(whole),
            subtests: files(subtests),
        };
        // What is owed behind main where the merge builds a named test
        // otherwise, behind main where each is carried, and on main,
        // where each named test's pass at the head is asked for.
        let owed = [
            ("never heard", None, (true, true, true)),
            (
                "heard with no names kept",
                Some(heard(None)),
                (true, true, true),
            ),
            (
                "heard to name one whole",
                Some(heard(Some(names(&["vm-a"], &[])))),
                (true, false, false),
            ),
            (
                "heard to name subtests",
                Some(heard(Some(names(&[], &["vm-b"])))),
                (true, false, false),
            ),
            (
                "heard to name none",
                Some(heard(Some(names(&[], &[])))),
                (false, false, false),
            ),
        ];
        for (name, heard, owes) in owed {
            // Nix is asked only of a head behind main, and of names.
            let asked = std::cell::Cell::new(0);
            let carried = |carried: bool| {
                let asked = &asked;
                move |named: &Named| {
                    asked.set(asked.get() + 1);
                    assert!(
                        !named.whole.is_empty() || !named.subtests.is_empty(),
                        "{name}: nix was asked of no VM test"
                    );
                    carried
                }
            };
            let unasked = |_: &Named| panic!("{name}: nix was asked of a head on main");
            assert_eq!(
                (
                    owes_vm(heard.as_ref(), true, &carried(false)),
                    owes_vm(heard.as_ref(), true, &carried(true)),
                    owes_vm(heard.as_ref(), false, &unasked)
                ),
                owes,
                "whether a VM test stands before the merge of a head behind main, of one \
                 whose tests the merge builds the same, and of one on main, was misread \
                 for a needs {name}"
            );
            assert_eq!(
                asked.get(),
                if owes.0 == owes.1 { 0 } else { 2 },
                "{name}: nix was asked where no VM test was named, or not asked where one was"
            );
        }
    }

    #[test]
    fn what_ready_says_names_the_pass_and_the_first_of_what_main_moved() {
        let pass = "c".repeat(40);
        let few = said("abc sits on origin's main,", &pass, &files(&["a", "b"]), 7);
        assert_eq!(
            few,
            "ready: abc sits on origin's main, and changed-checks built what it named at \
             cccccccccccc, the same change; origin's main has since moved a, b, which that \
             run didn't see, and each of the 7 checks it named that the merge still has, \
             VM tests apart, passes at what the head lands as",
            "a head that merges on a pass built again at the merge isn't said so"
        );
        let many = said(
            "abc is behind",
            &pass,
            &files(&["a", "b", "c", "d", "e"]),
            1,
        );
        assert!(
            many.contains("has since moved a, b, c and 2 more, which"),
            "more files than are named aren't counted: {many}"
        );
    }
}
