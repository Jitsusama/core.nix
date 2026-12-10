//! The daemon's cases, each asked over a socket as a page asks: what a
//! record holds, when a disk is read again and when it isn't, what a
//! watch hears, what health says of a disk that won't read, and which
//! paths it serves at all. Each serves a folder of its own for a disk,
//! with every place the guards keep things under it.

use std::collections::BTreeSet;
use std::sync::mpsc::RecvTimeoutError;

use daemon_client::Client;
use tempfile::TempDir;

use super::*;

/// A day's swap peaks, as the account's guard keeps them.
const PEAKS: &str = r#"{"2026-12-10":{"used":1,"on_disk":1}}"#;

/// Where a case's guards keep things: every place under `root`.
fn places(root: &Path) -> Env {
    Env {
        config: root.join("config.json"),
        state: root.join("state"),
        status: root.join("status.json"),
        system_config: root.join("system-config.json"),
        system_state: root.join("system-state"),
        system_status: root.join("system-status.json"),
        system_socket: root.join("system.sock"),
        processes: root.join("proc"),
    }
}

/// A daemon serving a folder of the case's own, and what the case sets
/// its clock by.
struct Served {
    root: TempDir,
    env: Env,
    socket: PathBuf,
    holder: Arc<Holder>,
    wakes: Receiver<()>,
    clock: Arc<Mutex<f64>>,
}

impl Served {
    /// Serves the case's folder as its one disk, and each of `more`
    /// under it too, the clock at a hundred seconds.
    fn disks(more: &[&str]) -> Served {
        let root = tempfile::tempdir().expect("the case has a folder");
        let env = places(root.path());
        std::fs::create_dir_all(&env.state).expect("the state folder is made");
        let mut disks = vec![root.path().to_owned()];
        disks.extend(more.iter().map(|name| root.path().join(name)));
        let clock = Arc::new(Mutex::new(100.0));
        let read = Arc::clone(&clock);
        let said: Clock = Arc::new(move || *read.lock().expect("the clock reads"));
        let (shared, holder, wakes) = serving(env.clone(), disks, said);
        let socket = root.path().join("daemons/disk-account.sock");
        let listener = serve::listen(&socket).expect("the socket is bound");
        serve::accept(shared, listener);
        Served {
            root,
            env,
            socket,
            holder,
            wakes,
            clock,
        }
    }

    fn client(&self) -> Client {
        Client::connect(&self.socket)
    }

    /// Sets the clock an ask's read is timed by.
    fn at(&self, now: f64) {
        *self.clock.lock().expect("the clock sets") = now;
    }

    /// The key of the case's own disk.
    fn key(&self) -> String {
        format!("disk-account:{}", self.root.path().display())
    }

    /// The records a list answers.
    fn listed(&self) -> Vec<Value> {
        let answer = self.client().ask(&json!({"id": 1, "ask": "list"}));
        answer["records"]
            .as_array()
            .unwrap_or_else(|| panic!("a list answered no records: {answer}"))
            .clone()
    }
}

#[test]
fn a_record_is_the_commands_answer_with_its_key_and_when_it_was_read() {
    let served = Served::disks(&[]);
    let disk = served.root.path();
    let before = cli::account_answer(&served.env, disk).expect("the command answers");
    let records = served.listed();
    let after = cli::account_answer(&served.env, disk).expect("the command answers again");
    let [record] = records.as_slice() else {
        panic!("one disk served is one record, not {records:?}");
    };
    let fields = |said: &Value| -> BTreeSet<String> {
        said.as_object()
            .expect("an account is an object")
            .keys()
            .cloned()
            .collect()
    };
    let mut wanted = fields(&before);
    wanted.extend(["key", "kind", "read_at"].map(str::to_owned));
    assert_eq!(
        fields(record),
        wanted,
        "the record's fields aren't the command's and the daemon's three"
    );
    // A build beside this one moves what the disk holds between two
    // reads, so a field is held to the command's where the command said
    // it the same before and after.
    for (name, said) in before.as_object().expect("an account is an object") {
        if after[name] == *said {
            assert_eq!(&record[name], said, "{name} isn't as the command says it");
        }
    }
    assert_eq!(
        (&record["key"], &record["kind"], &record["read_at"]),
        (&json!(served.key()), &json!("disk-account"), &json!(100.0)),
        "the record's own fields aren't its key, its kind and when it was read"
    );
    assert!(
        DOMAIN
            .kinds
            .contains(&record["kind"].as_str().unwrap_or("")),
        "the record's kind is none the domain declares"
    );
}

