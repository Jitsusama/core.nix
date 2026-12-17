//! `merge-net needs`, on a branch: whether its change runs VM tests before
//! it merges, rather than after on the net, and which. It names each VM
//! test whose area the change touches (`rules/`), whole or, of a module's
//! source, by its subtests, and each that owns one of its files
//! (`owners/`), saying of each owed by its subtests what named it
//! (`by_subtests.rs`), and keeps only those whose derivation moved
//! from main, read from a run that passed at a clean head where one did
//! (`gated.rs`) and asked of changed-checks otherwise.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::earlier::reads::{self, Pass};
use crate::state::{self, short};
use crate::{SYSTEM, gated, git, macs, owners, ready, rules};

mod by_subtests;
mod files;
mod lock;
mod wider;

/// Say whether the branch's change runs VM tests before merging, and which,
/// then each of a Mac's comparisons its gate passed without (`macs.rs`).
/// Asked what it `touched`, a head no gate passed at says `wider.rs`'s list alone.
pub fn needs(base: &str, touched: bool) -> Result<ExitCode, String> {
    let answered = answer(base, touched);
    // A read `ready` will want is said here, while the gate runs, so
    // that it isn't first asked for once everything else is green.
    let owed = git(&["rev-parse", "HEAD"])
        .ok()
        .and_then(|head| ready::pull::his_side::owed(Path::new("."), &head, base));
    if let Some(owed) = owed {
        eprintln!("merge-net: {owed}");
    }
    // A tree with edits holds what no gate at its head saw, so its record
    // speaks only of the commit.
    let clean = git(&["status", "--porcelain"]).is_ok_and(|status| status.is_empty());
    if clean && let Ok(head) = git(&["rev-parse", "HEAD"]) {
        print!("{}", macs::said(&ready::record(&head), short(&head)));
    }
    answered
}

