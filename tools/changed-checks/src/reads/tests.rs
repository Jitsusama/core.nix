use super::*;
use crate::scratch::Scratch;

/// The flake's source as Nix copied it on the lent builder, where
/// `traced.txt` was traced: one stand-in check for each way a check reads
/// a file, each evaluated alone from `path:` and this path.
const SOURCE: &str = "/nix/store/0rnx5qbx219cyjiiaiml7jl7jkpr3sgs-source";

/// What evaluating the stand-in check `check` read, by its trace.
fn read_by(check: &str) -> Reads {
    let traced = include_str!("traced.txt");
    let section = traced
        .split("== ")
        .find_map(|section| section.strip_prefix(&format!("{check}\n")))
        .unwrap_or_else(|| panic!("traced.txt traces no {check}"));
    Reads::traced(section, SOURCE, None)
        .unwrap_or_else(|line| panic!("{check}'s trace wasn't read at {line}"))
}

/// Which of `files`, touched so, reach what `check` read, when no folder
/// came or went with them.
fn reaching(check: &str, files: &[(&str, Touched)]) -> Vec<String> {
    let reads = read_by(check);
    files
        .iter()
        .filter(|(file, how)| reads.reached_by(file, *how, &STAYED))
        .map(|(file, _)| (*file).to_owned())
        .collect()
}

use Touched::{Added, Changed, Input, Removed};

/// No folder came or went.
const STAYED: fn(&str) -> bool = |_| false;

#[test]
fn a_file_read_any_way_is_reached_by_its_change_and_one_elsewhere_isnt() {
    for (check, file) in [
        ("vm-imports", "imported/a.nix"),
        ("vm-reads", "read/b.txt"),
        ("vm-fileset", "set/e.txt"),
        ("vm-src", "whole/f.txt"),
        ("vm-cleaned", "cleaned/g.txt"),
        ("vm-interpolated", "other/h.txt"),
    ] {
        assert_eq!(
            reaching(check, &[(file, Changed), ("elsewhere/x.nix", Changed)]),
            [file],
            "{check} read {file}, by its trace, and nothing else"
        );
    }
}

#[test]
fn a_folder_listed_is_reached_only_by_an_entry_coming_or_going() {
    // readDir gives a folder's names and kinds alone, so a file changed in
    // place moves nothing a listing gave. A copy of a folder reads each
    // file in it as well, which reaches it apart.
    let files = [
        ("listed/c3", Added),
        ("listed/c1", Changed),
        ("listed/c2", Removed),
        ("listed-not/c", Added),
    ];
    assert_eq!(
        reaching("vm-lists", &files),
        ["listed/c3", "listed/c2"],
        "readDir's folder"
    );
    let reads = read_by("vm-lists");
    assert!(
        reads.reached_by("listed/new/c", Added, &|folder| folder == "listed/new"),
        "a folder that came in a listed one is an entry of it"
    );
    assert!(
        !reads.reached_by("listed/old/c", Added, &STAYED),
        "a file added in a folder that was already an entry"
    );
    assert_eq!(
        reaching("vm-src", &[("whole/g.txt", Added)]),
        ["whole/g.txt"],
        "a folder as a source takes in a file added to it"
    );
    assert_eq!(
        reaching("vm-fileset", &[("set/new.txt", Added)]),
        ["set/new.txt"],
        "a fileset of a folder takes in a file added to it"
    );
}

#[test]
fn a_path_looked_up_and_not_found_is_reached_by_adding_it_or_under_it() {
    let files = [
        ("looked/missing", Added),
        ("looked/missing/inside", Added),
        ("looked/present", Changed),
    ];
    assert_eq!(
        reaching("vm-looks", &files),
        ["looked/missing", "looked/missing/inside"],
        "pathExists of a path that wasn't there"
    );
}

#[test]
fn a_folder_only_passed_through_is_reached_only_by_its_going() {
    // Importing imported/a.nix looks the folder up on the way, which a file
    // added, changed or removed beside it can't move while the folder
    // stays: on 13 November #4085 turned one file under modules/ into a
    // folder, and every check, having looked modules/ up, was evaluated
    // in each gate until a record came past it.
    let files = [
        ("imported/new.nix", Added),
        ("imported/b.nix", Changed),
        ("imported/old.nix", Removed),
    ];
    assert_eq!(
        reaching("vm-imports", &files),
        Vec::<String>::new(),
        "a file removed beside one imported reached it, though the folder stayed"
    );
    let reads = read_by("vm-imports");
    assert!(
        reads.reached_by("imported/old.nix", Removed, &|folder| folder == "imported"),
        "the last file removed from a folder looked up took the folder, unreached"
    );
}

