//! Cases of a laid run: its name, its record, its holder and what is
//! kept of it.

use super::*;
use crate::wire::Ran;

/// A record as a node writes it before a holder has its run: laid
/// `by` for `quest`, to run `life` seconds.
fn laid_by(by: By, quest: Option<&str>, life: u64) -> Kept {
    Kept {
        name: "kestrel:abcdefghijklmnop".to_owned(),
        by,
        quest: quest.map(str::to_owned),
        from: "kestrel".to_owned(),
        sessions: Vec::new(),
        word: None,
        command: vec!["true".to_owned()],
        life,
        holder: 0,
        began_at: 0,
        cut_bytes: 0,
        ended: None,
    }
}

/// The letters every case here keeps its run under.
const LETTERS: &str = "abcdefghijklmnop";

/// Holds `script`, a shell's words, as the run kept in `kept`, laid
/// to run `life` seconds, until it ends or `stopped` resolves, and
/// answers its record.
async fn held_to_its_end(
    kept: &Path,
    script: &str,
    life: u64,
    stopped: impl Future<Output = ()>,
) -> Kept {
    let agent = By::Agent(crate::declared::Kind::Fence);
    keep(kept, LETTERS, &laid_by(agent, Some("QEST-1"), life)).expect("its record");
    let words = ["/bin/sh", "-c", script].map(str::to_owned);
    let path = file(kept, LETTERS, "json");
    holder::hold(&path, &words, |_| Ok(()), stopped)
        .await
        .expect("it is held to its end");
    record(kept, LETTERS).expect("its record reads")
}

/// What `tell_said` tells of the run kept in `kept`, as bytes.
async fn said_of(kept: &Path) -> Vec<u8> {
    let (ran, mut said) = tokio::sync::mpsc::channel(64);
    let told = async {
        tell_said(kept, LETTERS, &ran).await.expect("it is told");
        drop(ran);
    };
    let heard = async {
        let mut all = Vec::new();
        while let Some(Ran::Out(piece)) = said.recv().await {
            all.extend(crate::run::bytes(&piece).expect("base64"));
        }
        all
    };
    tokio::join!(told, heard).1
}

#[test]
fn a_laid_runs_name_is_its_machine_a_colon_and_sixteen_small_letters() {
    assert_eq!(
        named("kestrel:abcdefghijklmnop"),
        Some(("kestrel", "abcdefghijklmnop"))
    );
    for none in [
        "abcdefghijklmnop",
        ":abcdefghijklmnop",
        "kestrel:abcdefghijklmno",
        "kestrel:abcdefghijklmnopq",
        "kestrel:Abcdefghijklmnop",
        "kestrel:../../etc/passwd",
        "kestrel:abcdefgh/jklmnop",
    ] {
        assert_eq!(named(none), None, "{none} names no laid run");
    }
    let (drawn, again) = (drawn(), drawn());
    assert!(named(&format!("osprey:{drawn}")).is_some(), "{drawn}");
    assert_ne!(drawn, again, "each draw is its own");
}

#[tokio::test]
async fn a_holder_keeps_what_its_run_said_and_how_it_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let script = "echo out; echo err >&2; exit 3";
    let record = held_to_its_end(dir.path(), script, 60, std::future::pending()).await;

    let ended = record.ended.expect("its end is kept");
    assert_eq!((ended.code, ended.signal), (Some(3), None));
    assert_eq!(ended.how, How::ItsOwn);
    assert_eq!(ended.said, 8, "every byte it said is counted");
    assert_eq!(record.holder, std::process::id(), "its holder is named");
    assert!(
        record.began_at > 0 && ended.at >= record.began_at,
        "it began at {} and ended at {}",
        record.began_at,
        ended.at
    );
    let said = String::from_utf8(said_of(dir.path()).await).expect("text");
    assert!(said.contains("out\n") && said.contains("err\n"), "{said:?}");
    let stands = stands(dir.path(), "kestrel", LETTERS).expect("it stands");
    assert_eq!(stands.state, "ended");
    assert_eq!(stands.how.as_deref(), Some("its own"));
    assert_eq!((stands.said, stands.cut_bytes), (8, None));
    assert_eq!(code(&stands), 3, "an ask of it ends as it ended");
}

#[tokio::test(start_paused = true)]
async fn a_laid_run_is_ended_at_its_life_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = held_to_its_end(dir.path(), "sleep 600", 5, std::future::pending()).await;

    let ended = record.ended.expect("its end is kept");
    assert_eq!(ended.how, How::ItsLife);
    assert!(ended.signal.is_some(), "a signal ended it: {ended:?}");
    let stands = stands(dir.path(), "kestrel", LETTERS).expect("it stands");
    assert_eq!(stands.how.as_deref(), Some("its life"));
    assert_eq!(code(&stands), 128 + ended.signal.expect("its signal"));
}

