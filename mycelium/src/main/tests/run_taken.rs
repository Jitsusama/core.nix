//! The cases of a run asked until a machine takes it: one a machine's
//! queue turned away asked of another, with every need it had and
//! each machine passed; the runs asked once; and what a first refusal
//! for cores taken now, or memory held now, ends with; the flag that
//! tolerates a taint read each time it is said; and a run at a commit
//! asked of a worker socket, and one that says its cores and what it
//! tolerates. A module of the command's cases, whose imports they
//! share.

use super::*;

/// Runs [`run_where_taken`] over `work`, each asking answered by the
/// next of `goes`, and answers its code, the needs each asking
/// carried and what it said.
fn taken(work: Work, goes: &[Went]) -> (u8, Vec<Vec<Need>>, Vec<String>) {
    let (mut asked, mut said, mut goes) = (Vec::new(), Vec::new(), goes.iter());
    let ask = |work: &Work| {
        asked.push(work.needs.clone());
        goes.next()
            .cloned()
            .ok_or_else(|| io::Error::other("asked once more than it should"))
    };
    let code = run_where_taken(work, ask, |line| said.push(line)).expect("it ends");
    (code, asked, said)
}

fn ended(machine: &str, code: u8) -> Went {
    Went::Ended {
        machine: machine.to_owned(),
        code,
    }
}

pub(super) fn working(needs: &[&str]) -> Work {
    Work {
        needs: needs
            .iter()
            .map(|said| need(said).expect("a need"))
            .collect(),
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    }
}

#[test]
fn a_run_naming_cores_that_a_machine_turned_away_is_asked_of_another() {
    let (code, asked, said) = taken(
        working(&["cores=12"]),
        &[ended("tern", 75), ended("osprey", 3)],
    );
    assert_eq!(code, 3, "it ends as the run the second machine took ended");
    let twelve = need("cores=12").expect("a need");
    assert_eq!(
        asked,
        [
            vec![twelve.clone()],
            vec![twelve, Need::Other("tern".to_owned())]
        ],
        "asked again needing another machine than the one that turned it away"
    );
    assert_eq!(
        said,
        ["tern turned the run away; asking for another machine"]
    );
    // The next machine couldn't run it at all: it ends as that one
    // ended, and what each said is already on its asker's screen.
    let (code, asked, said) = taken(
        working(&["cores=12"]),
        &[ended("tern", 75), ended("osprey", 255)],
    );
    assert_eq!((code, asked.len(), said.len()), (255, 2, 1));
}

#[test]
fn a_run_asked_again_keeps_every_need_it_had_and_each_machine_passed() {
    let needs = |said: &[&str]| working(said).needs;
    let (code, asked, _) = taken(
        working(&["other=wren", "cores=12"]),
        &[ended("tern", 75), ended("skiff", 75), ended("osprey", 0)],
    );
    assert_eq!(code, 0);
    assert_eq!(
        asked,
        [
            needs(&["other=wren", "cores=12"]),
            needs(&["other=wren", "cores=12", "other=tern"]),
            needs(&["other=wren", "cores=12", "other=tern", "other=skiff"]),
        ],
        "each asking passes every machine that turned it away, beside what its \
             asker said, and never the last one alone"
    );
    // A machine it would only rather have is no machine named.
    let rather = Work {
        prefers: vec![need("machine=tern").expect("a need")],
        ..working(&["cores=12"])
    };
    let (code, asked, _) = taken(rather, &[ended("tern", 75), ended("osprey", 0)]);
    assert_eq!((code, asked.len()), (0, 2));
}

#[test]
fn a_run_that_only_prefers_cores_is_asked_once() {
    // Preferred, cores only rank: it may have been sent where none
    // were said free, and asked again it would run on every machine.
    let preferring = Work {
        prefers: vec![need("cores=12").expect("a need")],
        ..working(&[])
    };
    let (code, asked, said) = taken(preferring, &[ended("tern", 75)]);
    assert_eq!((code, asked.len(), said.len()), (75, 1, 0));
}