/// Say whether the branch's change runs VM tests before merging, and which.
fn answer(base: &str, touched: bool) -> Result<ExitCode, String> {
    let began = state::now();
    let head = git(&["rev-parse", "HEAD"])?;
    let merge_base = git(&["merge-base", "HEAD", base])?;
    let files = files::changed(Path::new("."), &merge_base)?;
    let areas = rules::areas();
    let known = known_vm_tests();
    let root = git(&["rev-parse", "--show-toplevel"])?;
    let (files, lock_moved) = lock::left(files, &merge_base, Path::new(&root));
    let owning = owning(&root, &files);
    let clean = git(&["status", "--porcelain"]).is_ok_and(|status| status.is_empty());
    // What a gate that passed here says moved is read before deciding
    // nothing runs, since it costs no evaluation and a change can move a
    // machine's initrd from a file no area names. A rebased head has no run
    // of its own, but an earlier commit of the same change whose files main
    // hasn't moved since speaks for it, as it does for `ready`; so does one
    // whose second step `ready` lends the head across what main moved.
    let (kept, read) = already_named(&head, base, &merge_base, clean);
    let lender = lent_by(kept.as_ref().map(|(_, how)| *how), read.as_ref());
    let named = kept.as_ref().map(|(said, _)| said.as_str());
    let wide = rules::first(&areas, &files, named, known.as_deref());
    if nothing_asked(&owning, &wide, named, lock_moved) {
        // A no reads the run kept, so one that rested on a lender's
        // names it, as an answer does.
        let asked = (gated::Asked::Nothing, lender);
        say_asked(asked, &head);
        println!("no: nothing here needs its VM tests before merging; the net runs them after");
        let none = the_heads(&git, clean, base, gated::Named::default());
        say_unkept(none.is_some(), base);
        gated::keep(&head, began, asked, none.as_ref(), &[]);
        return Ok(ExitCode::SUCCESS);
    }
    // Only a test whose derivation moved from main can give a result main
    // hasn't, so changed-checks is asked which moved; it costs an
    // evaluation, which only a change touching an area or a VM test's
    // files pays, and none whose gate already passed at its head.
    if wider::owed(kept.is_some(), gated::asked_by_ready()) {
        let early = (&wide, owning.as_slice(), known.is_some());
        print!("{}", wider::said(early, &areas, base, lock_moved, touched));
        if touched {
            return Ok(ExitCode::SUCCESS);
        }
    }
    let asking = (read.as_ref(), head.as_str(), gated::asked_by_ready());
    let say = |said: &str| eprintln!("{said}");
    let (said, asked) = learned(kept, asking, say, || moved_from(base))?;
    say_asked((asked, lender), &head);
    if said.is_none() {
        println!("(changed-checks couldn't say which VM tests moved, so every one named runs)");
    }
    let files = lock::kept_unsaid(files, lock_moved, said.as_deref());
    let found = rules::first(&areas, &files, said.as_deref(), known.as_deref());
    let moved = said.as_deref().map(rules::moved);
    // Those that own a file are kept apart from those an area names, since
    // each is said with what named it; both are owed by their subtests.
    let owners: Vec<String> = owning
        .into_iter()
        .filter(|test| moved.as_ref().is_none_or(|moved| moved.contains(test)))
        .collect();
    let owed = found.by_subtests(&owners);
    let named = the_heads(&git, clean, base, named_to_run(&found.tests, &owed));
    say_unkept(named.is_some(), base);
    gated::keep(&head, began, (asked, lender), named.as_ref(), &found.there);
    // The list is read from the base, main, so a branch can't quarantine
    // its own failure.
    let list = crate::quarantine::at(&git, base).unwrap_or_else(|why| {
        eprintln!("merge-net: {base}'s quarantine list doesn't read, so none is held: {why}");
        serde_json::Value::Null
    });
    if found.tests.is_empty() && found.there.is_empty() && owed.is_empty() {
        println!(
            "no: none of the VM tests the change touches moved from {base}, so each would \
             give main's result; the net runs the rest after"
        );
        return Ok(ExitCode::SUCCESS);
    }
    println!("yes:");
    let told = by_subtests::said(&owners, (&found, areas.as_slice()), base, &list);
    print!("{told}");
    if !found.whole {
        return Ok(ExitCode::SUCCESS);
    }
    println!("the change touches");
    for (area, hits) in &found.touched {
        println!("  {area}: {}", hits.join(" "));
    }
    for area in &found.there {
        println!(
            "send one VM test through the changed {area}, end to end: run one VM test's \
             subtests with run-subtests --there, with the change's own {area} first on PATH"
        );
    }
    println!("{}", whole_said(&found, base));
    for test in &found.tests {
        println!("{}", rules::named(test, &list));
    }
    if let Some(said) = listed_by_subtests(&found.tests, &list) {
        println!("{said}");
    }
    if known.is_none() && !found.tests.is_empty() {
        println!("(the names are patterns: no list of the checks was found to match them against)");
    }
    Ok(ExitCode::SUCCESS)
}

/// The line that opens the VM tests `found` names to run whole before
/// the merge, or says that none does. They are said to have moved from
/// `base` only where `found` says that was read.
fn whole_said(found: &rules::Needs, base: &str) -> String {
    match (found.tests.is_empty(), found.moved) {
        (true, true) => format!("no VM test it runs moved from {base}, so none runs whole first"),
        (true, false) => {
            "no area it touches names a VM test to run whole, so none runs whole first".to_owned()
        }
        (false, true) => {
            format!("run these VM tests whole before merging, since they moved from {base}:")
        }
        (false, false) => format!(
            "run these VM tests whole before merging; which of them moved from {base} wasn't \
             read, so each one an area names runs:"
        ),
    }
}

/// What a run that passed already named as moved from `merge_base` for
/// `head`, and whose run it was (`gated::kept`); with it, what was read
/// of an earlier commit of its change, where the head has no run of its
/// own (`earlier/reads.rs`).
fn already_named(
    head: &str,
    base: &str,
    merge_base: &str,
    clean: bool,
) -> (Option<(String, gated::Asked)>, Option<Pass>) {
    let came_before = |commit: &str| {
        crate::gits::git()
            .args(["merge-base", "--is-ancestor", commit, merge_base])
            .status()
            .is_ok_and(|status| status.success())
    };
    let mut read = None;
    let own = ready::record(head);
    let kept = gated::kept(&own, clean, merge_base, &came_before, || {
        let main = git(&["rev-parse", base]).ok()?;
        read = reads::pass(head, &main);
        match &read {
            Some(Pass::Speaks(at) | Pass::Lends(at)) => Some(ready::record(at)),
            Some(Pass::Withholds(..)) | None => None,
        }
    });
    (kept, read)
}

