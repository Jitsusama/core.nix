//! What a session is told where the node on its machine runs as
//! another account, so it has no node socket and asks through the
//! worker socket that node named to it: an act that socket doesn't
//! take is refused before anything is asked, in words that say whose
//! the node is and what works from there, and an act it takes is
//! asked of it as before.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The code a refusal ends with, by core.nix's terminal kit's table.
const REFUSED: i32 = 77;

/// The code a run ends with where no node answers, by the same table.
const UNAVAILABLE: i32 = 69;

/// A home whose node, were there one, would go by `skiff`: the name
/// a node records for every command on its machine to read.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    let state = home.path().join("s/mycelium");
    fs::create_dir_all(&state).expect("the state folder");
    fs::write(state.join("machine"), "skiff\n").expect("the machine's name");
    home
}

/// Where a worker socket of another account's would stand: a name no
/// file bears, in a folder another account than the one running the
/// tests holds, which is how the command reads whose a socket that
/// isn't there is. The test's account can make no socket that is
/// another's, so none stands there.
fn anothers(home: &Path) -> PathBuf {
    let me = fs::metadata(home).expect("the home's facts").uid();
    let folder = ["/", "/nix/store", "/etc", "/usr"]
        .into_iter()
        .map(Path::new)
        .find(|folder| fs::metadata(folder).is_ok_and(|facts| facts.uid() != me));
    let Some(folder) = folder else {
        panic!(
            "account {me} holds each of /, /nix/store, /etc and /usr that is here, so no \
             folder stands for another account's: these cases run as an account that \
             isn't the system's own"
        )
    };
    folder.join("no-node-of-this-account.sock")
}