#[test]
fn asks_in_a_burst_read_the_disk_once_a_second() {
    let served = Served::disks(&[]);
    let read_at = |now: f64| {
        served.at(now);
        served.listed()[0]["read_at"].clone()
    };
    let read: Vec<Value> = [100.0, 100.5, 100.99, 101.0, 50.0, 50.25]
        .into_iter()
        .map(read_at)
        .collect();
    assert_eq!(
        read,
        [100.0, 100.0, 100.0, 101.0, 50.0, 50.0].map(|at| json!(at)),
        "asks within a second of a whole read weren't answered from it, or one a second \
         on, or after the clock was set back, wasn't read again"
    );
}

#[test]
fn a_kept_file_that_moved_is_read_at_the_next_look_and_told_to_a_watch() {
    let served = Served::disks(&[]);
    let mut watching = served.client();
    let answer = watching.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    assert_eq!(
        answer["records"][0]["swap_peaks"],
        json!([]),
        "no peaks are kept yet, so the watch's first answer should say none: {answer}"
    );
    assert!(
        !served.holder.look(160.0),
        "a look that saw nothing move read the disk whole"
    );
    std::fs::write(served.env.state.join("swap.json"), PEAKS).expect("the peaks are kept");
    assert!(
        served.holder.look(220.0),
        "a look that saw a kept file move didn't read the disk whole"
    );
    let told = watching.changed(&served.key());
    assert_eq!(
        (&told["swap_peaks"][0]["day"], &told["read_at"]),
        (&json!("2026-12-10"), &json!(220.0)),
        "the watch wasn't told the day the guard kept, as read at the look: {told}"
    );
    assert!(
        !served.holder.look(280.0),
        "a look after the read that took the file in read the disk whole again"
    );
    let health = watching.ask(&json!({"id": 8, "ask": "health"}));
    assert_eq!(
        (&health["read_at"], &health["looked_at"], &health["watched"]),
        (&json!(220.0), &json!(280.0), &json!(true)),
        "health doesn't say the last whole read, the last look and the watch: {health}"
    );
}

#[test]
fn each_file_the_account_reads_brings_a_whole_read_when_it_moves() {
    let served = Served::disks(&[]);
    let kept = [
        "system-state/account.json",
        "system-state/written.json",
        "system-state/store.json",
        "system-state/least.json",
        "state/swap.json",
        "state/least.json",
        "system-config.json",
    ]
    .map(|name| served.root.path().join(name));
    assert_eq!(
        cli::account_kept_files(&served.env),
        kept,
        "the files a look marks aren't the seven the account reads"
    );
    std::fs::create_dir_all(&served.env.system_state).expect("the machine's state is made");
    served.listed();
    let mut now = 160.0;
    for file in &kept {
        std::fs::write(file, "{}").expect("the file is kept");
        assert!(
            served.holder.look(now),
            "{} came and the next look read nothing",
            file.display()
        );
        assert!(
            !served.holder.look(now + 1.0),
            "the look after {} was taken in read the disk again",
            file.display()
        );
        now += 60.0;
    }
    // Written again at the same size, a file moves by its time alone;
    // and written at the same second, by its size alone.
    let written = |text: &str| {
        std::fs::write(&kept[4], text).expect("the file is kept again");
        let file = std::fs::File::options().write(true).open(&kept[4]);
        file.and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(1000)))
            .expect("the file's time is set");
    };
    written("{}");
    assert!(
        served.holder.look(now),
        "a kept file written again at the same size wasn't seen to move"
    );
    written("{ }");
    assert!(
        served.holder.look(now + 60.0),
        "a kept file written again in the same second wasn't seen to move"
    );
}

