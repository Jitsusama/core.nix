//! Each file the account reads moves a field of its answer: the ten
//! `cli::account_kept_files` names where the machine's config names a
//! night's word, by which the disk-account daemon
//! (../../../disk-account) sees when to read a disk again, and the
//! guard's memory, which is saved every five minutes whatever it holds
//! and so is seen by the one figure read from it
//! (`cli::owed_at_a_glance`). A file the
//! account came to read that the list didn't name would leave that
//! daemon's records as they were until a tenth of a GiB moved. And each
//! field the answer then says, at every depth, is one a list beside
//! this case names (`account_fields.txt`), which that daemon's table
//! of what a record tells is held to: its records tell no path, so a
//! field added here reaches a page only once the table decides it.
//! That daemon sees a disk fill by one figure more, the disk's use at
//! a glance, which is held here to the kernel's own count.

use crate::account_kept::{DECEMBER_9, least, measured, store_read, written};
use crate::accounting::{account, counted, sysfs};
use crate::cli::{Machine, write_file};
use disk_guard::accounting::{names_no_place, pool};
use disk_guard::cli::{
    AccountBeside, account_answer, account_answer_beside, account_kept_files, owed_at_a_glance,
    used_at_a_glance,
};
use disk_guard::least::dated;
use serde_json::Value;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Each field the account answers, at every depth, one a line, each
/// marked with how the disk-account daemon's records tell it.
const FIELDS: &str = include_str!("account_fields.txt");

/// Notes in `into` each field `said` holds beneath `at`, as the list
/// spells one, with each thing said there: a member of a list of
/// objects as `[]`, a field of an object after a dot.
fn fields<'said>(said: &'said Value, at: &str, into: &mut BTreeMap<String, Vec<&'said Value>>) {
    match said {
        Value::Object(inner) => {
            for (name, said) in inner {
                let dot = if at.is_empty() { "" } else { "." };
                fields(said, &format!("{at}{dot}{name}"), into);
            }
        }
        Value::Array(members) if members.iter().any(Value::is_object) => {
            for member in members {
                fields(member, &format!("{at}[]"), into);
            }
        }
        _ => into.entry(at.to_owned()).or_default().push(said),
    }
}

/// Whether `said` is what a field of `mark` may say, as the list's
/// head has each mark.
fn shaped(mark: &str, said: &Value) -> bool {
    match mark {
        "" => said.is_number() || said.is_boolean() || said.is_null(),
        "word" => said.is_null() || said.as_str().is_some_and(names_no_place),
        "day" => said.is_null() || said.as_str().is_some_and(dated),
        "count" => said.is_array(),
        "whether" | "untold" => true,
        other => panic!("the list marks a field {other:?}, which no case knows"),
    }
}

/// Since when the account's guard owes a measure of what holds the
/// disks, as its memory keeps it: the afternoon after.
const OWED: f64 = DECEMBER_9 + 54_000.0;

/// A machine's config holding its disks' use to a kibibyte, healthy
/// only while they hold nothing, and the class the count kept to a
/// kibibyte of its own. So the account says a budget of the disk the
/// case runs on that had a day within it, one that had none, since
/// each day kept holds half a kibibyte, and one on a class: every
/// field of a budget is said as something.
/// It names the word a night's balance keeps of the case's disk, in
/// the folder `ROOT` stands for.
const CONFIG: &str = r#"{"version": 1, "scope": "system", "boot": "/boot", "budget": "1KiB",
    "bands": {"pressure": "100%", "target": "100%"},
    "account": {"classes": {"work trees": {"roots": ["/home/u/trees"]}},
                "budgets": {"classes": {"work trees": "1KiB"}},
                "chunks_short": {"file": "ROOT/var/lib/chunks-given-back/short", "of": "ROOT"}},
    "sources": {"cores": {"kind": "coredumps", "path": "/var/lib/systemd/coredump"}}}"#;

/// The word of a night that ended with a GiB in no chunk, under the
/// five it holds a disk short below, as the night's balance keeps it.
const SHORT: &str = "{\"ended\":1796774400,\"free\":1073741824,\"floor\":5368709120}\n";

