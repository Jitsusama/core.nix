use disk_guard::clock::Awake;
use disk_guard::pass::Learned;
use disk_guard::plan::{Candidate, Class};
use disk_guard::state::{Memory, forget_part_written, load, private, save, share};
use disk_guard::surveyed::{self, Offered, Surveyed};
use std::fs;

fn remembered() -> Memory {
    let mut learned = Learned::default();
    learned.learn(Class::Target, 100.0, 60.0);
    Memory {
        awake: Awake::default(),
        learned,
        upkept: Some(1_760_000_000.0),
        ..Memory::default()
    }
}

#[test]
fn what_is_saved_is_loaded() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    save(&path, &remembered()).unwrap();
    let loaded: Memory = load(&path).unwrap().unwrap();
    assert_eq!(loaded, remembered());
    crate::assert_exactly(loaded.learned.ratio(Class::Target), 0.6);
}

// On 27 November a measure's stamp, 1795802163.1340997, came back from the
// journal as 1795802163.1340995, since serde_json parses a float within an
// ulp of it unless its float_roundtrip feature is on. About one wall in
// eight near it reads back off without it, so this wall, known to be one,
// fails here every run should the feature go.
#[test]
fn a_wall_is_loaded_exactly_as_it_was_saved() {
    let wall = 1_795_802_163.134_099_7;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    let memory = Memory {
        upkept: Some(wall),
        ..Memory::default()
    };
    save(&path, &memory).unwrap();
    let loaded: Memory = load(&path).unwrap().expect("nothing was saved");
    crate::assert_exactly(loaded.upkept.expect("the wall wasn't loaded"), wall);
}

#[test]
fn nothing_saved_loads_as_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        load::<Memory>(&dir.path().join("memory.json")).unwrap(),
        None
    );
}

// Written in a folder of its own beside it, so a watcher of the file's
// folder hears only the rename, and nothing is left in either.
#[test]
fn a_save_replaces_the_file_whole_and_leaves_nothing_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    fs::write(&path, "x".repeat(100_000)).unwrap();
    save(&path, &remembered()).unwrap();
    let mut names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, [".writing", "memory.json"]);
    assert_eq!(
        fs::read_dir(dir.path().join(".writing")).unwrap().count(),
        0
    );
    let loaded = load::<Memory>(&path).unwrap();
    assert!(loaded.is_some(), "the saved file isn't there");
}

// A write that fails leaves nothing of itself: on a folder with no
// room left, the part it wrote held the room every later write needed.
#[test]
fn a_save_that_fails_leaves_nothing_part_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    // A folder with something in it where the file goes: no rename
    // puts a file there.
    fs::create_dir(&path).unwrap();
    fs::write(path.join("held"), "").unwrap();
    assert!(
        save(&path, &remembered()).is_err(),
        "a file was saved over a folder"
    );
    assert_eq!(
        fs::read_dir(dir.path().join(".writing")).unwrap().count(),
        0,
        "a save that failed left what it had written"
    );
}

// What a writer killed part way left is named for a process that has
// ended, so nothing writes it again: a guard clears it as it starts,
// and leaves what a process still running may be writing.
#[test]
fn what_an_ended_writer_left_part_written_goes_and_a_running_ones_stays() {
    let dir = tempfile::tempdir().unwrap();
    let writing = dir.path().join(".writing");
    fs::create_dir(&writing).unwrap();
    let mut ended = std::process::Command::new("true").spawn().unwrap();
    let gone = ended.id();
    ended.wait().unwrap();
    let mine = std::process::id();
    let left = [
        format!("survey.json.{gone}.new"),
        format!("survey.json.{mine}.new"),
        "survey.json.new".to_owned(),
    ];
    for name in &left {
        fs::write(writing.join(name), "part").unwrap();
    }
    forget_part_written(dir.path());
    let mut names: Vec<_> = fs::read_dir(&writing)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let mut kept = left[1..].to_vec();
    kept.sort();
    assert_eq!(
        names, kept,
        "what an ended writer left stayed, or more went"
    );
    // A folder never written in has nothing to clear.
    forget_part_written(&dir.path().join("none"));
}

