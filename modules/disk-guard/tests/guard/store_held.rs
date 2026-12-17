//! What an account says of a tree someone holds, whatever its quests
//! say, and of what says who holds one where that won't read.

use crate::cli::{Machine, write_file};
use crate::store_owners::said::{
    NO_FOLDER, NOT_THERE, OWNERS, keeping, kept, owners, quoted, told, with_one_unread,
};
use crate::written::said::account;
use disk_guard::store_holders::Shape;
use serde_json::{Value, json};

/// When the machine of these cases booted, in wall seconds.
const BOOTED: u64 = 1_760_000_000;

/// Writes `machine`'s account a config whose guard reads its quests,
/// the broker's records of its trees, the hosts' rosters and the
/// markers of parked sessions, and its kernel's word of when it booted.
fn holding(machine: &Machine) {
    holding_by(machine, &["work"]);
}

/// The same, with a source of each of these names reading them.
fn holding_by(machine: &Machine, sources: &[&str]) {
    let at = |folder: &str| machine.root.join(folder).display().to_string();
    let source = |name: &&str| {
        format!(
            r#""{name}": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                "trees": "{}", "rosters": "{}", "parked": "{}" }}"#,
            at("workspaces"),
            at("quests"),
            at("cut"),
            at("rosters"),
            at("parked")
        )
    };
    let sources: Vec<String> = sources.iter().map(source).collect();
    let config = format!(
        r#"{{ "version": 1, "scope": "user", "sources": {{ {} }} }}"#,
        sources.join(", ")
    );
    write_file(&machine.env.config, &config);
    let stat = format!("cpu  1 2 3\nbtime {BOOTED}\n");
    write_file(&machine.env.processes.join("stat"), &stat);
}

