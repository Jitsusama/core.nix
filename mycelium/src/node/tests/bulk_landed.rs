//! A carried session's scratch laid by the node of the machine its
//! parts landed on: the word of a landing as a client's line,
//! refused in words where the node reads none whole, and the lay it
//! asks where it does, as a laid run of the harness's own program
//! that its log follows to the end.

use super::super::makers::{self, a_machine};
use super::*;
use crate::bulk::unlaid;
use crate::declared::Kind;
use crate::hold::start::{Scope, Starter};
use crate::run::laid;

/// The word that every part of the cases' session landed from `from`.
fn landed(from: &str) -> Value {
    json!({"BulkLanded": {"quest": QUEST, "session": SESSION, "from": from}})
}

/// Has skiff hold under `dir` the done file kestrel left of the
/// cases' session, naming `parts`, and each of them `lies` says, by
/// its place, as it landed. Answers the folder they landed in.
fn carried_from_kestrel(dir: &Path, parts: &[&[u8]], lies: impl Fn(usize) -> bool) -> PathBuf {
    let scratch = dir.join("scratch").join(QUEST);
    let handover = scratch.join("handover").join("kestrel");
    let bulk = scratch.join("bulk").join("kestrel");
    fs::create_dir_all(&handover).expect("the handover is made");
    fs::create_dir_all(&bulk).expect("the parts' folder is made");
    let mut named = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let file = format!("{SESSION}.scratch.{}.tar", at + 1);
        if lies(at) {
            fs::write(bulk.join(&file), part).expect("the part");
        }
        let sum = crate::bulk::lines::sum_of(part);
        named.push(json!({"file": file, "bytes": part.len(), "sha256": sum}));
    }
    let done = json!({
        "session": SESSION,
        "scratch": {"archive": format!("{SESSION}.scratch.tar"), "parts": named},
    });
    let file = handover.join(format!("{SESSION}.done.json"));
    fs::write(file, done.to_string()).expect("the done file");
    bulk
}

#[tokio::test]
async fn a_node_refuses_in_words_a_landing_out_of_shape_unshared_or_with_a_part_yet_to_land() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff(dir.path(), true);
    let long = "k".repeat(65);

    for (session, from) in [("../0193-ab", "kestrel"), (SESSION, long.as_str())] {
        let word = json!({"BulkLanded": {"quest": QUEST, "session": session, "from": from}});
        assert_eq!(
            answers(&socket, word).await,
            json!({"Err": unlaid::no_landing_said("skiff")}),
            "a landing of {session} from {from}, one of them no plain name, is read as a word"
        );
    }
    let not_whole = json!({"Err": unlaid::not_whole("skiff", "kestrel", SESSION)});
    assert_eq!(
        answers(&socket, landed("kestrel")).await,
        not_whole,
        "a landing no done file is held of is taken"
    );
    let (first, second) = (vec![7_u8; 300], vec![9_u8; 500]);
    let bulk = carried_from_kestrel(dir.path(), &[&first, &second], |at| at == 0);
    assert_eq!(
        answers(&socket, landed("kestrel")).await,
        not_whole,
        "a landing whose last part has yet to land is taken"
    );
    let short = bulk.join(format!("{SESSION}.scratch.2.tar"));
    fs::write(short, &second[..499]).expect("a part a byte short");
    assert_eq!(
        answers(&socket, landed("kestrel")).await,
        not_whole,
        "a part a byte shorter than its done file names is read as landed"
    );

    let apart = tempfile::tempdir().expect("a temporary folder");
    let (_unsharing, socket) = skiff(apart.path(), false);
    assert_eq!(
        answers(&socket, landed("kestrel")).await,
        json!({"Err": unlaid::shares_none("skiff")}),
        "a node that shares no hyphae takes a landing"
    );
}