// The machine's guard keeps its state in a folder any account may pass
// through to read its journal, so only what's meant to be read is.
#[test]
fn what_is_saved_is_the_owners_alone_and_what_is_shared_anyones() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let (kept, shared) = (
        dir.path().join("memory.json"),
        dir.path().join("status.json"),
    );
    save(&kept, &remembered()).unwrap();
    share(&shared, &remembered()).unwrap();
    let mode = |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(
        mode(&kept),
        0o600,
        "a saved file should be its owner's alone"
    );
    assert_eq!(
        mode(&shared),
        0o644,
        "a shared file should be readable by anyone"
    );
}

// What an earlier guard saved under the umask, which a folder of root's
// alone hid, is made its owner's alone before the folder opens: only the
// journal and what every account reads of the disks stay readable.
#[test]
fn what_an_earlier_guard_left_readable_is_made_private_but_the_journal() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let open = |path: &std::path::Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    for name in [
        "memory.json",
        "journal.jsonl",
        "journal.jsonl.1",
        "account.json",
        "account-ended.json",
        "least.json",
        "written.json",
    ] {
        fs::write(dir.path().join(name), "{}").unwrap();
        open(&dir.path().join(name), 0o644);
    }
    fs::create_dir(dir.path().join(".writing")).unwrap();
    open(&dir.path().join(".writing"), 0o755);
    private(dir.path()).unwrap();
    let mode = |name: &str| {
        fs::metadata(dir.path().join(name))
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    };
    assert_eq!(
        mode("memory.json"),
        0o600,
        "an old memory file should be root's alone"
    );
    assert_eq!(
        mode(".writing"),
        0o700,
        "the folder saves are made in should be root's alone"
    );
    assert_eq!(
        mode("journal.jsonl"),
        0o644,
        "the journal should stay readable"
    );
    assert_eq!(
        mode("account.json"),
        0o644,
        "the disks' count, which every account reads, should too"
    );
    assert_eq!(
        mode("account-ended.json"),
        0o644,
        "and what a count told to end read of a disk, which is read beside it"
    );
    assert_eq!(
        mode("least.json"),
        0o644,
        "and each disk's least use by day, which the account reads beside it"
    );
    assert_eq!(
        mode("written.json"),
        0o644,
        "and what each disk was written by day, which the account reads too"
    );
    assert_eq!(
        mode("journal.jsonl.1"),
        0o644,
        "the earlier journal should stay readable"
    );
}

// A guard from before a file was shared, run over the folder since,
// made it its owner's alone, which no later save undoes where none is
// made: the guard that shares it opens it again as it starts.
#[test]
fn what_every_account_reads_is_made_readable_again_where_an_earlier_guard_closed_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "account.json",
        "account-ended.json",
        "least.json",
        "written.json",
    ] {
        let path = dir.path().join(name);
        fs::write(&path, "{}").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    }
    private(dir.path()).unwrap();
    for name in [
        "account.json",
        "account-ended.json",
        "least.json",
        "written.json",
    ] {
        let found = fs::metadata(dir.path().join(name)).unwrap();
        let mode = found.permissions().mode() & 0o777;
        assert_eq!(mode, 0o644, "{name} is every account's to read again");
    }
}

#[test]
fn fields_a_newer_guard_wrote_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    save(&path, &remembered()).unwrap();
    let mut json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["version"], 1);
    json["version"] = 2.into();
    json["fill_rates"] = serde_json::json!({ "root": 3 });
    fs::write(&path, json.to_string()).unwrap();
    let loaded: Memory = load(&path).unwrap().unwrap();
    save(&path, &loaded).unwrap();
    let again: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(again["fill_rates"]["root"], 3);
    assert_eq!(again["version"], 2, "a newer file stays as new as it was");
}

