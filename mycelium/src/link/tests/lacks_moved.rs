//! What a session started on a machine would lack, said anew by
//! each link of its node the moment its queue's record says
//! another: by an end the node keeps in its own process as the node
//! wakes it, and by the end of a link another machine dialled as
//! the node writes it a line.
//!
//! A machine started from stopped was fed its token as its first
//! link came up, and every other node read it as lacking that token
//! for up to a minute more, each ask of it refused meanwhile: an
//! end said its machine as it opened and at each keep. The words
//! are spelt here as they cross, so these tests name nothing that
//! came with the change.

use super::*;
use makers::greeted;

/// Where a machine is measured from whose kernel's files lie in
/// `home`, and whose node is told of the queue's record at
/// `record`.
fn told_of(home: &std::path::Path, record: &std::path::Path) -> facts::Sources {
    let procs = home.join("proc");
    std::fs::create_dir_all(procs.join("pressure")).expect("its pressure");
    let calm = "some avg10=0.00 avg60=0.00 avg300=0.00 total=1\n\
                full avg10=0.00 avg60=0.00 avg300=0.00 total=1\n";
    for name in ["pressure/cpu", "pressure/memory", "pressure/io"] {
        std::fs::write(procs.join(name), calm).expect("its kernel says it");
    }
    let memory = "MemTotal: 2048 kB\nMemAvailable: 1024 kB\n";
    std::fs::write(procs.join("meminfo"), memory).expect("its kernel says it");
    facts::Sources {
        procs,
        told_queue: Some(record.to_owned()),
        ..facts::Sources::nowhere()
    }
}

/// Keeps the queue's record at `file` as of now, saying that a
/// session started there would lack `lacks`, written beside and
/// moved over the file, as its keeper writes it.
fn keeps(file: &std::path::Path, lacks: &str) {
    let record = json!({
        "v": 1,
        "at": "2026-11-26T07:30:00.000Z",
        "heartbeat": jiff::Timestamp::now().as_second(),
        "room": {"vms": 0, "builds": 0,
            "running": {"run": 1}, "waiting": 0,
            "runningCores": {"said": 96, "unsaid": 0},
            "lacks": lacks}
    });
    let beside = file.with_extension("new");
    std::fs::write(&beside, record.to_string()).expect("its keeper writes the record");
    std::fs::rename(&beside, file).expect("the record is moved over the file");
}

/// A folder under `dir` a queue's record is kept in, and the record
/// there, which nobody keeps yet.
fn record_in(dir: &std::path::Path) -> PathBuf {
    let door = dir.join("door");
    std::fs::create_dir_all(&door).expect("the folder its record is kept in");
    door.join("queue.json")
}

/// Whether `frame` is a machine that says a session started there
/// would lack just `names`.
fn says_it_lacks(frame: &Frame, names: &[&str]) -> bool {
    let Frame::Machine(machine) = frame else {
        return false;
    };
    let lacks = (machine.room.as_ref()).and_then(|room| room.lacks.as_deref());
    lacks.is_some_and(|lacks| lacks == names)
}

/// The sum of a machine that says a session started there would
/// lack `names` ([`lacks_watch::sum_of`]).
fn sum_lacking(names: &[&str]) -> u64 {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    lacks_watch::sum_of(Some(&names), None)
}

/// A link of skiff's that its node keeps in its own process, skiff
/// measured from `sources`, once the far end, tern, has said hello:
/// how many times the link measured its machine, the node's asks,
/// by which it wakes its links, and what tern reads.
async fn kept_link(
    dir: &std::path::Path,
    sources: facts::Sources,
) -> (Arc<AtomicU64>, starts::Asks, FarLines) {
    let count = Arc::new(AtomicU64::new(0));
    let measure: starts::Measure = Arc::new({
        let count = Arc::clone(&count);
        move || {
            count.fetch_add(1, Ordering::SeqCst);
            facts::measure("skiff", &sources)
        }
    });
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        measure: Some(measure),
        ..starting_in(&dir.join("node"))
    };
    let hello = Hello {
        facts: true,
        ..realm("tern").hello()
    };
    // The far end's writing half is let go: it says no more.
    let (lines, _) = greeted("skiff", starting, hello).await;
    (count, asks, lines)
}

/// How long on a link's paused clock an end is given to take a
/// wake: by then it measured, or it did not.
const WAKE_TAKEN: Duration = Duration::from_secs(1);

