//! A run fed its asker's input at a node's socket, so what is
//! pasted into a cell on another machine reaches it wherever the
//! cell is. A run's ask says how many bytes follow it and names its
//! command beside them; the lines after carry the bytes and then say
//! they ended.
//! The node holds what comes to that count, feeds the command while
//! it hands on what the command says, closes the command's input
//! only on the end said at the count, and keeps the count, never the
//! bytes, in its record of runs. Each case that says a wrong thing
//! asks in the words of the wire, since no client of this crate's
//! says one.
//!
//! A fed run placed on a machine this node dialled is fed across the
//! link: the same bytes reach the command there, both nodes keep the
//! count, and an asker or a link that goes before the input's end
//! stops the command there, which reads no end. One placed on a
//! machine that dialled this node, whose link here carries no input,
//! is refused in words that name which machine dialled which.

use std::io::{BufRead as _, Write as _};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::carried::{carried, heard, node};
use super::*;
use crate::run::fed;

/// `long` bytes that repeat at no length a piece or a pipe is cut at.
fn input_of(long: usize) -> Vec<u8> {
    (0..long)
        .map(|at| u8::try_from(at % 251).expect("under 256"))
        .collect()
}

/// A run of `script` through `/bin/sh` on `machine`, fed `bytes`
/// bytes of its asker's input.
fn fed_run_of(machine: &str, script: &str, bytes: u64) -> Run {
    let plain = run_of(machine, script);
    fed::asked(plain.work, plain.folder, plain.command, bytes)
}

/// How far an asker of [`fed_through`] came, for the words of a wait
/// that ran out: a red that says only that the run didn't end tells
/// nobody whether the node never answered or the bytes stood still.
#[derive(Default)]
struct Reached {
    /// Whether the node answered the ask.
    answered: AtomicBool,
    /// How many bytes of what the command said were read back.
    out: AtomicUsize,
}

/// Asks the node at `socket` for `run`, feeds it `input` as this
/// crate's own client does, and reads all it says, or why it won't
/// run. Its wait is a [`PATIENCE`] for each MiB fed and one more,
/// since the largest case feeds 4 MiB across two nodes and a link,
/// which a loaded machine is longer over than over a case that
/// feeds none.
async fn fed_through(socket: PathBuf, run: Run, input: Vec<u8>) -> Result<Came, String> {
    let mebibytes = u32::try_from(input.len() / (1024 * 1024)).expect("few");
    let within = PATIENCE * (mebibytes + 1);
    let reached = Arc::new(Reached::default());
    let reaching = Arc::clone(&reached);
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&socket).expect("the client connects");
        client.ask(&Request::Run(run)).expect("the node answers")?;
        reaching.answered.store(true, Ordering::Relaxed);
        client.feed(input).expect("its input is fed");
        let mut came = Came::default();
        while let Some(ran) = client.next_ran().expect("the node says more") {
            match ran {
                Ran::Out(piece) => {
                    came.out.extend(run::bytes(&piece).expect("base64"));
                    reaching.out.store(came.out.len(), Ordering::Relaxed);
                }
                Ran::Err(piece) => came.err.extend(run::bytes(&piece).expect("base64")),
                ended => {
                    came.ended = Some(ended);
                    break;
                }
            }
        }
        Ok(came)
    });
    let ended = tokio::time::timeout(within, asked).await;
    let ended = ended.unwrap_or_else(|_| {
        panic!(
            "the run didn't end within {within:?}: the node answered its ask: {}, and {} bytes \
             of what the command said were read back",
            reached.answered.load(Ordering::Relaxed),
            reached.out.load(Ordering::Relaxed)
        )
    });
    ended.expect("the client asks")
}