#[test]
fn the_flakes_own_files_reach_every_check() {
    assert_eq!(
        reaching(
            "ordinary",
            &[
                ("flake.nix", Changed),
                ("flake.lock", Changed),
                ("imported/a.nix", Changed)
            ]
        ),
        ["flake.nix", "flake.lock"]
    );
    assert!(
        Reads::default().reached_by("flake.lock", Changed, &STAYED),
        "flake.lock reached nothing an empty record holds"
    );
}

#[test]
fn a_line_under_the_source_that_names_no_path_plainly_is_said_and_nothing_read() {
    let source = format!("\"{SOURCE}");
    for line in [
        format!("chdir({source}/a\") = 0"),
        format!("open(\"a.nix\", O_RDONLY) = 3</{SOURCE}/a.nix>"),
        format!("openat(AT_FDCWD</tmp>, {source}/b\\303\\251.nix\", O_RDONLY) = 3"),
        format!("openat(AT_FDCWD</tmp>, {source}/a/../b.nix\", O_RDONLY) = 3"),
    ] {
        let trace = format!("openat(AT_FDCWD</tmp>, {source}/a.nix\", O_RDONLY) = 3\n{line}\n");
        assert_eq!(
            Reads::traced(&trace, SOURCE, None),
            Err(line.clone()),
            "{line} was read, or not said"
        );
    }
}

#[test]
fn a_long_line_that_cant_be_read_is_said_only_in_part() {
    let line = format!("chdir(\"{SOURCE}/{}\") = 0", "a".repeat(400));
    let said = Reads::traced(&line, SOURCE, None).expect_err("a chdir was read");
    assert_eq!(said.chars().count(), LINE_SHOWN, "said: {said}");
    assert!(line.starts_with(&said), "{said} isn't the line's start");
}

#[test]
fn a_split_call_counts_as_read_and_missing_and_the_process_number_is_passed_over() {
    let trace = format!(
        "4242 newfstatat(AT_FDCWD</tmp>, \"{SOURCE}/a.nix\", <unfinished ...>\n\
         4242 <... newfstatat resumed>0x7ffd, 0) = 0\n\
         4243 openat(7<{SOURCE}/set>, \"e.txt\", O_RDONLY|O_CLOEXEC) = 8<{SOURCE}/set/e.txt>\n"
    );
    let reads = Reads::traced(&trace, SOURCE, None).expect("read");
    assert!(
        reads.reached_by("a.nix", Changed, &STAYED),
        "a split call's path"
    );
    assert!(
        reads.reached_by("a.nix/b", Added, &STAYED),
        "a split call's path may have been missing"
    );
    assert!(
        reads.reached_by("set/e.txt", Changed, &STAYED),
        "a path relative to a folder's descriptor"
    );
}

#[test]
fn a_record_is_kept_for_its_tree_and_read_for_no_other() {
    let reads = read_by("vm-lists");
    let kept = reads.kept("abc").to_string();
    // Why its inputs weren't trusted is said, never kept.
    assert_eq!(
        Reads::from_kept(&kept, "abc"),
        Some(Reads {
            distrusted: None,
            ..reads
        }),
        "a record didn't read back as it was kept"
    );
    assert_eq!(
        Reads::from_kept(&kept, "abd"),
        None,
        "another tree's record was used"
    );
    assert_eq!(
        Reads::from_kept("{\"tree\": \"abc\"}", "abc"),
        None,
        "a part was missing"
    );
}