/// The head that lent an answer the run it read: the one `read` says
/// lends the head its second step, where its run is the one kept, read
/// `how`. A lender whose record names nothing from this base lent the
/// answer nothing: it is then evaluated, and its line names no lender.
fn lent_by(how: Option<gated::Asked>, read: Option<&Pass>) -> Option<&str> {
    match (how, read) {
        (Some(gated::Asked::Earlier), Some(Pass::Lends(lender))) => Some(lender),
        _ => None,
    }
}

/// What moved from the base at the head, and how it was learned
/// (`gated::moved`), for an ask that `read` this of an earlier commit,
/// at `head`, asked `by_ready` or not. A head lent a second step and not
/// its `needs` is told first, through `say`, which file sent it past the
/// lend: here alone, where the ask goes on to evaluate or to be refused,
/// so that no ask that answers without either is told of an evaluation.
fn learned(
    kept: Option<(String, gated::Asked)>,
    (read, head, by_ready): (Option<&Pass>, &str, bool),
    say: impl FnOnce(&str),
    asking: impl FnOnce() -> Option<String>,
) -> Result<(Option<String>, gated::Asked), String> {
    if let Some(said) = read.and_then(|read| read.withheld(head, by_ready)) {
        say(&said);
    }
    gated::moved(kept, by_ready, asking)
}

/// Say [`asked_said`] where it speaks.
fn say_asked((asked, lent_by): (gated::Asked, Option<&str>), head: &str) {
    if let Some(said) = asked_said(asked, head, lent_by) {
        println!("{said}");
    }
}

/// Say where what moved was read from, when no evaluation said it: a
/// run that passed at `head`, or at an earlier commit of its change,
/// named where the head is `lent_by` it (`ready/writers/lent.rs`). An
/// answer that asked nothing names a lender too: its no rested on that
/// head's run, which is the one thing it says of what it read.
fn asked_said(asked: gated::Asked, head: &str, lent_by: Option<&str>) -> Option<String> {
    match (asked, lent_by) {
        (gated::Asked::Gate, _) => Some(format!(
            "(a run that passed at {} named what moved, so none was evaluated)",
            short(head)
        )),
        (gated::Asked::Earlier | gated::Asked::Nothing, Some(lender)) => Some(format!(
            "(a run that passed at {}, an earlier head of this change that lends it its \
             second step, named what moved; of the change's files origin's main has since \
             moved only mycelium's pages, notes that step is lent across and files main and \
             the change changed apart, so nothing was evaluated)",
            short(lender)
        )),
        (gated::Asked::Earlier, None) => Some(
            "(a run that passed at an earlier commit of the same change, whose files main \
             hasn't moved since, named what moved, so none was evaluated)"
                .to_owned(),
        ),
        (gated::Asked::Changed, _) | (gated::Asked::Nothing, None) => None,
    }
}

/// Each VM test an answer names to run before the merge, `whole` or
/// `owed` by the subtests that reach what the change touched, as one
/// that owns a file of it is and one an area names for a module's
/// source, once each, as its line keeps them for `ready` to hold a
/// pass against. One named both ways is owed whole.
fn named_to_run(whole: &[String], owed: &[String]) -> gated::Named {
    let mut whole = whole.to_vec();
    whole.sort();
    whole.dedup();
    let mut subtests: Vec<String> = owed
        .iter()
        .filter(|test| !whole.contains(test))
        .cloned()
        .collect();
    subtests.sort();
    subtests.dedup();
    gated::Named { whole, subtests }
}