/// Writes the broker's record `key` of the tree at `path`: held by
/// process `pid`, started `seconds` after the boot, and cut for
/// `session`.
fn record(machine: &Machine, key: &str, path: &str, (pid, seconds): (u32, u64), session: &str) {
    let started = (BOOTED + seconds) * 1000;
    let owners = format!(r#"[{{"pid":{pid},"startedAt":{started}}}]"#);
    let record = format!(r#"{{"path":"{path}","owners":{owners},"sessions":["{session}"]}}"#);
    let named = format!("cut/{key}.json");
    write_file(&machine.root.join(named), &record);
}

/// Has process `pid` run in `machine` since `seconds` after its boot.
fn runs(machine: &Machine, pid: u32, seconds: u64) {
    let proc = &machine.env.processes;
    let boot = disk_guard::sys::boot(&proc.join("stat")).expect("the boot is dated");
    let start = seconds * disk_guard::units::whole(boot.ticks);
    let said = crate::procs::stat(pid, "pi", 0, start);
    crate::procs::text(proc, &format!("{pid}/stat"), &said);
}

/// What the account's JSON says went unread of who holds its trees.
fn unread(machine: &Machine) -> Value {
    let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
    let answer: Value = serde_json::from_str(&out).unwrap();
    answer["store"]["trees_unread"].clone()
}

/// `OWNERS` with whether each has ended, where each tree of `held`
/// hasn't whatever its quests say.
fn with_held(held: &[&str]) -> Vec<(String, String)> {
    let said = |(_, name, ended): &(Shape, &str, &str)| {
        let ended = if held.contains(name) { "no" } else { *ended };
        ((*name).to_owned(), ended.to_owned())
    };
    OWNERS.iter().map(said).collect()
}

/// A place that says who holds a tree, under the machine's root, what
/// makes it unreadable, and what reading it then finds.
type Place = (&'static str, fn(&Machine), &'static str);

/// The guard's memory, under the machine's root.
const MEMORY: &str = "state/disk-guard/memory.json";

/// Makes `at`, under `machine`'s root, a link to a folder that is
/// gone.
fn gone_link(machine: &Machine, at: &str) {
    let at = machine.root.join(at);
    std::fs::create_dir_all(at.parent().expect("a place under the root")).unwrap();
    std::os::unix::fs::symlink(machine.root.join("gone"), at).unwrap();
}

/// The sentence of one place unread for `why`, and of `many`.
fn one_unread(why: &str) -> String {
    format!(
        "One of the places that say who holds this account's trees couldn't be read, so no \
         tree is said to have ended: {why}."
    )
}

fn many_unread(many: usize, why: &str) -> String {
    format!(
        "{many} of the places that say who holds this account's trees couldn't be read, so \
         no tree is said to have ended: the first, {why}."
    )
}

// A session goes on in the tree of a quest it concluded, to cut its
// next branch there: by its quests alone such a tree read as ended.
#[test]
fn a_tree_someone_holds_hasnt_ended_whatever_its_quests_say() {
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    // A holder that is gone holds nothing: a process that ended, one
    // whose number another process has now, and a session no host
    // holds and no marker parks.
    record(&machine, "done", "/home/u/trees/done/src", (7, 100), "s-1");
    record(&machine, "both", "/home/u/trees/both-over", (8, 100), "s-2");
    record(&machine, "stray", "/home/u/trees/stray", (9, 100), "s-3");
    record(
        &machine,
        "again",
        "/home/u/trees/done-again",
        (10, 100),
        "s-4",
    );
    runs(&machine, 8, 500);
    assert_eq!(told(&machine), with_held(&[]), "with every holder gone");
    // A tree whose name the held one's begins is no part of it.
    runs(&machine, 10, 100);
    assert_eq!(told(&machine), with_held(&[]), "with another tree held");
    // A process that still runs as it started holds its tree, which
    // may be a folder under the owner's.
    runs(&machine, 7, 100);
    let done = ["/home/u/trees/done"];
    assert_eq!(told(&machine), with_held(&done), "with a holder that runs");
    // So does a session a host's roster holds a conversation of.
    let roster = r#"{"sessions":[{"sessionId":"s-2","quest":null}]}"#;
    write_file(&machine.root.join("rosters/host.json"), roster);
    let hosted = ["/home/u/trees/done", "/home/u/trees/both-over"];
    assert_eq!(told(&machine), with_held(&hosted), "with a session hosted");
    // And one that is parked, of a tree no quest lists.
    write_file(&machine.root.join("parked/s-3.json"), "{}");
    let parked = [hosted[0], hosted[1], "/home/u/trees/stray"];
    assert_eq!(told(&machine), with_held(&parked), "with a session parked");
    let said = account(&machine);
    let row = "/home/u/trees/done tree 3 1.0 GiB 0 B no /home/u/trees/both-over tree 3 1.0 \
               GiB 0 B no";
    assert!(said.contains(row), "{row:?} isn't in: {said}");
    assert_eq!(unread(&machine), Value::Null, "nothing went unread");
    assert!(!said.contains("couldn't be"), "{said}");
}

// A stat that is there and won't read, as with descriptors run out,
// says nothing of its process having ended: taken for gone, its tree
// read as ended while a session worked in it.
#[test]
fn a_holder_whose_stat_wont_read_still_holds_its_tree() {
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    record(&machine, "done", "/home/u/trees/done/src", (7, 100), "s-1");
    assert_eq!(told(&machine), with_held(&[]), "with its holder gone");
    std::fs::create_dir_all(machine.env.processes.join("7/stat")).unwrap();
    let done = ["/home/u/trees/done"];
    assert_eq!(told(&machine), with_held(&done), "with a stat unread");
}

#[test]
fn a_tree_inside_one_someone_holds_hasnt_ended_and_no_quest_or_folder_is_held() {
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    record(&machine, "home", "/home/u", (7, 100), "s-1");
    // A folder is never said, held or not.
    record(&machine, "var", "/var/lib/updater", (7, 100), "s-1");
    runs(&machine, 7, 100);
    let trees: Vec<&str> = OWNERS
        .iter()
        .filter(|owner| owner.0 == Shape::Tree)
        .map(|owner| owner.1)
        .collect();
    assert_eq!(told(&machine), with_held(&trees), "with their folder held");
}

// A record half written, or a folder that wouldn't list, named no
// holder, so a tree someone worked in read as ended by its quests.
#[test]
fn what_says_who_holds_a_tree_and_wont_read_leaves_no_tree_ended() {
    let folder = "it is no file";
    // Each place, made unreadable, and what reading it found.
    let places: [Place; 12] = [
        // A folder that is a link to one that is gone, as where what
        // it was kept on isn't mounted, and a record that is one.
        ("cut", |machine| gone_link(machine, "cut"), NOT_THERE),
        (
            "rosters",
            |machine| gone_link(machine, "rosters"),
            NOT_THERE,
        ),
        ("parked", |machine| gone_link(machine, "parked"), NOT_THERE),
        (
            "cut/one.json",
            |machine| gone_link(machine, "cut/one.json"),
            "Too many levels of symbolic links (os error 40)",
        ),
        // The guard's memory, which says how long a marker has held,
        // where it is there and is none.
        (
            MEMORY,
            |machine| write_file(&machine.root.join(MEMORY), r#"{"awake":"#),
            "EOF while parsing a value at line 1 column 9",
        ),
        (
            MEMORY,
            |machine| std::fs::create_dir_all(machine.root.join(MEMORY)).unwrap(),
            "Is a directory (os error 21)",
        ),
        // A record that is no file.
        (
            "cut/one.json",
            |machine| std::fs::create_dir_all(machine.root.join("cut/one.json")).unwrap(),
            folder,
        ),
        // The folder of records, which is no folder.
        (
            "cut",
            |machine| write_file(&machine.root.join("cut"), "a file\n"),
            NO_FOLDER,
        ),
        // A host's roster that is no file, and the folder of them.
        (
            "rosters/host.json",
            |machine| std::fs::create_dir_all(machine.root.join("rosters/host.json")).unwrap(),
            folder,
        ),
        (
            "rosters",
            |machine| write_file(&machine.root.join("rosters"), "a file\n"),
            NO_FOLDER,
        ),
        // The folder of parked sessions' markers.
        (
            "parked",
            |machine| write_file(&machine.root.join("parked"), "a file\n"),
            NO_FOLDER,
        ),
        // The kernel's word of when the machine booted, which says
        // whether a record's process is the one that still runs.
        (
            "proc/stat",
            |machine| std::fs::remove_file(machine.env.processes.join("stat")).unwrap(),
            NOT_THERE,
        ),
    ];
    for (place, breaks, why) in places {
        let machine = keeping(&kept(&owners()));
        holding(&machine);
        breaks(&machine);
        assert_eq!(told(&machine), with_one_unread(), "with {place} unread");
        let one = one_unread(&format!("{}: {why}", quoted(&machine, place)));
        let said = account(&machine);
        assert!(said.contains(&one), "{one:?} isn't in: {said}");
        assert_eq!(unread(&machine), json!([one]), "with {place} unread");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(answer["store"]["quests_unread"], Value::Null, "{out}");
    }
}

#[test]
fn records_that_wont_read_are_counted_and_the_first_said_and_a_held_tree_stays_no() {
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    // A record cut short is said with what its reading found.
    write_file(&machine.root.join("cut/torn.json"), r#"{"path":"#);
    let opens = one_unread(&format!("{}: ", quoted(&machine, "cut/torn.json")));
    let opens = opens.trim_end_matches('.');
    let sentences = unread(&machine);
    let sentence = sentences[0].as_str().unwrap_or("");
    let reason = sentence.strip_prefix(opens);
    assert!(
        reason.is_some_and(|reason| reason.len() > 1 && reason.ends_with('.')),
        "{sentences}"
    );
    assert_eq!(sentences.as_array().map(Vec::len), Some(1), "{sentences}");
    // More than one are counted, and the first by its path said,
    // which is neither the first made nor the last.
    std::fs::create_dir_all(machine.root.join("cut/one.json")).unwrap();
    std::fs::create_dir_all(machine.root.join("cut/zero.json")).unwrap();
    let first = format!("{}: it is no file", quoted(&machine, "cut/one.json"));
    assert_eq!(
        unread(&machine),
        json!([many_unread(3, &first)]),
        "of three"
    );
    assert_eq!(told(&machine), with_one_unread(), "with three unread");
    // A tree a record that reads names a running holder of hasn't
    // ended, whatever went unread beside it.
    record(&machine, "done", "/home/u/trees/done", (7, 100), "s-1");
    runs(&machine, 7, 100);
    let done = told(&machine)
        .into_iter()
        .find(|owner| owner.0 == "/home/u/trees/done");
    let done = done.map(|owner| owner.1);
    assert_eq!(
        done.as_deref(),
        Some("no"),
        "a held tree beside records unread"
    );
}

#[test]
fn a_place_that_isnt_there_or_is_no_record_is_nothing_unread() {
    // No broker cut a tree here, no host runs and no session parked.
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    assert_eq!(unread(&machine), Value::Null, "with no folder there");
    assert_eq!(told(&machine), with_held(&[]), "with no folder there");
    // The broker stages each write beside its records, and a host
    // keeps a lock beside its roster: neither is a record.
    write_file(&machine.root.join("cut/one.json.7.ab12.tmp"), r#"{"path":"#);
    write_file(&machine.root.join("rosters/host.lock"), "");
    write_file(&machine.root.join("parked/notes"), "kept by a hand\n");
    assert_eq!(unread(&machine), Value::Null, "with what is no record");
    assert_eq!(told(&machine), with_held(&[]), "with what is no record");
}

// Nothing is asked of who holds a tree where no owner is one, so a
// store of quests alone costs no reading of the records.
#[test]
fn a_store_no_tree_owns_roots_of_asks_nothing_of_who_holds_trees() {
    let machine = keeping(&kept(&[(Shape::Quest, "AAAAAA")]));
    holding(&machine);
    write_file(&machine.root.join("cut"), "a file\n");
    assert_eq!(
        unread(&machine),
        Value::Null,
        "with no tree among the owners"
    );
    assert_eq!(told(&machine)[0].1, "yes", "the quest as its README says");
}

// Two sources may read one broker's records: what won't read there is
// one place, said once.
#[test]
fn a_place_two_sources_name_is_said_once() {
    let machine = keeping(&kept(&owners()));
    holding_by(&machine, &["work", "more"]);
    write_file(&machine.root.join("cut"), "a file\n");
    let one = one_unread(&format!("{}: {NO_FOLDER}", quoted(&machine, "cut")));
    assert_eq!(
        unread(&machine),
        json!([one]),
        "with two sources reading it"
    );
}

// A marker holds for a week the machine was awake, as the guard counts
// it: by the clock alone, a session parked before a week's sleep read
// as gone, and its tree as nobody's.
#[test]
fn a_session_parked_before_a_sleep_holds_its_tree_by_the_guards_awake() {
    const DAY: f64 = 86_400.0;
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    record(
        &machine,
        "stray",
        "/home/u/trees/stray",
        (9, 100),
        "s-slept",
    );
    let marker = machine.root.join("parked/s-slept.json");
    write_file(&marker, "{}");
    let now = std::time::SystemTime::now();
    let nine_days = std::time::Duration::from_hours(9 * 24);
    let written = std::fs::File::options().write(true).open(&marker).unwrap();
    written.set_modified(now - nine_days).unwrap();
    // With no memory of the guard's, the clock stands in.
    assert_eq!(told(&machine), with_held(&[]), "by the clock alone");
    // Awake half a day, asleep eight, awake half a day.
    let at = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    let moment = |wall: f64, monotonic: f64, suspended: f64| disk_guard::clock::Tick {
        wall,
        monotonic,
        suspended,
        boot: "b".into(),
    };
    let mut slept = disk_guard::clock::Awake::default();
    slept.observe(&moment(at - 9.0 * DAY, 0.0, 0.0));
    slept.observe(&moment(at - 8.5 * DAY, 0.5 * DAY, 0.0));
    slept.observe(&moment(at, DAY, 8.0 * DAY));
    // A guard that has kept no span yet remembers none.
    write_file(&machine.root.join(MEMORY), r#"{"version":1}"#);
    assert_eq!(told(&machine), with_held(&[]), "with no span remembered");
    assert_eq!(unread(&machine), Value::Null, "with no span remembered");
    let memory = json!({ "awake": slept }).to_string();
    write_file(&machine.root.join(MEMORY), &memory);
    let stray = ["/home/u/trees/stray"];
    assert_eq!(told(&machine), with_held(&stray), "by the guard's awake");
}

// A pipe left where a record goes would hold a plain read for good,
// and with it the daemon that answers every account's watchers.
#[test]
fn a_record_that_is_a_pipe_is_said_unread_and_never_waited_on() {
    use rustix::fs::{CWD, Mode, mkfifoat};
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    std::fs::create_dir_all(machine.root.join("cut")).unwrap();
    let pipe = machine.root.join("cut/pipe.json");
    mkfifoat(CWD, &pipe, Mode::RUSR | Mode::WUSR).unwrap();
    let one = one_unread(&format!(
        "{}: it is no file",
        quoted(&machine, "cut/pipe.json")
    ));
    assert_eq!(unread(&machine), json!([one]), "with a pipe for a record");
}

// A config whose guard reads quests and no record of its trees says
// nothing of who holds one: by its quests alone a tree a session goes
// on in read as ended.
#[test]
fn where_nothing_read_says_who_holds_a_tree_no_tree_is_said_to_have_ended() {
    let machine = keeping(&kept(&owners()));
    let config = format!(
        r#"{{ "version": 1, "scope": "user", "sources": {{ "work": {{ "kind": "workspaces",
            "path": "{}", "quests": "{}", "parked": "{}" }} }} }}"#,
        machine.root.join("workspaces").display(),
        machine.root.join("quests").display(),
        machine.root.join("parked").display()
    );
    write_file(&machine.env.config, &config);
    assert_eq!(told(&machine), with_one_unread(), "with no records named");
    let one = "Nothing this account's guard reads says who holds a tree, so no tree is said \
               to have ended.";
    assert_eq!(unread(&machine), json!([one]), "with no records named");
    let said = account(&machine);
    assert!(said.contains(one), "{one:?} isn't in: {said}");
}