#[tokio::test]
async fn a_holder_stopped_says_it_was_asked_only_where_the_word_was_kept() {
    use tokio::io::AsyncReadExt as _;
    for (asked, how) in [(true, How::Asked), (false, How::NotKnown)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // It is stopped once its run says, on a pipe of this case's,
        // that it began. The case holds the pipe open both ways, so
        // the run's word waits for no reader and reads as no end.
        let began = dir.path().join("began");
        let made = std::process::Command::new("mkfifo").arg(&began).status();
        assert!(made.is_ok_and(|made| made.success()), "a pipe is made");
        let pipe = fs::OpenOptions::new().read(true).write(true).open(&began);
        let pipe = tokio::net::unix::pipe::Receiver::from_file(pipe.expect("the pipe opens"));
        let mut pipe = pipe.expect("its reading end");
        let kept = dir.path().to_owned();
        let stopped = async move {
            let _ = pipe.read_exact(&mut [0; 1]).await;
            if asked {
                fs::write(file(&kept, LETTERS, "end"), b"").expect("the word that it was asked");
            }
        };
        let script = format!("echo began > '{}'; exec sleep 600", began.display());
        let record = held_to_its_end(dir.path(), &script, 60, stopped).await;

        let ended = record.ended.expect("its end is kept");
        assert_eq!(ended.how, how, "asked: {asked}");
        assert_eq!(ended.signal, Some(15), "it was told to end: {ended:?}");
        assert!(
            !file(dir.path(), LETTERS, "end").exists(),
            "the word goes with the run"
        );
    }
}

/// How many bytes of what the run kept in `kept` said are kept.
fn said_bytes(kept: &Path) -> u64 {
    kept_bytes(kept, LETTERS)
}

#[tokio::test]
async fn what_a_laid_run_said_past_its_bound_is_cut_from_its_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let most = SAID_KEPT + SAID_KEPT / 4;
    let script = format!("head -c {most} /dev/zero; printf last");
    let record = held_to_its_end(dir.path(), &script, 600, std::future::pending()).await;

    let ended = record.ended.expect("its end is kept");
    assert_eq!(ended.said, most + 4, "every byte it said is counted");
    let kept = said_bytes(dir.path());
    assert!(kept <= SAID_KEPT, "{kept} bytes are kept, past the bound");
    assert!(kept >= SAID_KEPT / 2, "{kept} bytes are kept, under half");
    assert_eq!(record.cut_bytes + kept, ended.said, "the rest is counted");
    let stands = stands(dir.path(), "kestrel", LETTERS).expect("it stands");
    assert_eq!(stands.cut_bytes, Some(record.cut_bytes));
    let said = said_of(dir.path()).await;
    assert_eq!(said.len() as u64, kept);
    assert!(said.ends_with(b"last"), "its newest is what is kept");
}

#[test]
fn only_the_person_and_a_session_of_its_hypha_end_a_laid_run() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let record = laid_by(agent, Some("QEST-1"), 60);
    assert_eq!(refuses(&record, By::Person, None), None);
    assert_eq!(refuses(&record, agent, Some("QEST-1")), None);
    let other = refuses(&record, agent, Some("QEST-2")).expect("another hypha's is refused");
    assert_eq!(
        other,
        "kestrel:abcdefghijklmnop was laid by a session of QEST-1, asked on kestrel: only a \
         session of the hypha a run was laid for, and the person, end it, so it runs on"
    );
    assert!(refuses(&record, agent, None).is_some(), "one of no hypha");
    let persons = laid_by(By::Person, None, 60);
    let refused = refuses(&persons, agent, None).expect("the person's is refused an agent");
    assert!(refused.contains("was laid by the person"), "{refused}");
    let unnamed = laid_by(agent, None, 60);
    let unnamed = refuses(&unnamed, agent, None).expect("no hypha matches none");
    assert!(
        unnamed.contains("was laid by an agent that named no hypha"),
        "{unnamed}"
    );
}