/// `mycelium` asked `words` of the realm `work` under `home`, where no
/// node's socket is, told the worker socket at `worker` and that it
/// is held in `realm`, as a node tells each program it holds.
fn told(home: &Path, worker: &Path, realm: &str, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work"])
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", realm)
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// `mycelium` asked `words` as [`told`] asks them, held in the realm
/// it asks of.
fn asked(home: &Path, worker: &Path, words: &[&str]) -> Output {
    told(home, worker, "work", words)
}

/// What `ran` said on stderr.
fn said(ran: &Output) -> String {
    String::from_utf8(ran.stderr.clone()).expect("stderr is text")
}

/// The refusal of `word`, an act a node alone does, told the worker
/// socket at `worker`: the sentence every such refusal opens with.
fn whose(word: &str, worker: &Path) -> String {
    format!(
        "mycelium: `mycelium {word}` is asked of a node by the account that runs it, and \
         no node on skiff runs as the account that asked: its node is another account's, \
         and a session there asks it through the worker socket at {}, which takes no such \
         ask.",
        worker.display()
    )
}

// A read the worker socket takes is asked of it whoever holds it:
// where nothing answers there it fails on that socket, named by its
// path, and is refused nothing.
#[test]
fn a_read_the_worker_socket_takes_is_asked_of_it_and_refused_nothing() {
    let home = home();
    let worker = anothers(home.path());
    let ran = asked(home.path(), &worker, &["sessions"]);
    let stderr = said(&ran);
    assert!(
        stderr.starts_with(&format!(
            "mycelium: no node answers at {}: ",
            worker.display()
        )),
        "`sessions` is asked of the worker socket it was told: {stderr}"
    );
    assert_ne!(
        ran.status.code(),
        Some(REFUSED),
        "`sessions` ends as a run that failed, not as one refused: {stderr}"
    );
}

// What a session does through the worker socket, or with no node at
// all, goes on as it did where the node is another account's: a read
// of the machines and of one hold, the end of its own
// hold, a join of a hold by its id, its cells and their networks,
// and a judgement of the placements and of the timings its machine
// keeps, each read from that machine's own lines. None is told
// whose the node is, and none ends as refused. The list of its holds
// is asked apart, below, by either word it goes by: named a worker
// socket it runs in a hold, so a list of none can't end as one that
// says nothing is held.
#[test]
fn what_a_session_does_without_a_nodes_socket_is_refused_nothing() {
    let home = home();
    let worker = anothers(home.path());
    for words in [
        &["machines"][..],
        &["holds", "7bf12940"][..],
        &["holds", "self", "end"][..],
        &["attach", "7bf12940"][..],
        &["cells"][..],
        &["networks"][..],
        &["placements", "--hours", "1"][..],
        &["timings", "--hours", "1"][..],
    ] {
        let ran = asked(home.path(), &worker, words);
        let stderr = said(&ran);
        assert!(
            !stderr.contains("another account's"),
            "{words:?} is told nothing of whose the node is: {stderr}"
        );
        assert_ne!(
            ran.status.code(),
            Some(REFUSED),
            "{words:?} doesn't end as refused: {stderr}"
        );
    }
}

// A process named a worker socket runs in a hold. Where nothing
// answers at that socket and its own account holds none, a list of
// nothing that ended well would say nothing is held, falsely: the
// list ends as refused, saying that the hold it runs in wasn't
// read, and still nothing of whose the node is.
#[test]
fn a_list_of_holds_where_no_node_answers_and_none_is_held_ends_refused() {
    let home = home();
    let worker = anothers(home.path());
    for word in ["holds", "held"] {
        let ran = asked(home.path(), &worker, &[word]);
        let stderr = said(&ran);
        assert_eq!(
            ran.status.code(),
            Some(REFUSED),
            "`{word}` ends as refused where the hold it runs in wasn't read and none is \
             held: {stderr}"
        );
        assert!(
            stderr.starts_with("mycelium: the hold this runs in wasn't read of its node: "),
            "`{word}` says the hold it runs in wasn't read, and why: {stderr}"
        );
        assert!(
            !stderr.contains("another account's"),
            "`{word}` is told nothing of whose the node is: {stderr}"
        );
        assert!(
            ran.stdout.is_empty(),
            "`{word}` lists nothing: {}",
            String::from_utf8_lossy(&ran.stdout)
        );
    }
}

// A worker socket the asker's own account holds is its own node's,
// which is then only stopped or starting: an act a node alone does
// is asked of that node's socket as it was, and fails on no node
// answering there, which is what is true. So does one whose holder
// can't be told, its folder not there either: nothing says the node
// is another's.
#[test]
fn an_act_asked_where_the_node_is_the_askers_own_is_asked_of_its_socket() {
    let home = home();
    let worker = home.path().join("r/worker.sock");
    for whose in ["nobody's that can be told", "the asker's own"] {
        let ran = asked(home.path(), &worker, &["starts"]);
        let stderr = said(&ran);
        assert!(
            stderr.starts_with(&format!(
                "mycelium: no node answers at {}: ",
                home.path().join("r/mycelium/work.sock").display()
            )),
            "`starts` isn't asked of the node's own socket where the worker socket is \
             {whose}: {stderr}"
        );
        assert_ne!(
            ran.status.code(),
            Some(REFUSED),
            "`starts` ends as refused where the worker socket is {whose}: {stderr}"
        );
        // The folder a socket not there is read by, the asker's own
        // from here on.
        fs::create_dir_all(home.path().join("r")).expect("the folder the socket stands in");
    }
}

// An act only a node does would be asked of the node's socket, which
// a session of another account never has, and fail on no node
// answering at a path it was never to ask. It is refused whole, by
// each word of the command down to its last, with nothing asked and
// nothing printed, whichever realm the session is told it is held
// in: the node is no more its own in another.
#[test]
fn an_act_a_node_alone_does_is_refused_saying_whose_the_node_is() {
    let home = home();
    let worker = anothers(home.path());
    for (words, word, realm) in [
        (&["business"][..], "business", "work"),
        (&["business"][..], "business", "home"),
        (
            &[
                "forge",
                "push",
                "--repo",
                "mycelium",
                "--branch",
                "agents/kestrel-fix",
            ][..],
            "forge push",
            "work",
        ),
    ] {
        let ran = told(home.path(), &worker, realm, words);
        assert_eq!(
            said(&ran),
            format!(
                "{} No call of a session's on skiff does this; it is asked where the node \
                 is the asker's own, as on the person's machine, or by whoever keeps \
                 skiff's node.\n",
                whose(word, &worker)
            ),
            "{words:?}, held in {realm}, is refused in these words whole"
        );
        assert_eq!(
            ran.status.code(),
            Some(REFUSED),
            "{words:?}, held in {realm}, ends as refused"
        );
        assert!(
            ran.stdout.is_empty(),
            "{words:?}, held in {realm}, prints nothing: {:?}",
            String::from_utf8_lossy(&ran.stdout)
        );
    }
}

// A share, a carry, a run and an ask of starts are each taken by a
// worker socket in one shape alone. Asked in another, each is refused
// naming the one call that works, and never sent to a node's socket
// that isn't there.
#[test]
fn an_act_taken_in_one_shape_alone_is_refused_naming_the_call_that_works() {
    let home = home();
    let worker = anothers(home.path());
    for (words, word, call) in [
        (
            &["share", "QEST-1", "--to", "tern", "--wait"][..],
            "share",
            "mycelium share QUEST",
        ),
        (
            &["carry", "QEST-1", "--to", "tern"][..],
            "carry",
            "mycelium carry QUEST --to MACHINE --itself --why WHY",
        ),
        (
            &["run", "--", "true"][..],
            "run",
            "mycelium run --need machine=MACHINE -- COMMAND",
        ),
        (
            &["starts", "stop"][..],
            "starts",
            "mycelium starts ACT MACHINE",
        ),
    ] {
        let ran = asked(home.path(), &worker, words);
        assert_eq!(
            said(&ran),
            format!(
                "{} Of this the worker socket takes only: `{call}`.\n",
                whose(word, &worker)
            ),
            "{words:?} is refused in these words whole"
        );
        assert_eq!(
            ran.status.code(),
            Some(REFUSED),
            "{words:?} ends as refused"
        );
        assert!(
            ran.stdout.is_empty(),
            "{words:?} prints nothing: {:?}",
            String::from_utf8_lossy(&ran.stdout)
        );
    }
}

// A line said under a session's name is asked of the worker socket,
// whose node says it as the session of the hold the asker runs in:
// where nothing answers there it fails on that socket, named by its
// path, and is refused nothing.
#[test]
fn a_sessions_line_is_asked_of_the_worker_socket_and_refused_nothing() {
    let home = home();
    let worker = anothers(home.path());
    let line = ["send", "--from", "HARBOR", "--text", "merged"];
    let ran = asked(
        home.path(),
        &worker,
        &[&line[..], &["peer.kelp01"]].concat(),
    );
    let stderr = said(&ran);
    assert!(
        stderr.starts_with(&format!(
            "mycelium: no node answers at {}: ",
            worker.display()
        )),
        "a session's line is asked of the worker socket it was told: {stderr}"
    );
    assert_ne!(
        ran.status.code(),
        Some(REFUSED),
        "it ends as a run that failed, not as one refused: {stderr}"
    );
}

// A worker socket's node says a line only as the session of the
// asker's hold, in this realm, and keeps no proposal as one. A line
// for a program, for another realm or that only proposes is refused
// naming the one send that socket takes, and never sent to a node's
// socket that isn't there.
#[test]
fn a_send_no_worker_socket_takes_is_refused_naming_the_one_it_takes() {
    let home = home();
    let worker = anothers(home.path());
    let answered = "1795000000000-KELP01-7-0c0ffee0";
    for words in [
        &["--program", "nightly-backup"][..],
        &["--from", "HARBOR", "--to-realm", "home"][..],
        &["--from", "HARBOR", "--re", answered, "--proposes"][..],
    ] {
        let line = [&["send", "--text", "merged"][..], words, &["peer.kelp01"]].concat();
        let ran = asked(home.path(), &worker, &line);
        assert_eq!(
            said(&ran),
            format!(
                "{} Of this the worker socket takes only: `mycelium send --from NAME --text \
                 TEXT GROUPS`.\n",
                whose("send", &worker)
            ),
            "{words:?} is refused in these words whole"
        );
        assert_eq!(
            ran.status.code(),
            Some(REFUSED),
            "{words:?} ends as refused"
        );
        assert!(
            ran.stdout.is_empty(),
            "{words:?} prints nothing: {:?}",
            String::from_utf8_lossy(&ran.stdout)
        );
    }
}

// The person's words are kept by the node they spoke through, and no
// worker socket answers a read of them: a session that asks for them
// is told where they are read, and never that no node answers.
#[test]
fn the_persons_words_are_refused_saying_where_they_are_read() {
    let home = home();
    let worker = anothers(home.path());
    let ran = asked(home.path(), &worker, &["said"]);
    assert_eq!(
        said(&ran),
        "mycelium: `mycelium said` is answered by the node the person spoke through, which \
         keeps their words on its own machine and sends them over no link: skiff's node \
         holds none said to its sessions from elsewhere, and its worker socket answers no \
         such ask. No call of a session's on skiff reads them; they are read on the \
         person's own machine.\n",
        "`said` is refused in these words whole"
    );
    assert_eq!(ran.status.code(), Some(REFUSED), "`said` ends as refused");
    assert!(
        ran.stdout.is_empty(),
        "`said` prints nothing: {:?}",
        String::from_utf8_lossy(&ran.stdout)
    );
}

// Which holds a node keeps is the node's to say, and no worker socket
// answers it: a session that asks is told where they are read, in
// the words an act a node alone does ends on, and ends as refused.
#[test]
fn which_holds_a_node_keeps_is_refused_saying_where_they_are_read() {
    let home = home();
    let worker = anothers(home.path());
    let ran = asked(home.path(), &worker, &["holds", "kept"]);
    assert_eq!(
        said(&ran),
        "mycelium: which holds a node keeps is the node's to say, and this session reaches \
         only the worker socket its node named to it, which answers no such ask. No call of \
         a session's on skiff reads them; they are read where the node is the asker's own, \
         as on the person's machine, or by whoever keeps skiff's node.\n",
        "`holds kept` is refused in these words whole"
    );
    assert_eq!(
        ran.status.code(),
        Some(REFUSED),
        "`holds kept` ends as refused"
    );
    assert!(
        ran.stdout.is_empty(),
        "`holds kept` prints nothing: {:?}",
        String::from_utf8_lossy(&ran.stdout)
    );
}

// Where the worker socket is the asker's own, the node is its own
// too and only stopped, so which holds it keeps is asked of that
// node's socket and fails on no node answering there, which is what
// is true: a session that can ask its node is told of no other place.
#[test]
fn which_holds_the_askers_own_node_keeps_is_asked_of_its_socket() {
    let home = home();
    let worker = home.path().join("r/worker.sock");
    fs::create_dir_all(home.path().join("r")).expect("the folder the socket stands in");
    let ran = asked(home.path(), &worker, &["holds", "kept"]);
    let stderr = said(&ran);
    assert!(
        stderr.starts_with(&format!(
            "mycelium: no node answers at {}: ",
            home.path().join("r/mycelium/work.sock").display()
        )),
        "`holds kept` isn't asked of the node's own socket where the worker socket is the \
         asker's own: {stderr}"
    );
    assert_eq!(
        ran.status.code(),
        Some(UNAVAILABLE),
        "`holds kept` ends as no node answering where the worker socket is the asker's \
         own: {stderr}"
    );
}

// A worker socket whose holder can't be told, neither it nor its
// folder being there, is not said to be another account's: nothing
// then says the node is, so which holds it keeps is asked of the
// node's socket as where the socket is the asker's own.
#[test]
fn which_holds_a_node_keeps_is_asked_of_its_socket_where_no_holder_can_be_told() {
    let home = home();
    let worker = home.path().join("r/worker.sock");
    assert!(
        !home.path().join("r").exists(),
        "the folder the worker socket would stand in is made by nothing here"
    );
    let ran = asked(home.path(), &worker, &["holds", "kept"]);
    let stderr = said(&ran);
    assert!(
        stderr.starts_with(&format!(
            "mycelium: no node answers at {}: ",
            home.path().join("r/mycelium/work.sock").display()
        )),
        "`holds kept` is asked of the node's own socket where the worker socket's \
         holder can't be told: {stderr}"
    );
    assert_eq!(
        ran.status.code(),
        Some(UNAVAILABLE),
        "`holds kept` ends as no node answering where the worker socket's holder can't \
         be told: {stderr}"
    );
}

/// A worker socket the test plays at `worker`, its own account's
/// since it can make no other's: it answers the one ask made of it
/// with `answer`, a line each, and hangs up. What comes back reads
/// what it was asked, once the command has ended: nothing, where
/// the command asked nothing of it.
fn answering(worker: &Path, answer: Vec<String>) -> impl FnOnce() -> String {
    let listener = UnixListener::bind(worker).expect("a worker socket");
    let at = worker.to_owned();
    let played = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("an asker connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        // The test's own knock, made once the command has ended.
        if asked.is_empty() {
            return asked;
        }
        for line in answer {
            (&stream)
                .write_all(format!("{line}\n").as_bytes())
                .expect("the answer is written");
        }
        asked.trim_end().to_owned()
    });
    move || {
        // Wakes a socket the command never asked; one that answered
        // is gone, and nothing connects.
        drop(UnixStream::connect(&at));
        played.join().expect("the worker socket answered")
    }
}