#[test]
fn a_watch_is_told_what_moved_with_nobody_asking() {
    let served = Served::disks(&[]);
    let key = served.key();
    let health = served.client().ask(&json!({"id": 1, "ask": "health"}));
    assert_eq!(
        (&health["looked_at"], &health["watched"], &health["disks"]),
        (&json!(null), &json!(false), &json!([served.root.path()])),
        "with no watch open health should say no look, no watch and its disk: {health}"
    );
    let mut watching = served.client();
    watching.ask(&json!({"id": 7, "ask": "watch", "keys": [&key]}));
    std::fs::write(served.env.state.join("swap.json"), PEAKS).expect("the peaks are kept");
    let Served {
        root: _root,
        holder,
        wakes,
        clock,
        ..
    } = served;
    let said: Clock = Arc::new(move || *clock.lock().expect("the clock reads"));
    // The loop goes on looking past the case's end: its channel's other
    // end lives as long as the daemon's threads do.
    std::thread::spawn(move || looking(&holder, &wakes, Duration::from_millis(20), &said));
    let told = watching.changed(&key);
    assert_eq!(
        told["swap_peaks"][0]["day"],
        json!("2026-12-10"),
        "the watch wasn't told the day kept while it was open: {told}"
    );
}

#[test]
fn it_is_watched_only_while_a_watch_is_open() {
    let served = Served::disks(&[]);
    let woken = || served.wakes.recv_timeout(Duration::from_secs(10));
    assert!(
        !served.holder.watched(),
        "nobody watches a daemon nobody asked"
    );
    let mut by_kind = served.client();
    by_kind.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    assert_eq!(woken(), Ok(()), "a watch beginning didn't wake the loop");
    assert!(served.holder.watched(), "a watch by kind isn't seen as one");
    by_kind.ask(&json!({"id": 7, "ask": "unwatch"}));
    assert_eq!(woken(), Ok(()), "a watch ending didn't wake the loop");
    assert!(
        !served.holder.watched(),
        "a watch that ended is still seen as one"
    );
    let mut by_key = served.client();
    by_key.ask(&json!({"id": 9, "ask": "watch", "keys": [served.key()]}));
    assert_eq!(woken(), Ok(()), "a watch by key didn't wake the loop");
    assert!(served.holder.watched(), "a watch by key isn't seen as one");
    served.listed();
    assert_eq!(
        served
            .wakes
            .try_recv()
            .map_err(|_| RecvTimeoutError::Timeout),
        Err(RecvTimeoutError::Timeout),
        "a list woke the loop, which only a watch beginning or ending should"
    );
}

#[test]
fn a_disk_that_isnt_there_has_no_record_and_health_says_why() {
    let served = Served::disks(&["gone"]);
    let records = served.listed();
    let keys: Vec<&Value> = records.iter().map(|record| &record["key"]).collect();
    assert_eq!(
        keys,
        [&json!(served.key())],
        "only the disk that reads should have a record"
    );
    let gone = served.root.path().join("gone").display().to_string();
    let here = served.root.path().display().to_string();
    let health = served.client().ask(&json!({"id": 2, "ask": "health"}));
    assert_eq!(
        (
            &health["sources"][&here]["state"],
            &health["sources"][&gone]["state"]
        ),
        (&json!("answering"), &json!("not answering")),
        "health doesn't say which disk answers and which doesn't: {health}"
    );
    let reason = health["sources"][&gone]["reason"].as_str().unwrap_or("");
    assert!(
        reason.starts_with(&gone),
        "the reason doesn't name the disk that won't read: {reason:?}"
    );
    std::fs::create_dir(served.root.path().join("gone")).expect("the disk comes");
    assert!(
        served.holder.look(160.0),
        "a disk that began answering wasn't read at the next look"
    );
    assert_eq!(
        served.listed().len(),
        2,
        "a disk that came should have a record from then on"
    );
}

