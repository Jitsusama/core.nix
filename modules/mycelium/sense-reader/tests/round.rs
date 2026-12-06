//! Rounds made against a stand-in mycelium and stand-in programs, each a
//! script in a folder of the test's own that keeps what it was asked.
//! Long because every case makes its round on the one stand-in machine
//! built here, its mycelium and its programs, which a split would have
//! to pass from file to file.

mod common;

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::executable;

use sense_reader::hosts::{Host, Told};
use sense_reader::round::{Outcome, Patience, Round};
use sense_reader::stand::Kept;
use serde_json::{Value, json};

/// A mycelium that answers `wants` from `wants-REALM` beside it, failing
/// where there's none, keeps what it's handed to `found-REALM`,
/// refusing a line where `refuses-REALM` is there, and takes how a
/// receptor stands unless `deaf-REALM` is there, which it then says.
const MYCELIUM: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$*" >> "$here/asked"
case "$4" in
wants)
    [ -f "$here/wants-$2" ] || { echo "no node answers" >&2; exit 1; }
    cat "$here/wants-$2"
    ;;
found)
    cat > "$here/found-$2"
    echo "moved 1, same 0, unwanted 0, refused 0"
    [ ! -f "$here/refuses-$2" ] || { echo "a line named a field it has none of" >&2; exit 1; }
    ;;
say)
    [ ! -f "$here/deaf-$2" ] || { cat "$here/deaf-$2" >&2; exit 2; }
    ;;
esac
"#;

/// A program that keeps what it was asked and given beside it, says what
/// its `.says` holds and ends as its `.ends` says.
const PROGRAM: &str = r#"#!/bin/sh
cat > "$0.asked"
echo "$1|$STATE_DIRECTORY|${CREDENTIAL_FILE-none}|${CREDENTIALS_DIRECTORY-none}" > "$0.given"
cat "$0.says"
exit "$(cat "$0.ends")"
"#;

const TERN: &str = "changes/git.example/jsama/tern";