/// A day's most swap, as the account's guard keeps it.
const PEAKS: &str = r#"{"2026-12-09":{"used":1,"on_disk":1,"programs":1}}"#;

/// The two days the case's guards kept the disk's least use on. The
/// account says no day after its own today, which is the wall's and no
/// case's to set, so they are days no clock comes before.
const DAYS: [&str; 2] = ["0001-01-01", "0001-01-02"];

/// What `said` says under `field` that its disk's use doesn't move: a
/// budget less what the disk holds and how far past its line that is.
/// Each file a step writes lands on the disk the account is of, so
/// those two move at every step whatever the file says, and a file
/// the account never read would pass by them.
fn steady(said: &Value, field: &str) -> Value {
    let unread = &said["budgets_unread"];
    let mut said = said[field].clone();
    if field == "budgets" {
        let budgets = said
            .as_array_mut()
            .unwrap_or_else(|| panic!("the account says no budgets: {unread}"));
        for budget in budgets {
            for follows_use in ["bytes", "over_bytes"] {
                assert!(
                    budget
                        .as_object_mut()
                        .unwrap()
                        .remove(follows_use)
                        .is_some(),
                    "a budget says no {follows_use}: {budget}"
                );
            }
        }
    }
    said
}

/// Holds the days `said` says beside the budget on its disk's use to
/// both guards': the oldest the account's kept, and the last within
/// the budget the machine's.
fn says_both_guards_days(said: &Value) {
    let used = said["budgets"]
        .as_array()
        .and_then(|budgets| budgets.iter().find(|budget| budget["on"] == "used"))
        .expect("the disk's use is held to a budget");
    assert_eq!(
        (&used["oldest_day_kept"], &used["last_within"]),
        (&Value::from(DAYS[0]), &Value::from(DAYS[1])),
        "the budget on the disk's use doesn't say the days its two guards kept: {used}"
    );
}

/// Each file the account reads, the field of its answer it moves and
/// what a case writes there, in the order a case lays them. The quest
/// the store's owner is is written here, concluded.
fn steps(machine: &Machine) -> [(PathBuf, &'static str, String); 11] {
    let (env, root) = (&machine.env, &machine.root);
    let disk = disk_guard::pool::pool(root).unwrap();
    let machines = |file: &str| env.system_state.join(file);
    // The quest the store's owner is, over before any file comes: it
    // is the account's config that says where it is read.
    let quests = root.join("quests");
    let readme = quests.join("QEST-20261115-AAAAAA/README.md");
    write_file(&readme, "---\nstatus: concluded\n---\n# A quest\n");
    let reads_quests = format!(
        r#"{{ "version": 1, "scope": "user", "sources": {{ "workspaces": {{
             "kind": "workspaces", "path": "{}", "quests": "{}" }} }} }}"#,
        root.join("workspaces").display(),
        quests.display()
    );
    // The config comes first: the days a guard kept are said beside a
    // budget, and a machine that declares none says none.
    [
        (
            env.system_config.clone(),
            "budgets",
            CONFIG.replace("ROOT", root.to_str().unwrap()),
        ),
        (
            root.join("var/lib/chunks-given-back/short"),
            "chunks_short",
            SHORT.to_owned(),
        ),
        (
            machines(disk_guard::accounting::KEPT),
            "classes",
            serde_json::to_string(&[counted(disk, DECEMBER_9)]).unwrap(),
        ),
        (machines(disk_guard::written::FILE), "written", written()),
        (
            machines(disk_guard::store_kept::FILE),
            "store",
            store_read(),
        ),
        (env.config.clone(), "store", reads_quests),
        (
            machines(disk_guard::least::FILE),
            "budgets",
            least(root, DAYS[1]),
        ),
        (
            env.state.join(disk_guard::swap::FILE),
            "swap_peaks",
            PEAKS.to_owned(),
        ),
        (
            env.state.join(disk_guard::least::FILE),
            "budgets",
            least(root, DAYS[0]),
        ),
        (
            env.state.join(disk_guard::ledger::FILE),
            "holders_measured_at",
            measured(),
        ),
        (
            env.state.join(disk_guard::state::MEMORY),
            "holders_owed_since",
            format!(r#"{{ "holders_owed": {{ "since": {OWED} }} }}"#),
        ),
    ]
}

