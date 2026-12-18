//! What no argument list shows of a start that hands its session
//! first words and a seed. The real holder is started twice: as
//! `holds add` starts one, and as a node from before the words left
//! a holder's arguments starts one, with the command whole. Each is
//! read from outside, by what the kernel says a process was started
//! with. The words reach the session in its environment all the
//! same, and the hold's record says its command whole.
//!
//! Whoever lists a machine's processes reads every argument of each,
//! whatever account runs it. A session's first words stood so for
//! the session's life, and a program that looked for another by its
//! name found the session whose words only said that name.
#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead as _, BufReader};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long a holder has to hold and its program to say what it was
/// handed, on a machine building much else; a case that passes waits
/// none of it out.
const PATIENCE: Duration = Duration::from_secs(60);

/// A home for one case, short enough for the socket a holder binds
/// under it and this account's alone, holding the folder its hold
/// begins in, which a sprout's guard holds to be another than home,
/// and a `pi` that says the first words and the seed its environment
/// holds, each in a file of the home, and then stays. The files are
/// named by the home's own path: a holder starts its program in the
/// person's environment as it stands, whose home is another.
fn home() -> tempfile::TempDir {
    const SHORT: usize = 50;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= SHORT)
        .unwrap_or_else(|| "/tmp".into());
    let home = tempfile::tempdir_in(&within).expect("a temporary home");
    for folder in ["r", "work", "bin"] {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(home.path().join(folder))
            .expect("a folder of the home");
    }
    let at = home.path().display();
    let says = |name: &str, file: &str| {
        format!(
            "printf '%s' \"${{{name}-unset}}\" > '{at}/{file}.new' && \
             mv '{at}/{file}.new' '{at}/{file}'\n"
        )
    };
    let seed = says("QUEST_WORKFLOW_SPROUT", "seed");
    let first = says("QUEST_WORKFLOW_FIRST_TEXT", "first");
    program(
        &home.path().join("bin"),
        "pi",
        &format!("{seed}{first}exec sleep 300\n"),
    );
    home
}

/// Puts `body` in place as the program `name` in `dir`, by a child
/// process, since another case's fork holding the file open for
/// writing would keep it from running.
fn program(dir: &Path, name: &str, body: &str) {
    let text = dir.join(format!("{name}.sh"));
    fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the program is written");
    let put = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join(name))
        .status()
        .expect("install runs");
    assert!(put.success(), "{name} is put in place");
}

/// The first words and the seed a case's start hands its session,
/// each holding the name of the case's own home, which no other run
/// of these cases on the machine holds.
fn handed(home: &Path) -> (String, String) {
    let own = home.file_name().expect("a home's own name");
    let own = own.to_str().expect("a name of text");
    (
        format!("mend the reef {own} and say so"),
        format!(r#"{{"v":1,"words":"sound the reef {own}"}}"#),
    )
}

/// `mycelium` run with `args` in `home`, finding the home's `pi`
/// first on its path, and no service manager of the person the
/// cases run as, whose environment a holder would lay over its own
/// at each start.
fn with_its_pi(home: &Path, args: &[&str]) -> std::process::Command {
    let mut command = mycelium(home, args);
    let path = std::env::var("PATH").unwrap_or_default();
    command
        .env("PATH", format!("{}:{path}", home.join("bin").display()))
        .env_remove("DBUS_SESSION_BUS_ADDRESS");
    command
}

/// What the kernel says the process `pid` was started with, each
/// argument a word.
fn arguments(pid: u64) -> Vec<String> {
    let said = fs::read(format!("/proc/{pid}/cmdline")).expect("a process's arguments");
    said.split(|byte| *byte == 0)
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect()
}

/// Every process this one may read the arguments of that holds
/// `words` in one of them, each with its arguments.
fn processes_showing(words: &str) -> Vec<(String, Vec<u8>)> {
    let processes = fs::read_dir("/proc").expect("the processes of this machine");
    processes
        .filter_map(Result::ok)
        .filter_map(|process| {
            let pid = process.file_name().to_str()?.parse::<u32>().ok()?;
            let said = fs::read(process.path().join("cmdline")).ok()?;
            let shows = said
                .windows(words.len())
                .any(|part| part == words.as_bytes());
            shows.then(|| (pid.to_string(), said))
        })
        .collect()
}

/// The record of the hold `id` kept under `home`.
fn record(home: &Path, id: &str) -> serde_json::Value {
    let held = home.join("r").join("mycelium").join("work.held");
    let said = fs::read(held.join(format!("{id}.json"))).expect("the hold's record");
    serde_json::from_slice(&said).expect("a record")
}

/// What the session of a hold under `home` says it was handed, its
/// first words and its seed, once it has said both.
fn session_says(home: &Path) -> (String, String) {
    made(home, &home.join("first"), PATIENCE);
    let said = |file: &str| fs::read_to_string(home.join(file)).expect("what the session said");
    (said("first"), said("seed"))
}

/// A holder told to end as the case that started it is done with
/// it, which ends its program with it.
struct Ends(u64);

impl Drop for Ends {
    fn drop(&mut self) {
        let pid = i32::try_from(self.0).ok();
        if let Some(pid) = pid.and_then(rustix::process::Pid::from_raw) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
        }
    }
}