#[test]
fn a_run_with_no_end_kept_whose_holder_is_gone_ended_nobody_knows_how() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut record = laid_by(By::Person, None, 60);
    (record.holder, record.began_at) = (1, 1_797_000_000);
    keep(dir.path(), LETTERS, &record).expect("its record");

    let stands = stands(dir.path(), "kestrel", LETTERS).expect("it stands");
    assert_eq!(stands.state, "ended");
    assert_eq!(stands.how.as_deref(), Some("not known"));
    assert_eq!(
        (stands.code, stands.signal, stands.ended_at),
        (None, None, None)
    );
    assert_eq!(code(&stands), ASK_AGAIN, "never a made-up 0");

    let lock = fs::File::create(file(dir.path(), LETTERS, "lock")).expect("its lock");
    rustix::fs::flock(&lock, FlockOperation::LockExclusive).expect("held");
    let runs = super::stands(dir.path(), "kestrel", LETTERS).expect("it stands");
    assert_eq!((runs.state.as_str(), runs.how.as_deref()), ("runs", None));
    assert_eq!(code(&runs), STILL_RUNS);
    assert_eq!(
        super::stands(dir.path(), "kestrel", "zzzzzzzzzzzzzzzz"),
        None
    );
}

/// Keeps a record under `letters` in `kept`, ended `ago` before now
/// where it ended, and answers the lock that says it still runs
/// where it doesn't.
fn kept_one(kept: &Path, letters: &str, ended: Option<Duration>) -> Option<fs::File> {
    let mut record = laid_by(By::Person, None, 60);
    (record.holder, record.began_at) = (1, 1_797_000_000);
    let Some(ago) = ended else {
        keep(kept, letters, &record).expect("its record");
        let lock = fs::File::create(file(kept, letters, "lock")).expect("its lock");
        rustix::fs::flock(&lock, FlockOperation::LockExclusive).expect("held");
        return Some(lock);
    };
    record.ended = Some(Ended {
        at: 1_797_000_060,
        code: Some(0),
        signal: None,
        how: How::ItsOwn,
        said: 0,
    });
    keep(kept, letters, &record).expect("its record");
    let written = fs::File::options()
        .write(true)
        .open(file(kept, letters, "json"))
        .expect("its record opens");
    written
        .set_modified(SystemTime::now() - ago)
        .expect("its time is set");
    None
}

/// Sixteen letters for the `count`th record of a case.
fn lettered(count: usize) -> String {
    let (tens, ones) = (count / 26, count % 26);
    let letter = |at: usize| char::from(b'a' + u8::try_from(at % 26).expect("a letter"));
    format!("run{}{}{}", letter(tens / 26), letter(tens), letter(ones)) + "aaaaaaaaaa"
}

#[test]
fn a_machine_keeps_no_more_laid_runs_than_its_most_and_none_past_seven_days() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path();
    let day = Duration::from_secs(24 * 60 * 60);
    let _running: Vec<_> = (0..KEPT_MOST - 2)
        .map(|count| kept_one(kept, &lettered(count), None))
        .collect();
    kept_one(kept, "oldoldoldoldoldo", Some(day * 8));
    kept_one(kept, "ayerayerayerayer", Some(day * 2));
    assert!(place(kept).is_ok(), "one past seven days makes a place");
    assert_eq!(record(kept, "oldoldoldoldoldo"), None, "it is let go");

    kept_one(kept, "newnewnewnewnewn", Some(day));
    assert_eq!(all(kept).len(), KEPT_MOST, "it holds its most");
    assert!(
        place(kept).is_ok(),
        "the one ended longest ago makes a place"
    );
    assert_eq!(
        record(kept, "ayerayerayerayer"),
        None,
        "the oldest ended goes"
    );
    assert!(
        record(kept, "newnewnewnewnewn").is_some(),
        "the newer stays"
    );

    let _one_more = kept_one(kept, "moremoremoremore", None);
    let _newest = kept_one(kept, "newnewnewnewnewn", None);
    assert_eq!(all(kept).len(), KEPT_MOST);
    assert!(place(kept).is_err(), "none more where every one still runs");
    let full = full("kestrel");
    assert!(full.len() < 240, "{} letters: {full}", full.len());
    assert!(full.ends_with("and lay it again"), "{full}");
}

/// A program that stands in for a holder: it says `line` and ends.
fn a_holder_saying(dir: &Path, line: &str) -> Starter {
    let program = dir.join("holder");
    crate::stand_in::program(&program, &format!("#!/bin/sh\necho '{line}'\n"));
    Starter {
        program,
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    }
}

/// Lays `true` by `starter`, kept in `dir`'s `laid`, under `word`.
async fn lays(starter: &Starter, dir: &Path, word: Option<&str>) -> Result<LaidAs, Unlaid> {
    let mut record = laid_by(By::Person, None, 60);
    record.word = word.map(str::to_owned);
    let kept = dir.join("laid");
    let laying = Laying {
        starter,
        realm: "test",
        machine: "kestrel",
        kept: &kept,
        record,
    };
    let words = vec!["true".to_owned()];
    lay(laying, words, dir.to_owned(), (None, None), By::Person, &[]).await
}

