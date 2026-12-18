//! A run that is laid, as a node takes it: the laying answered its
//! one line once a holder says it holds, by the words the node starts
//! that holder with, and an ask of one laid before answered of this
//! machine's own record or passed to the machine its name says.

use super::*;
use crate::declared::Kind;
use crate::hold::start::{Scope, Starter};
use crate::node::laid_run::named;
use crate::run::laid::{self, Kept};
use crate::wire::{Laid, LaidAs, LaidStands, OfLaid};

/// A node on tern, asked by the person, that keeps its runs in `home`
/// and starts as its holders a stand-in that keeps the words it was
/// started with in `home`'s `words` and says `line`.
fn tern_laying(home: &Path, line: &str) -> Shared<Memory> {
    let mut tern = on_a_calm_machine(home, None);
    tern.runs = Arc::new(runs_of(&home.join("node.sock")));
    tern.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let program = home.join("holder");
    let words = home.join("words");
    let script = format!(
        "#!/bin/sh\nfor word in \"$@\"; do echo \"$word\"; done > '{}'\necho '{line}'\n",
        words.display()
    );
    crate::stand_in::program(&program, &script);
    tern.starter = Some(Arc::new(Starter {
        program,
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    }));
    tern
}

/// A run of `script` through `/bin/sh` laid on `machine`, as its
/// node's socket is asked it and made its own ([`named`]).
fn laid_on(machine: &str, script: &str, life: Option<u64>) -> Run {
    let mut run = run_of(machine, script);
    run.laid = Some(Box::new(Laid {
        command: std::mem::take(&mut run.command),
        life,
        word: None,
        stranger: run::stranger::Whose::Own,
    }));
    named(&mut run).expect("it names what it lays");
    run
}

/// An ask of the laid run `name` as `of` says, on the machine its
/// name says.
fn ran_of(name: &str, of: impl FnOnce(&mut OfLaid)) -> Run {
    let (machine, _) = laid::named(name).expect("a laid run's name");
    let mut run = run_of(machine, "true");
    run.command.clear();
    run.folder = None;
    let mut asked = OfLaid {
        name: name.to_owned(),
        within: None,
        output: false,
        end: false,
    };
    of(&mut asked);
    run.ran = Some(Box::new(asked));
    run
}

/// What a run said on its output and its error, and how it ended.
async fn said_whole(mut said: mpsc::Receiver<Ran>) -> (String, String, Option<Ran>) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let read = async {
        loop {
            match said.recv().await {
                Some(Ran::Out(piece)) => out.extend(run::bytes(&piece).expect("base64")),
                Some(Ran::Err(piece)) => err.extend(run::bytes(&piece).expect("base64")),
                Some(ended) => break Some(ended),
                None => break None,
            }
        }
    };
    let ended = (tokio::time::timeout(PATIENCE, read).await).expect("it ends in time");
    let text = |said: Vec<u8>| String::from_utf8(said).expect("text");
    (text(out), text(err), ended)
}

/// A record kept on tern, in `home`, under `letters`: laid by an
/// agent for `quest`, ended with `code`.
fn kept_ended(home: &Path, letters: &str, quest: &str, code: i32) {
    let kept = laid::kept_in(&home.join("runs.jsonl"));
    fs::create_dir_all(&kept).expect("the folder of laid runs");
    let record = Kept {
        name: format!("tern:{letters}"),
        by: By::Agent(Kind::Fence),
        quest: Some(quest.to_owned()),
        from: "skiff".to_owned(),
        sessions: Vec::new(),
        word: None,
        command: vec!["true".to_owned()],
        life: 60,
        holder: 1,
        began_at: 1_797_000_000,
        cut_bytes: 0,
        ended: Some(laid::Ended {
            at: 1_797_000_009,
            code: Some(code),
            signal: None,
            how: laid::How::ItsOwn,
            said: 3,
        }),
    };
    laid::keep(&kept, letters, &record).expect("its record");
    fs::write(kept.join(format!("{letters}.out")), "hi\n").expect("what it said");
}