thread_local! {
    /// When the round a case is making first read its clock, none
    /// before it has.
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// How long the case says that round runs.
    static RUNS: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// The clock a case's round reads: the moment of its first reading,
/// and at every reading after it that moment and how long the case says
/// the round runs, however long the builder took over it. A case makes
/// its round on its own thread, so each has a clock of its own.
fn clock() -> Instant {
    STARTED.get().map_or_else(
        || {
            let now = Instant::now();
            STARTED.set(Some(now));
            now
        },
        |started| started + RUNS.get(),
    )
}

/// A machine's stand-ins: mycelium, the reader's state and what it's told.
struct Machine {
    folder: tempfile::TempDir,
    told: Told,
    /// How long a program may take: the reader's own patience, unless a
    /// case is of a program that never ends.
    reading: Duration,
    /// What keeps its rounds coming, where a case is of the reader
    /// saying itself.
    kept: Option<Kept>,
    /// How long each round's clock says it ran: no time at all, so
    /// what is said of how often is the wait alone however loaded the
    /// builder, unless a case is of a slow round.
    ran: Duration,
}

impl Machine {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        executable(&folder.path().join("mycelium"), MYCELIUM);
        fs::create_dir(folder.path().join("state")).expect("the state folder is made");
        Self {
            folder,
            told: Told {
                hosts: std::collections::BTreeMap::new(),
            },
            reading: Patience::default().reading,
            kept: None,
            ran: Duration::ZERO,
        }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// What `realm`'s node says its cells sense.
    fn wants(&self, realm: &str, units: &[&str]) {
        fs::write(self.at(&format!("wants-{realm}")), a_line_each(units))
            .expect("what is wanted is written");
    }

    /// A program named `name` that says `says` and ends `ends`.
    fn program(&self, name: &str, says: &[Value], ends: i32) -> PathBuf {
        let program = self.at(name);
        executable(&program, PROGRAM);
        fs::write(self.at(&format!("{name}.says")), a_line_each(says))
            .expect("its lines are written");
        fs::write(self.at(&format!("{name}.ends")), ends.to_string()).expect("its end is written");
        program
    }

    /// Names `programs` as what reads `host`, every minute.
    fn reads(&mut self, host: &str, programs: Vec<PathBuf>, credential: Option<&str>) {
        self.told.hosts.insert(
            host.to_owned(),
            Host {
                programs,
                credential: credential.map(str::to_owned),
                every: 60,
            },
        );
    }

    /// A round for `realms` at `now`, and what it said on the way.
    fn round(&self, realms: &[&str], now: u64) -> (Outcome, String) {
        let realms: Vec<String> = realms.iter().map(|&realm| realm.to_owned()).collect();
        let credentials = self.at("credentials");
        let mut notes = Vec::new();
        STARTED.set(None);
        RUNS.set(self.ran);
        let outcome = Round {
            source: "changes",
            mycelium: &self.at("mycelium"),
            realms: &realms,
            told: &self.told,
            state: &self.at("state"),
            credentials: credentials.is_dir().then_some(credentials.as_path()),
            now,
            patience: Patience {
                reading: self.reading,
                ..Patience::default()
            },
            kept: self.kept,
            clock,
        }
        .make(&mut notes);
        (outcome, String::from_utf8(notes).expect("notes are text"))
    }

    /// The JSON lines kept at `name`, none where it was never written.
    fn lines(&self, name: &str) -> Vec<Value> {
        let Ok(text) = fs::read_to_string(self.at(name)) else {
            return Vec::new();
        };
        text.lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect()
    }

    fn text(&self, name: &str) -> String {
        fs::read_to_string(self.at(name)).unwrap_or_default()
    }
}

/// Each of `said` on a line of its own.
fn a_line_each<Said: ToString>(said: &[Said]) -> String {
    said.iter()
        .flat_map(|each| [each.to_string(), "\n".to_owned()])
        .collect()
}

fn holds(unit: &str, fields: &Value) -> Value {
    json!({"unit": unit, "fields": fields})
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[test]
fn each_wanted_host_is_read_once_and_each_node_handed_what_its_own_cells_want() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN, "changes/forge/a/b/7"]);
    machine.wants(
        "work",
        &["changes/git.example/jsama/tern/12", "changes/forge/a/b/7"],
    );
    let open = json!({"state": "open"});
    let git = machine.program(
        "git",
        &[
            holds("changes/git.example/jsama/tern/12", &open),
            holds("changes/git.example/jsama/tern/13", &open),
            holds("changes/git.example/jsama/skiff/1", &open),
        ],
        0,
    );
    let forge = machine.program("forge", &[holds("changes/forge/a/b/7", &open)], 0);
    machine.reads("git.example", vec![git], None);
    machine.reads("forge", vec![forge], None);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(
        outcome,
        Outcome {
            answered: names(&["home", "work"]),
            read: names(&["forge", "git.example"]),
            ..Outcome::default()
        }
    );
    assert_eq!(
        machine.lines("git.asked"),
        [
            holds(TERN, &json!({})),
            holds("changes/git.example/jsama/tern/12", &json!({})),
        ],
        "one read for both realms, a change wanted beside its repository named too"
    );
    assert_eq!(
        machine.lines("forge.asked"),
        [holds("changes/forge/a/b/7", &json!({}))],
        "a unit both realms want is named once"
    );
    assert_eq!(
        machine.text("git.given"),
        format!(
            "read|{}|none|none\n",
            machine.at("state/hosts/git.example").display()
        )
    );
    assert_eq!(
        machine.lines("found-home"),
        [
            holds("changes/forge/a/b/7", &open),
            holds("changes/git.example/jsama/tern/12", &open),
            holds("changes/git.example/jsama/tern/13", &open),
        ]
    );
    assert_eq!(
        machine.lines("found-work"),
        [
            holds("changes/forge/a/b/7", &open),
            holds("changes/git.example/jsama/tern/12", &open),
        ]
    );
    assert_eq!(
        notes,
        format!(
            "sense-reader: 1 lines of {} named units nobody asked\n",
            machine.at("git").display()
        )
    );
    assert_eq!(
        machine.text("asked").lines().collect::<Vec<_>>(),
        [
            "--realm home receptors wants changes",
            "--realm work receptors wants changes",
            "--realm home receptors found changes",
            "--realm work receptors found changes",
        ]
    );
}