#[tokio::test]
async fn a_run_is_laid_once_its_holder_says_it_holds_and_answers_its_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starter = a_holder_saying(dir.path(), "held 1797000042");

    let laid = lays(&starter, dir.path(), None).await.expect("it is laid");

    assert_eq!(
        (laid.machine.as_str(), laid.began_at),
        ("kestrel", 1_797_000_042)
    );
    let (machine, letters) = named(&laid.laid).expect("its name is a laid run's");
    assert_eq!(machine, "kestrel");
    let record = record(&dir.path().join("laid"), letters).expect("its record is kept");
    assert_eq!(record.name, laid.laid);
    let line = String::from_utf8(line(&laid).expect("a line")).expect("text");
    assert_eq!(
        line,
        format!(
            "{{\"laid\":\"{}\",\"machine\":\"kestrel\",\"began_at\":1797000042}}\n",
            laid.laid
        )
    );
}

#[tokio::test]
async fn a_run_whose_holder_says_it_did_not_start_is_not_laid_and_keeps_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starter = a_holder_saying(dir.path(), "failed: it did not start: no such program");

    let unlaid = lays(&starter, dir.path(), None).await;

    let why = "it did not start: no such program".to_owned();
    assert_eq!(unlaid, Err(Unlaid::Failed(why)));
    assert!(all(&dir.path().join("laid")).is_empty(), "nothing is kept");
    let silent = a_holder_saying(dir.path(), "");
    let Err(Unlaid::Failed(why)) = lays(&silent, dir.path(), None).await else {
        panic!("a holder that says nothing lays nothing");
    };
    assert_eq!(why, "its holder ended saying nothing");
}

#[tokio::test]
async fn a_run_laid_again_under_its_askers_word_answers_the_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starter = a_holder_saying(dir.path(), "held 7");

    let first = lays(&starter, dir.path(), Some("gate-1"))
        .await
        .expect("laid");
    // Its holder's own writing of itself and of when it began, which
    // the stand-in leaves out.
    let kept = dir.path().join("laid");
    let (_, letters) = named(&first.laid).expect("its name");
    let mut record = record(&kept, letters).expect("its record");
    (record.holder, record.began_at) = (1, 7);
    keep(&kept, letters, &record).expect("kept");
    let again = lays(&starter, dir.path(), Some("gate-1"))
        .await
        .expect("answered");
    let other = lays(&starter, dir.path(), Some("gate-2"))
        .await
        .expect("laid");
    let unworded = lays(&starter, dir.path(), None).await.expect("laid");

    assert_eq!(
        again, first,
        "the first is answered, and nothing more is laid"
    );
    assert_ne!(other.laid, first.laid, "another word lays another");
    assert_ne!(unworded.laid, first.laid, "no word lays another");
    assert_eq!(all(&kept).len(), 3);
}

#[test]
fn a_holders_scope_is_named_apart_from_a_sessions() {
    let program = Path::new("/bin/mycelium");
    assert_eq!(
        scoped(Scope::None, program, LETTERS, By::Person),
        ["/bin/mycelium"],
        "beside what starts it where nothing has a service manager"
    );
    let words = scoped(Scope::Apart, program, LETTERS, By::Person);
    assert_eq!(words.first().map(String::as_str), Some("systemd-run"));
    assert!(
        words.contains(&format!("--unit=mycelium-run-{LETTERS}")),
        "{words:?}"
    );
    assert!(
        words.contains(&"--slice=agents.slice".to_owned()),
        "{words:?}"
    );
    assert!(
        !words.iter().any(|word| word.contains("mycelium-pi-")),
        "a session's scope is read as a session: {words:?}"
    );
    assert_eq!(words.last().map(String::as_str), Some("/bin/mycelium"));
}

// A node reads who asks at its socket by the unit the asker runs in,
// and a holder's scope keeps nothing of who laid its run but its
// name. So an agent's is named apart from one the person lays, whose
// name stays as it was, and each keeps the opening other programs
// find a run's scope by.
#[test]
fn an_agents_holder_is_scoped_apart_from_one_the_person_lays() {
    let program = Path::new("/bin/mycelium");
    let agent = By::Agent(crate::declared::Kind::Fence);
    let agents = scoped(Scope::Apart, program, LETTERS, agent);
    let persons = scoped(Scope::Apart, program, LETTERS, By::Person);
    assert!(
        agents.contains(&format!("--unit=mycelium-run-a-{LETTERS}")),
        "an agent's says so in its name: {agents:?}"
    );
    assert!(
        persons.contains(&format!("--unit=mycelium-run-{LETTERS}")),
        "the person's is named as it was: {persons:?}"
    );
    assert_eq!(
        scoped(Scope::None, program, LETTERS, agent),
        ["/bin/mycelium"],
        "and where nothing has a service manager there is no scope to name"
    );
}