#[test]
fn each_file_the_account_reads_moves_a_field_of_its_answer() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let steps = steps(&machine);
    let mut written: Vec<PathBuf> = steps.iter().map(|(file, ..)| file.clone()).collect();
    assert_eq!(
        account_kept_files(env).len(),
        9,
        "a machine whose config names no night's word has more files watched, or fewer, \
         than the nine its guards and its configs are"
    );
    assert_eq!(owed_at_a_glance(env), None, "a guard that never ran owes");
    let mut said = account_answer(env, root).unwrap();
    for (file, field, text) in steps {
        write_file(&file, &text);
        let now = account_answer(env, root).unwrap();
        assert_ne!(
            steady(&now, field),
            steady(&said, field),
            "{} came and the account's {field} says as it did",
            file.display()
        );
        said = now;
    }
    let mut named = account_kept_files(env);
    // The memory is none of those: its figure is read at a glance.
    let memory = env.state.join(disk_guard::state::MEMORY);
    assert!(
        !named.contains(&memory),
        "the memory, saved every five minutes, is watched as a file"
    );
    named.push(memory);
    written.sort();
    named.sort();
    assert_eq!(
        named, written,
        "the files the account says it reads, and its guard's memory, aren't the eleven \
         this case moves"
    );
    says_both_guards_days(&said);
    assert_eq!(
        (&said["holders_measured_at"], &said["holders_owed_since"]),
        (&Value::from(DECEMBER_9), &Value::from(OWED)),
        "the account doesn't say when its guard last measured what holds the disks, or \
         since when it owes a measure of them"
    );
    assert_eq!(
        said["store"]["owners"][0]["ended"], "yes",
        "the account's config came and its quest doesn't say the store's owner ended"
    );
    assert_eq!(
        Value::from(owed_at_a_glance(env)),
        said["holders_owed_since"],
        "a glance doesn't say since when a measure is owed as the answer does"
    );
    names_each_field(&said);
}

// A reader of several disks reads what the guards kept once and hands
// it to each disk's answer (the disk-account daemon does): the answer
// says each thing of it as it was handed. One that read any of the
// guards' files again would read it once a disk, and the costly one is
// the quests' READMEs, which say whether the store's owner ended. That
// is held apart: the store's file is laid before the second hand-off
// and the account's config, which names the quests, after it, so only
// a read of the quests moves what the store says.
#[test]
fn an_answer_handed_what_the_guards_kept_says_each_thing_of_it_as_handed() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let before = AccountBeside::of(env);
    let was = account_answer(env, root).unwrap();
    let steps = steps(&machine);
    for (file, _, text) in steps.iter().filter(|(file, ..)| *file != env.config) {
        write_file(file, text);
    }
    let (laid, said) = (AccountBeside::of(env), account_answer(env, root).unwrap());
    let names_quests = steps.iter().find(|(file, ..)| *file == env.config);
    let (file, _, text) = names_quests.expect("a step lays the account's config");
    write_file(file, text);
    let now = account_answer(env, root).unwrap();
    let handed = account_answer_beside(env, root, &|| &before).unwrap();
    let moves = [
        "swap_peaks",
        "written",
        "store",
        "holders_measured_at",
        "holders_owed_since",
        "chunks_short",
    ];
    for field in moves {
        assert_eq!(
            handed[field], was[field],
            "handed what the guards kept before any file came, the answer read {field} again"
        );
        assert_ne!(
            now[field], was[field],
            "the files came and the command's answer says {field} as it did"
        );
    }
    let handed = account_answer_beside(env, root, &|| &laid).unwrap();
    let ended = |said: &Value| said["store"]["owners"][0]["ended"].clone();
    assert_eq!(
        (ended(&handed), ended(&now)),
        (ended(&said), Value::from("yes")),
        "handed what the guards kept before the account's config named its quests, the \
         answer read the quests again, or the command's doesn't say the owner ended"
    );
    assert_ne!(
        ended(&said),
        "yes",
        "the store's owner is said ended before any config names its quest"
    );
}