// On 10 November a producer that had never run was offered as idle
// forever, which JSON writes as null, so the whole survey of 29,000
// candidates couldn't be read back and each plan walked for minutes.
#[test]
fn a_survey_with_a_candidate_idle_forever_is_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let never = Candidate {
        path: "/cache#producer".into(),
        class: Class::Target,
        idle: f64::INFINITY,
        size: 0,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    };
    let survey = Surveyed {
        version: 1,
        at: 1.0,
        offered: vec![Offered {
            device: 1,
            candidate: never,
        }],
    };
    surveyed::save(None, dir.path(), &survey).unwrap();
    assert_eq!(surveyed::load(None, dir.path()), Some(survey));
}

// JSON holds only text, and serde refuses a path that isn't UTF-8, so a
// file naming one was lost whole at every save. What the guard reads
// again keeps such a path to the byte, and every other as it always was.
#[test]
fn a_path_is_kept_as_its_text_and_one_that_isnt_utf8_to_the_byte() {
    use disk_guard::state::paths::{path, text};
    use std::path::Path;
    for plain in ["/home/u/src", "/a/100%/b", "caf\u{e9}/%41", ""] {
        assert_eq!(
            (text(Path::new(plain)).as_str(), path(plain).as_path()),
            (plain, Path::new(plain)),
            "a path that is UTF-8 wasn't kept as it is"
        );
    }
    for (bytes, kept) in [
        (&b"/t/caf\xe9"[..], "\0/t/caf%E9"),
        (b"/t/50%/\xff\xfe", "\0/t/50%25/%FF%FE"),
        (b"/t/\xe9t\xc3\xa9/%41", "\0/t/%E9t\u{e9}/%2541"),
        (b"\xff", "\0%FF"),
    ] {
        let odd = crate::odd(bytes);
        assert_eq!(text(&odd), kept, "{odd:?} wasn't kept as expected");
        assert_eq!(path(kept), odd, "{kept:?} didn't read back to the byte");
    }
}