#[tokio::test]
async fn a_laid_run_is_answered_its_name_once_its_holder_holds_it() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_laying(home.path(), "held 1797000042");

    let (machine, said) = tern
        .run(laid_on("tern", "echo never tied", Some(120)))
        .await
        .expect("it is laid here");
    let (out, err, ended) = said_whole(said).await;

    assert_eq!((machine.as_str(), err.as_str()), ("tern", ""));
    assert_eq!(ended, Some(Ran::Exited(0)), "a laying ends 0: {out}");
    let line: LaidAs = serde_json::from_str(&out).expect("its one line");
    assert_eq!(
        (line.machine.as_str(), line.began_at),
        ("tern", 1_797_000_042)
    );
    let (on, letters) = laid::named(&line.laid).expect("its name");
    assert_eq!(on, "tern", "its machine is in its name");
    let kept = laid::kept_in(&tern.runs.journal);
    let record = laid::record(&kept, letters).expect("its record is kept");
    assert_eq!((record.by, record.life), (By::Person, 120));
    assert_eq!(record.from, "tern", "where it was asked");
    assert!(
        record.command.contains(&"echo never tied".to_owned()),
        "its command is kept as the record of runs keeps one: {record:?}"
    );
    // Its holder is this program, told the run's record and its words.
    let words = fs::read_to_string(home.path().join("words")).expect("the holder's words");
    let words: Vec<&str> = words.lines().collect();
    let record = kept.join(format!("{letters}.json"));
    assert_eq!(
        &words[..6],
        [
            "--realm",
            "work",
            "run-holder",
            "--record",
            &record.to_string_lossy(),
            "--"
        ],
        "{words:?}"
    );
    assert!(words.contains(&"echo never tied"), "{words:?}");
    let journal = fs::read_to_string(&tern.runs.journal).expect("the record of runs");
    let started: Value =
        serde_json::from_str(journal.lines().next().expect("its start")).expect("JSON");
    assert_eq!(
        started["laid"],
        json!(120),
        "the record of runs says it was laid"
    );
}

#[tokio::test]
async fn a_run_whose_holder_does_not_hold_it_fails_and_nothing_is_kept() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_laying(home.path(), "failed: it did not start: no such file");

    let (_, said) = (tern.run(laid_on("tern", "true", None)).await).expect("it is placed");
    let (out, _, ended) = said_whole(said).await;

    assert_eq!(out, "", "no line is said of a run that isn't laid");
    let why = "it wasn't laid: it did not start: no such file".to_owned();
    assert_eq!(ended, Some(Ran::Failed(why)));
    let kept = laid::kept_in(&tern.runs.journal);
    // All that lies there is what one laying at a time is held by.
    let left: Vec<_> = fs::read_dir(&kept)
        .expect("the folder of laid runs")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    assert_eq!(left, ["laying"], "nothing is kept of it");
}

#[test]
fn a_laying_that_names_more_than_its_command_is_refused_before_it_is_placed() {
    fn script(run: &mut Run) -> &mut Laid {
        run.laid.as_mut().expect("laid")
    }
    let laid = |change: &dyn Fn(&mut Run)| {
        let mut run = run_of("tern", "true");
        run.laid = Some(Box::new(Laid {
            command: std::mem::take(&mut run.command),
            life: None,
            word: None,
            stranger: run::stranger::Whose::Own,
        }));
        change(&mut run);
        named(&mut run).map(|()| run.command)
    };
    assert_eq!(
        laid(&|_| ()).map(|command| command.is_empty()),
        Ok(false),
        "the command it lays is made its own"
    );
    let own = laid(&|run| run.command = vec!["true".to_owned()]).expect_err("two commands");
    assert!(own.contains("names another of its own too"), "{own}");
    let none = laid(&|run| script(run).command.clear()).expect_err("no command");
    assert_eq!(none, run::fed::NAMES_NO_COMMAND);
    for life in [0, laid::LIFE_MOST + 1] {
        let long = laid(&|run| script(run).life = Some(life)).expect_err("its life");
        assert!(
            long.contains("14400 seconds at most and 1 at least"),
            "{long}"
        );
    }
    let longest = laid(&|run| script(run).life = Some(laid::LIFE_MOST));
    assert_eq!(longest.map(drop), Ok(()), "the longest life is let");
    for word in ["", "two words", "a/b", &"x".repeat(65)] {
        let worded = laid(&|run| script(run).word = Some(word.to_owned()));
        let worded = worded.expect_err("a word that is none");
        assert!(worded.contains("1 to 64 letters"), "{word:?}: {worded}");
    }
    let worded = laid(&|run| script(run).word = Some("gate-1_a".to_owned()));
    assert_eq!(worded.map(drop), Ok(()), "a word of its letters is let");
    let both = laid(&|run| run.ran = ran_of("tern:abcdefghijklmnop", |_| ()).ran);
    let both = both.expect_err("laid and asked of one laid");
    assert!(both.contains("asks of no run laid before"), "{both}");
    let mut plain = run_of("tern", "true");
    let before = plain.clone();
    assert_eq!(named(&mut plain), Ok(()));
    assert_eq!(plain, before, "a run that isn't laid is left as it was");
}

