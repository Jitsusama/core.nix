//! Processes this account can't read, judged by what the system's guard
//! says of them: asked once a scan, asked again for a newcomer, waited on
//! while it scans, and left unknown when it can't or won't say.

use crate::host::{TARGET, hidden, sitting};
use disk_guard::activity::Use;
use disk_guard::host::Scan;
use disk_guard::reclaim::Looker;
use disk_guard::socket::Request;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// A system daemon answering `answers` asks with `touching`, telling each.
fn vouching(
    socket: &Path,
    touching: Vec<disk_guard::activity::Process>,
    answers: usize,
) -> std::sync::mpsc::Receiver<Request> {
    vouching_each(socket, vec![touching; answers], Duration::ZERO)
}

/// A system daemon answering each ask with the next of `answers`, letting
/// an account ask once `every`, and telling each ask it answers.
fn vouching_each(
    socket: &Path,
    answers: Vec<Vec<disk_guard::activity::Process>>,
    every: Duration,
) -> std::sync::mpsc::Receiver<Request> {
    let mut server = disk_guard::socket::Server::bind(socket, every).unwrap();
    let (sender, asked) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut answers = answers.into_iter();
        // A refused ask takes a connection without an answer.
        while answers.len() > 0 {
            server
                .serve(&mut |_, request, responder| {
                    let touching = answers.next().unwrap();
                    sender.send(request).unwrap();
                    responder.send(&disk_guard::socket::Reply::Answer(
                        disk_guard::vouch::Answer {
                            vouched: touching.iter().map(|p| (p.pid, p.start_ticks)).collect(),
                            touching,
                        },
                    ));
                })
                .unwrap();
        }
    });
    asked
}

fn building(pid: u32, start: u64) -> disk_guard::activity::Process {
    disk_guard::activity::Process {
        pid,
        start_ticks: start,
        name: "rustc".into(),
        cwd: Some("/home/u/src/app/target/debug".into()),
        readable: true,
        ..Default::default()
    }
}

fn vouched_scan(proc: &Path, socket: &Path, fresh: Duration) -> Scan {
    Scan::new(proc, &proc.join("locks"), 42, fresh)
        .vouched_by(socket, &[Path::new("/home/u/src").to_owned()])
}

#[test]
fn a_process_this_account_cant_read_is_judged_by_what_the_system_says() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let mut alone = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO);
    assert_eq!(
        alone.judge(Path::new(TARGET), None).unwrap(),
        Use::Unknown(300)
    );
    let socket = proc.path().join("socket");
    let _asked = vouching(&socket, vec![building(300, 77)], 1);
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
}

#[test]
fn the_system_is_asked_only_about_what_this_account_cant_read() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    sitting(proc.path(), 400, "/home/u/src/app");
    let socket = proc.path().join("socket");
    let asked = vouching(&socket, vec![building(300, 77)], 1);
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    scan.judge(Path::new(TARGET), None).unwrap();
    assert_eq!(
        asked.try_iter().collect::<Vec<_>>(),
        vec![Request::Processes {
            roots: vec!["/home/u/src".into()],
            pids: vec![300],
            raw: true,
        }],
        "it asked about more than the process it couldn't read"
    );
}

/// A system daemon from before paths crossed to the byte, answering
/// `answers` connections and telling each request as it came: it
/// refuses a request saying `raw`, a field it doesn't know, and reads a
/// root that isn't UTF-8 as one naming nothing, so asked of any roots
/// but the one it knows it vouches for the process and says it touches
/// none of the asker's files.
fn vouching_as_before(socket: &Path, answers: usize) -> std::sync::mpsc::Receiver<Value> {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
    let (sender, asked) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).unwrap();
            let request: Value = serde_json::from_str(&line).unwrap();
            let asks = &request["processes"];
            let reply = if asks.get("raw").is_some() {
                json!({ "error": "the request won't read: unknown field `raw`" })
            } else {
                let known = asks["roots"] == json!(["/home/u/src"]);
                let touching: Vec<_> = known.then(|| building(300, 77)).into_iter().collect();
                json!({ "answer": { "vouched": [[300, 77]], "touching": touching } })
            };
            sender.send(request).unwrap();
            writeln!(stream, "{reply}").unwrap();
        }
    });
    asked
}