/// What stands in for a laid run's holder and runs nothing: it
/// counts its start and keeps the words and the session it was
/// started with, writes what its run said, takes away the files
/// named where any are, and keeps its record as held and ended by
/// itself with a code, before it says it holds.
const HOLDER: &str = r#"#!/bin/sh
echo started >> '@DIR@/starts'
printf '%s\n' "$@" > '@DIR@/words'
printf '%s' "${PI_SESSION_ID-none}" > '@DIR@/told'
while [ "$1" != --record ]; do shift; done
record=$2
printf '%s\n' 'reading what landed' '@LAST@' '' > "${record%.json}.out"
@TAKES@
read -r kept < "$record"
opens=${kept%%'"holder":0'*}
rest=${kept#*'"holder":0'}
ended='"ended":{"at":1797000050,"code":@CODE@,"how":"its own","said":64}'
printf '%s"holder":1%s,%s}' "$opens" "${rest%\}}" "$ended" > "$record.new"
mv "$record.new" "$record"
echo 'held 1797000042'
"#;

/// Skiff, a worker machine that shares hyphae and keeps their
/// scratch under `dir`, whose strict fence runs a command, and
/// which starts as each laid run's holder a stand-in ([`HOLDER`])
/// whose run said `last` last, took `takes` away and ended `code`.
fn laying(dir: &Path, code: i32, last: &str, takes: &[PathBuf]) -> Shared<Memory> {
    let (mut skiff, _) = a_machine(dir, makers::Keeps::AsAWorker, false);
    let scratch = dir.join("scratch");
    skiff.scratch = Some(scratch.clone());
    let mut keeps = (*skiff.keeps).clone().expect("it says its folders");
    keeps.shares = Some(crate::wire::Shares {
        quests: dir.join("quests"),
        scratch,
        home: dir.join("home"),
    });
    skiff.keeps = Arc::new(Ok(keeps));
    let takes = takes.iter().fold(String::new(), |takes, file| {
        format!("{takes}rm -f '{}'\n", file.display())
    });
    let program = dir.join("lays-holder");
    let script = HOLDER
        .replace("@DIR@", &dir.display().to_string())
        .replace("@LAST@", last)
        .replace("@TAKES@", takes.trim_end())
        .replace("@CODE@", &code.to_string());
    crate::stand_in::program(&program, &script);
    skiff.starter = Some(Arc::new(Starter {
        program,
        scope: Scope::None,
        kit: None,
        worker_socket: Some("/run/held/worker.sock".into()),
    }));
    skiff
}

/// What `skiff` answers the word that the cases' session landed
/// from kestrel, read from its JSON as a client's line is, so a
/// node from before the word fails the case as it would the client.
async fn told(skiff: &Shared<Memory>) -> Result<Response, String> {
    let word = serde_json::from_value::<Request>(landed("kestrel"))
        .map_err(|error| format!("not a request: {error}"))?;
    match answered(skiff, Ok(word)).await {
        Answer::Ok(response) => Ok(response),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// The lines of this case's log that hold `words`, once there are
/// `many` of them.
async fn logged(words: &str, many: usize) -> Vec<String> {
    let said = async {
        loop {
            let lines = crate::lines::said_holding(words);
            if lines.len() >= many {
                break lines;
            }
            tokio::task::yield_now().await;
        }
    };
    (tokio::time::timeout(PATIENCE, said).await).unwrap_or_else(|_| {
        let log = crate::lines::said();
        panic!("a minute on, the log holds {words:?} fewer than {many} times: {log:#?}")
    })
}

/// The name of the laid run `skiff`'s log says the lay of the cases'
/// session is, the last of `many` times it said one.
async fn laid_as(many: usize) -> String {
    let named = logged(&unlaid::laid_as(SESSION, ""), many).await;
    let name = named.last().and_then(|line| line.rsplit(' ').next());
    name.unwrap_or_default().to_owned()
}

// The lay is the harness's own, so it runs as the session whose
// scratch it lays: for that session's hypha, in the fence the
// session runs in here, which is the strict one for a session this
// node lists none of, and told where the hyphae's scratch lies and
// the worker socket, neither of which a run's shell has of itself.
#[tokio::test]
async fn a_node_told_every_part_landed_lays_the_scratch_as_a_run_of_the_sessions_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (first, second) = (vec![7_u8; 300], vec![9_u8; 500]);
    carried_from_kestrel(dir.path(), &[&first, &second], |_| true);
    let skiff = laying(dir.path(), 0, "laid", &[]);

    let answer = told(&skiff).await;
    let asks = logged("so this node asks its lay", 1).await;
    let name = laid_as(1).await;

    assert_eq!(
        answer,
        Ok(Response::Noted),
        "a landing read whole is answered otherwise than as noted"
    );
    assert_eq!(
        asks,
        [format!(
            "every part of {SESSION}'s scratch landed from kestrel, 2 parts of 800 bytes, so \
             this node asks its lay without waiting on a turn of the session's, to end within \
             720 s"
        )],
        "the log says otherwise what landed and how long its lay may run"
    );
    let (machine, letters) = laid::named(&name).expect("the log names a laid run");
    let kept = laid::kept_in(&skiff.runs.journal);
    let record = laid::record(&kept, letters).expect("the lay's record is kept");
    let word = record.word.clone().unwrap_or_default();
    assert_eq!(
        (machine, record.by, record.quest.as_deref(), record.life),
        ("skiff", By::Agent(Kind::Strict), Some(QUEST), 720),
        "the lay is laid otherwise than here, strictly fenced, for its hypha, for 720 s"
    );
    assert_eq!(
        (record.sessions, word.len(), word.starts_with("lays-")),
        (vec![SESSION.to_owned()], 37, true),
        "the lay is laid for another than its session, or under no word of its parts: {word}"
    );
    let words = fs::read_to_string(dir.path().join("words")).expect("the holder's words");
    let lines: Vec<&str> = words.lines().collect();
    let workspaces = format!(
        "PI_QUEST_WORKSPACES={}",
        dir.path().join("scratch").display()
    );
    let lays = [
        "env",
        workspaces.as_str(),
        "MYCELIUM_WORKER_SOCKET=/run/held/worker.sock",
        "pi-carry",
        "lays",
        "--session",
        SESSION,
    ];
    let fenced = lines.iter().position(|one| one.contains("FENCED=strict"));
    let run = lines.windows(lays.len()).position(|run| run == lays);
    assert!(
        fenced.zip(run).is_some_and(|(fenced, run)| fenced < run),
        "the holder isn't given the harness's lay through the strict fence's launcher: {words}"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("told")).ok().as_deref(),
        Some(SESSION),
        "the lay isn't told the session whose scratch it lays"
    );
}

// A word comes again where a stream found the last part laid, and
// the parts lie whole until a lay takes them: the run is laid under
// a word made of its parts, so the second is answered the first.
#[tokio::test]
async fn a_lay_is_said_in_the_log_to_its_end_and_a_second_word_of_it_lays_no_second_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let part = vec![7_u8; 300];
    carried_from_kestrel(dir.path(), &[&part], |_| true);
    let last = format!("pi-carry: lays {SESSION}: its part read \"short\"");
    let skiff = laying(dir.path(), 75, &last, &[]);

    let first = told(&skiff).await;
    let name = laid_as(1).await;
    let ended = logged(&format!("{name}, ended "), 1).await;
    let second = told(&skiff).await;
    let again = laid_as(2).await;
    logged(&format!("{name}, ended "), 2).await;

    assert_eq!(
        (first, second),
        (Ok(Response::Noted), Ok(Response::Noted)),
        "a landing read whole is answered otherwise than as noted, each time it is said"
    );
    assert_eq!(
        ended,
        [format!(
            "the lay of {SESSION}'s scratch, {name}, ended 75: not every part had landed as \
             it read them, so the session's own turn lays it; it said last: \"pi-carry: lays \
             {SESSION}: its part read \\\"short\\\"\""
        )],
        "the log says otherwise how the lay ended and what it said last"
    );
    let starts = fs::read_to_string(dir.path().join("starts")).unwrap_or_default();
    assert_eq!(
        (again, starts.lines().count()),
        (name, 1),
        "a second word of one landing lays a run of its own"
    );
}