// KP0L6A dab810d6: a first asking the node refused ended 255
// whatever the reason, so a run sent nowhere only because every
// machine's cores were taken read as one that could never run.
#[test]
fn a_first_refusal_for_cores_taken_now_ends_75_and_any_other_255() {
    let nowhere = "nowhere: osprey lacks 12 cores free";
    let taken_now = format!("{}{nowhere}", mycelium::node::CORES_TAKEN_NOW);
    for needs in [&["cores=12"][..], &["cores=12", "machine=osprey"]] {
        let (code, asked, said) = taken(working(needs), &[Went::Refused(taken_now.clone())]);
        assert_eq!(
            (code, asked.len()),
            (75, 1),
            "its asker may ask again later, and nothing asks again here: {needs:?}"
        );
        assert_eq!(
            said,
            std::slice::from_ref(&taken_now),
            "in the node's words, whole"
        );
    }
    let (code, _, said) = taken(working(&["cores=12"]), &[Went::Refused(nowhere.to_owned())]);
    assert_eq!(
        (code, said),
        (255, vec![nowhere.to_owned()]),
        "a node from before the words refuses without them, and it ends as before"
    );
    let further_in = format!("osprey says: {taken_now}");
    let (code, ..) = taken(working(&["cores=12"]), &[Went::Refused(further_in)]);
    assert_eq!(
        code, 255,
        "the words are read where a refusal opens, never further in"
    );
}

#[test]
fn a_run_every_machine_turned_away_ends_75_naming_each() {
    let refused = Went::Refused("no machine takes it: osprey lacks 12 cores free".to_owned());
    let (code, asked, said) = taken(
        working(&["cores=12"]),
        &[ended("tern", 75), ended("skiff", 75), refused.clone()],
    );
    assert_eq!(
        (code, asked.len()),
        (75, 3),
        "its asker reads the same code a machine's queue gave: try again later"
    );
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "turned away by tern, skiff; asked again, the node answered: no machine \
                 takes it: osprey lacks 12 cores free"
        ),
        "each machine that turned it away, and the node's own words for the rest, \
             which may be of no machine at all"
    );
    let (code, asked, said) = taken(working(&["cores=12"]), &[refused]);
    assert_eq!((code, asked.len()), (255, 1));
    assert_eq!(
        said,
        ["no machine takes it: osprey lacks 12 cores free"],
        "a run no machine was ever sent couldn't run, as before, for the node's reason"
    );
    // A node that sent it back where it was turned away, as one too
    // old to read `other` would, is not asked a third time.
    let (code, asked, said) = taken(
        working(&["cores=12"]),
        &[ended("tern", 75), ended("tern", 75)],
    );
    assert_eq!((code, asked.len()), (75, 2));
    assert_eq!(
        said.last().map(String::as_str),
        Some("turned away by tern, and the node sent it to tern again")
    );
    // Second round of our council (5 December): the repeat pinned was
    // the last machine's alone, so a guard on the last would pass.
    let (code, asked, said) = taken(
        working(&["cores=12"]),
        &[ended("tern", 75), ended("skiff", 75), ended("tern", 75)],
    );
    assert_eq!((code, asked.len()), (75, 3));
    assert_eq!(
        said.last().map(String::as_str),
        Some("turned away by tern, skiff, and the node sent it to tern again"),
        "any machine that turned it away ends it, not only the last"
    );
}