// A marker holds only from the boot it was made in, and a process is
// the one a record names only where it started within two seconds of
// when the record says. A marker that names its boot is this boot's by
// the kernel's token for it, read under the processes: dated before the
// boot it still holds where it names this one or this one's can't be
// read, and dated since it holds nothing where it names another.
#[test]
fn a_marker_from_before_the_boot_and_a_holder_started_too_far_off_hold_nothing() {
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    record(&machine, "stray", "/home/u/trees/stray", (9, 100), "s-3");
    write_file(&machine.root.join("parked/s-3.json"), "{}");
    let stray = ["/home/u/trees/stray"];
    assert_eq!(told(&machine), with_held(&stray), "parked since the boot");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let later = format!("cpu  1 2 3\nbtime {}\n", now + 60);
    write_file(&machine.env.processes.join("stat"), &later);
    assert_eq!(told(&machine), with_held(&[]), "parked before the boot");
    let named = r#"{"boot":"boot-a"}"#;
    write_file(&machine.root.join("parked/s-3.json"), named);
    assert_eq!(
        told(&machine),
        with_held(&stray),
        "this boot's token unread"
    );
    let token = machine.env.processes.join("sys/kernel/random/boot_id");
    write_file(&token, "boot-a\n");
    assert_eq!(told(&machine), with_held(&stray), "naming this boot");
    let stat = format!("cpu  1 2 3\nbtime {BOOTED}\n");
    write_file(&machine.env.processes.join("stat"), &stat);
    write_file(&token, "boot-b\n");
    assert_eq!(told(&machine), with_held(&[]), "naming another boot");
    std::fs::remove_file(machine.root.join("parked/s-3.json")).unwrap();
    for (started, held) in [(97, false), (98, true), (102, true), (103, false)] {
        runs(&machine, 9, started);
        let holds: &[&str] = if held { &stray } else { &[] };
        assert_eq!(told(&machine), with_held(holds), "started at {started}");
    }
}