// A lay takes a part away as it lays it, and a harness from before
// a lay said how it went ends 0 whatever it did: so 0 is said as
// laid only where no part the done file names lies there, and by
// the count of them where any does.
#[tokio::test]
async fn a_lay_that_ended_0_is_said_as_laid_only_where_it_left_no_part_lying() {
    let takes = |bulk: &Path| [1, 2].map(|part| bulk.join(format!("{SESSION}.scratch.{part}.tar")));
    let left = "ended 0 with 2 of its parts still lying where they landed";
    let cases = [(true, "ended 0: laid, or laid already"), (false, left)];
    for (case, (taken, said)) in cases.into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (first, second) = (vec![7_u8; 300], vec![9_u8; 500]);
        let bulk = carried_from_kestrel(dir.path(), &[&first, &second], |_| true);
        let takes = if taken {
            takes(&bulk).to_vec()
        } else {
            Vec::new()
        };
        let skiff = laying(dir.path(), 0, "laid", &takes);

        let answer = told(&skiff).await;
        let name = laid_as(case + 1).await;
        let ended = logged(&format!("{name}, ended "), 1).await;

        assert_eq!(
            answer,
            Ok(Response::Noted),
            "a landing read whole isn't noted"
        );
        assert_eq!(
            ended,
            [format!(
                "the lay of {SESSION}'s scratch, {name}, {said}; it said last: \"laid\""
            )],
            "a lay that ended 0, its parts taken away or not ({taken}), is said otherwise"
        );
    }
}