/// A commit a run may say it runs at, in shape.
fn a_commit() -> run::at_commit::Commit {
    run::at_commit::Commit {
        repository: "nest".to_owned(),
        id: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        command: vec!["true".to_owned()],
    }
}

/// What the node at `socket` answers the one line `ask`.
async fn answered(socket: &Path, ask: &Value) -> Value {
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
    let node = UnixStream::connect(socket).await;
    let mut asker = BufReader::new(node.expect("the node is reached"));
    let line = format!("{ask}\n");
    let sent = asker.get_mut().write_all(line.as_bytes()).await;
    sent.expect("the node is asked");
    let mut said = String::new();
    let read = tokio::time::timeout(PATIENCE, asker.read_line(&mut said));
    let read = read.await.expect("the node answers in time");
    read.expect("its answer is read");
    serde_json::from_str(&said).expect("a line of JSON")
}

// A fed run and a run at a commit each reach the node by a road of
// its own. One that says it is laid too was taken down that road and
// run tied to its asker, its laying unread: it is refused before
// either road is taken, since which was meant is not the node's to
// choose.
#[tokio::test]
async fn a_run_that_is_laid_and_is_fed_or_runs_at_a_commit_too_lays_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let _running = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let mut laid = run_of("skiff", "true");
    laid.laid = Some(Box::new(Laid {
        command: std::mem::take(&mut laid.command),
        life: None,
        word: None,
        stranger: run::stranger::Whose::Own,
    }));
    let mut fed = serde_json::json!(laid);
    fed["fed"] = serde_json::json!({"command": ["cat"], "bytes": 0});
    laid.folder = None;
    laid.commit = Some(Box::new(a_commit()));
    for (ask, what) in [(fed, "fed"), (serde_json::json!(laid), "at a commit")] {
        let answered = answered(&socket, &serde_json::json!({"Run": ask})).await;
        let why = answered["Err"].as_str().unwrap_or_default();
        assert!(
            why.contains("is no act, runs at no commit, is fed no input")
                && why.contains("so nothing was laid"),
            "a laying that is {what} too is refused as a laying: {answered}"
        );
    }
    let record = fs::read_to_string(socket.with_file_name("runs.jsonl"));
    assert_eq!(
        record.ok(),
        None,
        "nothing was started, so the record of runs was never made"
    );
}

#[tokio::test]
async fn an_ask_of_a_laid_run_says_how_it_stands_and_ends_as_it_ended() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_laying(home.path(), "held 1");
    kept_ended(home.path(), "abcdefghijklmnop", "QEST-1", 3);
    let name = "tern:abcdefghijklmnop";

    let (machine, said) = tern.ran(ran_of(name, |_| ())).await.expect("answered");
    let (out, err, ended) = said_whole(said).await;

    assert_eq!((machine.as_str(), err.as_str()), ("tern", ""));
    assert_eq!(ended, Some(Ran::Exited(3)), "it ends as the run ended");
    let line: LaidStands = serde_json::from_str(&out).expect("its one line");
    assert_eq!((line.name.as_str(), line.state.as_str()), (name, "ended"));
    assert_eq!((line.code, line.how.as_deref()), (Some(3), Some("its own")));
    assert_eq!(
        (line.began_at, line.ended_at),
        (1_797_000_000, Some(1_797_000_009))
    );
    assert!(
        out.contains(r#""said":3"#) && !out.contains("cut_bytes"),
        "{out}"
    );

    let asked = ran_of(name, |of| of.output = true);
    let (_, said) = tern.ran(asked).await.expect("answered");
    let (out, _, ended) = said_whole(said).await;
    assert_eq!((out.as_str(), ended), ("hi\n", Some(Ran::Exited(3))));

    let (_, said) = (tern.ran(ran_of("tern:zzzzzzzzzzzzzzzz", |_| ())).await).expect("answered");
    let (out, err, ended) = said_whole(said).await;
    assert_eq!(
        (out.as_str(), ended),
        ("", Some(Ran::Exited(laid::NOT_KEPT)))
    );
    assert!(
        err.starts_with("nothing is kept under tern:zzzzzzzzzzzzzzzz on tern"),
        "{err}"
    );
}