// Second round of our council on asking again (5 December): an
// asking again the node never answered, as while it restarts, ended
// the run 1 with the bare error, losing the 75 a machine had given
// it and saying nothing of that machine.
#[test]
fn a_run_turned_away_whose_next_asking_goes_unanswered_still_ends_75() {
    let unanswered = || Went::Unanswered {
        kind: io::ErrorKind::ConnectionRefused,
        why: "no node answers at work.sock".to_owned(),
    };
    let mut goes = vec![Ok(ended("tern", 75)), Ok(unanswered())].into_iter();
    let mut said = Vec::new();
    let code = run_where_taken(
        working(&["cores=12"]),
        |_: &Work| goes.next().expect("asked twice and no more"),
        |line| said.push(line),
    )
    .expect("a machine turned it away, so it ends as turned away");
    assert_eq!(code, 75, "its asker reads what the machine's queue gave");
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "turned away by tern; asked again, the node didn't answer: no node answers \
                 at work.sock"
        ),
        "the machine that turned it away, and why nothing came of asking again"
    );
    let first = run_where_taken(working(&["cores=12"]), |_: &Work| Ok(unanswered()), |_| {});
    assert_eq!(
        first.map_err(|error| (error.kind(), error.to_string())),
        Err((
            io::ErrorKind::ConnectionRefused,
            "no node answers at work.sock".to_owned()
        )),
        "an asking no machine came before fails as any command its node doesn't answer"
    );
    // Third round (5 December): every failure of an asking again read
    // as the node not answering, so a run the next machine had taken
    // and whose reader then left, as `| head` does, ended 75.
    let mut goes = vec![
        Ok(ended("tern", 75)),
        Err(io::Error::from(io::ErrorKind::BrokenPipe)),
    ]
    .into_iter();
    let broke = run_where_taken(
        working(&["cores=12"]),
        |_: &Work| goes.next().expect("asked twice and no more"),
        |_| {},
    );
    assert_eq!(
        broke.map_err(|error| error.kind()),
        Err(io::ErrorKind::BrokenPipe),
        "a failure once the node was asked may be of a run a machine has, so it \
             fails as it did and never reads as turned away"
    );
}

#[test]
fn a_run_is_asked_once_where_nothing_sent_it_to_free_cores() {
    for (needs, went, ends) in [
        (&["system=linux"][..], ended("tern", 75), 75),
        (&["cores=12", "machine=tern"][..], ended("tern", 75), 75),
        (&["cores=12"][..], ended("tern", 1), 1),
        (&["cores=12"][..], ended("tern", 255), 255),
    ] {
        let (code, asked, said) = taken(working(needs), &[went]);
        assert_eq!(
            (code, asked.len(), said.len()),
            (ends, 1, 0),
            "{needs:?}: a run that names no cores, or its own machine, or that ended \
                 any other way, ends as it ended"
        );
    }
}

/// Work needing `gib` GiB of memory free and nothing else.
fn holding(gib: u32) -> Work {
    let asked = std::num::NonZeroU32::new(gib).expect("more than none");
    Work {
        needs: vec![Need::Memory(asked)],
        ..working(&[])
    }
}

// A run naming memory is sent where it is free, as one naming cores
// is, so its machine's queue turning it away says the same of it.
#[test]
fn a_run_naming_memory_that_a_machine_turned_away_is_asked_of_another() {
    let (code, asked, said) = taken(holding(64), &[ended("tern", 75), ended("osprey", 3)]);
    assert_eq!(code, 3, "it ends as the run the second machine took ended");
    let needed = holding(64).needs;
    assert_eq!(
        asked,
        [
            needed.clone(),
            [needed, vec![Need::Other("tern".to_owned())]].concat()
        ],
        "asked again needing another machine than the one that turned it away"
    );
    assert_eq!(
        said,
        ["tern turned the run away; asking for another machine"]
    );
}

#[test]
fn a_first_refusal_for_memory_held_now_ends_75() {
    let nowhere = "nowhere: osprey lacks 64 GiB of memory free";
    let held_now = format!("{}{nowhere}", mycelium::node::MEMORY_HELD_NOW);
    let (code, asked, said) = taken(holding(64), &[Went::Refused(held_now.clone())]);
    assert_eq!(
        (code, asked.len()),
        (75, 1),
        "its asker may ask again later, and nothing asks again here"
    );
    assert_eq!(
        said,
        std::slice::from_ref(&held_now),
        "in the node's words, whole"
    );
    let further_in = format!("osprey says: {held_now}");
    let (code, ..) = taken(holding(64), &[Went::Refused(further_in)]);
    assert_eq!(
        code, 255,
        "the words are read where a refusal opens, never further in"
    );
}