/// The tests an answer `named`, where it is the head's own: asked of a
/// `clean` tree against origin's main. Round 1 of #8124: an answer of a
/// tree with edits, or against another `base`, is filed under the head
/// and the newest line is the one heard, so asking again that way could
/// have replaced the head's list with a shorter one. Such a line keeps
/// no names, and `ready` asks for needs again.
fn the_heads(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    clean: bool,
    base: &str,
    named: gated::Named,
) -> Option<gated::Named> {
    let at = |commit: &str| git(&["rev-parse", "--verify", &format!("{commit}^{{commit}}")]);
    let mains = matches!(
        (at(base), at("refs/remotes/origin/main")),
        (Ok(base), Ok(main)) if base == main
    );
    (clean && mains).then_some(named)
}

/// What `needs` says of an answer against `base` that `kept` no names
/// for the head. Round 2 of #8124: it said nothing, so a lane learned
/// that its answer held no test only from `ready`'s refusal, after
/// running them.
fn unkept(kept: bool, base: &str) -> Option<String> {
    (!kept).then(|| {
        format!(
            "this answer isn't kept as the head's, since the tree holds edits or {base} \
             isn't origin's main: ready holds a pass against none of it, and refuses the \
             head until merge-net needs is asked at a clean tree against origin's main"
        )
    })
}

/// What `needs` adds when a test it names whole is one main's
/// quarantine `list` names subtests of: how its pass is kept. Round 1
/// of #8135: the test's own line says a failure in those alone blocks
/// nothing, which holds only for a run that reads the list, so a lane
/// that built the check alone learned otherwise from `ready`.
fn listed_by_subtests(tests: &[String], list: &serde_json::Value) -> Option<String> {
    tests
        .iter()
        .any(|test| {
            !crate::quarantine::whole(list).contains(test)
                && !crate::quarantine::subtests_of(list, test).is_empty()
        })
        .then(|| {
            "(a quarantined test's failure in the subtests named blocks nothing where \
             changed-checks --build builds it with every VM test the change moved, which \
             keeps its pass at this commit when all of it passes, unless nix-offload \
             replayed the change; built alone it keeps none while they fail, and ready \
             holds the head)"
                .to_owned()
        })
}

/// Say [`unkept`] where it speaks.
fn say_unkept(kept: bool, base: &str) {
    if let Some(said) = unkept(kept, base) {
        eprintln!("merge-net: {said}");
    }
}

/// Whether `needs` may answer no without asking changed-checks which VM
/// tests moved: no VM test owns a file of the change, `found` touches no
/// area, and no lock was let through unread, since a lock's inputs can move
/// a machine's initrd, which only a passed gate's record (`named`) or an
/// evaluation says.
fn nothing_asked(
    owning: &[String],
    found: &rules::Needs,
    named: Option<&str>,
    lock_moved: bool,
) -> bool {
    owning.is_empty() && found.touched.is_empty() && (named.is_some() || !lock_moved)
}

/// The VM tests that own one of `files` in the checkout at `root`, saying
/// which the reading couldn't find, each named for any change.
fn owning(root: &str, files: &[String]) -> Vec<String> {
    let Some(owning) = owners::in_tree(Path::new(root), files) else {
        println!(
            "({} couldn't be read, so no VM test is named for the change's files)",
            owners::unread(Path::new(root)).join(" ")
        );
        return Vec::new();
    };
    if !owning.unread.is_empty() {
        println!(
            "({} couldn't be read from checks.nix, so each is named for any change)",
            owning.unread.join(" ")
        );
    }
    if let Some(line) = unplaced(&owning.unplaced, &owners::unread(Path::new(root))) {
        println!("{line}");
    }
    owning.tests
}