#[test]
fn with_nothing_wanted_no_program_runs_and_no_node_is_told() {
    let mut machine = Machine::new();
    machine.wants("home", &[]);
    let git = machine.program("git", &[], 0);
    machine.reads("git.example", vec![git], None);

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(
        outcome,
        Outcome {
            answered: names(&["home"]),
            ..Outcome::default()
        }
    );
    assert_eq!(outcome.short(), None);
    assert_eq!(notes, "");
    assert!(!machine.at("git.asked").exists(), "the program wasn't run");
    assert_eq!(
        machine.text("asked"),
        "--realm home receptors wants changes\n"
    );
}

#[test]
fn a_host_is_read_again_only_once_its_seconds_have_passed() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN]);
    let git = machine.program(
        "git",
        &[holds("changes/git.example/jsama/tern/12", &json!({}))],
        0,
    );
    machine.reads("git.example", vec![git], None);

    let read_at = |now| {
        let _ = fs::remove_file(machine.at("git.asked"));
        let (outcome, _) = machine.round(&["home"], now);
        (outcome.read.len(), machine.at("git.asked").exists())
    };

    assert_eq!(read_at(1000), (1, true));
    assert_eq!(
        read_at(1059),
        (0, false),
        "a round a second early reads nothing"
    );
    assert_eq!(read_at(1060), (1, true));
}

#[test]
fn a_later_program_reads_what_the_earlier_said_and_its_fields_are_kept_over_them() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN]);
    let twelve = "changes/git.example/jsama/tern/12";
    let first = machine.program(
        "first",
        &[holds(
            twelve,
            &json!({"checks": "failing", "failed": ["lint"], "advice": "none"}),
        )],
        0,
    );
    let second = machine.program(
        "second",
        &[holds(twelve, &json!({"advice": "findings"}))],
        0,
    );
    machine.reads("git.example", vec![first, second], None);

    machine.round(&["home"], 1000);

    assert_eq!(
        machine.lines("second.asked"),
        [
            holds(TERN, &json!({})),
            holds(
                twelve,
                &json!({"checks": "failing", "failed": ["lint"], "advice": "none"})
            ),
        ]
    );
    assert_eq!(
        machine.lines("found-home"),
        [holds(
            twelve,
            &json!({"checks": "failing", "failed": ["lint"], "advice": "findings"})
        )]
    );
}

#[test]
fn a_program_that_read_none_says_nothing_and_its_host_is_said_unread() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN, "changes/forge/a/b/7"]);
    let open = json!({"state": "open"});
    let git = machine.program(
        "git",
        &[holds("changes/git.example/jsama/tern/12", &open)],
        2,
    );
    let forge = machine.program("forge", &[holds("changes/forge/a/b/7", &open)], 1);
    machine.reads("git.example", vec![git, machine.at("missing")], None);
    machine.reads("forge", vec![forge], None);

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(
        outcome,
        Outcome {
            answered: names(&["home"]),
            read: names(&["forge"]),
            unread: names(&["git.example"]),
            ..Outcome::default()
        }
    );
    assert_eq!(
        outcome.short().as_deref(),
        Some("nothing read of git.example")
    );
    assert_eq!(
        machine.lines("found-home"),
        [holds("changes/forge/a/b/7", &open)],
        "what a program that read some said is kept, and no other's"
    );
    for said in [
        format!(
            "{} read nothing of git.example: it ended 2",
            machine.at("git").display()
        ),
        format!(
            "{} read nothing of git.example: it couldn't be run",
            machine.at("missing").display()
        ),
    ] {
        assert!(notes.contains(&said), "{said} isn't in {notes}");
    }
}

