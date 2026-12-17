//! What `ready` answers, case by case: what a run built, what an earlier
//! pass of the same change speaks for, and which shared files stand apart.

use super::*;

const MAIN: &str = "aaaa";

fn on_main(commit: &str) -> bool {
    commit == MAIN
}

fn nothing(_: &str) -> String {
    String::new()
}

/// What a branch changing `files` shares with main moving `moved`,
/// with nothing renamed on either side.
fn sharing(files: &[String], moved: Option<Vec<String>>) -> Option<Vec<String>> {
    moved.map(|moved| {
        let branch = Side {
            changed: files,
            gone: &[],
            text: &nothing,
        };
        let main = Side {
            changed: &moved,
            gone: &[],
            text: &nothing,
        };
        shared(&branch, &main)
    })
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_head_behind_main_speaks_for_itself_first() {
    // On 15 November #4791 rebased four times in 20 minutes as main
    // moved eight times, none of them in its files, and each rebase
    // ran nothing again: its own run spoke for it as well as before.
    assert_eq!(
        speakers("head", true, &owned(&["earlier"])),
        owned(&["head", "earlier"]),
        "a head behind main wasn't judged by its own run first"
    );
    assert_eq!(
        speakers("head", true, &owned(&["earlier", "head"])),
        owned(&["head", "earlier"]),
        "a head behind main that was a candidate spoke twice"
    );
    assert_eq!(
        speakers("head", false, &owned(&["head", "earlier"])),
        owned(&["earlier"]),
        "a head on main spoke for itself, which its own record already judged"
    );
}

#[test]
fn a_file_naming_a_path_the_other_side_renamed_is_shared() {
    // #2597's case: the branch renamed a script, and main since moved a
    // list naming its old path, which the branch never touched.
    let list = "tests/rules/every-script-waiting/tests+pi-rings-low-and-says-it.sh.nix";
    let at_main = |file: &str| {
        if file == list {
            "{ \"tests/pi-rings-low-and-says-it.sh\" = 21; }".to_owned()
        } else {
            String::new()
        }
    };
    let renamed = owned(&["tests/pi-rings-low-and-says-it.sh"]);
    let branch_files = owned(&["tests/pi-rings-low.sh", "modules/pi/home.nix"]);
    let main_files = owned(&[list, "docs/glossary.md"]);
    let branch = Side {
        changed: &branch_files,
        gone: &renamed,
        text: &nothing,
    };
    let main = Side {
        changed: &main_files,
        gone: &[],
        text: &at_main,
    };
    assert_eq!(shared(&branch, &main), owned(&[list]));
    // The other way round: main renamed a module's file, and the
    // branch's file names it from its own folder, as a Nix path does.
    let at_head = |file: &str| {
        if file == "modules/pi/home.nix" {
            "{ imports = [ ./rings.nix ]; }".to_owned()
        } else {
            String::new()
        }
    };
    let gone = owned(&["modules/pi/rings.nix"]);
    let branch = Side {
        changed: &branch_files,
        gone: &[],
        text: &at_head,
    };
    let main = Side {
        changed: &main_files,
        gone: &gone,
        text: &nothing,
    };
    assert_eq!(shared(&branch, &main), owned(&["modules/pi/home.nix"]));
    // Naming another file of that folder isn't naming the gone one.
    let at_head = |_: &str| "{ imports = [ ./ringside.nix ]; }".to_owned();
    let branch = Side {
        changed: &branch_files,
        gone: &[],
        text: &at_head,
    };
    assert_eq!(shared(&branch, &main), Vec::<String>::new());
}

#[test]
fn a_run_that_built_what_it_named_is_ready() {
    let record = "{\"check\":\"checks.x86_64-linux.b\",\"dir\":null}\n\
                  {\"dir\":null,\"printed\":\"changed  b\\n\",\
                  \"run\":[\"--system\",\"x86_64-linux\"]}\n";
    assert!(
        built_there(record, &on_main),
        "a run that built what it named wasn't taken as ready"
    );
}

#[test]
fn a_gate_run_on_another_machine_counts_once_brought() {
    let root = std::env::temp_dir().join(format!("merge-net-gate-brought-{}", std::process::id()));
    let own = root.join("own");
    let run = "{\"dir\":null,\"printed\":\"changed  b\\n\",\
               \"run\":[\"--system\",\"x86_64-linux\"]}\n";
    assert!(
        !built_there(&record_in(Some(&own), &root, "abc"), &on_main),
        "a commit no machine's run was kept for read as built"
    );
    let brought = passes::brought(&root, "abc");
    fs::create_dir_all(brought.parent().expect("the file has a folder"))
        .expect("the folder wasn't made");
    fs::write(&brought, run).expect("the brought record wasn't written");
    assert!(
        built_there(&record_in(Some(&own), &root, "abc"), &on_main),
        "a gate another machine ran, its record brought here, wasn't counted"
    );
    assert!(
        built_there(&record_in(None, &root, "abc"), &on_main),
        "a brought gate wasn't counted where this machine keeps no record"
    );
    assert!(
        !built_there(&record_in(Some(&own), &root, "abd"), &on_main),
        "another commit read the gate brought for this one"
    );
    // This machine's own lines stay, each on a line of its own, also
    // when its file doesn't end one.
    fs::write(&own, "{\"check\":\"checks.x86_64-linux.b\",\"dir\":null}")
        .expect("this machine's record wasn't written");
    let both = record_in(Some(&own), &root, "abc");
    assert_eq!(
        both.lines().count(),
        2,
        "this machine's line and the brought one ran together: {both}"
    );
    assert!(
        built_there(&both, &on_main),
        "a brought gate wasn't counted beside this machine's own lines"
    );
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn a_run_for_another_system_isnt_this_gate() {
    // Round 1 of #8139: a Mac's comparison keeps a run line too, and a
    // record brought from one read as the gate with no Linux check built.
    let mac = "{\"dir\":null,\"printed\":\"changed  b\\n\",\
               \"run\":[\"--system\",\"aarch64-darwin\"]}\n";
    assert!(
        !built_there(mac, &on_main),
        "a run that built another system's checks read as this machine's gate"
    );
    let unnamed = "{\"dir\":null,\"printed\":\"changed  b\\n\",\"run\":[]}\n";
    assert!(
        built_there(unnamed, &on_main),
        "a run naming no system, as older records keep one, no longer reads as the gate"
    );
}

#[test]
fn a_commit_only_another_machine_gated_is_listed_among_the_recent() {
    let root = std::env::temp_dir().join(format!("merge-net-recent-{}", std::process::id()));
    // A folder left by an earlier run is cleared; none is the usual case.
    let _ = fs::remove_dir_all(&root);
    let own = root.join("own");
    let brought = root.join("passed-elsewhere");
    for folder in [&own, &brought] {
        fs::create_dir_all(folder).expect("the folder wasn't made");
    }
    let here = "a".repeat(40);
    let there = "b".repeat(40);
    fs::write(own.join(&here), "").expect("this machine's record wasn't written");
    fs::write(brought.join(&there), "").expect("the brought record wasn't written");
    fs::write(brought.join(&here), "").expect("the brought record wasn't written");
    fs::write(brought.join("notes"), "").expect("the other file wasn't written");
    // Forty letters long, as a commit's name is, and no commit's.
    fs::write(brought.join("g".repeat(40)), "").expect("the odd file wasn't written");
    let mut listed = recent_in(&[own.as_path(), brought.as_path()]);
    listed.sort();
    assert_eq!(
        listed,
        vec![here, there],
        "a commit whose only record was brought wasn't listed, one kept in both was listed \
         twice, or a file that names no commit was"
    );
    assert_eq!(
        recent_in(&[root.join("none").as_path()]),
        Vec::<String>::new(),
        "a folder that isn't there listed a commit"
    );
    fs::remove_dir_all(&root).expect("the folder wasn't cleared");
}

#[test]
fn a_run_that_only_named_or_kept_a_base_is_not() {
    let named = "{\"dir\":null,\"printed\":\"\",\
                 \"run\":[\"--name-only\",\"--system\",\"x86_64-linux\"]}\n\
                 {\"dir\":null,\"printed\":\"\",\
                 \"run\":[\"--keep-base\",\"--system\",\"x86_64-linux\"]}\n\
                 {\"check\":\"checks.x86_64-linux.b\",\"dir\":null}\n";
    assert!(
        !built_there(named, &on_main),
        "a run that only named or kept a base was taken as built"
    );
    assert!(!built_there("", &on_main), "nothing passed there");
}

#[test]
fn a_run_against_a_base_main_lacks_is_not() {
    let run = |base: &str| {
        format!(
            "{{\"dir\":null,\"printed\":\"\",\"run\":[\"--base\",\"{base}\",\
             \"--system\",\"x86_64-linux\"]}}\n"
        )
    };
    assert!(
        built_there(&run(MAIN), &on_main),
        "a run against a base main holds wasn't taken as built"
    );
    assert!(
        !built_there(&run("bbbb"), &on_main),
        "a base on the branch skips what came before it"
    );
}

#[test]
fn the_same_change_checked_before_a_clean_rebase_is_ready() {
    let passed = "{\"dir\":null,\"printed\":\"\",\"run\":[\"--system\",\"x86_64-linux\"]}\n";
    let record = |commit: &str| {
        if commit == "old" || commit == "older" {
            passed.to_owned()
        } else {
            String::new()
        }
    };
    let files = vec!["a.rs".to_owned(), "b.md".to_owned()];
    let candidates = vec!["other".to_owned(), "old".to_owned(), "older".to_owned()];
    // Main moved other files since: the rebase changed nothing checked.
    let moved = |commit: &str| (commit == "old").then(|| vec!["c.nix".to_owned()]);
    assert_eq!(
        checked_before(&candidates, &record, &on_main, &|at: &str| sharing(
            &files,
            moved(at)
        )),
        Before::Clean("old".to_owned())
    );
    // Main moved one of its files: changed-checks runs again at the
    // head, whatever single checks passed there.
    let moved =
        |commit: &str| (commit == "old").then(|| vec!["b.md".to_owned(), "c.nix".to_owned()]);
    assert_eq!(
        checked_before(&candidates, &record, &on_main, &|at: &str| sharing(
            &files,
            moved(at)
        )),
        Before::Shares("old".to_owned(), vec!["b.md".to_owned()])
    );
    // Only single checks passed at a later commit of the same change:
    // they don't say what read the shared file.
    let rerun = "{\"check\":\"checks.x86_64-linux.formatting\",\"dir\":null}\n";
    let record_rechecked = |commit: &str| match commit {
        "old" => passed.to_owned(),
        "rebased" => rerun.to_owned(),
        _ => String::new(),
    };
    let candidates = vec!["rebased".to_owned(), "old".to_owned()];
    let moved = |commit: &str| match commit {
        "old" => Some(vec!["b.md".to_owned(), "c.nix".to_owned()]),
        "rebased" => Some(vec!["c.nix".to_owned()]),
        _ => None,
    };
    assert_eq!(
        checked_before(&candidates, &record_rechecked, &on_main, &|at: &str| {
            sharing(&files, moved(at))
        }),
        Before::Shares("old".to_owned(), vec!["b.md".to_owned()])
    );
    // changed-checks passed at that later commit, and main moved none of
    // the change's files since its base.
    let record_rerun = |commit: &str| match commit {
        "old" | "rebased" => passed.to_owned(),
        _ => String::new(),
    };
    assert_eq!(
        checked_before(&candidates, &record_rerun, &on_main, &|at: &str| sharing(
            &files,
            moved(at)
        )),
        Before::Clean("rebased".to_owned())
    );
    let candidates = vec!["other".to_owned(), "old".to_owned(), "older".to_owned()];
    // An earlier commit of another change, or the same change that
    // never passed, says nothing.
    let moved = |commit: &str| (commit == "other").then(Vec::new);
    assert_eq!(
        checked_before(&candidates, &record, &on_main, &|at: &str| sharing(
            &files,
            moved(at)
        )),
        Before::Unchecked
    );
}

#[test]
fn another_change_is_told_apart_by_its_id_before_mains_moves_are_read() {
    let read = std::cell::Cell::new(0);
    let base_of = |candidate: &str| Some(format!("{candidate}-base"));
    let id_of = |_: &str, candidate: &str| {
        Some(if candidate == "same" { "id" } else { "other" }.to_owned())
    };
    let mains_moves = |base: String| {
        read.set(read.get() + 1);
        Some(base)
    };
    assert_eq!(
        when_same("another", "id", base_of, id_of, mains_moves),
        None,
        "a change with another id counted as the same"
    );
    assert_eq!(read.get(), 0, "it read what main moved for another change");
    assert_eq!(
        when_same("same", "id", base_of, id_of, mains_moves),
        Some("same-base".to_owned()),
        "the same change wasn't read from its own base"
    );
}

#[test]
fn the_same_change_passed_at_two_commits_still_shares_what_main_moved() {
    let passed = "{\"dir\":null,\"printed\":\"\",\"run\":[\"--system\",\"x86_64-linux\"]}\n";
    let files = vec!["a.rs".to_owned(), "b.md".to_owned()];
    let candidates = vec!["rebased".to_owned(), "old".to_owned(), "other".to_owned()];
    let moved = |commit: &str| match commit {
        "rebased" => Some(vec!["b.md".to_owned()]),
        "old" => Some(vec!["a.rs".to_owned(), "b.md".to_owned()]),
        _ => None,
    };
    let both = |commit: &str| match commit {
        "rebased" | "old" | "other" => passed.to_owned(),
        _ => String::new(),
    };
    assert_eq!(
        checked_before(&candidates, &both, &on_main, &|at: &str| sharing(
            &files,
            moved(at)
        )),
        Before::Shares("rebased".to_owned(), vec!["b.md".to_owned()]),
        "passed at two commits of the same change, it merged as it stood over main's move"
    );
    // Passed once, and another change passed: one run still asks.
    let once = |commit: &str| match commit {
        "rebased" | "other" => passed.to_owned(),
        _ => String::new(),
    };
    assert_eq!(
        checked_before(&candidates, &once, &on_main, &|at: &str| sharing(
            &files,
            moved(at)
        )),
        Before::Shares("rebased".to_owned(), vec!["b.md".to_owned()])
    );
}

#[test]
fn mains_commit_pushing_a_shared_file_past_a_checks_limit_is_refused() {
    // #6727's case, 26 November: the change passed at two commits, then
    // main moved a file it shared, and the two merged past what the
    // formatting check allows, so it went red on main at 11:07. The
    // stand-in check fails a file past 500 lines, and main takes the
    // merged file unchecked only when ready says the earlier pass
    // speaks for the head; otherwise a run at the head reads it first
    // and refuses it.
    const LIMIT: usize = 500;
    let file = "modules/quickshell/launcher/Presented.js";
    let holds = |lines: usize| lines <= LIMIT;
    let (base, own, mains) = (488, 495, 496);
    let merged = own + mains - base;
    assert!(
        holds(own) && holds(mains) && !holds(merged),
        "the stand-in's check didn't pass on each side alone and fail merged"
    );
    let passed = "{\"dir\":null,\"printed\":\"\",\"run\":[\"--system\",\"x86_64-linux\"]}\n";
    let files = owned(&[file, "modules/quickshell/Launcher.qml"]);
    let candidates = owned(&["rebased", "old"]);
    let record = |_: &str| passed.to_owned();
    let moved = |_: &str| Some(owned(&[file, "docs/glossary.md"]));
    let before = checked_before(&candidates, &record, &on_main, &|at: &str| {
        sharing(&files, moved(at))
    });
    assert_eq!(
        before.speaker(),
        None,
        "ready let a head merge as it stands over main's move past a check's limit: \
         {merged} lines on main"
    );
    assert_eq!(
        before,
        Before::Shares("rebased".to_owned(), owned(&[file])),
        "the file main pushed past the limit wasn't named for a run at the head"
    );
}

#[test]
fn passes_sharing_mains_moves_are_read_no_further_than_two() {
    // Each read of a sharing pass diffs what main moved since its base,
    // so a change that passed four times in a day reads two of its
    // sharing passes. Another change's pass, and a commit with no
    // pass, count for nothing.
    let passed = "{\"dir\":null,\"printed\":\"\",\"run\":[\"--system\",\"x86_64-linux\"]}\n";
    let files = owned(&["a.rs"]);
    let candidates = owned(&["third", "another", "unpassed", "second", "first", "clean"]);
    let record = |at: &str| {
        if at == "unpassed" {
            String::new()
        } else {
            passed.to_owned()
        }
    };
    let read = std::cell::RefCell::new(Vec::new());
    let before = checked_before(&candidates, &record, &on_main, &|at| {
        read.borrow_mut().push(at.to_owned());
        match at {
            "another" => None,
            "clean" => sharing(&files, Some(Vec::new())),
            _ => sharing(&files, Some(files.clone())),
        }
    });
    assert_eq!(before, Before::Shares("third".to_owned(), files.clone()));
    assert_eq!(
        *read.borrow(),
        owned(&["third", "another", "second"]),
        "another change's pass counted toward the two, or a third sharing pass was read"
    );
}

#[test]
fn only_a_clean_pass_speaks_for_the_head() {
    // A head merges on an earlier pass only so.
    assert_eq!(
        Before::Clean("old".to_owned()).speaker(),
        Some("old"),
        "a pass main moved none of its files under didn't speak for the head"
    );
    assert_eq!(
        Before::Shares("old".to_owned(), owned(&["b.md"])).speaker(),
        None,
        "a pass main moved a shared file under spoke for the head"
    );
    assert_eq!(
        Before::Unchecked.speaker(),
        None,
        "no pass at all spoke for the head"
    );
}

#[test]
fn a_file_naming_what_main_took_away_is_named_whatever_ran() {
    let files = vec!["tests/list.nix".to_owned()];
    let moved = vec!["tests/old.sh".to_owned()];
    let names_old = |_: &str| "[ ./old.sh ]".to_owned();
    let branch = Side {
        changed: &files,
        gone: &[],
        text: &names_old,
    };
    let main = Side {
        changed: &moved,
        gone: &moved,
        text: &nothing,
    };
    assert_eq!(names_gone(&branch, &main), files);
    let branch = Side {
        changed: &files,
        gone: &[],
        text: &nothing,
    };
    assert_eq!(names_gone(&branch, &main), Vec::<String>::new());
}

#[test]
fn a_folders_checks_changed_at_different_checks_stand_apart() {
    // #2807's case: the branch added a check while main changed another.
    let entry = |name: &str, does: &str| format!("\n  {name} = {does};\n");
    let file = "modules/shell/checks.nix";
    let around = |entries: &str| format!("{{ pkgs }}:\nlet\n  x = 1;\nin\n{{{entries}}}\n");
    let base = around(&entry("a", "x"));
    let ours = around(&(entry("a", "x") + &entry("b", "x")));
    let theirs = around(&entry("a", "x + 1"));
    let head = around(&(entry("a", "x + 1") + &entry("b", "x")));
    let files = owned(&[file]);
    let (at_head, at_main) = (|_: &str| head.clone(), |_: &str| theirs.clone());
    let branch = Side {
        changed: &files,
        gone: &[],
        text: &at_head,
    };
    let main = Side {
        changed: &files,
        gone: &[],
        text: &at_main,
    };
    let (at_base, checked) = (|_: &str| base.clone(), |_: &str| ours.clone());
    assert!(
        stands_apart(file, &branch, &main, &at_base, &checked),
        "two checks changed apart in a folder's checks.nix were counted as one file"
    );
    assert!(
        !stands_apart(
            "modules/shell/tests.nix",
            &branch,
            &main,
            &at_base,
            &checked
        ),
        "another Nix file was read as checks"
    );
}

#[test]
fn lists_of_modules_given_a_line_each_stand_apart() {
    // 12 November's case: two changes each listed a module of its own.
    let base = "[\n  ./a\n  ./c\n]\n";
    let (ours, theirs) = ("[\n  ./a\n  ./b\n  ./c\n]\n", "[\n  ./0\n  ./a\n  ./c\n]\n");
    let head = "[\n  ./0\n  ./a\n  ./b\n  ./c\n]\n";
    let (at_head, at_main) = (|_: &str| head.to_owned(), |_: &str| theirs.to_owned());
    let (at_base, checked) = (|_: &str| base.to_owned(), |_: &str| ours.to_owned());
    // Each list of modules and the `lib` outputs by its own name, so one
    // dropped from `LISTS` fails here rather than being read as any file is.
    let modules = [
        "darwin-modules.nix",
        "home-modules.nix",
        "lib-outputs.nix",
        "nixos-modules.nix",
    ];
    for (file, list) in LISTS
        .iter()
        .chain(&modules)
        .map(|file| (*file, true))
        .chain([("a.nix", false)])
    {
        let files = owned(&[file]);
        let (branch, main) = (
            Side {
                changed: &files,
                gone: &[],
                text: &at_head,
            },
            Side {
                changed: &files,
                gone: &[],
                text: &at_main,
            },
        );
        assert_eq!(
            stands_apart(file, &branch, &main, &at_base, &checked),
            list,
            "{file}, given a line by each side, was judged wrongly"
        );
    }
}

#[test]
fn what_another_wrote_is_said_with_no_mark_a_terminal_obeys_or_a_reader_cant_see() {
    for (wrote, said) in [
        ("a\nready: yes.nix", "a ready: yes.nix"),
        ("a\r\u{1b}[2Kb", "a  [2Kb"),
        ("a\u{2028}b\u{2029}c", "a b c"),
        ("txt.\u{202E}xin", "txt. xin"),
        ("a\u{2066}b\u{2069}", "a b "),
        ("a\u{200B}b\u{200F}c\u{FEFF}", "a b c "),
        ("a\u{61C}b\u{206A}c\u{E0001}d", "a b c d"),
        ("a\tb\u{9b}c\u{7f}", "a b c "),
    ] {
        assert_eq!(plainly(wrote), said, "{wrote:?} isn't said plainly");
    }
    // A joiner that shapes a script, an accent, another script and the
    // tags that spell a flag are letters people write paths with.
    for kept in [
        "modules/caf\u{e9}/\u{65e5}.nix",
        "docs/\u{645}\u{6cc}\u{200C}\u{62e}\u{648}\u{627}\u{647}\u{645}.md",
        "\u{1f469}\u{200D}\u{1f4bb}",
        "\u{1f3f4}\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}",
        "a b, c: d (e)",
    ] {
        assert_eq!(plainly(kept), kept, "{kept:?} lost a letter of its own");
    }
}

#[test]
fn a_run_in_another_folder_of_the_repository_is_not() {
    let record = "{\"dir\":\"sub\",\"printed\":\"\",\"run\":[\"--system\",\"x86_64-linux\"]}\n";
    assert!(
        !built_there(record, &on_main),
        "a run in another folder spoke for the repository's root"
    );
}

#[test]
fn a_file_a_commit_lacks_holds_nothing_and_one_git_cant_show_is_said() {
    let repo = crate::tests::scratch("text-at");
    fs::write(repo.join("kept"), "kept's words\n").unwrap();
    // A file named as the mark that ends a command's options.
    fs::write(repo.join("--"), "a mark's\n").unwrap();
    fs::write(repo.join("dec\u{fffd}y"), "a decoy's\n").unwrap();
    fs::create_dir(repo.join("below")).unwrap();
    fs::write(repo.join("below/held"), "held's words\n").unwrap();
    crate::tests::git_in(&repo, &["add", "."]);
    let at = crate::tests::commit(&repo, "one\n");
    let held = text_at(&repo, &at, "kept");
    let lacked = text_at(&repo, &at, "never");
    // A name read from bytes that are no text has this mark where each
    // was, and so is a name the commit lacks whatever it holds.
    let no_text = text_at(&repo, &at, "caf\u{fffd}");
    // One truly named with the mark isn't read in such a file's place.
    let decoy = text_at(&repo, &at, "dec\u{fffd}y");
    // The file's object goes, as from a clone that lacks it.
    let id = crate::tests::git_in(&repo, &["rev-parse", &format!("{at}:kept")]);
    fs::remove_file(repo.join(".git/objects").join(&id[..2]).join(&id[2..])).unwrap();
    let unshown = text_at(&repo, &at, "kept");
    let nowhere = text_at(&repo, "no-such-commit", "kept");
    // A folder's object goes: what is under it is no path the commit
    // lacks, whether or not the folder names it.
    let id = crate::tests::git_in(&repo, &["rev-parse", &format!("{at}:below")]);
    fs::remove_file(repo.join(".git/objects").join(&id[..2]).join(&id[2..])).unwrap();
    let under = ["below/held", "below/never"].map(|file| text_at(&repo, &at, file));
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (held, lacked),
        (Ok("kept's words".to_owned()), Ok(String::new())),
        "a file wasn't read as the commit holds it, or a path the commit lacks wasn't \
         read as holding nothing, in a tree that holds a file named `--`"
    );
    assert!(
        unshown.as_ref().is_err_and(|why| why.contains("kept")),
        "a file the commit has, which git couldn't show, was read as {unshown:?}"
    );
    for marked in [no_text, decoy] {
        assert!(
            marked.as_ref().is_err_and(|why| why.contains("no text")),
            "a file named in bytes that are no text, or one truly named as such a name \
             is read, was read as {marked:?}"
        );
    }
    assert!(
        nowhere.is_err(),
        "a file asked for at a commit git doesn't know was read as {nowhere:?}"
    );
    assert!(
        under.iter().all(Result::is_err),
        "a path under a folder git couldn't read was taken as one the commit lacks, or \
         as read: {under:?}"
    );
}

// Git quotes a path with a quote or a tab in it unless asked not to,
// and what it says was cut at both ends before it was read: a path
// taken away is named as the tree had it, and so is one led by a
// space, which sorts ahead of every other.
#[test]
fn a_path_taken_away_or_led_by_a_space_is_named_as_the_tree_has_it() {
    let repo = crate::tests::scratch("named-as-had");
    // The one renamed sorts ahead of the one deleted by either of its
    // names, so its new name is followed by another path's.
    let (quoted, moved, led) = ("z \"quoted\"\tpath", "one \"moved\"", " led by a space");
    fs::write(repo.join(quoted), "quoted's words\n").unwrap();
    fs::write(
        repo.join(moved),
        "moved's words, enough to be found by again\n",
    )
    .unwrap();
    crate::tests::git_in(&repo, &["add", "."]);
    let before = crate::tests::commit(&repo, "one\n");
    crate::tests::git_in(&repo, &["rm", "-q", quoted]);
    crate::tests::git_in(&repo, &["mv", moved, "moved to"]);
    fs::write(repo.join(led), "led's words\n").unwrap();
    crate::tests::git_in(&repo, &["add", "."]);
    let after = crate::tests::commit(&repo, "two\n");
    let gone = gone_in(&repo, &before, &after);
    let touched = crate::touched_in(&repo, &before, &after);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        gone,
        Ok(vec![moved.to_owned(), quoted.to_owned()]),
        "a path deleted and one renamed weren't each named once, as the tree had them"
    );
    assert!(
        touched
            .as_ref()
            .is_ok_and(|files| files.iter().any(|file| file == led)),
        "a path led by a space wasn't named as the tree has it: {touched:?}"
    );
}

// A clone cut without files truly lacks a file's object, and git asks
// its remote for it: where the remote gives none, the file is unshown.
#[test]
fn a_file_a_partial_clone_cant_fetch_is_said_and_is_no_empty_file() {
    let (from, clone) = partial::tests::cut("text-at-cut", "--filter=blob:none");
    let older = crate::tests::git_in(&clone, &["rev-parse", "HEAD~1"]);
    crate::tests::git_in(&clone, &["config", "remote.origin.uploadpack", "false #"]);
    let unshown = text_at(&clone, &older, "w");
    let lacked = text_at(&clone, &older, "never");
    for repo in [&from, &clone] {
        fs::remove_dir_all(repo).unwrap();
    }
    assert!(
        unshown.as_ref().is_err_and(|why| why.contains(":w")),
        "a file whose object the clone lacks and couldn't fetch was read as {unshown:?}"
    );
    assert_eq!(
        lacked,
        Ok(String::new()),
        "a path the commit lacks wasn't read as holding nothing in a clone cut without files"
    );
}

mod named;