#[test]
fn a_whole_read_stands_until_a_file_or_a_tenth_of_a_gib_moves() {
    let stamp = |seconds: u64, size: u64| Some((UNIX_EPOCH + Duration::from_secs(seconds), size));
    let read = Glance {
        files: vec![stamp(10, 4), None],
        used: vec![Some(50 * MOVED), None],
    };
    let seen = |files: Vec<Option<(SystemTime, u64)>>, used: Vec<Option<u64>>| {
        read.moved_to(&Glance { files, used })
    };
    let files = || read.files.clone();
    let stands = [
        seen(files(), vec![Some(50 * MOVED), None]),
        seen(files(), vec![Some(51 * MOVED - 1), None]),
        seen(files(), vec![Some(49 * MOVED + 1), None]),
    ];
    assert_eq!(
        stands, [false; 3],
        "a read was made again with no file moved and under a tenth of a GiB either way"
    );
    let moved = [
        seen(files(), vec![Some(51 * MOVED), None]),
        seen(files(), vec![Some(49 * MOVED), None]),
        seen(files(), vec![None, None]),
        seen(files(), vec![Some(50 * MOVED), Some(0)]),
        seen(vec![stamp(11, 4), None], read.used.clone()),
        seen(vec![stamp(10, 5), None], read.used.clone()),
        seen(vec![None, None], read.used.clone()),
        seen(vec![stamp(10, 4), stamp(10, 0)], read.used.clone()),
    ];
    assert_eq!(
        moved, [true; 8],
        "a read stood though a tenth of a GiB moved, a disk began or stopped answering, \
         or a kept file's time or size moved, came or went"
    );
}

#[test]
fn it_serves_a_disk_by_where_it_is_mounted_and_no_folder_within_one() {
    let root = tempfile::tempdir().expect("the case has a folder");
    let folder = root.path().display().to_string();
    let words =
        |line: &[&str]| -> Vec<String> { line.iter().map(|&word| word.to_owned()).collect() };
    let socket = PathBuf::from("/run/x.sock");
    assert_eq!(
        asked(&words(&["--socket", "/run/x.sock"])).ok(),
        Some((socket.clone(), vec![PathBuf::from("/")])),
        "with no disk named it should serve the root's"
    );
    assert_eq!(
        asked(&words(&["--socket", "/run/x.sock", "/", "/"])).ok(),
        Some((socket, vec![PathBuf::from("/")])),
        "a mount named twice should be served once"
    );
    let refused = [
        vec!["--socket", "/run/x.sock", folder.as_str()],
        vec!["--socket", "/run/x.sock", "/", "/no/such/mount"],
        vec!["--socket", "/run/x.sock", "relative"],
        vec!["--socket"],
    ];
    let unknown = asked(&words(&["--socket", "/run/x.sock", "--every"])).err();
    assert_eq!(
        unknown.map(|failure| (failure.exit, failure.what)),
        Some((Exit::Usage, "no option called --every".to_owned())),
        "an option it doesn't take should be refused as one, not as a mount"
    );
    for line in refused {
        let exit = asked(&words(&line)).err().map(|failure| failure.exit);
        assert_eq!(
            exit,
            Some(Exit::Usage),
            "{line:?} should be refused as usage"
        );
    }
    assert_eq!(
        (mounted(Path::new("/")).ok(), mounted(root.path()).ok()),
        (Some(true), Some(false)),
        "the root is a mount and a folder made within one is none"
    );
}