// The disk answers before anything the guards kept is asked for: a
// reader of several disks asks for that at the first disk that reads,
// so one whose disk won't read opens no kept file for it.
#[test]
fn an_answer_asks_for_what_the_guards_kept_only_once_its_disk_has_read() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let kept = AccountBeside::of(env);
    let asked = Cell::new(0);
    let beside = || {
        asked.set(asked.get() + 1);
        &kept
    };
    let gone = account_answer_beside(env, &root.join("not-there"), &beside);
    assert_eq!(
        (gone.is_err(), asked.get()),
        (true, 0),
        "a path that isn't there should be refused with nothing the guards kept asked for"
    );
    account_answer_beside(env, root, &beside).expect("the case's disk answers");
    assert_eq!(
        asked.get(),
        1,
        "a disk that read should ask once for what the guards kept"
    );
}

// The command and the guard are different builds for the length of a
// switch: read as the guard's own type, a memory with one field this
// build didn't know said a guard that owes a measure owes none.
#[test]
fn a_memory_this_build_cant_read_whole_still_says_since_when_a_measure_is_owed() {
    let machine = Machine::new();
    let env = &machine.env;
    let memory = env.state.join(disk_guard::state::MEMORY);
    write_file(
        &memory,
        &format!(r#"{{ "frozen": "not a list", "holders_owed": {{ "since": {OWED} }} }}"#),
    );
    assert_eq!(
        owed_at_a_glance(env),
        Some(OWED),
        "a memory with a field of another shape says nothing is owed"
    );
    // One owed for a clear alone is no debt to say, as the guard's
    // own status has it.
    let for_clear = format!(r#"{{ "holders_owed": {{ "since": {OWED}, "for_clear": true }} }}"#);
    write_file(&memory, &for_clear);
    assert_eq!(
        owed_at_a_glance(env),
        None,
        "a measure owed for a clear alone is said as one a disk short of room is owed"
    );
    write_file(&memory, "not json");
    assert_eq!(owed_at_a_glance(env), None, "a memory that won't read owes");
}

/// Each field the list names, as it spells one, with its mark.
fn named() -> Vec<(&'static str, &'static str)> {
    FIELDS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split_once(' ').unwrap_or((line, "")))
        .collect()
}

/// Holds each thing `answered` says under a field the list names to
/// the field's mark: the daemon's table tells a field as its mark has
/// it, so a size that came to be said as text, or a word as a path,
/// would be told as nothing in every record with no case of that
/// suite red.
fn says_each_as_marked(answered: &BTreeMap<String, Vec<&Value>>) {
    for (field, mark) in named() {
        for said in answered.get(field).into_iter().flatten() {
            assert!(
                shaped(mark, said),
                "the account says {said} under {field}, which tests/guard/account_fields.txt \
                 marks {mark:?}: no record of the disk-account daemon's would tell it"
            );
        }
    }
}

/// Each field the list marks as a figure, a word or a day that
/// `answered` says, and only as nothing. Nothing passes each mark, as a record
/// tells nothing as nothing, so such a field is held to no mark: said
/// as text, or as a path, it would pass still.
fn said_only_as_nothing(answered: &BTreeMap<String, Vec<&Value>>) -> Vec<&'static str> {
    let nothing = |field: &&str| {
        let said = answered.get(*field).map_or(&[][..], Vec::as_slice);
        !said.is_empty() && said.iter().all(|said| said.is_null())
    };
    let marked = named().into_iter();
    let marked = marked.filter(|(_, mark)| ["", "word", "day"].contains(mark));
    marked.map(|(field, _)| field).filter(nothing).collect()
}