// A machine `heard_until` hears was said ahead of the link's next
// keep and not at it: it gives up half a keep on, so these tests
// hold no clock of their own to that.
const _: () = assert!(
    PATIENCE.as_secs() * 2 <= KEEP_EVERY.as_secs(),
    "a wait that gives up at the keep could hear what the keep said"
);

/// The frames the other end has said by now, waiting on none.
async fn heard_by_now(lines: &mut FarLines) -> Vec<Frame> {
    let mut heard = Vec::new();
    let a_moment = Duration::from_millis(1);
    while let Ok(line) = tokio::time::timeout(a_moment, lines.next_line()).await {
        let line = line.expect("the pipe reads").expect("the link stands");
        heard.push(serde_json::from_str(&line).expect("a frame"));
    }
    heard
}

// The turn-up clock's measure (682636f4): a worker machine's token
// stood at 12:30:02.875Z and another node read the machine as
// lacking it until 12:31:14.677Z, refusing 77 asks of it, since the keep
// alone said the machine again. The node watches the record, and a
// link it keeps says the machine as the record moves.
#[tokio::test]
async fn a_kept_link_says_its_machine_at_once_as_what_its_record_says_it_lacks_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = record_in(dir.path());
    keeps(&record, "tool-gateway");
    let sources = told_of(dir.path(), &record);
    let (_count, asks, mut lines) = kept_link(dir.path(), sources.clone()).await;
    heard_until(&mut lines, |frame| says_it_lacks(frame, &["tool-gateway"])).await;

    // The watch says what it first reads once it is made, so a
    // change after that word is one it hears.
    let mut woken = asks.moves_said().subscribe();
    tokio::spawn(lacks_watch::keep(sources, asks));
    let made = within_patience(woken.changed()).await;
    assert!(
        matches!(made, Some(Ok(()))),
        "the node says what its record sums to as its watch is made"
    );
    // Heard at all, it was said as the record moved and not at the
    // link's next keep, a minute apart.
    keeps(&record, "");
    heard_until(&mut lines, |frame| says_it_lacks(frame, &[])).await;
}

// What the watch is paced by and held to (the keeper of the links'
// terms, 8fe8b915): the record is written again each few seconds
// with what it held, and a wake is the node's to say for more than
// one reason, so an end woken with the sum it said last measures
// nothing, however often.
#[tokio::test(start_paused = true)]
async fn an_end_woken_with_the_sum_it_said_last_measures_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = record_in(dir.path());
    keeps(&record, "tool-gateway");
    let sources = told_of(dir.path(), &record);
    let (count, asks, mut lines) = kept_link(dir.path(), sources).await;
    heard_until(&mut lines, |frame| says_it_lacks(frame, &["tool-gateway"])).await;
    let opened = count.load(Ordering::SeqCst);

    for _ in 0..2 {
        asks.lacks_moved(sum_lacking(&["tool-gateway"]));
        tokio::time::sleep(WAKE_TAKEN).await;
    }
    assert_eq!(
        count.load(Ordering::SeqCst),
        opened,
        "a wake with the sum the end said as it opened costs it no measure"
    );

    // Heard at all, it was said as the node woke the end and not at
    // its next keep.
    keeps(&record, "");
    asks.lacks_moved(sum_lacking(&[]));
    let heard = heard_until(&mut lines, |frame| says_it_lacks(frame, &[])).await;
    let machines = heard
        .iter()
        .filter(|frame| matches!(frame, Frame::Machine(_)))
        .count();
    let since = count.load(Ordering::SeqCst) - opened;
    assert_eq!(
        usize::try_from(since).expect("a count"),
        machines,
        "one measure, of the machine said: {heard:?}"
    );

    let said = count.load(Ordering::SeqCst);
    asks.lacks_moved(sum_lacking(&[]));
    tokio::time::sleep(WAKE_TAKEN).await;
    assert_eq!(
        count.load(Ordering::SeqCst),
        said,
        "woken again with the sum it has said since, it measures nothing"
    );
}

