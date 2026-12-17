//! How the command line itself ends, before any node is asked: a wrong
//! ask exits 64 and help, the version, a bare `mycelium` or a group
//! typed with none of its commands exits 0, as core.nix's terminal kit
//! has every command end (its docs/commands.md), rather than clap's own
//! 2. Each is asked with a realm set and without, since a person's
//! shell most often sets one.

use std::process::{Command, Output};

/// The realms each case is asked under: none, and one set as a shell sets
/// it.
const REALMS: [Option<&str>; 2] = [None, Some("work")];

/// Each command that has commands under it.
const GROUPS: [&str; 6] = ["stops", "lend", "forge", "web", "hyphae", "receptors"];

/// Each of [`GROUPS`] under each of [`REALMS`].
fn groups() -> impl Iterator<Item = (Option<&'static str>, &'static str)> {
    let under = |realm| GROUPS.map(|group| (realm, group));
    REALMS.into_iter().flat_map(under)
}

fn mycelium(words: &[&str], realm: Option<&str>) -> Output {
    let home = tempfile::tempdir().expect("a home");
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(words)
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env_remove("MYCELIUM_REALM")
        // Nor a worker socket a node told that shell, as a session's on
        // a worker machine is told one: an ask such a socket doesn't
        // take is refused there before it is judged asked wrongly.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        // No theme, journal or width of the shell running the tests, so a
        // failure is drawn the same wherever they run.
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("JOURNAL_STREAM")
        .env_remove("COLUMNS");
    if let Some(realm) = realm {
        command.env("MYCELIUM_REALM", realm);
    }
    command.output().expect("mycelium runs")
}

fn said(output: &[u8]) -> String {
    String::from_utf8(output.to_vec()).expect("text")
}

/// What `words` say on a stderr that is the journal's, as a service's
/// is: a file named in `JOURNAL_STREAM` by its device and inode, ending
/// `code`.
fn journal_said(words: &[&str], code: i32) -> String {
    use std::os::unix::fs::MetadataExt as _;
    let home = tempfile::tempdir().expect("a home");
    let journal = home.path().join("journal");
    let stream = std::fs::File::create(&journal).expect("a journal");
    let facts = stream.metadata().expect("its facts");
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(words)
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env("JOURNAL_STREAM", format!("{}:{}", facts.dev(), facts.ino()))
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("COLUMNS")
        .stderr(stream)
        .output()
        .expect("mycelium runs");
    assert_eq!(ran.status.code(), Some(code), "{words:?}");
    std::fs::read_to_string(&journal).expect("what it said")
}