/// Holds `said`, the account's answer with every file kept, to the
/// list of its fields: each it says at any depth is named there and
/// says what its mark there allows, as something at least once, and
/// each named is said but those the case's disk can't say.
fn names_each_field(said: &Value) {
    let named: Vec<&str> = named().into_iter().map(|(field, _)| field).collect();
    let mut answered = BTreeMap::new();
    fields(said, "", &mut answered);
    says_each_as_marked(&answered);
    let nothing = said_only_as_nothing(&answered);
    assert!(
        nothing.is_empty(),
        "the case's account says {nothing:?} only as nothing, so nothing holds what each \
         says to its mark: have the files the case writes say each as something"
    );
    for field in answered.keys() {
        // A list with no member, or an object said as nothing, is the
        // field above those the list names.
        let within = |line: &&str| {
            line.strip_prefix(field.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
        };
        assert!(
            named.iter().any(within),
            "the account answers {field}, which tests/guard/account_fields.txt doesn't name: \
             name it there, and have modules/disk-account/src/serve/told.rs tell it or \
             leave it out, or no record of that daemon's tells it"
        );
    }
    // What this case's disk can't say: a Btrfs pool's chunks and a swap
    // file, on the folder a case runs in, which the case after this
    // holds to the list, and budgets that went unread.
    let unsaid: Vec<&str> = named
        .iter()
        .copied()
        .filter(|line| !answered.contains_key(*line))
        .filter(|line| !line.starts_with("btrfs.") && !line.starts_with("swap_files[]."))
        .collect();
    assert_eq!(
        unsaid,
        ["budgets_unread"],
        "the case's account no longer says each field the list names but those"
    );
}

/// Whether the list names `field` beneath a Btrfs pool or a swap file.
fn beneath(field: &&str) -> bool {
    field.starts_with("btrfs.") || field.starts_with("swap_files[].")
}

#[test]
fn an_account_of_a_pool_and_a_swap_file_says_each_field_the_list_names_beneath_them() {
    let dir = tempfile::tempdir().unwrap();
    let said = account(pool(&sysfs(dir.path())).unwrap()).json();
    let mut answered = BTreeMap::new();
    fields(&said, "", &mut answered);
    says_each_as_marked(&answered);
    let nothing: Vec<&str> = said_only_as_nothing(&answered)
        .into_iter()
        .filter(beneath)
        .collect();
    assert!(
        nothing.is_empty(),
        "an account of a pool and a swap file says {nothing:?} only as nothing, so \
         nothing holds what each says to its mark"
    );
    let answered: Vec<&str> = answered
        .keys()
        .map(String::as_str)
        .filter(beneath)
        .collect();
    let named = named().into_iter().map(|(field, _)| field);
    let named: BTreeSet<&str> = named.filter(beneath).collect();
    assert_eq!(
        answered,
        Vec::from_iter(named),
        "what an account says beneath a pool and a swap file is no longer what \
         tests/guard/account_fields.txt names there: name it, and have \
         modules/disk-account/src/serve/told.rs tell it or leave it out"
    );
}

/// How many readings of a disk other cases write to are taken before
/// it is said never to have stood still.
const READINGS: usize = 10_000;

// The disk-account daemon reads a disk whole again once this figure
// moved a tenth of a GiB, and its suite sets the figure by hand in
// every case but one, which reads none back. Said in blocks, or as
// the disk's size, it would never move so far, and a watch would be
// told a disk filled only once a kept file moved.
#[test]
fn a_disks_use_at_a_glance_is_the_bytes_of_its_blocks_less_those_free_to_an_account() {
    let dir = tempfile::tempdir().unwrap();
    let kernels = || {
        let said = rustix::fs::statvfs(dir.path()).unwrap();
        (said.f_blocks - said.f_bavail) * said.f_frsize
    };
    // Other cases write to the disk this folder is on, so the glance
    // is read again until it says what the kernel just did: a block
    // taken or given back between the two calls parts them once, where
    // a figure said in blocks, or as the disk's size, parts them at
    // every reading.
    let mut last = (0, 0);
    for _ in 0..READINGS {
        let kernel = kernels();
        let said = used_at_a_glance(dir.path()).unwrap();
        if said == kernel {
            return;
        }
        last = (said, kernel);
    }
    let (said, kernel) = last;
    panic!(
        "at none of {READINGS} readings was a disk's use at a glance its blocks less those \
         free to an account, in bytes, as the kernel had just counted them: at the last it \
         said {said} and the kernel {kernel}"
    );
}