// The keep is the floor: where the record's folder can't be watched
// the node says so once, and what the record comes to say is said
// at each link's next keep, a minute apart, as it was before any
// watch.
#[tokio::test(start_paused = true)]
async fn where_its_record_cant_be_watched_what_a_machine_lacks_is_said_at_the_next_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let door = dir.path().join("door");
    let record = door.join("queue.json");
    let sources = told_of(dir.path(), &record);
    let (_count, asks, mut lines) = kept_link(dir.path(), sources.clone()).await;
    let says_why_none = |frame: &Frame| {
        matches!(frame, Frame::Machine(machine)
            if machine.room.as_ref().is_some_and(|room| room.lacks_unsaid.is_some()))
    };
    heard_until(&mut lines, says_why_none).await;

    // No folder is there to watch, so the watch ends as it is asked.
    lacks_watch::keep(sources, asks).await;
    let line = format!(
        "{} can't be watched, so a change of {} isn't said at once: what a session started \
         here would lack is said at each keep of a link, a minute apart",
        door.display(),
        record.display()
    );
    assert_eq!(
        crate::lines::said_holding("can't be watched"),
        [line],
        "the log is told once that the keep is all there is"
    );

    std::fs::create_dir_all(&door).expect("the folder its record is kept in");
    keeps(&record, "tool-gateway");
    tokio::time::sleep(KEEP_EVERY / 2).await;
    let early = heard_by_now(&mut lines).await;
    assert!(
        !early
            .iter()
            .any(|frame| says_it_lacks(frame, &["tool-gateway"])),
        "nothing wakes the link, so the record's word waits for its keep: {early:?}"
    );
    tokio::time::sleep(KEEP_EVERY).await;
    heard_until(&mut lines, |frame| says_it_lacks(frame, &["tool-gateway"])).await;
}

/// A node of kestrel's that stands in for the real one, as the end
/// of a link another machine dialled asks it.
struct Node {
    /// What each link said as it asked to carry the node's asks.
    carry: mpsc::UnboundedReceiver<Value>,
    /// Where a line goes that the node writes the link carrying its
    /// asks.
    lines: mpsc::UnboundedSender<Value>,
    /// How many times it was asked what it measures its machine to
    /// be.
    measured: Arc<AtomicU64>,
}

/// A node at `socket` that measures its machine from `sources`: it
/// takes a link's asks, and answers what it measures its machine to
/// be. All else it refuses.
fn node_at(socket: &std::path::Path, sources: facts::Sources) -> Node {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (carried, carry) = mpsc::unbounded_channel();
    let (lines, written) = mpsc::unbounded_channel::<Value>();
    let written = Arc::new(tokio::sync::Mutex::new(written));
    let measured = Arc::new(AtomicU64::new(0));
    let asked = Arc::clone(&measured);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (carried, written) = (carried.clone(), Arc::clone(&written));
            let (asked, sources) = (Arc::clone(&asked), sources.clone());
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut heard = BufReader::new(reading).lines();
                let Ok(Some(line)) = heard.next_line().await else {
                    return;
                };
                let reply: Reply = match serde_json::from_str(&line) {
                    Ok(crate::wire::Request::Machine) => {
                        asked.fetch_add(1, Ordering::SeqCst);
                        let machine = facts::measure("kestrel", &sources);
                        Ok(Response::Machine(Box::new(machine)))
                    }
                    Ok(crate::wire::Request::Carry { .. }) => {
                        let said = serde_json::from_str(&line).expect("a line of JSON");
                        let _ = carried.send(said);
                        Ok(Response::Carrying)
                    }
                    _ => Err(format!("not a request this node answers: {line}")),
                };
                let stays = matches!(reply, Ok(Response::Carrying));
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
                if !stays {
                    return;
                }
                // One link carries its asks at a time, which is
                // written each line until it hangs up.
                let mut written = written.lock().await;
                loop {
                    tokio::select! {
                        line = written.recv() => {
                            let Some(line) = line else { break };
                            let _ = writing.write_all(format!("{line}\n").as_bytes()).await;
                        }
                        said = heard.next_line() => {
                            if !matches!(said, Ok(Some(_))) {
                                break;
                            }
                        }
                    }
                }
            });
        }
    });
    Node {
        carry,
        lines,
        measured,
    }
}