// A run its machine refuses by two taints is told to ask again with
// the flag said twice, a key after each. The command reads each as a
// taint the work tolerates, so a run asked again in those words is
// weighed tolerating both.
#[test]
fn a_run_that_says_the_flag_twice_tolerates_both_taints() {
    let flags = "--tolerate stepping --tolerate on-loan";
    let line = (["mycelium", "run", "--need", "machine=osprey"].into_iter())
        .chain(flags.split(' '))
        .chain(["--", "true"]);
    let Ok(Some(Action::Run(asked))) = Command::try_parse_from(line).map(|asked| asked.action)
    else {
        panic!("a run's line that says the flag twice asks for a run");
    };
    assert_eq!(
        Work::from(asked.work).tolerates,
        ["stepping", "on-loan"],
        "each key said after the flag is a taint the work tolerates, in the order said"
    );
}

// A run at a commit is asked by one flag beside the machine it names,
// and never beside a folder or input: the machine lays the folder it
// runs in, and the run reads nothing.
#[test]
fn a_run_names_the_commit_it_runs_at_and_no_folder_or_input_beside_it() {
    let at = "nest@0123456789abcdef0123456789abcdef01234567";
    let line = |more: &[&'static str]| {
        let line = [
            "mycelium",
            "run",
            "--need",
            "machine=osprey",
            "--commit",
            at,
        ];
        let typed = (line.into_iter().chain(more.iter().copied())).chain(["--", "true"]);
        Command::try_parse_from(typed).map(|asked| asked.action)
    };
    assert!(
        matches!(line(&[]), Ok(Some(Action::Run(_)))),
        "a run's line that names a commit asks for a run"
    );
    for beside in [&["--folder", "/var/empty"][..], &["--input"][..]] {
        assert!(
            line(beside).is_err(),
            "{beside:?} beside a commit is refused as it is typed"
        );
    }
}

// A session on a worker machine asks a run at a commit of its worker
// socket, as it asks any run of a machine it names: the machine, the
// commit as its repository and its id, and the command beside them,
// which is all that socket takes of one. What the socket answers is
// said as this command's own, and nothing is asked of another socket.
#[test]
fn a_run_at_a_commit_asked_on_a_worker_machine_goes_by_its_worker_socket() {
    use std::io::{BufRead as _, Write as _};
    use std::process::ExitCode;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = dir.path().join("worker.sock");
    let listener = std::os::unix::net::UnixListener::bind(&worker).expect("a socket to answer at");
    let (says, heard) = std::sync::mpsc::channel();
    let answers = std::thread::spawn(move || {
        let (mut caller, _) = listener.accept().expect("an asker");
        let mut ask = String::new();
        let read = io::BufReader::new(&caller).read_line(&mut ask);
        read.expect("its ask is read");
        says.send(ask).expect("the ask is kept");
        let refusal = b"{\"Err\":\"osprey declares no repository nest\"}\n";
        caller.write_all(refusal).expect("an answer is said");
    });
    let line = [
        "mycelium",
        "run",
        "--need",
        "machine=osprey",
        "--commit",
        "nest@0123456789abcdef0123456789abcdef01234567",
        "--",
        "cargo",
        "test",
    ];
    let Ok(Some(Action::Run(asked))) = Command::try_parse_from(line).map(|asked| asked.action)
    else {
        panic!("a run's line that names a commit asks for a run");
    };
    let node = dir.path().join("node.sock");

    let ended = crate::run_there(&node, Some(&worker), asked).expect("it ends as it was answered");

    let ask = heard
        .try_recv()
        .expect("the worker socket is asked the run");
    let ask: serde_json::Value = serde_json::from_str(&ask).expect("an ask of a worker socket");
    let commit = serde_json::json!({
        "repository": "nest",
        "id": "0123456789abcdef0123456789abcdef01234567",
    });
    assert_eq!(
        ask,
        serde_json::json!({
            "Run": {"on": "osprey", "commit": commit, "command": ["cargo", "test"]},
        }),
        "its machine, its commit and its command beside them, and nothing else of a run"
    );
    assert_eq!(
        format!("{ended:?}"),
        format!("{:?}", ExitCode::from(crate::DIDNT_RUN)),
        "a refusal the socket answers ends it as a run that didn't run"
    );
    answers.join().expect("what answered ends");
}

