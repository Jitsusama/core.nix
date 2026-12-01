use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

const MYCELIUM: &str = "/nix/store/x-mycelium/bin/mycelium";

/// How many times a stand-in another test's fork holds busy is run again
/// before the test fails.
const BUSY_TRIES: usize = 1000;

fn speaker() -> Speaker {
    Speaker::named(Some(MYCELIUM.into()), Some("work".into())).expect("a sound speaker")
}

fn words(said: &[OsString]) -> Vec<&str> {
    said.iter()
        .map(|word| word.to_str().expect("every argument is text"))
        .collect()
}

#[test]
fn only_an_absolute_program_and_a_realm_of_mycelium_s_letters_are_taken() {
    let program = || Some(OsString::from(MYCELIUM));
    let taken = [
        Speaker::named(program(), Some("work".into())),
        Speaker::named(program(), Some("personal-2".into())),
        Speaker::named(Some("mycelium".into()), Some("work".into())),
        Speaker::named(program(), Some("work; rm".into())),
        Speaker::named(program(), Some("--realm".into())),
        Speaker::named(program(), Some("Work".into())),
        Speaker::named(program(), Some(String::new().into())),
        Speaker::named(program(), None),
        Speaker::named(None, Some("work".into())),
    ]
    .map(|named| named.is_some());
    assert_eq!(
        taken,
        [true, true, false, false, false, false, false, false, false],
        "only an absolute program and a realm of mycelium's letters are taken"
    );
}

#[test]
fn mycelium_is_given_fixed_words_the_realm_and_integers() {
    let told = Told {
        source: Source::GitHub,
        state: State::Reading,
        hour: 1,
        today: 2,
        addressed: 3,
    };
    let said = speaker().arguments(told, Duration::from_secs(60), 4242);
    assert_eq!(
        words(&said),
        [
            "--realm",
            "work",
            "receptors",
            "say",
            "github",
            "--state",
            "reading",
            "--hour",
            "1",
            "--today",
            "2",
            "--addressed",
            "3",
            "--every",
            "60",
            "--pid",
            "4242",
        ]
    );
}

#[test]
fn a_count_past_what_mycelium_takes_is_said_as_the_most_it_takes() {
    let told = Told {
        source: Source::Calls,
        state: State::Reading,
        hour: u64::from(u32::MAX) + 1,
        today: u64::MAX,
        addressed: u64::MAX,
    };
    let said = speaker().arguments(told, Duration::from_secs(60), 1);
    let counts: Vec<&str> = [8, 10, 12].map(|at| words(&said)[at]).to_vec();
    assert_eq!(
        counts, ["4294967295"; 3],
        "a count past u32, which mycelium refuses, wasn't held to it"
    );
}

#[test]
fn a_round_shorter_than_a_second_is_said_as_one() {
    let said = speaker().arguments(Told::off(Source::Mail), Duration::from_millis(10), 1);
    assert_eq!(words(&said)[14], "1", "mycelium takes no round of 0 s");
}

#[test]
fn each_source_and_state_is_said_in_mycelium_s_own_word() {
    let sources = [
        Source::Slack,
        Source::Mail,
        Source::Calendar,
        Source::Calls,
        Source::Reviews,
        Source::GitHub,
        Source::Messages,
    ]
    .map(Source::word);
    assert_eq!(
        sources,
        [
            "slack", "mail", "calendar", "calls", "reviews", "github", "messages"
        ]
    );
    let states = [State::Reading, State::Quiet, State::Failing, State::Off].map(State::word);
    assert_eq!(states, ["reading", "quiet", "failing", "off"]);
}

#[test]
fn a_source_said_off_counts_nothing() {
    assert_eq!(
        Told::off(Source::Calendar),
        Told {
            source: Source::Calendar,
            state: State::Off,
            hour: 0,
            today: 0,
            addressed: 0,
        }
    );
}

#[test]
fn only_an_address_is_declared_as_one() {
    let declared = [
        "joel@example.com",
        "joel",
        "@example.com",
        "joel@",
        "joel @example.com",
        "joel@example.com\n",
    ]
    .map(|address| Declared::address(Some(address.into())).is_some());
    assert_eq!(
        declared,
        [true, false, false, false, false, false],
        "only an address with no space is declared"
    );
    assert_eq!(Declared::address(None), None, "nothing declared is none");
}