// A session's entries are a read the worker socket takes. A session
// with no node socket of its own, held in the realm it asks of, is
// read them through the socket its node named to it: asked there in
// the ask a node's own socket takes, and what the reader said is
// printed as it is.
#[test]
fn a_sessions_entries_are_asked_of_the_worker_socket_it_was_told_and_printed() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let lines = "{\"type\":\"entry\",\"entry\":{\"id\":\"e2\"}}\n";
    let answer = vec![
        "{\"Ok\":{\"Entering\":{\"machine\":\"skiff\"}}}".to_owned(),
        format!("{{\"Out\":\"{}\"}}", STANDARD.encode(lines)),
        "\"Ended\"".to_owned(),
    ];
    let was_asked = answering(&worker, answer);

    let ran = asked(
        home.path(),
        &worker,
        &["entries", "s-kite-07", "--after", "e1"],
    );

    assert_eq!(
        was_asked(),
        "{\"Entries\":{\"session\":\"s-kite-07\",\"after\":\"e1\"}}",
        "wanted the worker socket asked for the session's entries after the one named"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        lines,
        "wanted what the reader said printed as it is"
    );
    assert_eq!(said(&ran), "", "wanted nothing more said");
    assert_eq!(ran.status.code(), Some(0), "wanted it to end well");
}