/// What a worker socket is asked by the run `said` after
/// `mycelium run --need machine=osprey`, on a worker machine: the
/// one run it asks, which is refused so the command ends. Anything
/// else it asks there first, as which machine this is, is refused
/// too, so the run is asked as of a socket that answers no such ask.
fn asked_below(said: &[&str]) -> serde_json::Value {
    use std::io::{BufRead as _, Write as _};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (node, worker) = (dir.path().join("node.sock"), dir.path().join("worker.sock"));
    let below = std::os::unix::net::UnixListener::bind(&worker).expect("a worker socket");
    let answers = std::thread::spawn(move || {
        loop {
            let (mut session, _) = below.accept().expect("a session asks");
            let mut asked = String::new();
            let heard = io::BufReader::new(&session).read_line(&mut asked);
            heard.expect("what it asks is read");
            let refused = session.write_all(b"{\"Err\":\"osprey takes no run now\"}\n");
            refused.expect("it is refused");
            if asked.starts_with("{\"Run\"") {
                break asked;
            }
        }
    });
    let line = (["mycelium", "run", "--need", "machine=osprey"].iter()).chain(said);
    let Ok(Some(Action::Run(asked))) = Command::try_parse_from(line).map(|asked| asked.action)
    else {
        panic!("a run's line asks for a run: {said:?}");
    };
    let ended = crate::run_there(&node, Some(&worker), asked);
    assert!(
        ended.is_ok(),
        "it is asked of the worker socket and of no other: {said:?}: {ended:?}"
    );
    let ask = answers.join().expect("the worker socket is asked");
    serde_json::from_str(&ask).expect("an ask of a worker socket")
}

// A session on a worker machine has its worker socket and no other,
// and a run that said the cores it needs, or a taint it tolerates,
// beside the machine it names was asked of the node's own socket,
// which no such session opens. It is asked of the worker socket,
// saying both by the names the node's own socket's run says them
// in its work; one that says neither writes neither key, so a node
// from before them reads it as it did.
#[test]
fn a_sessions_run_says_its_cores_and_what_it_tolerates_to_its_worker_socket() {
    let said = "--need cores=4 --tolerate stepping --tolerate on-loan -- cargo test";
    let said: Vec<&str> = said.split(' ').collect();
    assert_eq!(
        asked_below(&said),
        serde_json::json!({"Run": {
            "on": "osprey", "command": ["cargo", "test"],
            "cores": 4, "tolerates": ["stepping", "on-loan"],
        }}),
        "its machine and command, the cores it needs and each taint it tolerates"
    );
    let commit = "nest@0123456789abcdef0123456789abcdef01234567";
    let at_commit = ["--need", "cores=2", "--commit", commit, "--", "make"];
    assert_eq!(
        asked_below(&at_commit)["Run"]["cores"],
        serde_json::json!(2),
        "a run at a commit says its cores too"
    );
    assert_eq!(
        asked_below(&["--", "true"]),
        serde_json::json!({"Run": {"on": "osprey", "command": ["true"]}}),
        "a run that says neither writes neither key"
    );
}