/// A stand-in for kestrel's node in `dir`, whose record says a
/// session started there would lack `tool-gateway`, and kestrel's
/// end of a link skiff dialled, run apart from that node as SSH
/// starts it, once it has said so to skiff: the record, the node,
/// what skiff reads of the end, and what the end asked its node to
/// carry.
async fn dialled_by_skiff(dir: &std::path::Path) -> (PathBuf, Node, FarLines, Value) {
    let record = record_in(dir);
    keeps(&record, "tool-gateway");
    let socket = dir.join("node.sock");
    let mut node = node_at(&socket, told_of(dir, &record));
    let hello = Hello {
        facts: true,
        ..realm("skiff").hello()
    };
    // Skiff's writing half is let go: it says no more.
    let (mut lines, _) = greeted("kestrel", dialled_starting(dir, socket), hello).await;
    heard_until(&mut lines, |frame| says_it_lacks(frame, &["tool-gateway"])).await;
    let carry = within_patience(node.carry.recv()).await.flatten();
    let carry = carry.expect("the link asks to carry its node's asks");
    (record, node, lines, carry)
}

// A worker machine started from stopped is dialled by the machine
// that made it and by each worker beside it, and the end of such a
// link runs apart from the node, which wakes nothing there. The
// node writes it a line over the connection that carries its asks,
// where the link said it reads one, and the end weighs the line as
// an end the node keeps weighs a wake.
#[tokio::test(start_paused = true)]
async fn a_dialled_link_says_its_machine_at_once_as_its_node_writes_that_it_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (record, node, mut lines, carry) = dialled_by_skiff(dir.path()).await;
    assert_eq!(
        carry["Carry"]["machine_moved"],
        json!(true),
        "a link of this build says it reads the line: {carry}"
    );

    // Heard at all, it was said as the node wrote the line and not
    // at the link's next keep.
    keeps(&record, "");
    let line = json!({"machine_moved": {"here": null, "lacks_sum": sum_lacking(&[])}});
    (node.lines.send(line.clone())).expect("the node writes its link");
    heard_until(&mut lines, |frame| says_it_lacks(frame, &[])).await;

    let asked = node.measured.load(Ordering::SeqCst);
    node.lines.send(line).expect("the node writes its link");
    tokio::time::sleep(WAKE_TAKEN).await;
    assert_eq!(
        node.measured.load(Ordering::SeqCst),
        asked,
        "written the sum it said last, the end asks its node nothing"
    );
}

// A later node may say a word of whether the person is here that
// this build doesn't know. A line that didn't read ended the
// connection, with every ask and lend it carries: the word is read
// as none, which costs the end one measure.
#[tokio::test(start_paused = true)]
async fn a_dialled_link_reads_a_word_of_here_it_does_not_know_and_its_connection_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (record, mut node, mut lines, _carry) = dialled_by_skiff(dir.path()).await;

    // The word not known first, then one known over the connection
    // that carried it: each with a sum that is another.
    let writes: [(&str, &str, &[&str]); 2] = [
        ("asleep", "", &[]),
        ("here", "tool-gateway", &["tool-gateway"]),
    ];
    for (word, lacks, names) in writes {
        keeps(&record, lacks);
        let line = json!({"machine_moved": {"here": word, "lacks_sum": sum_lacking(names)}});
        node.lines.send(line).expect("the node writes its link");
        heard_until(&mut lines, |frame| says_it_lacks(frame, names)).await;
    }
    assert!(
        node.carry.try_recv().is_err(),
        "the link asked to carry once: the connection that carried the word stands"
    );
}

// The sum is compared for sameness alone, by the node that reads the
// record and by each end that said a machine: two readings that say
// another thing must not sum alike, or a move between them is said
// only at the keep.
#[test]
fn the_sum_of_what_a_machine_lacks_tells_each_reading_from_every_other() {
    let readings = [
        lacks_watch::sum_of(None, None),
        sum_lacking(&[]),
        sum_lacking(&["tool-gateway"]),
        sum_lacking(&["tool-gateway", "github"]),
        sum_lacking(&["github", "tool-gateway"]),
        sum_lacking(&["tool-gatewaygithub"]),
        lacks_watch::sum_of(None, Some("its queue's record isn't there")),
        lacks_watch::sum_of(
            None,
            Some("its queue's record wasn't kept within two minutes"),
        ),
    ];
    let apart: BTreeSet<u64> = readings.iter().copied().collect();
    assert_eq!(
        apart.len(),
        readings.len(),
        "each reading sums to a number of its own: {readings:?}"
    );
    assert_eq!(
        sum_lacking(&["tool-gateway"]),
        readings[2],
        "and the same reading to the same number"
    );
    assert!(
        readings.iter().all(|sum| *sum < 1 << 53),
        "a number any reader of JSON holds whole: {readings:?}"
    );
}