// What one machine of a realm holds, every session of that realm
// may read: how a laid run stands and what it said are told to a
// session of any hypha. Only its end is kept to the hypha it was
// laid for and the person, and an end refused leaves it running.
#[tokio::test]
async fn a_laid_run_is_told_to_any_session_of_its_realm_and_ended_only_by_its_hypha() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let mut tern = tern_laying(home.path(), "held 1");
    kept_ended(home.path(), "abcdefghijklmnop", "QEST-1", 0);
    tern.vouched = Some(Arc::new(Vouched {
        by: By::Agent(Kind::Fence),
        charged: Some("a-session".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    let of_another = |name: &str, of: fn(&mut OfLaid)| {
        let mut asked = ran_of(name, of);
        asked.quest = Some("QEST-2".to_owned());
        asked
    };

    let read = of_another("tern:abcdefghijklmnop", |of| of.output = true);
    let (_, said) = (tern.ran(read).await).expect("another hypha's session is told");
    let (out, _, ended) = said_whole(said).await;
    assert_eq!((out.as_str(), ended), ("hi\n", Some(Ran::Exited(0))));

    // One that still runs: its record says no end and its lock is
    // held, here by this case.
    let kept = laid::kept_in(&home.path().join("runs.jsonl"));
    let mut record = laid::record(&kept, "abcdefghijklmnop").expect("its record");
    record.name = "tern:runsrunsrunsruns".to_owned();
    record.ended = None;
    laid::keep(&kept, "runsrunsrunsruns", &record).expect("its record");
    let lock = fs::File::create(kept.join("runsrunsrunsruns.lock")).expect("its lock");
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).expect("held");

    let end = of_another("tern:runsrunsrunsruns", |of| of.end = true);
    let refused = (tern.ran(end).await).expect_err("another hypha's end is refused");
    assert_eq!(
        refused,
        "tern:runsrunsrunsruns was laid by a session of QEST-1, asked on skiff: only a session \
         of the hypha a run was laid for, and the person, end it, so it runs on"
    );
    assert!(
        !kept.join("runsrunsrunsruns.end").exists(),
        "nothing asked its end"
    );
    let stands = of_another("tern:runsrunsrunsruns", |_| ());
    let (_, said) = (tern.ran(stands).await).expect("how it stands is told all the same");
    let (out, _, ended) = said_whole(said).await;
    assert!(out.contains(r#""state":"runs""#), "{out}");
    assert_eq!(ended, Some(Ran::Exited(laid::STILL_RUNS)));
}

#[tokio::test]
async fn an_ask_that_names_more_than_a_laid_run_or_no_laid_run_is_refused() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_laying(home.path(), "held 1");
    let name = "tern:abcdefghijklmnop";

    let mut commanded = ran_of(name, |_| ());
    commanded.command = vec!["true".to_owned()];
    let refused = tern.ran(commanded).await.expect_err("it names a command");
    assert!(
        refused.contains("names that run and nothing to run"),
        "{refused}"
    );
    let mut at = ran_of(name, |_| ());
    at.commit = Some(Box::new(a_commit()));
    let refused = tern.ran(at).await.expect_err("it names a commit");
    assert!(
        refused.contains("a command, an act, a commit, an input or a laying too"),
        "{refused}"
    );
    let unnamed = ran_of(name, |of| of.name = "tern:../../etc/passwd".to_owned());
    let refused = tern.ran(unnamed).await.expect_err("no laid run's name");
    assert!(refused.contains("is no laid run's name"), "{refused}");
    let long = ran_of(name, |of| of.within = Some(laid::WAIT_MOST + 1));
    let refused = tern.ran(long).await.expect_err("too long a wait");
    assert!(refused.contains("waits 14400 seconds at most"), "{refused}");
}

#[tokio::test]
async fn an_ask_of_a_run_laid_elsewhere_is_passed_to_its_machine_or_ends_75() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_laying(home.path(), "held 1");
    let name = "osprey:abcdefghijklmnop";

    let (machine, said) = tern.ran(ran_of(name, |_| ())).await.expect("answered");
    let (out, err, ended) = said_whole(said).await;
    assert_eq!((machine.as_str(), out.as_str()), ("osprey", ""));
    assert_eq!(
        ended,
        Some(Ran::Exited(laid::ASK_AGAIN)),
        "no link reaches it: {err}"
    );
    assert!(
        err.starts_with("osprey is out of reach now, so ask again: "),
        "{err}"
    );

    let taken = tern.asks.taking_a_run("osprey");
    let (_, said) = (tern.ran(ran_of(name, |of| of.end = true)).await).expect("answered");
    let sent = (tokio::time::timeout(PATIENCE, taken).await)
        .expect("osprey is asked in time")
        .expect("osprey is asked");
    assert_eq!(
        sent.ran.as_deref().map(|of| (of.name.as_str(), of.end)),
        Some((name, true)),
        "the ask goes whole"
    );
    assert!(sent.command.is_empty(), "it names no command: {sent:?}");
    assert_eq!(sent.by, Some(By::Person), "who asks is said as judged here");
    drop(said);
}