/// The record of runs the node at `socket` keeps, once it holds
/// `lines` lines: each end keeps how a run ended once it has handed
/// that on, and nothing says when, so this looks again every few
/// milliseconds.
async fn kept(socket: &Path, lines: usize) -> (String, Vec<Value>) {
    let record = socket.with_file_name("runs.jsonl");
    tokio::time::timeout(PATIENCE, async {
        loop {
            let kept = fs::read_to_string(&record).unwrap_or_default();
            if kept.lines().count() >= lines {
                let read = (kept.lines())
                    .map(|line| serde_json::from_str(line).expect("a line is JSON"))
                    .collect();
                break (kept, read);
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the record is kept in time")
}

// No end waits to write while it has something to read: 4 MiB and
// more go through `cat` and come back the same, on one machine. `cat`
// says each byte back as it reads it, so a node that read its asker's
// whole input before it wrote what the command said would stand
// still, and so would a client that wrote it all before it read. The
// record's first line says how many bytes the ask said and its last
// how many reached the command's step, and the record holds none of
// them.
#[tokio::test]
async fn a_run_fed_at_a_nodes_socket_reads_its_askers_input_whole_and_is_kept_by_its_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let input = input_of(4 * 1024 * 1024 + 3);
    let long = input.len() as u64;
    let came = fed_through(
        socket.clone(),
        fed_run_of("skiff", "cat", long),
        input.clone(),
    )
    .await
    .expect("it runs here");
    let err = String::from_utf8_lossy(&came.err);
    assert_eq!(came.ended, Some(Ran::Exited(0)), "it read its end: {err}");
    assert_eq!(came.out.len(), input.len(), "every byte came back: {err}");
    assert!(came.out == input, "and each as it was sent");
    let (record, lines) = kept(&socket, 2).await;
    assert_eq!(
        lines[0]["input"],
        json!(long),
        "its start says how many bytes its ask said: {}",
        lines[0]
    );
    assert_eq!(
        lines[0]["command"],
        json!(["/bin/sh", "-c", "cat"]),
        "and the command it was fed for, as any run's"
    );
    assert_eq!(
        lines[1]["input"],
        json!(long),
        "its end says how many reached the command: {}",
        lines[1]
    );
    assert!(
        record.len() < 4096,
        "the record holds the count and never the bytes: {} bytes of record",
        record.len()
    );
    let (stop, node) = running;
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

#[tokio::test]
async fn a_run_fed_no_bytes_reads_its_end_and_a_run_that_isnt_fed_is_kept_with_no_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let fed = fed_run_of("skiff", "cat; echo read", 0);
    let came = fed_through(socket.clone(), fed, Vec::new())
        .await
        .expect("it runs here");
    assert_eq!(came.out, b"read\n", "its input is empty, and ended");
    let unfed = run_through(socket.clone(), run_of("skiff", "cat; echo read"))
        .await
        .expect("it runs here");
    assert_eq!(unfed.out, b"read\n", "as a run that isn't fed reads");
    let (_, lines) = kept(&socket, 4).await;
    let counts: Vec<&Value> = lines.iter().map(|line| &line["input"]).collect();
    assert_eq!(
        counts,
        [&json!(0), &json!(0), &Value::Null, &Value::Null],
        "a fed run's two lines say its count, and no other run's say one"
    );
}

/// An asker at a node's socket that says each line as it is told to.
struct Asker {
    said: io::BufReader<UnixStream>,
    says: UnixStream,
}

impl Asker {
    /// Asks the node at `socket` the line `ask`, and its first answer.
    fn asks(socket: &Path, ask: &Value) -> (Self, Value) {
        let says = UnixStream::connect(socket).expect("the node is reached");
        says.set_read_timeout(Some(PATIENCE))
            .expect("a wait is set");
        let said = io::BufReader::new(says.try_clone().expect("its other half"));
        let mut asker = Self { said, says };
        asker.says(&ask.to_string());
        let first = asker.hears().expect("the node answers");
        (asker, first)
    }

    /// Says `line`, whole.
    fn says(&mut self, line: &str) {
        writeln!(self.says, "{line}").expect("the line is written");
    }

    /// Says a piece carrying `bytes`.
    fn feeds(&mut self, bytes: &[u8]) {
        self.says(&json!({"Piece": STANDARD.encode(bytes)}).to_string());
    }

    /// The next line the node says, or nothing once it hung up.
    fn hears(&mut self) -> Option<Value> {
        let mut line = String::new();
        let read = self.said.read_line(&mut line).expect("a line is read");
        (read > 0).then(|| serde_json::from_str(&line).expect("a line in JSON"))
    }
}

/// What the node at `socket` says of a run of `script` asked to be
/// fed `bytes` bytes, once it runs, to an asker that then does as
/// `does` has it: each line it says after, to its hang-up.
async fn said_to(
    socket: &Path,
    (script, bytes): (&str, u64),
    does: impl FnOnce(&mut Asker) + Send + 'static,
) -> Vec<Value> {
    let ask = json!({"Run": fed_run_of("skiff", script, bytes)});
    said_of(socket, (ask, "skiff"), does).await
}

/// What the node at `socket` says of `ask`, a fed run, once
/// `machine` runs it, to an asker that then does as `does` has it:
/// each line it says after, to its hang-up.
async fn said_of(
    socket: &Path,
    (ask, machine): (Value, &'static str),
    does: impl FnOnce(&mut Asker) + Send + 'static,
) -> Vec<Value> {
    let socket = socket.to_owned();
    let asking = tokio::task::spawn_blocking(move || {
        let (mut asker, first) = Asker::asks(&socket, &ask);
        assert_eq!(
            first,
            json!({"Ok": {"Running": {"machine": machine}}}),
            "it runs"
        );
        does(&mut asker);
        std::iter::from_fn(|| asker.hears()).collect()
    });
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the node hangs up in time")
        .expect("the asker asks")
}

/// The one line `said` holds, a run stopped for `why`.
fn stopped_for(why: &str) -> Vec<Value> {
    let tells = crate::acts::TELLS;
    vec![json!({"Failed": format!("the run was stopped: {why}: {tells}")})]
}

// The second term: an end said before the count, bytes past it, and
// a line that is no piece each stop the command, and its asker is
// told why. The command would say `read` had it read an end.
#[tokio::test]
async fn input_that_isnt_as_its_ask_said_stops_the_run_and_its_asker_is_told_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let reads = "cat > /dev/null; echo read";
    let short = said_to(&socket, (reads, 10), |asker| {
        asker.feeds(b"four");
        asker.says("\"End\"");
    });
    assert_eq!(
        short.await,
        stopped_for("its input was said to end at 4 bytes, short of the 10 its ask said"),
        "an end said short of the count"
    );
    let long = said_to(&socket, (reads, 3), |asker| asker.feeds(b"four"));
    assert_eq!(
        long.await,
        stopped_for("its input ran past the 3 bytes its ask said"),
        "bytes past the count"
    );
    let other = said_to(&socket, (reads, 3), |asker| asker.says("\"Machine\""));
    assert_eq!(
        other.await,
        stopped_for("a line after its ask is neither a piece of its input nor its end"),
        "a line that is neither"
    );
    let most = fed::LINE_MOST;
    let endless = said_to(&socket, (reads, 3), move |asker| {
        // No line's end is said: the node reads no further than a
        // line's most to find one.
        let line = vec![b'a'; most + 1];
        asker.says.write_all(&line).expect("it is written");
    });
    assert_eq!(
        endless.await,
        stopped_for(&format!(
            "a line of its input is past {most} bytes, the most one that carries a piece is"
        )),
        "a line past the most one is read to"
    );
}

// An asker that hangs up before it said its input ended stops the
// run, as one that hangs up stops any: its record says so and how
// many bytes had reached the command, and the command read no end.
#[tokio::test]
async fn an_asker_that_hangs_up_before_its_input_ended_stops_the_command_which_reads_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let read_its_end = dir.path().join("read-its-end");
    let script = format!("cat > /dev/null; : > '{}'", read_its_end.display());
    let said = said_to(&socket, (&script, 10), |asker| {
        asker.feeds(b"four");
        // Its writing half alone, so what the node says is still read.
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    assert_eq!(said.await, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&socket, 2).await;
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its asker let go"}),
        "the run is kept as stopped: {}",
        lines[1]
    );
    assert_eq!(
        lines[1]["input"],
        json!(4),
        "with how much of its input had gone on: {}",
        lines[1]
    );
    assert!(
        !read_its_end.exists(),
        "the command read an end its asker never said"
    );
}

// A command that reads none of its input leaves its pipe full, and
// the pieces behind it waiting at the node. The node reads on all
// the same, so it hears its asker hang up and stops the run then,
// not once the command reads on or says something.
#[tokio::test]
async fn an_asker_that_hangs_up_while_the_command_reads_nothing_stops_it_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let input = input_of(1024 * 1024);
    let long = input.len() as u64;
    let said = said_to(&socket, ("exec sleep 600", long), move |asker| {
        for piece in input.chunks(run::PIECE) {
            asker.feeds(piece);
        }
        asker.says("\"End\"");
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    assert_eq!(said.await, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&socket, 2).await;
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its asker let go"}),
        "the run is kept as stopped, long before it would have ended: {}",
        lines[1]
    );
}

/// What the node at `socket` answers the line `ask`, a run it starts
/// nothing for.
async fn refused(socket: &Path, ask: Value) -> Value {
    let socket = socket.to_owned();
    let asking = tokio::task::spawn_blocking(move || Asker::asks(&socket, &ask).1);
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the node answers in time")
        .expect("the asker asks")
}

#[tokio::test]
async fn a_fed_run_that_names_an_act_a_second_command_or_too_many_bytes_starts_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let tells = crate::acts::TELLS;
    let fed = json!(fed_run_of("skiff", "cat", 4));
    let mut acts = fed.clone();
    acts["act"] = json!({"name": "says-so"});
    assert_eq!(
        refused(&socket, json!({"Run": acts})).await,
        json!({"Err": format!("an act takes no input, so nothing was started: {tells}")}),
        "an act is fed nothing"
    );
    let mut two = fed.clone();
    two["command"] = json!(["true"]);
    assert_eq!(
        refused(&socket, json!({"Run": two})).await,
        json!({"Err": format!(
            "a run that is fed names one command, beside its input, and this names another \
             of its own too, so nothing was started: {tells}"
        )}),
        "a command beside the one it is fed for"
    );
    let mut many = fed.clone();
    many["fed"]["bytes"] = json!(16_777_217);
    assert_eq!(
        refused(&socket, json!({"Run": many})).await,
        json!({"Err": format!(
            "its input is 16777217 bytes, and a run is fed 16777216 at most, so nothing was \
             started: {tells}"
        )}),
        "more bytes than a run is fed"
    );
    let mut none = fed;
    none["fed"]["command"] = json!([]);
    assert_eq!(
        refused(&socket, json!({"Run": none})).await,
        json!({"Err": "nothing to run: name a command"}),
        "no command to feed"
    );
    let record = fs::read_to_string(socket.with_file_name("runs.jsonl"));
    assert_eq!(
        record.ok(),
        None,
        "nothing was started, so the record of runs was never made"
    );
}

// A run that says it came from another machine is what a link's end
// asks its node at this socket. Until a link carried a run's input
// such a run was refused where it was fed; it is fed now as any
// asked here.
#[tokio::test]
async fn a_fed_run_that_says_it_came_from_another_machine_is_fed_as_any_asked_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let mut came = json!(fed_run_of("skiff", "cat", 4));
    came["from"] = json!("kestrel");
    let said = said_of(&socket, (json!({"Run": came}), "skiff"), |asker| {
        asker.feeds(b"four");
        asker.says("\"End\"");
    });
    assert_eq!(
        said.await,
        [
            json!({"Out": STANDARD.encode(b"four")}),
            json!({"Exited": 0})
        ],
        "it read its input whole, and its end"
    );
}

/// The folder each machine of [`linked_to_kestrel`] keeps in `dir`,
/// by its socket.
fn socket_of(dir: &Path, machine: &str) -> PathBuf {
    dir.join(machine).join("work.sock")
}

// The same where the cell is on a machine this node dialled: the
// input crosses the link a piece at a time, and 4 MiB and more
// through `cat` on kestrel, asked of skiff, come back the same, so
// no end of the link and neither node waits to write while it has
// something to read. Each node keeps the count in its own record,
// and no byte.
#[tokio::test]
async fn a_fed_run_placed_on_a_machine_this_node_dialled_is_fed_across_the_link_and_kept_by_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, nodes) = linked_to_kestrel(dir.path(), true).await;
    let input = input_of(4 * 1024 * 1024 + 3);
    let long = input.len() as u64;
    let came = fed_through(
        near_socket,
        fed_run_of("kestrel", "cat", long),
        input.clone(),
    )
    .await
    .expect("it runs on kestrel");
    let err = String::from_utf8_lossy(&came.err);
    assert_eq!(came.ended, Some(Ran::Exited(0)), "it read its end: {err}");
    assert_eq!(came.out.len(), input.len(), "every byte came back: {err}");
    assert!(came.out == input, "and each as it was sent");
    for machine in ["skiff", "kestrel"] {
        let (record, lines) = kept(&socket_of(dir.path(), machine), 2).await;
        assert_eq!(
            lines[0]["input"],
            json!(long),
            "{machine}'s start says how many bytes its ask said: {}",
            lines[0]
        );
        assert_eq!(
            lines[1]["input"],
            json!(long),
            "{machine}'s end says how many went on: {}",
            lines[1]
        );
        assert!(
            record.len() < 4096,
            "{machine}'s record holds the count and never the bytes: {} bytes of record",
            record.len()
        );
    }
    stop(nodes).await;
}