#[test]
fn a_program_that_never_ends_is_stopped_and_its_host_is_said_unread() {
    let mut machine = Machine::new();
    machine.wants("home", &["changes/slow/a/b/1"]);
    let slow = machine.at("slow");
    executable(
        &slow,
        "#!/bin/sh\necho '{\"unit\": \"changes/slow/a/b/1\", \"fields\": {}}'\nsleep 600\n",
    );
    machine.reads("slow", vec![slow], None);
    // Only the program that never ends runs in this round, so a short
    // patience can stop nothing that a loaded machine merely slowed.
    machine.reading = Duration::from_millis(300);

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(
        outcome,
        Outcome {
            answered: names(&["home"]),
            unread: names(&["slow"]),
            ..Outcome::default()
        }
    );
    assert_eq!(
        machine.lines("found-home"),
        Vec::<Value>::new(),
        "what a stopped program printed is handed to no node"
    );
    let said = format!(
        "{} read nothing of slow: it was stopped after 0 s",
        machine.at("slow").display()
    );
    assert!(notes.contains(&said), "{said} isn't in {notes}");
}

#[test]
fn a_host_s_credential_is_handed_to_its_programs_alone_and_one_not_loaded_reads_nothing() {
    let mut machine = Machine::new();
    machine.wants(
        "home",
        &[TERN, "changes/forge/a/b/7", "changes/keyless/a/b/1"],
    );
    fs::create_dir(machine.at("credentials")).expect("the credentials folder is made");
    fs::write(machine.at("credentials/git-token"), "planted").expect("a credential is loaded");
    let git = machine.program("git", &[], 0);
    let forge = machine.program("forge", &[], 0);
    let keyless = machine.program("keyless", &[], 0);
    machine.reads("git.example", vec![git], Some("git-token"));
    machine.reads("forge", vec![forge], Some("forge-token"));
    machine.reads("keyless", vec![keyless], None);

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(outcome.read, names(&["git.example", "keyless"]));
    assert_eq!(outcome.unread, names(&["forge"]));
    assert_eq!(
        machine.text("git.given"),
        format!(
            "read|{}|{}|none\n",
            machine.at("state/hosts/git.example").display(),
            machine.at("credentials/git-token").display()
        )
    );
    assert_eq!(
        machine.text("keyless.given"),
        format!(
            "read|{}|none|none\n",
            machine.at("state/hosts/keyless").display()
        ),
        "a host naming no credential is handed none, nor the folder they are in"
    );
    assert!(
        !machine.at("forge.asked").exists(),
        "forge's program wasn't run"
    );
    assert_eq!(
        notes,
        "sense-reader: forge isn't read: its credential forge-token wasn't loaded\n"
    );
}

#[test]
fn a_node_that_doesnt_answer_is_left_out_and_never_read_as_wanting_nothing() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN]);
    let git = machine.program(
        "git",
        &[holds("changes/git.example/jsama/tern/12", &json!({}))],
        0,
    );
    machine.reads("git.example", vec![git], None);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.answered, names(&["home"]));
    assert_eq!(outcome.unanswered, names(&["work"]));
    assert_eq!(
        outcome.short(),
        None,
        "a node newly silent may be one starting, which ends no round short"
    );
    assert_eq!(
        machine.lines("found-home").len(),
        1,
        "the realm that answered is served"
    );
    assert!(
        !machine.at("found-work").exists(),
        "the one that didn't is told nothing"
    );
    assert_eq!(
        notes,
        "sense-reader: the work realm's node didn't say what its cells sense, as one \
         starting doesn't, so the round is no shorter for it until it has said nothing \
         for 300 s: it ended 1: no node answers\n"
    );
}