#[test]
fn only_a_login_github_gives_is_declared_as_one() {
    let declared = [
        "jsama",
        "j-sama-2",
        "-jsama",
        "jsama-",
        "j--sama",
        "jsama@example.com",
        "j sama",
        "",
        "a123456789b123456789c123456789d12345678",
        "a123456789b123456789c123456789d123456789",
    ]
    .map(|login| Declared::login(Some(login.into())).is_some());
    assert_eq!(
        declared,
        [
            true, true, false, false, false, false, false, false, true, false
        ],
        "only GitHub's letters, single inner hyphens and at most 39 are declared"
    );
}

#[test]
fn the_declared_one_is_matched_exactly_but_for_ascii_case() {
    let declared = Declared::login(Some("JSama".into())).expect("a sound login");
    let matched = [
        "jsama", "JSAMA", "JSama", "jsama2", "jsam", " jsama", "jſama",
    ]
    .map(|said| declared.is(said));
    assert_eq!(
        matched,
        [true, true, true, false, false, false, false],
        "only the same login, ASCII case aside, is the declared one"
    );
}

/// A folder of the test's own under the temporary folder, made empty.
fn folder(name: &str) -> PathBuf {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let made = MADE.fetch_add(1, Ordering::Relaxed);
    let folder =
        std::env::temp_dir().join(format!("receptor-say-{}-{made}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    folder
}

/// A stand-in for mycelium that adds each argument it's given to `given`,
/// a line each, then a blank line, and fails when told to by a `fail`
/// file beside it.
fn stand_in(folder: &Path) -> (PathBuf, PathBuf) {
    let program = folder.join("mycelium");
    let given = folder.join("given");
    let fail = folder.join("fail");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" '' >> {}\n[ ! -e {} ]\n",
            given.display(),
            fail.display()
        ),
    )
    .expect("the stand-in is written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    (program, given)
}

/// Says `told` through `speaker`, running the stand-in again while another
/// test's child, forked while the stand-in was still open for writing,
/// holds it busy, which lasts only until that child execs.
fn said_through(speaker: &Speaker, told: &[Told]) -> Result<(), String> {
    let mut said = speaker.say(told, Duration::from_secs(60), 4242);
    for _ in 0..BUSY_TRIES {
        match &said {
            Err(why) if why.contains("os error 26") => {
                std::thread::yield_now();
                said = speaker.say(told, Duration::from_secs(60), 4242);
            }
            _ => break,
        }
    }
    said
}

#[test]
fn each_receptor_is_said_by_running_mycelium_with_its_arguments_alone() {
    let folder = folder("said");
    let (program, given) = stand_in(&folder);
    let speaker = Speaker::named(Some(program.into()), Some("work".into())).expect("sound");
    let told = [Told::off(Source::Mail), Told::off(Source::Calendar)];
    said_through(&speaker, &told).expect("the stand-in takes it");
    let expected: String = told
        .iter()
        .map(|&one| {
            let mut lines: Vec<String> =
                words(&speaker.arguments(one, Duration::from_secs(60), 4242))
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
            lines.push(String::new());
            lines.join("\n") + "\n"
        })
        .collect();
    assert_eq!(
        std::fs::read_to_string(&given).expect("the stand-in wrote what it was given"),
        expected,
        "mycelium wasn't given each receptor's arguments alone"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_receptor_said_with_more_words_is_given_them_after_its_own() {
    let folder = folder("with");
    let (program, given) = stand_in(&folder);
    let speaker = Speaker::named(Some(program.into()), Some("work".into())).expect("sound");
    let told = Told::off(Source::GitHub);
    let more = || vec![OsString::from("--owner"), OsString::from("kestrel-co")];
    let mut said = speaker.say_with(told, Duration::from_secs(60), 4242, more());
    for _ in 0..BUSY_TRIES {
        match &said {
            Err(why) if why.contains("os error 26") => {
                std::thread::yield_now();
                said = speaker.say_with(told, Duration::from_secs(60), 4242, more());
            }
            _ => break,
        }
    }
    said.expect("the stand-in takes it");
    let built = speaker.arguments_with(told, Duration::from_secs(60), 4242, more());
    assert_eq!(
        words(&built)[built.len() - 2..],
        ["--owner", "kestrel-co"],
        "the more words weren't put after the receptor's own"
    );
    let mut expected: Vec<&str> = words(&built);
    expected.push("");
    assert_eq!(
        std::fs::read_to_string(&given).expect("the stand-in wrote what it was given"),
        expected.join("\n") + "\n",
        "mycelium wasn't given what arguments_with builds"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn saying_off_says_each_source_off_with_no_counts() {
    let folder = folder("off");
    let (program, given) = stand_in(&folder);
    let speaker = Speaker::named(Some(program.into()), Some("work".into())).expect("sound");
    let mut said = speaker.say_off(
        &[Source::Mail, Source::Calendar],
        Duration::from_secs(60),
        1,
    );
    for _ in 0..BUSY_TRIES {
        match &said {
            Err(why) if why.contains("os error 26") => {
                std::thread::yield_now();
                said = speaker.say_off(
                    &[Source::Mail, Source::Calendar],
                    Duration::from_secs(60),
                    1,
                );
            }
            _ => break,
        }
    }
    said.expect("the stand-in takes it");
    let given = std::fs::read_to_string(&given).expect("the stand-in wrote what it was given");
    let receptors: Vec<&str> = given.split("\n\n").filter(|one| !one.is_empty()).collect();
    assert_eq!(receptors.len(), 2, "both sources weren't said: {given}");
    for (one, source) in receptors.iter().zip(["mail", "calendar"]) {
        let lines: Vec<&str> = one.lines().collect();
        assert_eq!(
            [lines[4], lines[6], lines[8], lines[10], lines[12]],
            [source, "off", "0", "0", "0"],
            "{source} wasn't said off with no counts"
        );
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_realms_owners_are_its_own_alone_and_held_as_github_holds_them() {
    let declared = "work=Acme,shared;personal=jsama,SHARED";
    let work = Owners::of(declared, "work");
    let held = ["acme", "ACME", "shared", "jsama", "osprey"].map(|owner| work.hold(owner));
    assert_eq!(
        held,
        [true, true, false, false, false],
        "an owner outside the realm, or listed for two, was held"
    );
    for split in [
        "work=Acme personal=jsama",
        "work=Acme,\tshared",
        "work=Acme ",
    ] {
        assert!(
            Owners::of(split, "work").is_empty(),
            "owners declared with whitespace were held: {split:?}"
        );
    }
    assert!(
        Owners::of(declared, "elsewhere").is_empty(),
        "a realm the machine didn't list held another's owners"
    );
    assert!(
        Owners::of("work=,;personal=jsama", "work").is_empty(),
        "an empty owner was held as one, so a realm declaring none read as declared"
    );
}

#[test]
fn only_names_mycelium_takes_are_named() {
    let long = "a".repeat(LONGEST_NAME);
    let longer = "a".repeat(LONGEST_NAME + 1);
    let cases = [
        ("acme", true),
        ("Kestrel-Co_2.x", true),
        (long.as_str(), true),
        (longer.as_str(), false),
        ("", false),
        ("-acme", false),
        ("..", false),
        ("acme/world", false),
        ("acme world", false),
        ("caf\u{e9}", false),
    ];
    for (word, takes) in cases {
        assert_eq!(named(word), takes, "{word:?}");
    }
}

#[test]
fn owners_are_named_sorted_and_once_before_the_items_as_given() {
    // B is declared and a is an item's, so a sort that ignored case would
    // put B after a, where byte order puts it before.
    let owners = Owners::of("work=b,A,B,-x", "work");
    let items = ["c/x#1", "a/y#2", "c/z#3"].map(str::to_owned);
    let words: Vec<String> = owners
        .naming(&items)
        .into_iter()
        .map(|word| word.into_string().expect("text"))
        .collect();
    assert_eq!(
        words,
        [
            "--owner", "A", "--owner", "B", "--owner", "a", "--owner", "b", "--owner", "c",
            "--item", "c/x#1", "--item", "a/y#2", "--item", "c/z#3",
        ],
        "the owners weren't each named once in byte order, a name mycelium refuses left out"
    );
    let none: Vec<String> = owners
        .naming(&[])
        .into_iter()
        .map(|word| word.into_string().expect("text"))
        .collect();
    assert_eq!(
        none,
        ["--owner", "A", "--owner", "B", "--owner", "b"],
        "with no item the declared owners weren't named, to clear what mycelium kept"
    );
}

#[test]
fn a_mycelium_that_hangs_is_stopped_within_its_time_and_said_as_failing() {
    let folder = folder("hung");
    let program = folder.join("mycelium");
    // It writes its pid, then execs, so the sleep keeps that pid and the
    // test can see it was stopped and reaped rather than left running.
    let pid = folder.join("pid");
    std::fs::write(
        &program,
        format!("#!/bin/sh\necho $$ > {}\nexec sleep 30\n", pid.display()),
    )
    .expect("the stand-in is written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    let speaker = Speaker::named(Some(program.into()), Some("work".into()))
        .expect("sound")
        .within(Duration::from_millis(200));
    let began = Instant::now();
    let hung = said_through(&speaker, &[Told::off(Source::Mail)]);
    let waited = began.elapsed();
    assert!(
        hung.as_ref()
            .is_err_and(|why| why.contains("didn't answer within 200 ms")),
        "a hung mycelium wasn't said as failing to answer: {hung:?}"
    );
    assert!(
        waited < Duration::from_secs(5),
        "a hung mycelium held the round {waited:?}, past its 200 ms"
    );
    // A stand-in stopped before it wrote its pid is stopped all the same.
    if let Ok(pid) = std::fs::read_to_string(&pid) {
        let alive = std::process::Command::new("/bin/sh")
            .args(["-c", &format!("kill -0 {}", pid.trim())])
            .stderr(std::process::Stdio::null())
            .status()
            .expect("sh runs");
        assert!(
            !alive.success(),
            "a hung mycelium, pid {}, was left running past its time",
            pid.trim()
        );
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_mycelium_that_refuses_is_said_as_failing_and_stops_there() {
    let folder = folder("refused");
    let (program, given) = stand_in(&folder);
    std::fs::write(folder.join("fail"), "").expect("the stand-in is told to fail");
    let speaker = Speaker::named(Some(program.into()), Some("work".into())).expect("sound");
    let refused = said_through(
        &speaker,
        &[Told::off(Source::Mail), Told::off(Source::Calendar)],
    );
    assert!(refused.is_err(), "a refusal wasn't said: {refused:?}");
    let given = std::fs::read_to_string(&given).expect("the stand-in wrote what it was given");
    assert!(
        !given.contains("calendar"),
        "the receptor after a refusal was said anyway: {given}"
    );
    let _ = std::fs::remove_dir_all(folder);
}

/// A stand-in for mycelium in `folder` that runs `body` under sh.
fn stand_in_running(folder: &Path, body: &str) -> PathBuf {
    let program = folder.join("mycelium");
    std::fs::write(&program, format!("#!/bin/sh\n{body}\n")).expect("the stand-in is written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    program
}

#[test]
fn a_refusal_is_said_by_mycelium_s_exit_alone_whatever_it_wrote() {
    let folder = folder("worded");
    // Each round words its refusal afresh, as a count or a time would.
    let program = stand_in_running(&folder, "echo \"refused at $$\" >&2\nexit 3");
    let speaker = Speaker::named(Some(program.clone().into()), Some("work".into())).expect("sound");
    let told = [Told::off(Source::Mail)];
    let first = said_through(&speaker, &told);
    let second = said_through(&speaker, &told);
    let exit = Err(format!("{} exit status: 3", program.display()));
    assert_eq!(
        (&first, &second),
        (&exit, &exit),
        "a refusal wasn't said by mycelium's exit alone, the same each round"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_mycelium_writing_more_than_a_pipe_holds_is_still_heard_refusing() {
    let folder = folder("wordy");
    // About 200 KB, past the 64 KiB a pipe holds before its writer waits.
    let program = stand_in_running(
        &folder,
        "i=0\nwhile [ $i -lt 4000 ]; do\n  \
         echo 0123456789012345678901234567890123456789012345678 >&2\n  i=$((i + 1))\ndone\nexit 1",
    );
    let speaker = Speaker::named(Some(program.into()), Some("work".into()))
        .expect("sound")
        .within(Duration::from_secs(5));
    let (said, logged) = heard_through(&speaker, Source::Mail);
    assert!(
        said.as_ref()
            .is_err_and(|why| why.ends_with("exit status: 1")),
        "a mycelium writing more than a pipe holds wasn't heard refusing: {said:?}"
    );
    // 2 KiB is 40 of its 50-byte lines, their breaks one space each, and
    // the first 48 bytes of the next.
    let line = "0123456789012345678901234567890123456789012345678";
    let first = format!("{} {}", [line; 40].join(" "), &line[..48]);
    assert_eq!(
        logged.as_deref(),
        Some(first.as_str()),
        "a mycelium's words past a pipe's size weren't kept to their first 2 KiB exactly"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_program_holding_mycelium_s_error_output_delays_a_refusal_a_moment_its_words_heard() {
    let folder = folder("held");
    let pid = folder.join("pid");
    // The sleep keeps the error output open after mycelium has exited.
    let program = stand_in_running(
        &folder,
        &format!(
            "echo no node >&2\nsleep 30 &\necho $! > {}\nexit 1",
            pid.display()
        ),
    );
    let speaker = Speaker::named(Some(program.into()), Some("work".into()))
        .expect("sound")
        .within(Duration::from_secs(5));
    let began = Instant::now();
    let (refused, logged) = heard_through(&speaker, Source::Mail);
    let waited = began.elapsed();
    if let Ok(pid) = std::fs::read_to_string(&pid) {
        let _ = std::process::Command::new("/bin/sh")
            .args(["-c", &format!("kill {}", pid.trim())])
            .status();
    }
    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.ends_with("exit status: 1")),
        "a refusal whose output stayed open wasn't said by its exit: {refused:?}"
    );
    assert!(
        waited < Duration::from_secs(2),
        "a program holding mycelium's output held a quick refusal {waited:?}, waiting out its time"
    );
    assert!(
        waited >= Duration::from_millis(250),
        "a refusal whose output stayed open didn't wait its moment for the end: {waited:?}"
    );
    assert_eq!(
        logged.as_deref(),
        Some("no node"),
        "words written before another program held mycelium's output weren't heard"
    );
    let _ = std::fs::remove_dir_all(folder);
}

/// Says `source` off through `speaker` as `said_through` does, giving how
/// it went and the words that would be logged.
fn heard_through(speaker: &Speaker, source: Source) -> (Result<(), String>, Option<String>) {
    let arguments = || speaker.arguments(Told::off(source), Duration::from_secs(60), 4242);
    let mut heard = speaker.heard_run(source, arguments());
    for _ in 0..BUSY_TRIES {
        match &heard.0 {
            Err(why) if why.contains("os error 26") => {
                std::thread::yield_now();
                heard = speaker.heard_run(source, arguments());
            }
            _ => break,
        }
    }
    heard
}

#[test]
fn mycelium_s_words_are_read_and_logged_once_until_they_change() {
    let folder = folder("heard");
    let words = folder.join("words");
    // With no words to write, the stand-in answers.
    let program = stand_in_running(
        &folder,
        &format!(
            "test -s {words} || exit 0\ncat {words} >&2\nexit 1",
            words = words.display()
        ),
    );
    let speaker = Speaker::named(Some(program.into()), Some("work".into())).expect("sound");
    let mut logged = Vec::new();
    for said in [
        "no node\n",
        "no node\n",
        "",
        "no node\n",
        "refused, past the day\n",
    ] {
        std::fs::write(&words, said).expect("the stand-in's words are written");
        logged.push(heard_through(&speaker, Source::Mail).1);
    }
    std::fs::write(&words, "a".repeat(3000)).expect("the stand-in's words are written");
    logged.push(heard_through(&speaker, Source::Mail).1);
    assert_eq!(
        logged,
        [
            Some("no node".to_owned()),
            None,
            None,
            Some("no node".to_owned()),
            Some("refused, past the day".to_owned()),
            Some("a".repeat(2048)),
        ],
        "mycelium's words weren't read, kept to 2 KiB, and logged once until they or an answer \
         changed"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_hung_mycelium_s_words_are_logged_as_it_is_stopped() {
    let folder = folder("stuck");
    let program = stand_in_running(&folder, "echo stuck on the socket >&2\nexec sleep 30");
    let speaker = Speaker::named(Some(program.into()), Some("work".into()))
        .expect("sound")
        .within(Duration::from_secs(1));
    let (said, logged) = heard_through(&speaker, Source::Mail);
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("didn't answer within 1000 ms")),
        "a hung mycelium wasn't said as failing to answer: {said:?}"
    );
    assert_eq!(
        logged.as_deref(),
        Some("stuck on the socket"),
        "a hung mycelium's words weren't logged as it was stopped"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn each_source_s_failure_is_logged_once_until_its_words_exit_or_answer_change() {
    let speaker = speaker();
    let failure = |exit: &str, words: &str| Some((exit.to_owned(), words.to_owned()));
    let logged = [
        speaker.answered(Source::Mail, failure("exit status: 1", "no node")),
        speaker.answered(Source::Mail, failure("exit status: 1", "no node")),
        // Another source answering leaves the mail's failure as it was.
        speaker.answered(Source::Calendar, None),
        speaker.answered(Source::Mail, failure("exit status: 1", "no node")),
        speaker.answered(Source::Mail, failure("exit status: 2", "no node")),
        speaker.answered(Source::Mail, failure("exit status: 2", "refused")),
        // Words unheard log nothing, and hide no reason heard after them.
        speaker.answered(Source::Mail, failure("exit status: 2", "")),
        speaker.answered(Source::Mail, failure("exit status: 2", "refused")),
        speaker.answered(Source::Mail, None),
        speaker.answered(Source::Mail, failure("exit status: 2", "refused")),
        speaker.answered(Source::Calendar, failure("exit status: 2", "refused")),
    ];
    assert_eq!(
        logged,
        [
            Some("no node".to_owned()),
            None,
            None,
            None,
            Some("no node".to_owned()),
            Some("refused".to_owned()),
            None,
            Some("refused".to_owned()),
            None,
            Some("refused".to_owned()),
            Some("refused".to_owned()),
        ],
        "a source's failure wasn't logged once until its words, its exit or an answer changed"
    );
}

#[test]
fn every_ignorable_range_is_dropped_or_spaced_whole_and_no_further() {
    let letter = |point: u32| char::from_u32(point).expect("a code point");
    let dropped = [
        (0xad, 0xad),
        (0x34f, 0x34f),
        (0x61c, 0x61c),
        (0x17b4, 0x17b5),
        (0x180b, 0x180f),
        (0x200b, 0x200f),
        (0x202a, 0x202e),
        (0x2060, 0x206f),
        (0xfe00, 0xfe0f),
        (0xfeff, 0xfeff),
        (0xfff0, 0xfffb),
        (0x1bca0, 0x1bca3),
        (0x1d173, 0x1d17a),
        (0xe0000, 0xe0fff),
    ];
    let spaced = [(0x115f, 0x1160), (0x3164, 0x3164), (0xffa0, 0xffa0)];
    let ranges = dropped.iter().map(|range| (range, "ab", "dropped"));
    let rows = ranges.chain(spaced.iter().map(|range| (range, "a b", "made a space")));
    for (&(first, last), becomes, done) in rows {
        // Every code point, not the ends alone, so a gap opened inside a
        // range fails as a range made narrower does.
        for within in first..=last {
            assert_eq!(
                plain(format!("a{}b", letter(within)).as_bytes()),
                becomes,
                "U+{within:04X}, in U+{first:04X} to U+{last:04X}, wasn't {done}"
            );
        }
        for beside in [first - 1, last + 1] {
            let kept = letter(beside);
            let spelled = if kept.is_whitespace() {
                "a b".to_owned()
            } else {
                format!("a{kept}b")
            };
            assert_eq!(
                plain(format!("a{kept}b").as_bytes()),
                spelled,
                "U+{beside:04X}, beside U+{first:04X} to U+{last:04X}, was taken out"
            );
        }
    }
}

#[test]
fn mycelium_s_words_are_logged_as_a_warning_naming_its_program_and_the_source() {
    assert_eq!(
        speaker().logged(Source::Calendar, "no node"),
        format!("<4>{MYCELIUM} said, saying the calendar receptor: no node"),
        "mycelium's words weren't logged at the journal's warning, with its program and source"
    );
}

/// Says `source` off through `speaker` as `heard_through` does, logging
/// to `log`. A try the busy stand-in refuses never ran, so logs nothing.
fn logged_through(speaker: &Speaker, source: Source, log: &mut dyn Write) -> Result<(), String> {
    let arguments = || speaker.arguments(Told::off(source), Duration::from_secs(60), 4242);
    let mut said = speaker.run_logging(source, arguments(), log);
    for _ in 0..BUSY_TRIES {
        match &said {
            Err(why) if why.contains("os error 26") => {
                std::thread::yield_now();
                said = speaker.run_logging(source, arguments(), log);
            }
            _ => break,
        }
    }
    said
}

#[test]
fn a_say_logs_mycelium_s_words_as_its_warning_line() {
    let folder = folder("logged");
    let program = stand_in_running(&folder, "echo no node >&2\nexit 1");
    let speaker = Speaker::named(Some(program.clone().into()), Some("work".into())).expect("sound");
    let mut log = Vec::new();
    let said = logged_through(&speaker, Source::Mail, &mut log);
    assert!(
        said.as_ref()
            .is_err_and(|why| why.ends_with("exit status: 1")),
        "a refusal logged wasn't said by its exit: {said:?}"
    );
    assert_eq!(
        String::from_utf8_lossy(&log),
        format!("<4>{} said, saying the mail receptor: no node\n", program.display()),
        "a say didn't log mycelium's words as its one warning line"
    );
    let _ = std::fs::remove_dir_all(folder);
}

/// A log every write to fails, as a closed journal stream does.
struct Gone;

impl Write for Gone {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::from(ErrorKind::BrokenPipe))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Err(std::io::Error::from(ErrorKind::BrokenPipe))
    }
}

#[test]
fn a_log_gone_loses_its_line_and_the_say_is_said_as_it_went() {
    let folder = folder("unlogged");
    let program = stand_in_running(&folder, "echo no node >&2\nexit 1");
    let speaker = Speaker::named(Some(program.into()), Some("work".into())).expect("sound");
    let said = logged_through(&speaker, Source::Mail, &mut Gone);
    assert!(
        said.as_ref()
            .is_err_and(|why| why.ends_with("exit status: 1")),
        "a say whose log was gone wasn't said as it went: {said:?}"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn mycelium_s_words_are_logged_as_one_plain_line() {
    assert_eq!(
        plain(
            concat!(
                "  refused:\n\x1b[31mno\tnode\x07\r\n<0>gone ",
                "\u{9b}2J\u{202e}dahs\u{200b}\u{feff}\u{61c}\u{e0041} \n"
            )
            .as_bytes()
        ),
        "refused: [31mno node <0>gone 2Jdahs",
        "mycelium's words kept a control character, a hiding mark or a line break"
    );
    assert_eq!(
        plain(
            concat!(
                "no\u{ad}de\u{34f} re\u{17b4}\u{17b5}\u{180b}fu\u{180e}\u{180f}sed",
                " go\u{206a}\u{206f}ne\u{fe00}\u{fe0f} for\u{fff0}\u{fff9}\u{fffb}",
                " go\u{1bca0}\u{1bca3}od\u{1d173}\u{1d17a} now\u{e0100}\u{e0fff}"
            )
            .as_bytes()
        ),
        "node refused gone for good now",
        "mycelium's words kept a code point Unicode says to ignore"
    );
    assert_eq!(
        plain("no\u{115f}node\u{1160}is\u{3164}up\u{ffa0}\u{ffa0}yet".as_bytes()),
        "no node is up yet",
        "Hangul's fillers weren't each run one space, as they draw"
    );
    assert_eq!(
        plain(b"cut at \xe2\x80"),
        "cut at \u{fffd}",
        "bytes that aren't UTF-8 weren't replaced"
    );
}
