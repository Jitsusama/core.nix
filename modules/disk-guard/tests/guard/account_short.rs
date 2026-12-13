//! The night's balance (../../../disko/chunks-given-back.sh) keeps a
//! word while it ended with a disk short of room in no chunk, which
//! `df` doesn't show. The machine's config names the file and the disk
//! it is of, and the account of that disk says the word, in its answer
//! and in its words: of another disk, or with no word kept, it says
//! none, and a word that won't read is said as that, not as room.

use crate::account_kept::SHORT;
use crate::cli::{Machine, write_file};
use disk_guard::cli::{account_answer, account_kept_files};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Lays a machine's config naming the file a night keeps its word in,
/// and `of` as on the disk the word is of: the file.
fn names(machine: &Machine, of: &Path) -> PathBuf {
    let file = machine.root.join("var/lib/chunks-given-back/short");
    let config = format!(
        r#"{{"version": 1, "scope": "system", "boot": "/boot",
            "account": {{"chunks_short": {{"file": "{}", "of": "{}"}}}},
            "sources": {{"cores": {{"kind": "coredumps", "path": "/var/c"}}}}}}"#,
        file.display(),
        of.display()
    );
    write_file(&machine.env.system_config, &config);
    file
}

/// What the account of the machine's folder says in words.
fn in_words(machine: &Machine) -> String {
    let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
    assert_eq!(code, 0, "the account of the case's folder failed: {err}");
    // Words wrap where a terminal would: a phrase is looked for whole.
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_account_of_the_disk_a_night_left_short_says_the_nights_word() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let file = names(&machine, root);
    assert_eq!(
        account_answer(env, root).unwrap()["chunks_short"],
        Value::Null,
        "no night kept a word, and the account says one"
    );
    assert!(
        !in_words(&machine).contains("in no chunk"),
        "no night kept a word, and the account's words say the disk short"
    );
    write_file(&file, SHORT);
    assert_eq!(
        account_answer(env, root).unwrap()["chunks_short"],
        json!({
            "ended_at": 1_796_774_400, "unallocated_bytes": 1_u64 << 30,
            "floor_bytes": 5_u64 << 30, "unread": null,
        }),
        "a night ended short of room in no chunk, and the account doesn't say its word"
    );
    let words = in_words(&machine);
    for said in [
        "ended, at 2026-12-09T00:00:00Z, with 1.0 GiB of this disk in no chunk",
        "under the 5.0 GiB below which it is short",
        "That is the night's reading, not the disk's now",
    ] {
        assert!(
            words.contains(said),
            "a night ended short, and the account's words don't say {said:?}: {words}"
        );
    }
    // The word is of a disk and not of a folder: the night balances
    // the root, and an account asked of any folder on it says the word.
    let within = root.join("var");
    assert_eq!(
        account_answer(env, &within).unwrap()["chunks_short"]["floor_bytes"],
        json!(5_u64 << 30),
        "a night left the disk short, and the account of a folder on it says no word"
    );
    names(&machine, &within);
    assert_eq!(
        account_answer(env, root).unwrap()["chunks_short"]["floor_bytes"],
        json!(5_u64 << 30),
        "a word named by a folder on the disk isn't said by the account of the disk"
    );
    std::fs::remove_file(&file).expect("the night removes its word");
    assert_eq!(
        account_answer(env, root).unwrap()["chunks_short"],
        Value::Null,
        "a night ended with room enough and removed its word, and the account says it still"
    );
}

// A night that couldn't read the clock keeps 0 as when it ended: the
// account says the room and no time, where 1970 would read as a word
// long stale.
#[test]
fn a_word_kept_by_a_night_that_read_no_clock_says_no_time() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    write_file(&names(&machine, root), &SHORT.replace("1796774400", "0"));
    let said = account_answer(env, root).unwrap();
    assert_eq!(
        (
            &said["chunks_short"]["ended_at"],
            &said["chunks_short"]["floor_bytes"]
        ),
        (&Value::Null, &json!(5_u64 << 30)),
        "a night that read no clock should say its room and no time"
    );
    let words = in_words(&machine);
    assert!(
        words.contains("last ended with 1.0 GiB of this disk in no chunk"),
        "a night that read no clock is said in words with a time, or not at all: {words}"
    );
}

// The word is of one disk, and a reader of several asks about each:
// said beside a disk the night never balanced, it would have that one
// read as failing writes.
#[test]
fn the_account_of_another_disk_than_the_nights_says_no_word() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    // The kernel's own filesystem of processes is no disk a case's
    // folder is on, wherever cases run.
    let other = Path::new("/proc");
    let (ours, theirs) = (disk_guard::pool::pool(root), disk_guard::pool::pool(other));
    assert_ne!(
        ours.expect("the case's folder is on a disk"),
        theirs.expect("/proc is there to stand for another disk"),
        "the case's folder is on the disk /proc is, so nothing here is another disk"
    );
    write_file(&names(&machine, other), SHORT);
    assert_eq!(
        account_answer(env, root).unwrap()["chunks_short"],
        Value::Null,
        "a night left another disk short, and the account of this one says its word"
    );
    assert!(
        !in_words(&machine).contains("in no chunk"),
        "a night left another disk short, and this one's words say it"
    );
}