#[test]
fn a_word_it_doesnt_know_is_asked_wrongly_and_says_what_was_meant() {
    for realm in REALMS {
        let ran = mycelium(&["netwerks"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        // The kit's mark for a failure is its glyph or the console's
        // stand-in, as TERM says, so only clap's own `error:` is looked
        // for, and must be gone.
        assert!(
            !stderr.contains("error:"),
            "said as the kit says a failure: {stderr}"
        );
        assert!(stderr.contains("netwerks"), "it names the word: {stderr}");
        assert!(
            stderr.contains("'networks'"),
            "clap's suggestion stays: {stderr}"
        );
        assert!(
            stderr.contains("try  mycelium --help"),
            "it says what to try: {stderr}"
        );
    }
}

#[test]
fn a_subcommands_wrong_flag_points_at_its_own_help() {
    for realm in REALMS {
        let ran = mycelium(&["networks", "--nope"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        assert!(
            stderr.contains("try  mycelium networks --help"),
            "the help of the command it was asking: {stderr}"
        );
    }
}

#[test]
fn a_missing_argument_is_named() {
    let ran = mycelium(&["forge", "serve"], None);
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(stderr.contains("--listen"), "which it wants: {stderr}");
    assert!(
        stderr.contains("try  mycelium forge serve --help"),
        "{stderr}"
    );
}

// Only a leaf acts: a group typed with none of its commands prints its
// help where a help is read, starts nothing and ends done.
#[test]
fn a_group_typed_with_none_of_its_commands_prints_its_help_and_ends_done() {
    for (realm, group) in groups() {
        let ran = mycelium(&[group], realm);
        let (stdout, stderr) = (said(&ran.stdout), said(&ran.stderr));
        assert_eq!(ran.status.code(), Some(0), "{realm:?} {group}: {stderr}");
        assert_eq!(stderr, "", "{realm:?} {group}");
        // The help itself, not a line saying a command is missing, which
        // clap says alone where the realm counts as an argument given.
        assert!(
            stdout.contains(&format!("Usage: mycelium {group}")) && stdout.contains("Commands:"),
            "{realm:?} {group}: {stdout}"
        );
    }
}

// A group holds no record to give, so asked for a machine's form it is
// asked wrongly rather than answered with help a program would read.
#[test]
fn a_group_typed_alone_and_asked_for_json_is_asked_wrongly() {
    for (realm, group) in groups() {
        let ran = mycelium(&[group, "-o", "json"], realm);
        let (stdout, stderr) = (said(&ran.stdout), said(&ran.stderr));
        assert_eq!(ran.status.code(), Some(64), "{realm:?} {group}: {stderr}");
        assert_eq!(stdout, "", "{realm:?} {group}");
    }
}

// A group whose line goes on past it and still names none of its
// commands asked wrongly, whatever the group says typed alone.
#[test]
fn a_group_whose_line_goes_on_and_names_none_of_its_commands_is_asked_wrongly() {
    for realm in REALMS {
        let ran = mycelium(&["web", "QEST-20261112-HARBOR"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        assert!(ran.stdout.is_empty(), "{realm:?}: {}", said(&ran.stdout));
        assert!(
            stderr.contains("Usage: mycelium web"),
            "{realm:?}: {stderr}"
        );

        let ran = mycelium(&["hyphae", "lst"], realm);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{realm:?}: {stderr}");
        assert!(ran.stdout.is_empty(), "{realm:?}: {}", said(&ran.stdout));
        assert!(stderr.contains("'lst'"), "it names the word: {stderr}");
    }
}

#[test]
fn a_journal_stream_inherited_onto_another_stderr_marks_no_line() {
    // Held programs and services pass JOURNAL_STREAM on to what they
    // start, so a wrong ask with stderr on a pipe of its own is said
    // plainly, the journal's marks only where stderr is the journal's.
    let home = tempfile::tempdir().expect("a home");
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("netwerks")
        .env("HOME", home.path())
        .env("NO_COLOR", "1")
        .env("JOURNAL_STREAM", "0:0")
        .env_remove("MYCELIUM_REALM")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("COLUMNS")
        .output()
        .expect("mycelium runs");
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(!stderr.contains("<3>"), "no journal marks: {stderr}");
    assert!(stderr.contains("netwerks"), "{stderr}");
    // And so does a refusal mycelium makes itself, said by main's own arm.
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "no/such", "sessions"])
        .env("HOME", home.path())
        .env("JOURNAL_STREAM", "0:0")
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("mycelium runs");
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(
        stderr.starts_with("mycelium: "),
        "no journal marks: {stderr}"
    );
    // And so does a refusal a command says in its own words, by an arm
    // of its own: `made`'s of a help flag beside another word.
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["made", "-h", "stopped", "--by", "the person"])
        .env("HOME", home.path())
        .env("JOURNAL_STREAM", "0:0")
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("mycelium runs");
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(
        stderr.starts_with("mycelium: "),
        "no journal marks on a command's own refusal: {stderr}"
    );
}

#[test]
fn help_and_the_version_answer_on_stdout_and_end_done() {
    for realm in REALMS {
        for words in [&["--help"][..], &["networks", "--help"], &["help"]] {
            let ran = mycelium(words, realm);
            assert_eq!(ran.status.code(), Some(0), "{words:?} {realm:?}");
            assert!(said(&ran.stdout).contains("Usage:"), "{words:?}");
            assert!(ran.stderr.is_empty(), "{words:?}: {}", said(&ran.stderr));
        }
        let ran = mycelium(&["--version"], realm);
        assert_eq!(ran.status.code(), Some(0), "{realm:?}");
        assert!(
            said(&ran.stdout).starts_with("mycelium "),
            "{}",
            said(&ran.stdout)
        );
        assert!(ran.stderr.is_empty(), "{}", said(&ran.stderr));
    }
}

/// A sprout says the words that join its hold only where its last
/// line has none that open the session, so its help is where a person
/// with no portal learns they are still to be had.
#[test]
fn sprouts_help_says_where_the_words_that_join_it_are() {
    for realm in REALMS {
        let ran = mycelium(&["sprout", "--help"], realm);
        assert_eq!(ran.status.code(), Some(0), "{realm:?}");
        let help = said(&ran.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            help.contains(
                "It runs held, in no window, and this says what opens it in \
                 the portal; the words that join its hold are said only where \
                 nothing opens it, and by `-o json` always, as `attach`. With \
                 --join this terminal becomes its window"
            ),
            "{realm:?}: {help}"
        );
        assert!(ran.stderr.is_empty(), "{}", said(&ran.stderr));
    }
}

/// The help `words` draw, which must end done, with each run of
/// spaces and line ends in it one space, so words a narrow terminal
/// broke over lines are read as they were written.
fn help_of(words: &[&str]) -> String {
    let ran = mycelium(words, None);
    assert_eq!(ran.status.code(), Some(0), "{words:?} ends done");
    said(&ran.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// A session of a machine is read the entries of any session its
// node keeps, and a strictly fenced one only those of a session it
// started, beside the person's own login, so the help of `entries`
// says who is answered what.
#[test]
fn entries_help_says_which_sessions_a_session_is_answered() {
    let help = help_of(&["entries", "--help"]);
    assert!(
        help.contains(
            "The person's own login is answered, and a session of this machine: any \
             session's its node keeps, or only those it started where it is strictly \
             fenced."
        ),
        "wanted the help to say who is answered: {help}"
    );
}

/// Work that may wait is refused all the same where it is run or
/// started, and a placing of it too unless only a machine out of reach
/// would take it, so the flag's help says what it does do under each
/// of the three that take it.
#[test]
fn may_waits_help_says_what_it_does_for_a_placing_a_run_and_a_start() {
    for words in [["place", "--help"], ["run", "--help"], ["start", "--help"]] {
        let help = help_of(&words);
        assert!(
            help.contains(
                "Says a machine out of reach for now would do. Where only such a \
                 machine would take the work, a placing answers `pending` rather \
                 than refused; a run or a start is refused all the same, and told \
                 that such a machine would do"
            ),
            "{words:?} says what --may-wait does, and no wait: {help}"
        );
    }
}

/// A machine says what its heavy runs have in hand and what memory it
/// uses, so the help of the cores and the memory a run needs names the
/// machine as what says and uses them, under each of the three that
/// take the flag.
#[test]
fn needs_help_names_the_machine_as_what_says_and_uses_its_cores_and_memory() {
    for words in [["place", "--help"], ["run", "--help"], ["start", "--help"]] {
        let help = help_of(&words);
        assert!(
            help.contains("that many free of the heavy runs the machine says it has in hand"),
            "{words:?} says whose word the cores in hand are: {help}"
        );
        assert!(
            help.contains("that many GiB free of what those runs said and the machine uses"),
            "{words:?} says what uses the memory: {help}"
        );
    }
}

/// A sprout is weighed by a taint it tolerates only where the node
/// reads the word, and a session learns the key from the machine
/// that refused it, so the flag's help says what a key is, where it
/// is said, and what a node from before the option does.
#[test]
fn sprouts_help_says_what_tolerating_a_taint_asks_and_what_an_older_node_does() {
    let help = help_of(&["sprout", "--help"]);
    assert!(
        help.contains(
            "A taint of the machine it starts on that the work doesn't mind, by its key, \
             such as `on-battery`, as for `place`; given again for each"
        ),
        "says what a key is and that each is given by itself: {help}"
    );
    assert!(
        help.contains(
            "A machine that takes only work tolerating a key says the key where it \
             refuses a sprout that names it"
        ),
        "says where a session learns the key: {help}"
    );
    // Read with the end of the sentence before it, since the help of
    // `--quest` says the same of its own option.
    assert!(
        help.contains(
            "a sprout that names it. A node older than the option starts nothing for it, \
             and this command says so"
        ),
        "says, of this option, what a node from before it does: {help}"
    );
}

/// The help of the commands that read said an old word of a machine
/// another made, where a session runs as a worker's account and asks
/// the worker socket. That word stays for how much more a machine
/// can take, which any of these may come to say, so each is held
/// only to not saying it of a machine: of several, of one, or of the
/// one that did a thing. The sentences that said it another way are
/// held to their new words.
#[test]
fn the_help_of_the_commands_that_read_calls_a_machine_a_machine() {
    let reads = [
        "shown", "business", "rests", "hyphae", "sensed", "health", "stood", "stands", "claims",
    ];
    for command in reads {
        let help = help_of(&[command, "--help"]);
        for old in [" rooms", " a room", " the room that"] {
            assert!(
                !help.contains(old),
                "{command}'s help says the old word of a machine, as{old}: {help}"
            );
        }
    }
    let help = help_of(&["rests", "--help"]);
    assert!(
        help.contains("its own word gone old, no machine beside it naming it"),
        "rests' help says what names a machine as one a link stands with: {help}"
    );
    for command in ["sensed", "health"] {
        let help = help_of(&[command, "--help"]);
        assert!(
            help.contains("A session on a worker machine asks the worker socket it is told"),
            "{command}'s help says where a worker machine's session asks: {help}"
        );
    }
    for command in ["stood", "stands"] {
        let help = help_of(&[command, "--help"]);
        assert!(
            help.contains("on a worker machine asks its node's worker socket"),
            "{command}'s help says where a worker machine's session asks: {help}"
        );
    }
}

/// The forms of an old word that can only mean a machine another
/// made. The word itself stays for how much more a machine can
/// take, which none of these says.
const OF_A_MACHINE: [&str; 15] = [
    " rooms",
    " a room",
    " the room that",
    " the room is",
    " on the room",
    " each room",
    " every room",
    " room made",
    " room hears",
    " room keeps",
    " dials no room",
    "room's",
    "A room",
    "The room, such as",
    "The room whose",
];

/// Fails where the help `words` draw says the old word of a machine
/// in any of those forms, saying which.
fn calls_a_machine_a_machine(words: &[&str]) {
    let help = help_of(words);
    for old in OF_A_MACHINE {
        assert!(
            !help.contains(old),
            "{words:?} says the old word of a machine, as {old:?}: {help}"
        );
    }
}

/// The help of what is asked of a machine this one made said an old
/// word of that machine. It is held to none of the forms of it that
/// mean a machine, and to no sentence's new words, so only the old
/// word coming back fails it.
#[test]
fn the_help_of_what_a_made_machine_is_asked_calls_it_a_machine() {
    let helps: [&[&str]; 5] = [
        &["stays", "--help"],
        &["stops", "--help"],
        &["stops", "keep", "--help"],
        &["stops", "drop", "--help"],
        &["starts", "--help"],
    ];
    for words in helps {
        calls_a_machine_a_machine(words);
    }
}

/// The help of a sprout, a start, an attach, the receptors and a
/// node's flags said the same old word of a machine another made,
/// and one flag of the node's an old word of a session there. Each
/// is held to none of the forms that mean a machine, and the node's
/// to not saying the session's old word where it stood.
#[test]
fn the_help_of_a_sprout_and_of_a_nodes_flags_calls_a_machine_a_machine() {
    let helps: [&[&str]; 6] = [
        &["sprout", "--help"],
        &["start", "--help"],
        &["attach", "--help"],
        &["receptors", "wants", "--help"],
        &["receptors", "found", "--help"],
        &["node", "--help"],
    ];
    for words in helps {
        calls_a_machine_a_machine(words);
    }
    let help = help_of(&["node", "--help"]);
    assert!(
        !help.contains(" a seat on"),
        "a node's help says the old word of a session on a machine: {help}"
    );
}

/// The command that lists, names and takes out the machines made for
/// agents to share is to take a second word. Until every program out
/// types that one, help lists the word they type and no other.
#[test]
fn help_lists_the_machines_made_for_agents_under_the_word_programs_type() {
    let help = help_of(&["--help"]);
    assert!(
        help.contains(" rooms "),
        "the word every program out types is listed: {help}"
    );
    assert!(
        !help.contains("agent-machines"),
        "and the word the command is to have is not, yet: {help}"
    );
}

/// The second word is taken wherever the first is, so a program may
/// type it before help lists it: the two are one command.
#[test]
fn the_machines_made_for_agents_are_asked_of_by_either_word() {
    assert_eq!(
        help_of(&["agent-machines", "--help"]),
        help_of(&["rooms", "--help"]),
        "the word the command is to have draws the help its first word does"
    );
}

/// A collection is asked of by its singular too, shown in no help, and
/// these two were refused: each draws the help its plural does, which
/// says what a terminal is drawn where it said JSON alone.
#[test]
fn sessions_and_messages_are_asked_of_by_the_singular_too() {
    for (singular, plural) in [("session", "sessions"), ("message", "messages")] {
        let help = help_of(&[plural, "--help"]);
        assert!(help.contains("At a terminal"), "{plural}: {help}");
        assert_eq!(help_of(&[singular, "--help"]), help, "{singular}");
    }
}

#[test]
fn bare_prints_its_help_and_ends_done() {
    for realm in REALMS {
        let ran = mycelium(&[], realm);
        assert_eq!(ran.status.code(), Some(0), "{realm:?}");
        let stdout = said(&ran.stdout);
        assert!(stdout.starts_with("Usage: mycelium "), "{stdout}");
        assert!(stdout.contains("\nSessions:\n"), "its commands: {stdout}");
        assert_eq!(
            stdout,
            said(&mycelium(&["-h"], realm).stdout),
            "{realm:?}: the help `-h` draws"
        );
        assert!(ran.stderr.is_empty(), "{}", said(&ran.stderr));
    }
}

#[test]
fn a_failure_of_the_work_still_ends_one() {
    // A socket nothing serves, so the node can't be reached: the work's
    // failure, not the words'.
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let socket = scratch.path().join("none.sock");
    let socket = socket.to_str().expect("a path in words");
    let ran = mycelium(&["--socket", socket, "sessions"], Some("work"));
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{stderr}");
    let said_first = format!("mycelium: no node answers at {socket}: ");
    assert!(stderr.starts_with(&said_first), "said as before: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "one line: {stderr}");
    // Into the journal, the same line is marked an error too.
    let words = ["--realm", "work", "--socket", socket, "sessions"];
    let marked = journal_said(&words, 1);
    assert!(marked.starts_with(&format!("<3>{said_first}")), "{marked}");
    assert_eq!(marked.lines().count(), 1, "one line: {marked}");
}

#[test]
fn words_mycelium_itself_refuses_end_as_asked_wrongly_with_their_line() {
    for (words, said_first) in [
        (
            &["sessions"][..],
            "mycelium: say which realm, with --realm or MYCELIUM_REALM\n",
        ),
        (
            &["--realm", "no/such", "sessions"],
            "mycelium: \"no/such\" is not a realm",
        ),
        (
            &[
                "--realm", "work", "holds", "h0", "attach", "--tree", "clean",
            ],
            "mycelium: --tree is for holds ID end",
        ),
        (
            &["--realm", "work", "swarm", "say"],
            "mycelium: say which team?\n",
        ),
        (
            &[
                "--realm",
                "work",
                "send",
                "--from",
                "HARBOR",
                "--text",
                "",
                "peer.4uhc5q",
            ],
            "mycelium: nothing is said\n",
        ),
        (
            &[
                "--realm",
                "work",
                "attach",
                "--host",
                "elsewhere-attended",
                "--session",
                "s1",
            ],
            "mycelium: \"elsewhere-attended\" is no host of realm work",
        ),
    ] {
        let ran = mycelium(words, None);
        let stderr = said(&ran.stderr);
        assert_eq!(ran.status.code(), Some(64), "{words:?}: {stderr}");
        assert!(stderr.starts_with(said_first), "{words:?}: {stderr}");
    }
}

// A lead's row of 10 December 2026: a realm is typed after `--realm`
// in lines this program runs and prints, where one that opens with a
// dash reads as a flag. The flag's own `=` and the environment both
// passed one, so it is asked by each; a dash further in is a realm's
// still, and its asking goes on to the node.
#[test]
fn a_realm_that_opens_with_a_dash_is_asked_wrongly_however_it_is_said() {
    for realm in ["-x", "--socket", "-"] {
        let line = format!(
            "mycelium: {realm:?} is not a realm: one can't open with -, since a line \
             that names it after --realm would read it as a flag\n"
        );
        let by_flag = format!("--realm={realm}");
        for (words, set) in [
            (&[by_flag.as_str(), "sessions"][..], None),
            (&["sessions"][..], Some(realm)),
        ] {
            let ran = mycelium(words, set);
            let stderr = said(&ran.stderr);
            assert_eq!(ran.status.code(), Some(64), "{words:?} {set:?}: {stderr}");
            assert_eq!(stderr, line, "{words:?} {set:?}");
        }
    }
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let socket = scratch.path().join("none.sock");
    let socket = socket.to_str().expect("a path in words");
    let ran = mycelium(&["--realm", "a-b", "--socket", socket, "sessions"], None);
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.starts_with("mycelium: no node answers at "),
        "{stderr}"
    );
}

// A keeper's row on the case above: the flag with a space after it.
// What follows `--realm` and opens with a dash is read as a flag by
// the reading of the words itself, which refuses it in its own words,
// as it did before a realm's refusal; a lone dash alone is taken as
// the realm, and that the realm's line refuses.
#[test]
fn a_dash_after_the_realms_flag_and_a_space_is_asked_wrongly_too() {
    for (words, holds) in [
        (
            &["--realm", "-x", "sessions"][..],
            "unexpected argument '-x' found",
        ),
        (
            &["--realm", "--socket", "sessions"],
            "a value is required for '--realm <REALM>' but none was supplied",
        ),
        (
            &["--realm", "-", "sessions"],
            "mycelium: \"-\" is not a realm: one can't open with -, since a line that names \
             it after --realm would read it as a flag\n",
        ),
    ] {
        for realm in REALMS {
            let ran = mycelium(words, realm);
            let stderr = said(&ran.stderr);
            assert_eq!(ran.status.code(), Some(64), "{words:?} {realm:?}: {stderr}");
            assert!(stderr.contains(holds), "{words:?} {realm:?}: {stderr}");
            assert!(
                ran.stdout.is_empty(),
                "{words:?} {realm:?}: nothing is asked"
            );
        }
    }
}

#[test]
fn a_misnamed_host_on_another_machine_is_refused_before_any_dial() {
    // An ssh first on the path that keeps a mark and fails, so a dial ends
    // the test at once rather than being tried again while it drops.
    let home = tempfile::tempdir().expect("a home");
    let bin = home.path().join("bin");
    std::fs::create_dir(&bin).expect("a folder of programs");
    let dialled = home.path().join("dialled");
    let text = home.path().join("ssh.sh");
    std::fs::write(
        &text,
        format!("#!/bin/sh\ntouch '{}'\nexit 1\n", dialled.display()),
    )
    .expect("the stand-in is written");
    // By a child process, since another test's fork holding the file open
    // for writing would keep it from running.
    let put = Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(bin.join("ssh"))
        .status()
        .expect("install runs");
    assert!(put.success(), "the stand-in is put in place");
    let path = std::env::var("PATH").unwrap_or_default();
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args([
            "--realm",
            "work",
            "attach",
            "--on",
            "skiff",
            "--host",
            "elsewhere-attended",
            "--session",
            "s1",
        ])
        .env("HOME", home.path())
        .env("PATH", format!("{}:{path}", bin.display()))
        .env("NO_COLOR", "1")
        .env_remove("MYCELIUM_REALM")
        .env_remove("JOURNAL_STREAM")
        .output()
        .expect("mycelium runs");
    let stderr = said(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{stderr}");
    assert!(
        stderr.starts_with("mycelium: \"elsewhere-attended\" is no host of realm work"),
        "{stderr}"
    );
    assert!(!dialled.exists(), "nothing was dialled");
}

#[test]
fn words_mycelium_itself_refuses_are_marked_errors_in_the_journal() {
    let said = journal_said(&["--realm", "no/such", "sessions"], 64);
    assert_eq!(
        said,
        "<3>mycelium: \"no/such\" is not a realm: use letters, digits, - and _\n"
    );
}

// #711's round (D): a failure quotes what it was given or answered, so a
// newline in that drew a line the journal read as one of its own.
#[test]
fn a_failure_says_a_newline_it_quotes_within_its_one_line() {
    let said = journal_said(
        &[
            "--realm",
            "work",
            "placements",
            "--replay",
            "/nowhere/w\nren",
        ],
        1,
    );
    assert_eq!(said.lines().count(), 1, "one line: {said:?}");
    assert!(
        said.starts_with("<3>mycelium: /nowhere/w\\nren: "),
        "marked, the newline escaped: {said:?}"
    );
}

#[test]
fn a_wrong_ask_said_into_the_journal_marks_every_line_an_error() {
    let said = journal_said(&["netwerks"], 64);
    assert!(!said.is_empty(), "it said something");
    assert!(
        said.lines().all(|line| line.starts_with("<3>")),
        "every line marked: {said}"
    );
}