// A node started before its worker socket read a session's entries
// refuses the ask as none of that socket's. The command says that
// of it, and that the node is to be started on this build, where
// the parser's words alone would send a session looking for a
// mistake in what it typed.
#[test]
fn entries_at_a_worker_socket_from_before_it_read_them_fail_saying_the_node_is_older() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let older = "not an ask of the worker socket: unknown variant `Entries`, expected one of \
                 `Presence`, `Send`";
    let was_asked = answering(&worker, vec![format!("{{\"Err\":\"{older}\"}}")]);

    let ran = asked(home.path(), &worker, &["entries", "s-kite-07"]);

    assert_eq!(
        was_asked(),
        "{\"Entries\":{\"session\":\"s-kite-07\"}}",
        "wanted the worker socket asked"
    );
    assert_eq!(
        said(&ran),
        format!(
            "mycelium: the node here was started before it said a session's entries: \
             restart it on this build ({older})\n"
        ),
        "wanted the refusal said as an older node's"
    );
    assert_eq!(ran.status.code(), Some(1), "wanted it to fail");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "",
        "wanted nothing printed that a pipe reads as a line"
    );
}

// Only a refusal that opens as the parser's does is an older node's.
// One that holds the parser's words further on, as a refusal that
// quotes what it read may, is said as it is.
#[test]
fn a_refusal_that_only_quotes_the_parsers_words_is_said_as_the_worker_socket_said_it() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let why = "the reader's last line was no entry: unknown variant `entree`";
    let was_asked = answering(&worker, vec![format!("{{\"Err\":\"{why}\"}}")]);

    let ran = asked(home.path(), &worker, &["entries", "s-kite-07"]);

    assert_eq!(
        was_asked(),
        "{\"Entries\":{\"session\":\"s-kite-07\"}}",
        "wanted the worker socket asked"
    );
    assert_eq!(
        said(&ran),
        format!("mycelium: {why}\n"),
        "wanted the refusal said as it was answered, and of no older node"
    );
    assert_eq!(ran.status.code(), Some(1), "wanted it to fail");
}