#[test]
fn a_node_silent_five_minutes_ends_the_round_short_and_one_that_answered_starts_over() {
    let machine = Machine::new();
    machine.wants("home", &[]);
    let short = Some("no answer from the realm work");
    let mut last = String::new();
    for (now, ends) in [
        (1000, None),
        (1120, None),
        (1299, None),
        (1300, short),
        (1420, short),
    ] {
        let (outcome, notes) = machine.round(&["home", "work"], now);
        assert_eq!(
            outcome.short().as_deref(),
            ends,
            "at {now}, silent since 1000: {notes}"
        );
        last = notes;
    }
    assert_eq!(
        last,
        "sense-reader: the work realm's node didn't say what its cells sense, and hasn't \
         for 420 s: it ended 1: no node answers\n",
        "past its time the silence is said with how long it has lasted"
    );
    machine.wants("work", &[]);
    let (outcome, notes) = machine.round(&["home", "work"], 1480);
    assert_eq!(
        (outcome.short(), notes.as_str()),
        (None, ""),
        "it answers again"
    );
    fs::remove_file(machine.at("wants-work")).expect("the node stops answering again");
    for (now, ends) in [(1540, None), (1839, None), (1840, short)] {
        let (outcome, notes) = machine.round(&["home", "work"], now);
        assert_eq!(
            outcome.short().as_deref(),
            ends,
            "at {now}, silent anew since 1540: {notes}"
        );
    }
    let (outcome, notes) = machine.round(&["home", "work"], 900);
    assert_eq!(
        outcome.short(),
        None,
        "a silence stamped ahead of the clock is counted from now, so a clock set back \
         gives it five minutes more and never holds it unsaid for good: {notes}"
    );
    let (outcome, notes) = machine.round(&["home", "work"], 1200);
    assert_eq!(outcome.short().as_deref(), short, "{notes}");
}

#[test]
fn a_silence_that_cant_be_kept_or_read_is_given_no_time() {
    let machine = Machine::new();
    machine.wants("home", &[]);
    fs::create_dir(machine.at("state/silent.json")).expect("a folder where the file goes");

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(
        outcome.short().as_deref(),
        Some("no answer from the realm work"),
        "when its silence began can't be told, so it is taken as a node that is down: \
         {notes}"
    );
    assert!(
        notes.contains("silent.json couldn't be read, so no node's silence is taken as a start")
            && notes.ends_with(
                "sense-reader: the work realm's node didn't say what its cells sense: \
                 it ended 1: no node answers\n"
            ),
        "why is said, and the silence as it was before any was given time: {notes}"
    );
}

#[test]
fn a_node_naming_what_is_no_unit_of_the_source_gave_no_answer_and_is_given_no_time() {
    let machine = Machine::new();
    machine.wants("home", &[TERN, "mail/inbox"]);
    machine.wants("work", &["changes/-tern"]);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.unanswered, names(&["home", "work"]));
    assert_eq!(
        outcome.short().as_deref(),
        Some("no answer from the realm home, work"),
        "a node that answered what can't be read isn't one starting: {notes}"
    );
}

#[test]
fn a_node_that_refuses_a_line_is_said_once_the_rest_is_done() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN]);
    machine.wants("work", &[TERN]);
    fs::write(machine.at("refuses-home"), "").expect("home's node is made to refuse");
    let git = machine.program(
        "git",
        &[holds("changes/git.example/jsama/tern/12", &json!({}))],
        0,
    );
    machine.reads("git.example", vec![git], None);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.untaken, names(&["home"]));
    assert_eq!(
        machine.lines("found-work").len(),
        1,
        "the other realm's node is still told"
    );
    assert_eq!(
        notes,
        "sense-reader: the home realm's node didn't take all that was found: it ended 1: \
         moved 1, same 0, unwanted 0, refused 0: a line named a field it has none of\n"
    );
}

#[test]
fn a_wide_unit_refused_beside_a_narrower_one_read_hands_on_what_was_read() {
    let mut machine = Machine::new();
    machine.wants("home", &["changes/git.example/jsama"]);
    machine.wants("work", &[TERN]);
    let open = json!({"state": "open"});
    let said = holds("changes/git.example/jsama/tern/12", &open);
    let git = machine.program(
        "git",
        &[
            json!({"unit": "changes/git.example/jsama", "refused": "too many beneath it"}),
            said.clone(),
        ],
        1,
    );
    machine.reads("git.example", vec![git], None);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.short(), None, "a refusal doesn't fail the round");
    assert_eq!(
        machine.lines("git.asked"),
        [
            holds("changes/git.example/jsama", &json!({})),
            holds(TERN, &json!({})),
        ],
        "the program is handed both, and covers neither with the other"
    );
    // Each node is handed what is beneath what its own cells want, the
    // one whose own unit was refused too.
    for realm in ["found-home", "found-work"] {
        assert_eq!(machine.lines(realm), std::slice::from_ref(&said), "{realm}");
    }
    assert_eq!(
        notes,
        format!(
            "sense-reader: {} refused changes/git.example/jsama: too many beneath it\n",
            machine.at("git").display()
        )
    );
}