/// A script that reads four bytes of its input, says `got`, reads
/// the rest and then leaves the file `read_its_end`: what it does
/// only once it read an end.
fn says_got_then_reads_on(read_its_end: &Path) -> String {
    format!(
        "head -c 4 > /dev/null; echo got; cat > /dev/null; : > '{}'",
        read_its_end.display()
    )
}

/// What a command says as it writes `got` and a line's end.
fn got() -> Value {
    json!({"Out": STANDARD.encode(b"got\n")})
}

// An asker that hangs up on its own node before its input ended
// stops the command on the other machine, as one that hangs up
// stops any run there, and the command reads no end. It hangs up
// only once the command said it read what was sent, so the piece
// had crossed and kestrel's record says how much.
#[tokio::test]
async fn an_asker_that_hangs_up_before_its_input_ended_stops_the_command_on_the_other_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, nodes) = linked_to_kestrel(dir.path(), true).await;
    let read_its_end = dir.path().join("read-its-end");
    let script = says_got_then_reads_on(&read_its_end);
    let ask = json!({"Run": fed_run_of("kestrel", &script, 10)});
    let said = said_of(&near_socket, (ask, "kestrel"), |asker| {
        asker.feeds(b"four");
        assert_eq!(asker.hears(), Some(got()), "the piece reached the command");
        // Its writing half alone, so what the node says is still read.
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    assert_eq!(said.await, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&socket_of(dir.path(), "kestrel"), 2).await;
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its asker let go"}),
        "kestrel keeps the run as stopped: {}",
        lines[1]
    );
    assert_eq!(
        lines[1]["input"],
        json!(4),
        "with how much of its input had reached the command: {}",
        lines[1]
    );
    assert!(
        !read_its_end.exists(),
        "the command read an end its asker never said"
    );
    stop(nodes).await;
}