// Where another account holds the worker socket, a session's entries
// are refused nothing: held in the realm it asks of, the ask goes to
// that socket and fails on it by its path where nothing answers
// there. Held in another realm, the worker socket answers for none
// of what is asked, so the node's own socket is asked, as where no
// worker socket was told, and the command says first why the socket
// it was told wasn't asked.
#[test]
fn a_sessions_entries_are_refused_nothing_where_the_node_is_another_accounts() {
    let home = home();
    let worker = anothers(home.path());

    let held = asked(home.path(), &worker, &["entries", "s-kite-07"]);
    let elsewhere = told(home.path(), &worker, "home", &["entries", "s-kite-07"]);

    let (held_said, elsewhere_said) = (said(&held), said(&elsewhere));
    assert!(
        held_said.starts_with(&format!(
            "mycelium: no node answers at {}: ",
            worker.display()
        )),
        "wanted the entries asked of the worker socket it was told: {held_said}"
    );
    assert_eq!(
        held.status.code(),
        Some(1),
        "wanted it to fail as any ask no node answers, not as refused: {held_said}"
    );
    assert!(
        elsewhere_said.starts_with(&format!(
            "mycelium: the worker socket at {} wasn't asked: it answers for the realm this \
             process is held in, and MYCELIUM_REALM names home where work was asked\n\
             mycelium: no node answers at {}: ",
            worker.display(),
            home.path().join("r/mycelium/work.sock").display()
        )),
        "wanted it told why the worker socket wasn't asked, then that no node answers: \
         {elsewhere_said}"
    );
    assert_eq!(
        elsewhere.status.code(),
        Some(1),
        "wanted it to fail as any ask no node answers, not as refused: {elsewhere_said}"
    );
}