/// A holder this case started itself, waited on once told to end.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        drop(Ends(u64::from(self.0.id())));
        let _ = self.0.wait();
    }
}

// A sprouted session's first words and its seed stood whole as
// arguments of its holder for the session's life: a holder of 33
// arguments and 11,243 bytes, read by every account of its machine
// through its list of processes. Two keepers that looked for a
// running program by its name passed their machine over, since a
// session's first words said that name.
#[test]
fn a_starts_first_words_and_seed_stand_in_no_argument_of_any_process() {
    let home = home();
    let home = home.path();
    let (first, seed) = handed(home);
    let command = mycelium::sprout::command(&first, Some(&seed));
    let work = home.join("work");
    let work = work.to_str().expect("a path of text");
    let words: Vec<&str> = ["holds", "add", "--detached", "--folder", work, "--"]
        .into_iter()
        .chain(command.iter().map(String::as_str))
        .collect();

    let started = with_its_pi(home, &words).output().expect("a hold added");
    let id = String::from_utf8_lossy(&started.stdout).trim().to_owned();
    assert!(
        started.status.success() && !id.is_empty(),
        "the hold wasn't started, so nothing can be read of it: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    let kept = record(home, &id);
    let holder = kept["holder"].as_u64().expect("the record says its holder");
    let _ends = Ends(holder);

    assert_eq!(
        session_says(home),
        (first.clone(), seed.clone()),
        "the session's environment holds other first words or another seed than its start \
         handed it"
    );
    let shown = arguments(holder);
    assert!(
        shown.iter().any(|word| word == "holder") && shown.contains(&id),
        "the process the record names is no holder of this hold, so its arguments say \
         nothing of one: {shown:?}"
    );
    assert!(
        shown.iter().any(|word| word == "pi"),
        "the holder's arguments no longer say the program it holds: {shown:?}"
    );
    for (what, words) in [("first words", &first), ("seed", &seed)] {
        assert!(
            !shown.iter().any(|word| word.contains(words.as_str())),
            "the holder's own arguments hold the session's {what}, which every account of \
             the machine reads there: {shown:?}"
        );
        let showing = processes_showing(words);
        assert!(
            showing.is_empty(),
            "a process of this machine holds the session's {what} among its arguments: {:?}",
            showing
                .iter()
                .map(|(pid, said)| (pid, String::from_utf8_lossy(said)))
                .collect::<Vec<_>>()
        );
    }
    let recorded: Vec<String> =
        serde_json::from_value(record(home, &id)["command"].clone()).expect("a command");
    assert_eq!(
        recorded, command,
        "the hold's record says another command than the one started, so whoever reads what \
         a start hands its session there reads it wrong"
    );
}

// What a holder is handed may add to the command its arguments show
// only the words those leave out: a holder that took any command its
// standard input gave it would hold a program nobody reads in its
// arguments.
#[test]
fn a_holder_handed_another_command_than_its_arguments_show_holds_nothing() {
    use std::io::Write as _;

    let home = home();
    let home = home.path();
    let (first, _) = handed(home);
    let work = home.join("work");
    let work = work.to_str().expect("a path of text");
    let told = ["holder", "--id", "other1", "--folder", work];
    let words: Vec<&str> = told
        .into_iter()
        .chain(["--handed", "--", "env", "pi"])
        .collect();
    let said = format!("QUEST_WORKFLOW_FIRST_TEXT={first}");
    let other = format!("env\0{said}\0pi\0--session\0another\0");

    let mut holder = with_its_pi(home, &words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let mut input = holder.stdin.take().expect("its standard input");
    // A holder that never reads it has closed it, which the lines
    // below say better than a write that failed.
    let _ = input.write_all(other.as_bytes());
    drop(input);
    let ended = holder.wait_with_output().expect("the holder ends");
    let said = String::from_utf8_lossy(&ended.stdout);
    assert_eq!(
        said.trim(),
        "what its standard input handed its holder isn't the whole of the command its \
         arguments show: its words differ",
        "a holder handed another command than it shows doesn't tell its starter so"
    );
    assert!(
        !ended.status.success() && !home.join("first").exists(),
        "a holder handed another command than it shows held it, or ended as though it had"
    );
}

/// A launcher in `home` that says each word it was started with in
/// the home's `launched` and then runs what follows its `--`.
fn launcher_that_says_its_words(home: &Path) -> PathBuf {
    let at = home.display();
    let body = format!(
        "printf '%s\\n' \"$@\" > '{at}/launched.new' && \
         mv '{at}/launched.new' '{at}/launched'\nshift\nexec \"$@\"\n"
    );
    program(&home.join("bin"), "launcher", &body);
    home.join("bin").join("launcher")
}

// A holder starts its program within the launcher its machine
// declares, and a launcher that stays beside what it runs, as one
// that runs it as another account does, held the command's words in
// its own arguments for the session's life. A node from before the
// words left a holder's arguments starts a holder with the command
// whole: that holder holds the words, and what it starts holds none.
#[test]
fn a_holder_started_with_its_command_whole_shows_what_it_starts_none_of_what_it_hands() {
    let home = home();
    let home = home.path();
    let (first, seed) = handed(home);
    let command = mycelium::sprout::command(&first, Some(&seed));
    let launcher = launcher_that_says_its_words(home);
    let within = serde_json::json!([launcher, "--"]).to_string();
    let work = home.join("work");
    let work = work.to_str().expect("a path of text");
    let told = ["holder", "--id", "whole1", "--folder", work, "--within"];
    let words: Vec<&str> = told
        .into_iter()
        .chain([within.as_str(), "--"])
        .chain(command.iter().map(String::as_str))
        .collect();

    let mut holder = with_its_pi(home, &words)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let mut said = String::new();
    BufReader::new(holder.stdout.take().expect("its standard output"))
        .read_line(&mut said)
        .expect("the holder says how it went");
    let _running = Running(holder);
    assert_eq!(
        said.trim(),
        "held",
        "a holder started as a node from before starts one holds its program no longer"
    );

    assert_eq!(
        session_says(home),
        (first.clone(), seed.clone()),
        "the session's environment holds other first words or another seed than its start \
         handed it"
    );
    let began = fs::read_to_string(home.join("launched")).expect("what the launcher was told");
    assert!(
        began.lines().any(|word| word == "pi") && began.lines().any(|word| word == "sprout"),
        "the launcher wasn't started with the command its holder holds: {began}"
    );
    let program = record(home, "whole1")["pid"]
        .as_u64()
        .expect("the record says its program");
    let started = arguments(program).join("\n");
    for (what, words) in [("first words", &first), ("seed", &seed)] {
        assert!(
            !began.contains(words.as_str()),
            "the launcher's arguments hold the session's {what}, which stand there for as \
             long as the launcher does: {began}"
        );
        assert!(
            !started.contains(words.as_str()),
            "the program's own arguments hold the session's {what}: {started}"
        );
    }
}