// A link that drops while a run is fed stops the command on the
// other machine, which reads no end. The link drops here as skiff's
// node stops, once the command said it read what had crossed.
#[tokio::test]
async fn a_link_that_drops_while_a_run_is_fed_stops_the_command_which_reads_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, [near, far]) = linked_to_kestrel(dir.path(), true).await;
    let read_its_end = dir.path().join("read-its-end");
    let script = says_got_then_reads_on(&read_its_end);
    let ask = json!({"Run": fed_run_of("kestrel", &script, 10)});
    let (reached, crossed) = tokio::sync::oneshot::channel();
    let (looked, looking) = std::sync::mpsc::channel::<()>();
    let said = said_of(&near_socket, (ask, "kestrel"), move |asker| {
        asker.feeds(b"four");
        assert_eq!(asker.hears(), Some(got()), "the piece reached the command");
        // The case stops skiff's node on this word, and what that
        // node says as it stops is none of this case's to read.
        let _ = reached.send(());
        let _ = looking.recv_timeout(PATIENCE);
        // Skiff's node has stopped by now, so the far end of this
        // socket may have closed first: a Mac answers a shutdown
        // then as not connected, where Linux answers nothing, and
        // the asker has let go either way.
        let let_go = (asker.says.shutdown(std::net::Shutdown::Both)).map_err(|why| why.kind());
        assert!(
            matches!(let_go, Ok(()) | Err(io::ErrorKind::NotConnected)),
            "it lets go: {let_go:?}"
        );
    });
    let looks = async {
        tokio::time::timeout(PATIENCE, crossed)
            .await
            .expect("the piece crosses in time")
            .expect("the asker says so");
        let (stop_near, near) = near;
        drop(stop_near);
        let stopped = tokio::time::timeout(PATIENCE, near).await;
        assert!(
            matches!(stopped, Ok(Ok(Ok(())))),
            "skiff's node stops, and its link with it: {stopped:?}"
        );
        let (_, lines) = kept(&socket_of(dir.path(), "kestrel"), 2).await;
        assert_eq!(
            lines[1]["ended"],
            json!({"Stopped": "its asker let go"}),
            "kestrel keeps the run as stopped: {}",
            lines[1]
        );
        assert!(
            !read_its_end.exists(),
            "the command read an end nobody said"
        );
        let _ = looked.send(());
    };
    tokio::join!(said, looks);
    let (stop_far, far) = far;
    drop(stop_far);
    let stopped = tokio::time::timeout(PATIENCE, far).await;
    assert!(
        matches!(stopped, Ok(Ok(Ok(())))),
        "kestrel's node stops cleanly: {stopped:?}"
    );
}