// The person's own login, or an agent shown unfenced, has a machine's
// starts stopped, resumed or listed by name where the person works.
// A session with no node socket of its own had none of it: the
// command refused it before any socket was asked. It is asked of the
// worker socket its node named to it, in the ask a node's own socket
// takes, and how it ended is printed as a node's own answer is.
#[test]
fn a_machines_starts_by_name_are_asked_of_the_worker_socket_it_was_told() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let stopped = "{\"Ok\":{\"StartsOf\":{\"machine\":\"tern\",\"ended\":\
                   {\"stopped\":{\"newest\":[]}}}}}";
    let was_asked = answering(&worker, vec![stopped.to_owned()]);

    let ran = asked(home.path(), &worker, &["starts", "stop", "tern"]);

    assert_eq!(
        was_asked(),
        "{\"StartsOf\":{\"machine\":\"tern\",\"act\":\"stop\"}}",
        "wanted the worker socket asked to stop tern's starts, saying no machine it \
         comes from"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "stopped\n",
        "wanted the one word of how it ended printed"
    );
    assert_eq!(said(&ran), "", "wanted nothing more said");
    assert_eq!(ran.status.code(), Some(0), "wanted it to end well");

    // Where the node is another account's, as on a worker machine,
    // it is refused nothing either: asked of the socket it was told.
    let anothers = anothers(home.path());
    let ran = asked(home.path(), &anothers, &["starts", "stop", "tern"]);
    let stderr = said(&ran);
    assert!(
        !stderr.contains("which takes no such ask"),
        "wanted it told of no ask the worker socket doesn't take: {stderr}"
    );
    assert_ne!(
        ran.status.code(),
        Some(REFUSED),
        "wanted it to end as no refusal of the command's own: {stderr}"
    );
}

// A node started before its worker socket took the ask refuses it
// as none of that socket's, which the command says as it says a
// node's own socket from before the ask: too old, in its own word
// and status.
#[test]
fn a_machines_starts_at_a_worker_socket_from_before_the_ask_are_too_old() {
    let home = home();
    let worker = home.path().join("worker.sock");
    let older = "not an ask of the worker socket: unknown variant `StartsOf`, expected one \
                 of `Presence`, `Send`";
    let was_asked = answering(&worker, vec![format!("{{\"Err\":\"{older}\"}}")]);

    let ran = asked(home.path(), &worker, &["starts", "list", "tern"]);

    assert_eq!(
        was_asked(),
        "{\"StartsOf\":{\"machine\":\"tern\",\"act\":\"list\"}}",
        "wanted the worker socket asked"
    );
    assert_eq!(
        said(&ran),
        format!("mycelium: too-old: this machine's node is from before the ask ({older})\n"),
        "wanted the refusal said as an older node's"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "too-old\n",
        "wanted the one word of how it ended printed"
    );
    assert_eq!(ran.status.code(), Some(76), "wanted the status of too old");
}