// A word there that isn't the night's would read as room enough were it
// taken as none: the account says it couldn't be read, and why.
#[test]
fn a_word_that_wont_read_is_said_as_unread_and_not_as_room_enough() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let file = names(&machine, root);
    write_file(&file, "{\"ended\":1796774400}\n");
    let said = account_answer(env, root).unwrap()["chunks_short"].clone();
    let why = said["unread"].as_str().unwrap_or_default();
    assert!(
        why.starts_with(file.to_str().unwrap()) && why.contains("free"),
        "a word with no room in it isn't said as unread, for the file and what it lacks: \
         {said}"
    );
    assert_eq!(
        (&said["unallocated_bytes"], &said["floor_bytes"]),
        (&Value::Null, &Value::Null),
        "a word that won't read says figures"
    );
    let words = in_words(&machine);
    assert!(
        words.contains("short of room in no chunk isn't known")
            && words.contains(file.to_str().unwrap()),
        "a word that won't read isn't said in words as not known, with its file: {words}"
    );
}

// A word the account can't open, as one kept where it may not read or
// a folder in the file's place, is there all the same: only no file is
// no word.
#[test]
fn a_word_that_cant_be_opened_is_said_as_unread_and_not_as_room_enough() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let file = names(&machine, root);
    std::fs::create_dir_all(&file).expect("a folder stands where the word is kept");
    let said = account_answer(env, root).unwrap()["chunks_short"].clone();
    let why = said["unread"].as_str().unwrap_or_default();
    assert!(
        why.starts_with(file.to_str().unwrap()),
        "a word that can't be opened isn't said as unread, for its file: {said}"
    );
    assert_eq!(
        (&said["unallocated_bytes"], &said["floor_bytes"]),
        (&Value::Null, &Value::Null),
        "a word that can't be opened says figures"
    );
    let words = in_words(&machine);
    assert!(
        words.contains("short of room in no chunk isn't known"),
        "a word that can't be opened isn't said in words as not known: {words}"
    );
}

// A word kept whose disk can't be told may be of the disk asked about:
// said beside none it would read as room enough, so it is said as
// unread, and no word kept still says nothing.
#[test]
fn a_word_of_a_disk_that_cant_be_told_is_said_as_unread() {
    let machine = Machine::new();
    let (env, root) = (&machine.env, &machine.root);
    let gone = root.join("gone");
    let file = names(&machine, &gone);
    assert_eq!(
        account_answer(env, root).unwrap()["chunks_short"],
        Value::Null,
        "no night kept a word, and the account says one for a disk that can't be told"
    );
    write_file(&file, SHORT);
    let said = account_answer(env, root).unwrap()["chunks_short"].clone();
    let why = said["unread"].as_str().unwrap_or_default();
    assert!(
        why.starts_with(gone.to_str().unwrap()) && why.contains("can't be told"),
        "a word of a disk that can't be told isn't said as unread, for what names the \
         disk: {said}"
    );
    assert_eq!(
        (&said["unallocated_bytes"], &said["floor_bytes"]),
        (&Value::Null, &Value::Null),
        "a word of a disk that can't be told says figures"
    );
}

// A word looked for where no night keeps it, or beside a disk it isn't
// of, says a short disk has room: a place that isn't a plain absolute
// path, or a word named by half, is refused as the config is read.
#[test]
fn a_nights_word_a_config_names_by_no_plain_path_or_by_half_is_refused() {
    let naming = |short: &str| {
        let config = format!(
            r#"{{"version": 1, "scope": "system", "boot": "/boot",
                "account": {{"chunks_short": {short}}},
                "sources": {{"cores": {{"kind": "coredumps", "path": "/var/c"}}}}}}"#
        );
        disk_guard::config::Config::parse(&config).map(|config| config.account.chunks_short)
    };
    let named = naming(r#"{"file": "/var/lib/night/short", "of": "/"}"#);
    let named = named.expect("a word named by two plain paths is taken");
    assert_eq!(
        named.map(|named| (named.file, named.of)),
        Some((PathBuf::from("/var/lib/night/short"), PathBuf::from("/"))),
        "a word named by two plain paths isn't read as named"
    );
    for (short, why) in [
        (r#"{"file": "var/short", "of": "/"}"#, "var/short is not"),
        (r#"{"file": "/var/short", "of": "disk"}"#, "disk is not"),
        (
            r#"{"file": "/var/../short", "of": "/"}"#,
            "/var/../short is not",
        ),
        (r#"{"file": "/var/short"}"#, "missing field `of`"),
        (
            r#"{"file": "/var/short", "of": "/", "on": 1}"#,
            "unknown field `on`",
        ),
    ] {
        let refused = naming(short).expect_err("a word named so is refused");
        assert!(
            refused.contains(why),
            "{short} is refused with no word of {why:?}: {refused}"
        );
    }
}

// Whoever holds an answer ready sees a night's word come and go by its
// file, which only a config that names one has it watch.
#[test]
fn the_nights_word_is_a_file_watched_only_where_the_machine_names_one() {
    let machine = Machine::new();
    let env = &machine.env;
    let before = account_kept_files(env);
    let file = names(&machine, &machine.root);
    let now = account_kept_files(env);
    assert_eq!(
        (before.contains(&file), now.contains(&file), now.len()),
        (false, true, before.len() + 1),
        "the night's word should be watched once the machine's config names it, and not \
         before"
    );
}