#[test]
fn what_a_program_refuses_and_a_host_nothing_reads_are_said_and_handed_to_no_node() {
    let mut machine = Machine::new();
    machine.wants(
        "home",
        &["changes/git.example/jsama", "changes/unread.example/a/b/1"],
    );
    let git = machine.program(
        "git",
        &[
            json!({"unit": "changes/git.example/jsama", "refused": "too many beneath it"}),
            json!("not a line"),
        ],
        1,
    );
    machine.reads("git.example", vec![git], None);
    machine.reads("idle.example", Vec::new(), None);

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(outcome.short(), None, "neither fails the round");
    assert!(
        !machine.at("found-home").exists(),
        "nothing was found to hand on"
    );
    let git = machine.at("git");
    assert_eq!(
        notes,
        format!(
            "sense-reader: {git} refused changes/git.example/jsama: too many beneath it\n\
             sense-reader: 1 lines of {git} weren't a change's line\n\
             sense-reader: nothing reads unread.example, which 1 wanted units are of\n",
            git = git.display()
        )
    );
}

/// What the stand-in mycelium was asked to say of the reader, a line a
/// saying as its arguments stood.
fn sayings(machine: &Machine) -> Vec<String> {
    machine
        .text("asked")
        .lines()
        .filter(|line| line.contains(" receptors say "))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_reader_told_what_keeps_its_rounds_says_each_realm_how_it_stands() {
    let mut machine = Machine::new();
    machine.kept = Some(Kept {
        every: 90,
        keeper: 4242,
    });
    machine.wants("read", &[TERN]);
    machine.wants("idle", &[]);
    machine.wants("shut", &[TERN]);
    machine.wants("lost", &["changes/down.example/a/b/1"]);
    fs::write(machine.at("refuses-shut"), "").expect("shut's node is made to refuse");
    let git = machine.program(
        "git",
        &[holds("changes/git.example/jsama/tern/12", &json!({}))],
        0,
    );
    let down = machine.program("down", &[], 69);
    machine.reads("git.example", vec![git], None);
    machine.reads("down.example", vec![down], None);

    let (outcome, _) = machine.round(&["read", "idle", "shut", "lost", "away"], 1000);

    let says = |realm: &str, state: &str| {
        format!("--realm {realm} receptors say changes --state {state} --every 90 --pid 4242")
    };
    assert_eq!(
        sayings(&machine),
        [
            says("read", "reading"),
            says("idle", "quiet"),
            says("shut", "failing"),
            says("lost", "failing"),
            says("away", "failing"),
        ],
        "what was wanted and read, nothing wanted, found but not taken, wanted of a host read \
         none of, and a node that didn't answer"
    );
    assert_eq!(outcome.unsaid, names(&[]), "every node took the saying");
    assert!(
        !machine.at("state/unsaid.json").exists(),
        "so nothing is kept of a refusal"
    );
}

#[test]
fn a_slow_round_says_its_own_length_with_the_wait_so_it_isnt_read_as_late() {
    let mut machine = Machine::new();
    machine.kept = Some(Kept {
        every: 60,
        keeper: 7,
    });
    machine.ran = Duration::from_secs(125);
    machine.wants("home", &[TERN]);
    let git = machine.program("git", &[], 0);
    machine.reads("git.example", vec![git], None);

    machine.round(&["home"], 1000);

    assert_eq!(
        sayings(&machine),
        ["--realm home receptors say changes --state reading --every 180 --pid 7"],
        "a round whose clock moved 125 s between its start and its saying, its rounds a \
         minute apart, says its sayings come three minutes apart: the wait and the round's \
         length in whole tens of seconds"
    );
}

#[test]
fn a_host_not_due_or_that_nothing_reads_leaves_the_reader_reading() {
    let mut machine = Machine::new();
    machine.kept = Some(Kept {
        every: 60,
        keeper: 7,
    });
    machine.wants("home", &[TERN, "changes/unread.example/a/b/1"]);
    let git = machine.program("git", &[], 0);
    machine.reads("git.example", vec![git], None);

    machine.round(&["home"], 1000);
    machine.round(&["home"], 1030);

    let reading = "--realm home receptors say changes --state reading --every 60 --pid 7";
    assert_eq!(
        sayings(&machine),
        [reading, reading],
        "a host read well, then not due, and one nothing reads"
    );
}

#[test]
fn a_host_that_read_none_keeps_the_reader_failing_until_it_is_read_again() {
    let mut machine = Machine::new();
    machine.kept = Some(Kept {
        every: 60,
        keeper: 7,
    });
    machine.wants("home", &[TERN]);
    let git = machine.program("git", &[], 69);
    machine.reads("git.example", vec![git], None);

    machine.round(&["home"], 1000);
    let (outcome, _) = machine.round(&["home"], 1030);
    assert_eq!(outcome.short(), None, "a host not due ends no round short");
    fs::write(machine.at("git.ends"), "0").expect("the program reads again");
    machine.round(&["home"], 1060);

    let says = |state: &str| {
        format!("--realm home receptors say changes --state {state} --every 60 --pid 7")
    };
    assert_eq!(
        sayings(&machine),
        [says("failing"), says("failing"), says("reading")],
        "read none of, then not due and still unread, then read"
    );
}

#[test]
fn a_reader_told_nothing_of_its_rounds_says_nothing_of_itself() {
    let mut machine = Machine::new();
    machine.wants("home", &[TERN]);
    let git = machine.program("git", &[], 0);
    machine.reads("git.example", vec![git], None);

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(sayings(&machine), names(&[]), "mycelium was told nothing");
    assert_eq!(outcome.unsaid, names(&[]), "so no realm went untold");
    assert_eq!(notes, "", "and nothing was noted of it");
}

#[test]
fn a_node_that_won_t_be_told_is_said_once_and_the_round_is_no_shorter() {
    let mut machine = Machine::new();
    machine.kept = Some(Kept {
        every: 60,
        keeper: 7,
    });
    machine.wants("home", &[TERN]);
    machine.wants("work", &[TERN]);
    let git = machine.program("git", &[], 0);
    machine.reads("git.example", vec![git], None);
    let deaf = machine.at("deaf-home");
    fs::write(&deaf, "changes is no source a receptor is of\n").expect("home's node is deaf");
    let said = "sense-reader: the home realm's node wasn't told how the reader stands, and this \
                is said once a day: it ended 2: changes is no source a receptor is of\n";

    let (outcome, notes) = machine.round(&["home", "work"], 1000);
    assert_eq!(outcome.unsaid, names(&["home"]), "home's node refused");
    assert_eq!(outcome.short(), None, "the round read all it was asked to");
    assert_eq!(notes, said, "its refusal is said");
    assert_eq!(
        sayings(&machine).len(),
        2,
        "the other realm's node is still told"
    );

    let (outcome, notes) = machine.round(&["home", "work"], 2000);
    assert_eq!(outcome.unsaid, names(&["home"]), "it is asked every round");
    assert_eq!(notes, "", "and its refusal said the once");

    fs::write(&deaf, "no node answers\n").expect("home's node refuses otherwise");
    let (_, notes) = machine.round(&["home", "work"], 3000);
    assert_eq!(
        notes,
        "sense-reader: the home realm's node wasn't told how the reader stands, and this is \
         said once a day: it ended 2: no node answers\n",
        "another reason is news"
    );

    fs::remove_file(&deaf).expect("home's node hears again");
    let (outcome, notes) = machine.round(&["home", "work"], 4000);
    assert_eq!(
        (outcome.unsaid, notes),
        (names(&[]), String::new()),
        "a node that hears is told, with nothing to note"
    );
    assert!(
        !machine.at("state/unsaid.json").exists(),
        "a node told leaves no refusal kept"
    );

    fs::write(&deaf, "changes is no source a receptor is of\n").expect("home's node is deaf");
    let (_, notes) = machine.round(&["home", "work"], 5000);
    assert_eq!(notes, said, "and its next refusal is news again");
    let (_, notes) = machine.round(&["home", "work"], 5000 + 86_400);
    assert_eq!(notes, said, "as it is a day on, for as long as it lasts");
}