/// Every string of up to `most` of `letters`.
fn strings<T: Copy>(letters: &[T], most: usize) -> Vec<Vec<T>> {
    let mut all = vec![Vec::new()];
    let mut last = all.clone();
    for _ in 0..most {
        last = last
            .iter()
            .flat_map(|string| {
                letters.iter().map(move |letter| {
                    let mut longer = string.clone();
                    longer.push(*letter);
                    longer
                })
            })
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}

// Four cases by hand held the round trip. Every short path over the
// bytes that matter reads back to the byte, and no two share a text, so
// a map by path keeps each of its keys.
#[test]
fn every_short_path_reads_back_to_the_byte_and_shares_its_text_with_none() {
    use disk_guard::state::paths::{path, text};
    let paths = strings(&[b'a', b'%', b'2', b'5', b'E', 0xe9, 0xc3, 0xa9], 4);
    let mut texts = std::collections::BTreeSet::new();
    for bytes in &paths {
        let odd = crate::odd(bytes);
        let kept = text(&odd);
        assert_eq!(path(&kept), odd, "{kept:?} didn't read back to the byte");
        texts.insert(kept);
    }
    assert_eq!(texts.len(), paths.len(), "two paths were kept as one text");
}

// A text the guard never wrote, as only a hand could leave, read as the
// path another text keeps: `\0a%e9` as `\0a%E9`, `\0abc` as `abc`, and
// `\0a%+5b`, a sign taken for a digit, as a byte and a `b`. Two keys of
// a map then read as one path, and the later took the earlier's place
// with no word. Each is read as it stands now, a path naming nothing,
// so every text reads as a path of its own.
#[test]
fn a_text_the_guard_never_wrote_is_read_as_no_other_texts_path() {
    use disk_guard::state::paths::{path, text};
    use std::path::Path;
    for (unwritten, written) in [
        ("\0a%e9", "\0a%E9"),
        ("\0abc", "abc"),
        ("\0a%+5b", "a\u{5}b"),
        ("\0%C3%A9%FF", "\0\u{e9}%FF"),
        ("\0/a%zz/b%4\u{e9}%E9", "\0/a%25zz/b%254\u{e9}%E9"),
    ] {
        assert_ne!(
            path(unwritten),
            path(written),
            "{unwritten:?} was read as the path {written:?} keeps"
        );
        assert_eq!(path(unwritten), Path::new(unwritten));
    }
    let letters: Vec<char> = "\0%25E9a\u{e9}".chars().collect();
    for letters in strings(&letters, 5) {
        let kept: String = letters.into_iter().collect();
        assert_eq!(
            text(&path(&kept)),
            kept,
            "a text was read as a path another text keeps"
        );
    }
}

// A memory from before the guard said which guard it was, and a survey
// from before a candidate said its checkout, name neither: read through
// `paths::maybe` each needs its `default` said, where a plain `Option`
// had it unsaid, or the file is refused as damaged and begun afresh.
#[test]
fn a_file_from_before_a_path_was_kept_in_it_is_still_read() {
    use disk_guard::state::Owners;
    let owners: Owners = serde_json::from_str(r#"{"boot":"b","spent":[]}"#)
        .unwrap_or_else(|error| panic!("owners naming no guard were refused: {error}"));
    assert_eq!(owners.guard, None);
    let candidate = r#"{"path":"/t/target","class":"Target","idle":60.0,"size":5,
        "occupied":false,"spent":false}"#;
    let candidate: Candidate = serde_json::from_str(candidate)
        .unwrap_or_else(|error| panic!("a candidate naming no checkout was refused: {error}"));
    assert_eq!(candidate.checkout, None);
}

// One such path in the memory, a disk mounted by such a name or a tree
// whose owner ended, refused every save of it: a writer frozen then would
// be forgotten by the next guard and never thawed.
#[test]
fn a_memory_naming_paths_that_arent_utf8_is_saved_and_loaded_as_it_was() {
    use disk_guard::band::Band;
    use disk_guard::state::Owners;
    use disk_guard::writers::Frozen;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    let (disk, tree) = (crate::odd(b"/mnt/d\xe9"), crate::odd(b"/trees/caf\xe9"));
    let mut memory = remembered();
    memory.emptied.insert(disk.clone(), 5.0);
    memory.emptied_for.insert(disk.clone(), 60.0);
    memory.keep_band(&disk, 5.0, Band::NearlyFull);
    memory.ended.insert(tree.clone());
    memory.owners = Some(Owners {
        boot: "boot".to_owned(),
        guard: Some(crate::odd(b"/guards/\xff")),
        spent: [tree].into(),
    });
    memory.frozen.push(Frozen {
        unit: "build.scope".to_owned(),
        pid: 7,
        start: 9,
        name: "cc".to_owned(),
        path: disk.clone(),
        at: 3.0,
        unrecorded: false,
    });
    save(&path, &memory).unwrap_or_else(|error| panic!("the memory was refused: {error}"));
    let loaded: Memory = load(&path).unwrap().expect("nothing was saved");
    assert_eq!(loaded, memory, "a path came back other than it was kept");
    assert_eq!(
        loaded.kept_band(&disk),
        Some(Band::NearlyFull),
        "the rest's band wasn't found again by its disk"
    );
}

// A survey offering one thing by such a name wasn't kept at all, so every
// `disk-guard plan` walked every source for itself.
#[test]
fn a_survey_offering_a_path_that_isnt_utf8_is_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let survey = Surveyed {
        version: 1,
        at: 1.0,
        offered: vec![Offered {
            device: 1,
            candidate: Candidate {
                path: crate::odd(b"/t/caf\xe9/target"),
                class: Class::Target,
                idle: 60.0,
                size: 5,
                occupied: false,
                session_keeps: None,
                spent: false,
                checkout: Some(crate::odd(b"/t/caf\xe9")),
            },
        }],
    };
    surveyed::save(None, dir.path(), &survey)
        .unwrap_or_else(|error| panic!("the survey was refused: {error}"));
    assert_eq!(surveyed::load(None, dir.path()), Some(survey));
}

#[test]
fn a_damaged_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("memory.json");
    fs::write(&path, "{ \"version\": 1, \"learned\": ").unwrap();
    load::<Memory>(&path).expect_err("a damaged file was read");
}
