//! The cases of the networks a node guards as the command reads them:
//! what a command and a link's dialled end each read of their node's
//! answer, of what answers as another account, and of no answer. A
//! module of the command's cases of its own node, whose helpers they
//! share.

use super::*;

/// The one line an asker puts for the networks its node guards.
const GUARDED_ASKED: &str = "{\"Guarded\":{}}\n";

// A lead's ruling of 11 December 2026: which networks are
// guarded is the word of the node of whoever judges a machine,
// which a process apart from its node asks at its socket. Our
// council on the first cut of that change (000001 of that day,
// F1, F10 and F14): nothing held that an asker reads what its
// node answers.
#[test]
fn a_command_and_a_dialled_end_each_read_the_networks_their_node_answers_in_its_order() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
    let (socket, heard) = answering(dir.path(), answer);

    let [command, end] = guarded_read(&socket, accounts().0);

    let said = ["moorage".to_owned(), "basin".to_owned()];
    assert_eq!(
        command.said(),
        said,
        "a command reads what its node answers, or the stand-in was four seconds answering"
    );
    assert_eq!(
        end.said(),
        said,
        "and so does a dialled end run as its node is, or the stand-in was four seconds answering"
    );
    let asked = Some(GUARDED_ASKED.to_owned());
    assert_eq!(
        heard_until_now(&socket, &heard),
        [asked.clone(), asked],
        "each on a connection of its own, asking the one line"
    );
}

// Our council 000017: no answer and an answer that names none read
// alike as a list of networks, and judge opposite ways, so each
// case here that reads no answer holds that none was read.
#[test]
fn a_dialled_end_asks_nothing_of_what_answers_as_another_account_and_reads_no_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
    let (socket, heard) = answering(dir.path(), answer);

    let [command, end] = guarded_read(&socket, accounts().1);

    assert!(
        !end.answered(),
        "the end reads no answer of another account's"
    );
    assert_eq!(
        command.said().len(),
        2,
        "where a command, which judges none, read two, or the stand-in was four seconds answering"
    );
    assert_eq!(
        heard_until_now(&socket, &heard),
        [Some(GUARDED_ASKED.to_owned()), None],
        "the command asked its line, and the end connected and asked nothing"
    );
}

#[test]
fn an_asker_reads_a_refusal_another_answer_a_hang_up_and_no_node_as_no_answer() {
    let none = |socket: &Path| {
        let read = guarded_read(socket, accounts().0);
        read.iter().all(|read| !read.answered())
    };
    let asked = Some(GUARDED_ASKED.to_owned());
    for (what, answer) in [
        (
            "refused",
            r#"{"Err":"not a request: unknown variant `Guarded`, expected one of"}"#,
        ),
        ("answered something else", r#"{"Ok":"Present"}"#),
        ("answered a line that is no answer", "moorage"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (socket, heard) = answering(dir.path(), answer);
        assert!(none(&socket), "{what}");
        assert_eq!(
            heard_until_now(&socket, &heard),
            [asked.clone(), asked.clone()],
            "{what}: each asked the one line, once"
        );
    }

    let silent = tempfile::tempdir().expect("a temporary folder");
    let (socket, heard) = hearing(silent.path());
    assert!(none(&socket), "hung up on");
    assert_eq!(
        heard_until_now(&socket, &heard),
        [asked.clone(), asked],
        "and one that hangs up unanswering was asked it by each, once"
    );

    let nowhere = silent.path().join("no-node.sock");
    assert!(none(&nowhere), "where nothing serves at the socket");
}

// Our council 000014 of 12 December 2026: a dialled end's ask ran
// once, on the command's own thread before a runtime was made. An
// end that asks again puts the ask on a thread its runtime sets
// apart, and nothing held that it reads its node from there. It is
// put so here twice, on a runtime of one thread as a link's is.
#[test]
fn a_dialled_ends_ask_reads_its_node_from_a_thread_a_runtime_sets_apart() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
    let (socket, heard) = answering(dir.path(), answer);
    let (account, asked_at) = (accounts().0, socket.clone());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of one thread");

    let read = runtime.block_on(async move {
        let mut read = Vec::new();
        for _ in 0..2 {
            let socket = asked_at.clone();
            let ask = move || super::super::super::guarded_by_its_node(&socket, account, PATIENCE);
            let apart = tokio::task::spawn_blocking(ask).await;
            read.push(apart.ok().map(|guarded| guarded.said().to_vec()));
        }
        read
    });

    let said = Some(vec!["moorage".to_owned(), "basin".to_owned()]);
    assert_eq!(
        read,
        [said.clone(), said],
        "each ask put apart reads what its node answers, or the stand-in was four seconds answering"
    );
    let asked = Some(GUARDED_ASKED.to_owned());
    assert_eq!(
        heard_until_now(&socket, &heard),
        [asked.clone(), asked],
        "each on a connection of its own, asking the one line"
    );
}

/// A socket under `dir`, made this account's alone as a node's
/// folder is, where what listens takes no connection and has place
/// for none waiting: its queue holds one, which is made here and
/// kept with the listener for as long as what this gives stands.
fn taking_none(dir: &Path) -> (PathBuf, impl Sized) {
    use rustix::net::{AddressFamily, SocketAddrUnix, SocketType};
    use std::os::unix::fs::PermissionsExt as _;

    let alone = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(dir, alone).expect("a folder of its own");
    let socket = dir.join("node.sock");
    let listener =
        rustix::net::socket(AddressFamily::UNIX, SocketType::STREAM, None).expect("a socket");
    let named = SocketAddrUnix::new(&socket).expect("a path a socket can be named by");
    rustix::net::bind(&listener, &named).expect("the socket is named");
    rustix::net::listen(&listener, 0).expect("it listens");
    let waits = UnixStream::connect(&socket).expect("the one connection its queue holds");
    (socket, (listener, waits))
}

// What listens at a node's socket may take no connection, its queue
// full: a node stopped where it stands, or one too busy to take
// any. On Linux a connect there waits for as long as that lasts:
// unbounded, the ask of the networks a node guards never ends, a
// command's or a dialled end's, and a link's end holds every ask
// after that one. Each of the two asks gives up on its connect as
// it does on an answer, and reads that no node answered. A Mac
// refuses such a connect at once, and reads the same.
#[test]
fn an_ask_gives_up_on_a_node_that_takes_no_connection_and_reads_no_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _full) = taking_none(dir.path());
    let brief = std::time::Duration::from_millis(200);
    let (says, read) = std::sync::mpsc::channel();
    let (account, asked_at, saying) = (accounts().0, socket.clone(), says.clone());
    std::thread::spawn(move || {
        let end = super::super::super::guarded_by_its_node(&asked_at, account, brief);
        let _ = saying.send(("a dialled end", end));
    });
    std::thread::spawn(move || {
        let command = super::super::super::guarded_by(&socket);
        let _ = says.send(("a command", command));
    });

    for _ in 0..2 {
        let (who, guarded) = read
            .recv_timeout(PATIENCE)
            .expect("each ask ends, though what listens takes no connection");
        assert!(
            !guarded.answered(),
            "{who} reads no answer of a node that takes no connection"
        );
    }
}