// A link to what never ends, left where a record goes, would be read
// until memory ran out: a record is read no further than 4 MiB.
#[test]
fn a_record_longer_than_is_read_is_said_unread() {
    const READ: usize = 4 << 20;
    let machine = keeping(&kept(&owners()));
    holding(&machine);
    let padded = |length: usize| {
        let open = r#"{"path":"/home/u/trees/stray","owners":[{"pid":9,"startedAt":"#;
        let close = format!("{}}}]}}", (BOOTED + 100) * 1000);
        let pad = " ".repeat(length - open.len() - close.len());
        format!("{open}{pad}{close}")
    };
    runs(&machine, 9, 100);
    write_file(&machine.root.join("cut/long.json"), &padded(READ));
    let stray = ["/home/u/trees/stray"];
    assert_eq!(told(&machine), with_held(&stray), "at the most read");
    assert_eq!(unread(&machine), Value::Null, "at the most read");
    write_file(&machine.root.join("cut/long.json"), &padded(READ + 1));
    let one = one_unread(&format!(
        "{}: it holds more than 4194304 bytes",
        quoted(&machine, "cut/long.json")
    ));
    assert_eq!(unread(&machine), json!([one]), "a byte past it");
}

// Only a marker is aged by the guard's memory, so where no source
// names markers a memory that won't read leaves nothing unsaid.
#[test]
fn a_memory_that_wont_read_is_nothing_unread_where_no_source_names_markers() {
    let machine = keeping(&kept(&owners()));
    let config = format!(
        r#"{{ "version": 1, "scope": "user", "sources": {{ "work": {{ "kind": "workspaces",
            "path": "{}", "quests": "{}", "trees": "{}" }} }} }}"#,
        machine.root.join("workspaces").display(),
        machine.root.join("quests").display(),
        machine.root.join("cut").display()
    );
    write_file(&machine.env.config, &config);
    write_file(&machine.root.join(MEMORY), r#"{"awake":"#);
    assert_eq!(unread(&machine), Value::Null, "with no markers named");
    assert_eq!(told(&machine), with_held(&[]), "with no markers named");
}