/// Why a VM test is named for any change: the modules it names that no
/// list of modules gave a folder, `unplaced`, the first few of them, and
/// the files that went `unread`, where a list was one. Where none did,
/// it says how the flake must name a list and how a list's line must
/// be written to be read, since a module is listed and still not
/// placed where either is written otherwise; an unread list is its own
/// reason, and the hint beside it sent a reader to lines that were
/// fine (council on pull 14057, F5 and F20). Without it a
/// list that stopped being read names nearly every VM test for a page
/// of prose, hours on shared builders, with no word of why.
fn unplaced(unplaced: &[String], unread: &[String]) -> Option<String> {
    let (first, rest) = unplaced.split_at(unplaced.len().min(3));
    let more = match rest.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let lacked = match unread {
        [] => String::new(),
        unread => format!("; {} couldn't be read", unread.join(" ")),
    };
    let read_where = if unread.is_empty() {
        "; a list is read where flake.nix names it as `homeModules = import \
         ./home-modules.nix` on one line, and a list's line where it is `name = \
         ./modules/…` or `name = moduleFrom ./modules/…` on one line, or the same \
         under roles/ or hardware/"
    } else {
        ""
    };
    (!first.is_empty()).then(|| {
        format!(
            "(no list of modules read from flake.nix places {}{more}{lacked}, so each VM \
             test naming one is named for any change{read_where})",
            first.join(" ")
        )
    })
}

/// What the changed-checks it was built with (the profile has none) says
/// moved between `base` and the working copy, or nothing when it couldn't compare.
fn moved_from(base: &str) -> Option<String> {
    let ran = Command::new(option_env!("MERGE_NET_CHANGED_CHECKS").unwrap_or("changed-checks"))
        .args(rules::changed_checks_asks(base, SYSTEM))
        .stderr(Stdio::inherit())
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&ran.stdout).into_owned();
    // It fails when a check no longer evaluates, and names it.
    (ran.status.success() || said.lines().any(|line| line.starts_with("broken"))).then_some(said)
}