// The node's end of a link another machine dialled answers a fed run
// itself where that link's process didn't say it carries a run's
// input, in words that name neither machine. What the node makes of
// them for the run's asker names both: the one that dialled, and
// this one as where the link's process runs. Whoever keeps each goes
// by which is which, and the link is handed nothing of the run. The
// run is asked as the node asks one it placed on tern, by no socket:
// no case here has a realm that places a run on a machine that
// dialled in.
#[tokio::test]
async fn a_fed_run_for_a_machine_whose_link_here_carries_no_input_names_who_dialled_whom() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let older = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let run = fed_run_of("tern", "cat", 3);
    let (_feeder, pieces) = fed::pieces();
    let asking = run_asked::afar(&shared.asks, ("tern", "skiff"), run, Some(pieces));
    let answered = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link that carries no input was handed {handed}"),
        answered = asking => answered.map(drop),
    };
    assert_eq!(
        answered,
        Err(format!(
            "the link tern dialled to skiff is run on skiff by a build from before one fed a \
             run over a link another machine dialled, so nothing was started and none of its \
             input was sent: what mends it is what starts tern's link on skiff running a \
             build that feeds such a run, which is for whoever keeps skiff to bring about; a \
             link that sees its build replaced ends by itself and tern dials again unasked, \
             and where this is still answered then, tern dialling skiff again is for whoever \
             keeps tern; asking the run again changes nothing until then: {}",
            crate::acts::TELLS
        )),
        "the asker reads tern as the machine that dialled and skiff as where its link runs"
    );
}