/// For as long as a switch leaves the system's guard from before, the
/// account's guard asks it as one from before did: refused for saying it
/// reads a path that isn't UTF-8, it asks again without. With a root so
/// named, alone or among others, it asks nothing more, as it never
/// could, and says the daemon is older: read as naming nothing, the
/// root had the process vouched as touching none of its files, and
/// what lay under it was free to clear with a build running there.
#[test]
fn a_system_guard_from_before_is_asked_as_one_from_before_asked() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    // One more than it should hear, so an ask it shouldn't get is
    // answered, and told.
    let asked = vouching_as_before(&socket, 7);
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    for _ in 0..2 {
        assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
        scan.moved();
    }
    let said_raw = |request: Value| request["processes"].get("raw").is_some();
    assert_eq!(
        asked.try_iter().map(said_raw).collect::<Vec<_>>(),
        [true, false, true, false],
        "it didn't ask again as one from before asked"
    );
    let odd = Path::new("/home/u").join(crate::odd(b"caf\xe9"));
    for roots in [vec![odd.clone()], vec!["/home/u/src".into(), odd.clone()]] {
        let mut scan = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO)
            .vouched_by(&socket, &roots);
        assert_eq!(
            scan.judge(&odd.join("app/target"), None).unwrap(),
            Use::Unknown(300),
            "a process was judged by a daemon that misreads a root it was asked about"
        );
        assert_eq!(
            asked.try_iter().map(said_raw).collect::<Vec<_>>(),
            [true],
            "a root that isn't UTF-8 was sent to a daemon that misreads it"
        );
        assert_eq!(
            scan.unheard(),
            Some(disk_guard::vouch::OLDER),
            "the pass's line wouldn't say the daemon is older"
        );
    }
}

#[test]
fn the_systems_word_is_kept_as_long_as_a_scan_is_fresh() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    let asked = vouching(&socket, vec![building(300, 77)], 2);
    let mut scan = vouched_scan(proc.path(), &socket, Duration::from_secs(3600));
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    scan.moved();
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    assert_eq!(asked.try_iter().count(), 1, "asked once");
    let mut fresh = vouched_scan(proc.path(), &socket, Duration::ZERO);
    fs::remove_dir_all(proc.path().join("300")).unwrap();
    hidden(proc.path(), 301, 90);
    assert_eq!(
        fresh.judge(Path::new(TARGET), None).unwrap(),
        Use::Unknown(301),
        "a process the system didn't vouch for"
    );
}

#[test]
fn a_process_started_since_the_answer_has_the_system_asked_again() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    let asked = vouching_each(
        &socket,
        vec![
            vec![building(300, 77)],
            vec![building(300, 77), building(301, 90)],
        ],
        Duration::ZERO,
    );
    let mut scan = vouched_scan(proc.path(), &socket, Duration::from_secs(3600));
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    fs::remove_dir_all(proc.path().join("300")).unwrap();
    hidden(proc.path(), 301, 90);
    scan.moved();
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(301));
    assert_eq!(asked.try_iter().count(), 2);
}

// A start that went unread is keyed by its pid alone on every scan,
// whichever process holds it: a kept answer taken as its own gave a
// process started since under that pid the files of the one before,
// or none.
#[test]
fn a_process_whose_start_went_unread_has_the_system_asked_at_every_scan() {
    let proc = tempfile::tempdir().unwrap();
    fs::create_dir_all(proc.path().join("300/stat")).unwrap();
    let socket = proc.path().join("socket");
    let asked = vouching_each(
        &socket,
        vec![vec![building(300, 77)], vec![]],
        Duration::ZERO,
    );
    let mut scan = vouched_scan(proc.path(), &socket, Duration::from_secs(3600));
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    scan.moved();
    assert_eq!(
        scan.judge(Path::new(TARGET), None).unwrap(),
        Use::Unknown(300),
        "judged by an answer about whatever held its pid before"
    );
    assert_eq!(asked.try_iter().count(), 2, "asked at each scan");
}

#[test]
fn a_process_the_system_cant_vouch_for_has_it_asked_only_once() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    hidden(proc.path(), 302, 95);
    let socket = proc.path().join("socket");
    let asked = vouching(&socket, vec![building(300, 77)], 2);
    let mut scan = vouched_scan(proc.path(), &socket, Duration::from_secs(3600));
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    scan.moved();
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    assert_eq!(asked.try_iter().count(), 1, "asked once");
}