/// The VM tests core has, from the list each new main writes
/// (`~/.local/state/check-names/core.json`), where there is one, since
/// evaluating the flake to name them waits on the machine's memory.
fn known_vm_tests() -> Option<Vec<String>> {
    let path = PathBuf::from(env::var_os("HOME")?).join(".local/state/check-names/core.json");
    let names: serde_json::Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    let tests: Vec<String> = names["checks"][SYSTEM]
        .as_array()?
        .iter()
        .filter_map(|name| name.as_str())
        .filter(|name| name.starts_with("vm-"))
        .map(str::to_owned)
        .collect();
    (!tests.is_empty()).then_some(tests)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_no_list_places_is_said_with_the_list_that_went_unread() {
        let words =
            |words: &str| -> Vec<String> { words.split_whitespace().map(str::to_owned).collect() };
        assert_eq!(unplaced(&[], &words("nixos-modules.nix")), None);
        assert_eq!(
            unplaced(&words("homeModules.a"), &[]).as_deref(),
            Some(
                "(no list of modules read from flake.nix places homeModules.a, so each VM \
                 test naming one is named for any change; a list is read where \
                 flake.nix names it as `homeModules = import ./home-modules.nix` on one \
                 line, and a list's line where it is `name = ./modules/…` or `name = \
                 moduleFrom ./modules/…` on one line, or the same under roles/ or \
                 hardware/)"
            )
        );
        assert_eq!(
            unplaced(
                &words("homeModules.a homeModules.b homeModules.c homeModules.d homeModules.e"),
                &words("home-modules.nix")
            )
            .as_deref(),
            Some(
                "(no list of modules read from flake.nix places homeModules.a homeModules.b \
                 homeModules.c and 2 more; home-modules.nix couldn't be read, so each VM \
                 test naming one is named for any change)"
            )
        );
    }

    #[test]
    fn a_test_listed_by_subtests_is_named_with_how_its_pass_is_kept() {
        let list = serde_json::json!([
            { "test": "vm-a", "reason": "r1", "owner_pr": 7, "subtests": ["test_p"] },
            { "test": "vm-b", "reason": "r2", "owner_pr": 8 },
        ]);
        let names = |tests: &[&str]| -> Vec<String> {
            tests.iter().map(|test| (*test).to_owned()).collect()
        };
        let said = listed_by_subtests(&names(&["vm-c", "vm-a"]), &list)
            .expect("a test main lists by subtests was named with no word on its pass");
        for part in [
            "changed-checks --build",
            "built alone it keeps none",
            "with every VM test the change moved",
            "unless nix-offload replayed the change",
        ] {
            assert!(said.contains(part), "the word lacks {part:?}: {said}");
        }
        assert_eq!(
            listed_by_subtests(&names(&["vm-b", "vm-c"]), &list),
            None,
            "a test listed whole, or not at all, was spoken of as one listed by subtests"
        );
    }

    #[test]
    fn a_needs_read_from_a_lent_step_says_which_head_lent_it_and_across_what() {
        let lender = "0123456789abcdef0123456789abcdef01234567";
        let said = |asked, lent_by| asked_said(asked, "fedcba9876543210", lent_by);
        let lent = "(a run that passed at 0123456789ab, an earlier head of this change that \
                    lends it its second step, named what moved; of the change's files \
                    origin's main has since moved only mycelium's pages, notes that step is \
                    lent across and files main and the change changed apart, so nothing \
                    was evaluated)";
        assert_eq!(
            [
                said(gated::Asked::Earlier, Some(lender)).as_deref(),
                said(gated::Asked::Earlier, None).as_deref(),
                said(gated::Asked::Gate, None).as_deref(),
                said(gated::Asked::Gate, Some(lender)).as_deref(),
                said(gated::Asked::Changed, None).as_deref(),
                said(gated::Asked::Changed, Some(lender)).as_deref(),
                said(gated::Asked::Nothing, Some(lender)).as_deref(),
                said(gated::Asked::Nothing, None).as_deref(),
            ],
            [
                Some(lent),
                Some(
                    "(a run that passed at an earlier commit of the same change, whose files \
                     main hasn't moved since, named what moved, so none was evaluated)"
                ),
                Some("(a run that passed at fedcba987654 named what moved, so none was evaluated)"),
                Some("(a run that passed at fedcba987654 named what moved, so none was evaluated)"),
                None,
                None,
                Some(lent),
                None,
            ],
            "a needs read from a lent step didn't name the head that lent it, a no that \
             rested on that head's run among them, or one read another way said it was lent"
        );
    }

    #[test]
    fn a_lender_is_named_only_where_its_run_was_the_one_read() {
        use gated::Asked::{Earlier, Gate};
        let at = || "0123456789abcdef".to_owned();
        let (lends, speaks) = (Pass::Lends(at()), Pass::Speaks(at()));
        let withholds = Pass::Withholds(at(), vec!["mycelium/src/lib.rs".to_owned()]);
        assert_eq!(
            [
                lent_by(Some(Earlier), Some(&lends)),
                lent_by(None, Some(&lends)),
                lent_by(Some(Gate), Some(&lends)),
                lent_by(Some(Earlier), Some(&speaks)),
                lent_by(None, Some(&withholds)),
                lent_by(Some(Earlier), None),
            ],
            [Some("0123456789abcdef"), None, None, None, None, None],
            "a head that lent the run read wasn't named; or one was whose record named \
             nothing from this base, so that the answer was evaluated, whose run the \
             head's own gate stood before, or that lent no run"
        );
    }

    #[test]
    fn a_head_lent_a_step_and_not_its_needs_is_told_which_file_as_it_evaluates_or_is_refused() {
        use gated::Asked::{Changed, Earlier};
        let head = "fedcba9876543210";
        let lender = || "0123456789abcdef".to_owned();
        let withholds = Pass::Withholds(lender(), vec!["mycelium/src/lib.rs".to_owned()]);
        let lends = Pass::Lends(lender());
        let told = std::cell::RefCell::new(Vec::new());
        let ask = |read: Option<&Pass>, kept: Option<gated::Asked>, by_ready: bool| {
            let kept = kept.map(|how| ("changed  vm-y\n".to_owned(), how));
            let say = |said: &str| told.borrow_mut().push(said.to_owned());
            let asking = || {
                told.borrow_mut().push("evaluated".to_owned());
                Some("changed  vm-z\n".to_owned())
            };
            let how = learned(kept, (read, head, by_ready), say, asking).map(|(_, how)| how);
            (how.ok(), told.take())
        };
        let sentence = |by_ready| withholds.withheld(head, by_ready).expect("a sentence");
        assert_eq!(
            [
                ask(Some(&withholds), None, false),
                ask(Some(&withholds), None, true),
                ask(Some(&lends), Some(Earlier), false),
                ask(None, None, false),
            ],
            [
                (Some(Changed), vec![sentence(false), "evaluated".to_owned()]),
                (None, vec![sentence(true)]),
                (Some(Earlier), Vec::new()),
                (Some(Changed), vec!["evaluated".to_owned()]),
            ],
            "a head lent a step and not its needs wasn't told which file sent it past the \
             lend before it evaluated, or as ready's ask was refused; or one lent the \
             needs, or lent nothing, was told so"
        );
    }

    #[test]
    fn the_tests_to_run_whole_are_said_to_have_moved_only_where_that_was_read() {
        let found = |tests: &[&str], moved: bool| rules::Needs {
            tests: tests.iter().map(|&test| test.to_owned()).collect(),
            moved,
            ..rules::Needs::default()
        };
        let said = |tests: &[&str], moved: bool| whole_said(&found(tests, moved), "origin/main");
        assert_eq!(
            [
                said(&["vm-a"], true),
                said(&["vm-a"], false),
                said(&[], true),
                said(&[], false),
            ],
            [
                "run these VM tests whole before merging, since they moved from origin/main:",
                "run these VM tests whole before merging; which of them moved from \
                 origin/main wasn't read, so each one an area names runs:",
                "no VM test it runs moved from origin/main, so none runs whole first",
                "no area it touches names a VM test to run whole, so none runs whole first",
            ],
            "the tests to run whole were said to have moved from main where that wasn't \
             read, or weren't where it was"
        );
    }

    #[test]
    fn a_needs_keeps_each_test_it_names_to_run_once() {
        let named = |tests: &[&str]| -> Vec<String> {
            tests.iter().map(|test| (*test).to_owned()).collect()
        };
        assert_eq!(
            named_to_run(
                &named(&["vm-b", "vm-a", "vm-b"]),
                &named(&["vm-d", "vm-c", "vm-a", "vm-c"])
            ),
            gated::Named {
                whole: named(&["vm-a", "vm-b"]),
                subtests: named(&["vm-c", "vm-d"]),
            },
            "a test wasn't kept once, or one named whole was owed only by its subtests"
        );
        assert_eq!(
            named_to_run(&[], &[]),
            gated::Named::default(),
            "an answer naming no test kept one"
        );
    }

    #[test]
    fn only_an_answer_of_a_clean_tree_against_origins_main_keeps_its_names() {
        let repo = std::env::temp_dir().join(format!("merge-net-heads-{}", std::process::id()));
        std::fs::create_dir_all(&repo).unwrap();
        let in_repo = |arguments: &[&str]| crate::tests::git_in(&repo, arguments);
        in_repo(&["init", "-q", "-b", "main"]);
        std::fs::write(repo.join("w"), "a\n").unwrap();
        in_repo(&["add", "w"]);
        in_repo(&["commit", "-qm", "w"]);
        let first = in_repo(&["rev-parse", "HEAD"]);
        let second = crate::tests::commit(&repo, "b\n");
        in_repo(&["update-ref", "refs/remotes/origin/main", &second]);
        let git = |arguments: &[&str]| crate::git_at(&repo, arguments);
        let named = gated::Named {
            whole: vec!["vm-a".to_owned()],
            subtests: Vec::new(),
        };
        let kept = |clean: bool, base: &str| the_heads(&git, clean, base, named.clone());
        for base in ["refs/remotes/origin/main", "origin/main", second.as_str()] {
            assert_eq!(
                kept(true, base),
                Some(named.clone()),
                "an answer against origin's main, named {base}, kept no names"
            );
        }
        assert_eq!(
            kept(false, "origin/main"),
            None,
            "an answer of a tree with edits kept names for the head"
        );
        assert_eq!(
            unkept(true, "origin/main"),
            None,
            "an answer kept as the head's was said not to be"
        );
        let said = unkept(false, "some-base").expect("an answer not kept was said in silence");
        assert!(
            said.contains("some-base") && said.contains("asked at a clean tree"),
            "the words don't name the base and what ends it: {said}"
        );
        for base in [first.as_str(), "no-such-ref"] {
            assert_eq!(
                kept(true, base),
                None,
                "an answer against {base}, not origin's main, kept names for the head"
            );
        }
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