/// Skiff's node linked to a kestrel whose node is the case's own:
/// skiff's socket, its node, and the socket kestrel's end of the
/// link hands a run to, which answers only what the case does.
async fn linked_to_a_kestrel_the_case_answers(dir: &Path) -> (PathBuf, Running, UnixListener) {
    let far_socket = socket_of(dir, "kestrel");
    let near_socket = socket_of(dir, "skiff");
    fs::create_dir_all(dir.join("kestrel")).expect("kestrel's folder is made");
    let kestrels = UnixListener::bind(&far_socket).expect("kestrel's socket is held");
    let near_store = Memory::default();
    let dial = Piped {
        machine: "kestrel",
        store: Memory::default(),
        socket: far_socket,
        held: dir.join("held"),
        proven: true,
        asks_back: false,
        shares: None,
    };
    let near = super::node(&near_store, "skiff", vec![dial], None, &near_socket);
    known_to(&near_store, "kestrel").await;
    asks_as_person(&near_socket);
    (near_socket, near, kestrels)
}

// A record ends with the bytes that went on from its node, and a
// piece goes on to a link only against the far end's word that it
// takes one. Kestrel's node here is a socket the case holds, which
// reads the run's ask and answers nothing, so kestrel's end of the
// link never says that word: the piece its asker gave waits at
// skiff's node, and the record its asker's hang-up ends counts none
// of it.
#[tokio::test]
async fn a_piece_no_far_end_said_it_takes_is_none_of_the_count_a_record_ends_with() {
    use tokio::io::AsyncBufReadExt as _;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (near_socket, near, kestrels) = linked_to_a_kestrel_the_case_answers(dir.path()).await;
    let ask = json!({"Run": fed_run_of("kestrel", "cat", 10)});
    let (handed, hands) = std::sync::mpsc::channel::<()>();
    let said = said_of(&near_socket, (ask, "kestrel"), move |asker| {
        // Only once kestrel's node was handed the run, so its end
        // of the link could have said it takes a piece.
        (hands.recv_timeout(PATIENCE)).expect("kestrel's node is handed the run");
        asker.feeds(b"four");
        (asker.says.shutdown(std::net::Shutdown::Write)).expect("it hangs up");
    });
    let holds = async {
        let asked = tokio::time::timeout(PATIENCE, kestrels.accept()).await;
        let (asked, _) = asked
            .expect("kestrel's end reaches its node in time")
            .expect("it connects");
        let mut lines = BufReader::new(asked).lines();
        let line = tokio::time::timeout(PATIENCE, lines.next_line()).await;
        let line = line
            .expect("kestrel's end asks in time")
            .expect("a line is read")
            .unwrap_or_default();
        let run: Value = serde_json::from_str(&line).expect("an ask in JSON");
        assert!(
            run["Run"]["fed"].is_object(),
            "kestrel's node is asked the fed run: {run}"
        );
        handed.send(()).expect("the asker waits on this");
        // Held open and unanswered until the case ends.
        lines
    };
    let (said, _unanswered) = tokio::join!(said, holds);
    assert_eq!(said, Vec::<Value>::new(), "it is told nothing more");
    let (_, lines) = kept(&near_socket, 2).await;
    assert_eq!(
        lines[0]["input"],
        json!(10),
        "skiff's start says how many bytes its ask said: {}",
        lines[0]
    );
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its asker let go"}),
        "skiff keeps the run as stopped: {}",
        lines[1]
    );
    assert_eq!(
        lines[1]["input"],
        json!(0),
        "a piece that waited on the far end's word went on to no link: {}",
        lines[1]
    );
    let (stop_near, near) = near;
    drop(stop_near);
    let stopped = tokio::time::timeout(PATIENCE, near).await;
    assert!(
        matches!(stopped, Ok(Ok(Ok(())))),
        "skiff's node stops cleanly: {stopped:?}"
    );
}