#[test]
fn an_ask_refused_as_too_soon_is_asked_again_once_allowed() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    let asked = vouching_each(
        &socket,
        vec![vec![building(300, 77)], vec![building(300, 77)]],
        Duration::from_millis(500),
    );
    // Another asker of the same account, as a plan beside the daemon is.
    let mut first = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(
        first.judge(Path::new(TARGET), None).unwrap(),
        Use::Busy(300)
    );
    let mut second = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(
        second.judge(Path::new(TARGET), None).unwrap(),
        Use::Busy(300)
    );
    assert_eq!(asked.try_iter().count(), 2);
}

/// A system daemon whose scan takes 3 s, as one of 2,100 processes does on
/// a loaded machine, waited on for its answer rather than given up on.
#[test]
fn a_system_daemon_slow_to_scan_is_waited_for() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    let mut server = disk_guard::socket::Server::bind(&socket, Duration::ZERO).unwrap();
    std::thread::spawn(move || {
        server
            .serve(&mut |_, _, responder| {
                // The scan's own time, which a loaded machine stretches.
                std::thread::sleep(Duration::from_secs(3));
                let touching = vec![building(300, 77)];
                responder.send(&disk_guard::socket::Reply::Answer(
                    disk_guard::vouch::Answer {
                        vouched: vec![(300, 77)],
                        touching,
                    },
                ));
            })
            .unwrap();
    });
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Busy(300));
    assert!(!scan.went_unheard(), "gave up on it: {:?}", scan.unheard());
}

/// A system daemon that finds `pid` gone by the time it scans, as a short
/// build step is once it's been asked about, and so can't vouch for it.
fn outlived(proc: &Path, socket: &Path, pid: u32, then: impl FnOnce(&Path) + Send + 'static) {
    let mut server = disk_guard::socket::Server::bind(socket, Duration::ZERO).unwrap();
    let dir = proc.join(pid.to_string());
    std::thread::spawn(move || {
        let mut then = Some(then);
        server
            .serve(&mut |_, _, responder| {
                fs::remove_dir_all(&dir).unwrap();
                (then.take().unwrap())(dir.parent().unwrap());
                responder.send(&disk_guard::socket::Reply::Answer(
                    disk_guard::vouch::Answer::default(),
                ));
            })
            .unwrap();
    });
}

#[test]
fn a_process_gone_before_the_system_could_vouch_for_it_keeps_nothing() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    outlived(proc.path(), &socket, 300, |_| {});
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Free);
}

#[test]
fn a_pid_taken_again_since_the_scan_is_another_process() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let socket = proc.path().join("socket");
    // The process the scan read exits and another starts under its pid.
    outlived(proc.path(), &socket, 300, |proc| hidden(proc, 300, 91));
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Free);
}

#[test]
fn a_process_still_running_that_the_system_didnt_vouch_for_stays_unknown() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    hidden(proc.path(), 301, 80);
    let socket = proc.path().join("socket");
    outlived(proc.path(), &socket, 300, |_| {});
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(
        scan.judge(Path::new(TARGET), None).unwrap(),
        Use::Unknown(301)
    );
}

#[test]
fn without_a_system_daemon_what_cant_be_read_stays_unknown() {
    let proc = tempfile::tempdir().unwrap();
    hidden(proc.path(), 300, 77);
    let mut scan = vouched_scan(proc.path(), &proc.path().join("socket"), Duration::ZERO);
    assert_eq!(
        scan.judge(Path::new(TARGET), None).unwrap(),
        Use::Unknown(300)
    );
}

#[test]
fn an_account_that_reads_everything_never_asks() {
    let proc = tempfile::tempdir().unwrap();
    sitting(proc.path(), 100, "/home/u");
    let socket = proc.path().join("socket");
    let asked = vouching(&socket, vec![], 1);
    let mut scan = vouched_scan(proc.path(), &socket, Duration::ZERO);
    assert_eq!(scan.judge(Path::new(TARGET), None).unwrap(), Use::Free);
    assert_eq!(asked.try_iter().count(), 0);
}