#[test]
fn a_flake_input_locked_to_a_local_path_is_found() {
    let scratch = Scratch::new("local-input");
    fs::create_dir_all(&*scratch).expect("made");
    let lock = scratch.join("flake.lock");
    let locked = |locked: &str| {
        format!(
            "{{\"nodes\": {{\"root\": {{\"inputs\": {{\"x\": \"x\"}}}}, \
             \"x\": {{\"locked\": {locked}}}}}, \"root\": \"root\", \"version\": 7}}"
        )
    };
    fs::write(&lock, locked(r#"{"type": "path", "path": "./sub"}"#)).expect("written");
    assert_eq!(local_input(&lock), Ok(Some("x".to_owned())));
    fs::write(&lock, locked(r#"{"type": "git", "url": "file:///here"}"#)).expect("written");
    assert_eq!(local_input(&lock), Ok(Some("x".to_owned())));
    fs::write(
        &lock,
        locked(r#"{"type": "github", "owner": "o", "repo": "r"}"#),
    )
    .expect("written");
    assert_eq!(local_input(&lock), Ok(None));
    assert_eq!(
        local_input(&scratch.join("none.lock")),
        Ok(None),
        "no lock, no inputs"
    );
}

/// The store path of a stand-in input's source, by a letter of its hash.
fn input(letter: char) -> String {
    format!("/nix/store/{}-source", letter.to_string().repeat(32))
}

/// A record that read `inputs`, or whose inputs can't be said.
fn reading(inputs: Option<&[char]>) -> Reads {
    Reads {
        inputs: inputs.map(|letters| letters.iter().copied().map(input).collect()),
        ..Reads::default()
    }
}

#[test]
fn a_moved_input_reaches_a_check_that_read_it_and_none_that_didnt() {
    let moved = input('a');
    assert!(
        reading(Some(&['a', 'b'])).reached_by(&moved, Input, &STAYED),
        "an input read didn't reach"
    );
    assert!(
        !reading(Some(&['b'])).reached_by(&moved, Input, &STAYED),
        "an input not read reached"
    );
    assert!(
        reading(None).reached_by(&moved, Input, &STAYED),
        "a record whose inputs can't be said wasn't reached"
    );
}

#[test]
fn a_trace_names_each_input_read_but_the_flakes_own_source() {
    let trace = format!(
        "openat(AT_FDCWD</tmp>, \"{SOURCE}/flake.nix\", O_RDONLY) = 3\n\
         openat(AT_FDCWD</tmp>, \"{a}/flake.nix\", O_RDONLY) = 4<{a}/flake.nix>\n\
         newfstatat(AT_FDCWD</tmp>, \"{b}\", 0x7ffd, 0) = 0\n",
        a = input('a'),
        b = input('b'),
    );
    let known = BTreeSet::from([input('a'), input('b'), input('c')]);
    let reads = Reads::traced(&trace, SOURCE, Some(&known)).expect("read");
    assert_eq!(
        reads.inputs,
        Some(BTreeSet::from([input('a'), input('b')])),
        "the inputs read"
    );
    assert!(reads.read.contains("flake.nix"), "the flake's own file");
    let unknown = BTreeSet::from([input('a')]);
    for (known, why) in [
        (Some(&unknown), "an input the lock doesn't name"),
        (None, "no lock"),
    ] {
        let reads = Reads::traced(&trace, SOURCE, known).expect("read");
        assert_eq!(reads.inputs, None, "a trace with {why} trusted its inputs");
    }
}

#[test]
fn a_trace_that_fetched_an_input_trusts_none_it_read() {
    // An input not in the store as the evaluation starts may be read from
    // Nix's fetcher cache, by no path of its source's, so the trace can't
    // say the check didn't read it.
    let known = BTreeSet::from([input('a')]);
    // Each cache under `$XDG_CACHE_HOME/nix`, or `$NIX_CACHE_HOME` with no
    // `nix`.
    for cache in [
        "/tmp/cache1/nix/tarball-cache/objects/pack",
        "/tmp/nix-cache/tarball-cache/objects/pack",
        "/tmp/cache1/nix/gitv3/0abc/HEAD",
        "/tmp/nix-cache/gitv3/0abc/HEAD",
    ] {
        let trace = format!(
            "openat(AT_FDCWD</tmp>, \"{a}/flake.nix\", O_RDONLY) = 4\n\
             openat(AT_FDCWD</tmp>, \"{cache}\", O_RDONLY) = 5\n",
            a = input('a'),
        );
        let reads = Reads::traced(&trace, SOURCE, Some(&known)).expect("read");
        assert_eq!(
            reads.inputs, None,
            "a trace opening {cache} trusted its inputs"
        );
    }
}

#[test]
fn joined_inputs_are_said_only_when_both_sides_say_theirs() {
    let mut reads = reading(Some(&['a']));
    reads.join(reading(Some(&['b'])));
    assert_eq!(reads, reading(Some(&['a', 'b'])), "inputs weren't joined");
    reads.join(reading(None));
    assert_eq!(reads.inputs, None, "a side that can't say was passed over");
}

#[test]
fn a_record_kept_before_inputs_were_traced_says_none() {
    let reads = reading(Some(&['a']));
    let kept = reads.kept("abc").to_string();
    assert_eq!(Reads::from_kept(&kept, "abc"), Some(reads), "kept inputs");
    let old = r#"{"tree": "abc", "read": [], "missing": [], "listed": []}"#;
    assert_eq!(
        Reads::from_kept(old, "abc"),
        Some(reading(None)),
        "an old record's inputs were said"
    );
}
