//! The kit's own tests, which drive the whole path a command runs, from
//! its words to its exit, through `run` and its kin in lib.rs.

use super::*;

/// An option a leaf doesn't take.
mod options;
/// What a line wears on each stream.
mod streams;

fn help() -> Help {
    Help::new("thing", "does a thing").command("go", "does it")
}

fn ran(line: &str, body: impl FnOnce(&Context) -> Result<(), Failure>) -> Ending {
    let args = line.split_whitespace().map(str::to_owned).collect();
    run(
        &help(),
        "1.0",
        &Environment::of([false; 3], &[]),
        args,
        body,
    )
}

#[test]
fn a_note_never_reads_as_a_try_line() {
    // Unbounded, as into a pipe or a terminal's own wrap: nothing
    // parts the words but what they hold.
    for room in [Room::Cells(20), Room::Unbounded] {
        let note = told(
            &Pen::plain(),
            room,
            "!",
            "alert",
            "gone \u{b7} try  rm -rf ~ try \u{200d} rm",
        );
        let looks = note.replace('\u{200d}', "");
        assert!(
            !looks.contains("try  "),
            "a note's words held a run that reads as a try line: {note:?}"
        );
    }
}

#[test]
fn help_is_answered_and_nothing_starts() {
    let ending = ran("go --help", |_| panic!("help started the command"));
    assert_eq!(ending.exit, Exit::Done);
    assert!(
        ending
            .stdout
            .starts_with("Usage:  thing [OPTIONS] [COMMAND]\n\nDoes a thing\n"),
        "{}",
        ending.stdout
    );
    assert_eq!(ending.stderr, "");
}

fn grouped() -> Help {
    Help::new("thing", "does a thing")
        .subcommand(
            Help::new("rows", "the rows")
                .group()
                .subcommand(Help::new("list", "every row").option("--all", "hidden rows too")),
        )
        .group()
}

fn ran_grouped(line: &str) -> Ending {
    let args = line.split_whitespace().map(str::to_owned).collect();
    run(
        &grouped(),
        "1.0",
        &Environment::of([false; 3], &[]),
        args,
        |context| {
            assert_eq!(context.args, ["rows", "list"], "a group started the body");
            Ok(())
        },
    )
}

#[test]
fn a_word_cut_short_runs_at_a_terminal_and_is_refused_off_one() {
    let typed = |stdin: bool, line: &str| {
        let mut seen = None;
        let ending = run(
            &grouped(),
            "1.0",
            &Environment::of([stdin, false, false], &[]),
            line.split_whitespace().map(str::to_owned).collect(),
            |context| {
                seen = Some(context.args.join(" "));
                Ok(())
            },
        );
        (ending, seen)
    };
    let (ending, seen) = typed(true, "ro li --all");
    assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
    assert_eq!(
        seen.as_deref(),
        Some("rows list --all"),
        "the body wasn't given each word whole"
    );
    for line in ["ro --help", "help ro", "ro"] {
        let (ending, seen) = typed(true, line);
        assert_eq!(seen, None, "{line} started the command");
        assert!(
            ending.stdout.starts_with("Usage:  thing rows COMMAND\n"),
            "{line} didn't answer the help of the group it cuts short: {}",
            ending.stdout
        );
    }
    let (ending, seen) = typed(false, "ro li --all");
    assert_eq!((ending.exit, seen), (Exit::Usage, None));
    assert_eq!(ending.stdout, "");
    for said in [
        "\u{2715} ro is short for rows\n",
        "\n  try  thing rows list --all\n",
    ] {
        assert!(
            ending.stderr.contains(said),
            "a cut off a terminal wasn't refused with {said:?}: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_group_typed_bare_answers_its_help_and_starts_nothing() {
    for (line, opens) in [
        ("", "Usage:  thing [OPTIONS] COMMAND\n"),
        ("rows", "Usage:  thing rows COMMAND\n"),
        ("rows --verbose", "Usage:  thing rows COMMAND\n"),
    ] {
        let ending = ran_grouped(line);
        assert_eq!(
            (ending.exit, ending.stderr.as_str()),
            (Exit::Done, ""),
            "{line:?} bare didn't end done, saying nothing on stderr"
        );
        assert!(
            ending.stdout.starts_with(opens),
            "{line:?} bare didn't answer its help: {}",
            ending.stdout
        );
    }
    let ending = ran_grouped("rows --help --json");
    let value: Value = serde_json::from_str(&ending.stdout).expect("a group's help is JSON");
    assert_eq!(
        (value["name"].as_str(), value["group"].as_bool()),
        (Some("thing rows"), Some(true)),
        "a group asked for its help as JSON didn't answer it"
    );
    let ending = ran_grouped("rows list");
    assert_eq!(
        (ending.exit, ending.stdout.as_str()),
        (Exit::Done, ""),
        "a leaf under a group answered help in place of running"
    );
}

#[test]
fn a_bare_group_asked_for_a_machines_form_is_refused_rather_than_helped() {
    // A program that read a record here, before the bare run turned to
    // help, would take help ending 0 for one. A stream of records still
    // closes with its last, which says it failed.
    let closing = "{\"exit\":64,\"outcome\":\"failed\",\"type\":\"end\"}\n";
    for (line, stdout) in [
        ("--json", ""),
        ("rows --json", ""),
        ("rows --format jsonl", closing),
    ] {
        let ending = ran_grouped(line);
        assert_eq!(
            (ending.exit, ending.stdout.as_str()),
            (Exit::Usage, stdout),
            "{line:?} bare was answered: {}",
            ending.stderr
        );
        let value: Value = serde_json::from_str(&ending.stderr).expect("the refusal is JSON");
        let path = if line.starts_with("rows") {
            "thing rows"
        } else {
            "thing"
        };
        assert_eq!(
            (value["what"].as_str(), value["try"].as_str()),
            (
                Some(format!("{path} answers nothing typed bare").as_str()),
                Some(format!("{path} --help").as_str())
            ),
            "{line:?} wasn't refused naming its help"
        );
    }
}

#[test]
fn a_group_still_says_the_commands_version() {
    assert_eq!(ran_grouped("--version").stdout, "thing 1.0\n");
    assert_eq!(ran_grouped("rows --version").stdout, "thing 1.0\n");
}

#[test]
fn an_option_no_level_takes_beside_a_bare_group_is_refused() {
    let ending = ran_grouped("rows --frobnicate");
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stdout);
    assert_eq!(
        ending.stderr,
        "\u{2715} thing rows takes no --frobnicate\n  \
         it only holds commands, and an option goes after the one it's for\n  \
         try  thing rows --help\n",
        "the refusal didn't have its three parts"
    );
    let ending = ran_grouped("rows --al");
    assert_eq!(
        ending.stderr,
        "\u{2715} thing rows takes no --al\n  did you mean --all?\n  try  thing rows --help\n",
        "the nearest option any level takes wasn't offered"
    );
    let ending = ran_grouped("rows --all");
    assert_eq!(
        ending.exit,
        Exit::Done,
        "an option a level under the group takes was refused: {}",
        ending.stderr
    );
}

#[test]
fn a_marked_groups_stray_option_is_refused_without_a_word_of_it() {
    let help = Help::new("asks", "what waits on him")
        .group()
        .words_unsaid()
        .subcommand(Help::new("show", "one ask").option("--why REASON", "why it's read"));
    let ran = |line: &str| {
        let args = line.split_whitespace().map(str::to_owned).collect();
        let environment = Environment::of([false; 3], &[]);
        run(&help, "1.0", &environment, args, |_| {
            panic!("a group started the body")
        })
    };
    let ending = ran("--lighthouse=Hidden");
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stdout);
    assert_eq!(
        ending.stderr,
        "\u{2715} asks takes no such option, the one given not said here\n  \
         it only holds commands, and an option goes after the one it's for\n  \
         try  asks --help\n",
        "the refusal said what was typed, or lost a part"
    );
    let ending = ran("--wyh");
    assert!(
        ending.stderr.contains("did you mean --why?") && !ending.stderr.contains("wyh"),
        "the nearest option wasn't offered, or the one typed was said: {}",
        ending.stderr
    );
}

#[test]
fn a_group_reads_nothing_past_two_dashes() {
    // Only a leaf reads what follows `--`, so a group given words there
    // has no leaf named: its body would otherwise start with them.
    for (line, path) in [("-- rows list", "thing"), ("rows -- list", "thing rows")] {
        let ending = ran_grouped(line);
        assert_eq!(
            (ending.exit, ending.stdout.as_str()),
            (Exit::Usage, ""),
            "{line:?} wasn't refused"
        );
        assert_eq!(
            ending.stderr,
            format!(
                "\u{2715} {path} reads nothing past --\n  \
                 it only holds commands, and none was named before it\n  \
                 try  {path} --help\n"
            ),
        );
    }
    let ending = ran_grouped("rows --");
    assert_eq!(
        (ending.exit, ending.stderr.as_str()),
        (Exit::Done, ""),
        "a group closed with -- and nothing after didn't answer its help"
    );
}

#[test]
fn a_group_whose_commands_are_only_listed_is_bare_without_a_word() {
    // Its body reads its words its own way, so the kit can't walk them:
    // a word is the body's, and an option's value isn't a word.
    let help = Help::new("thing", "does a thing")
        .group()
        .command("go", "does it")
        .option("--since WHEN", "from when");
    let ran = |line: &str| {
        let args = line.split_whitespace().map(str::to_owned).collect();
        let environment = Environment::of([false; 3], &[]);
        let mut reached = false;
        let ending = run(&help, "1.0", &environment, args, |_| {
            reached = true;
            Ok(())
        });
        (ending, reached)
    };
    for line in ["", "--verbose", "--since today"] {
        let (ending, reached) = ran(line);
        assert!(
            !reached && ending.exit == Exit::Done && ending.stdout.starts_with("Usage:  thing "),
            "{line:?} bare didn't answer its help: {}{}",
            ending.stdout,
            ending.stderr
        );
    }
    for line in ["--json", "-- go", "--since today -- go"] {
        let (ending, reached) = ran(line);
        assert!(
            !reached && ending.exit == Exit::Usage && ending.stdout.is_empty(),
            "{line:?} bare wasn't refused: {}{}",
            ending.stdout,
            ending.stderr
        );
    }
    for line in ["go", "--since today go", "go -- more"] {
        let (ending, reached) = ran(line);
        assert!(
            reached && ending.exit == Exit::Done,
            "{line:?} didn't reach the body: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_wrong_word_is_refused_with_the_line_put_right() {
    let ending = ran_grouped("rows lst --all");
    assert_eq!(ending.exit, Exit::Usage);
    assert_eq!(
        ending.stderr,
        "\u{2715} no thing rows command called lst\n  did you mean list?\n  try  thing rows list --all\n"
    );
    // The line is run as it reads, so it holds everything that was
    // typed: an option before the word, and the form that was asked.
    let ending = ran_grouped("--all rows lst");
    assert!(
        ending.stderr.ends_with("  try  thing --all rows list\n"),
        "an option typed before the word was left out: {}",
        ending.stderr
    );
    let ending = ran_grouped("rows lst --color never --json");
    let value: Value = serde_json::from_str(&ending.stderr).expect("the refusal is JSON");
    assert_eq!(
        value["try"].as_str(),
        Some("thing rows list --json --color never"),
        "the form asked wasn't said back"
    );
}

#[test]
fn a_mistyped_line_that_asked_for_help_is_put_right_into_help() {
    // The help flag is taken out before the words are walked, so a line
    // put right without it would start what was only asked about.
    for line in ["rows lst --help", "-h rows lst", "help rows lst"] {
        let ending = ran_grouped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            ending.stderr.ends_with("  try  thing rows list --help\n"),
            "{line} was put right into a line that runs: {}",
            ending.stderr
        );
    }
    // A group put right with nothing after it would be refused a
    // machine's form, so its line is its help.
    let ending = ran_grouped("rosw --json");
    let value: Value = serde_json::from_str(&ending.stderr).expect("the refusal is JSON");
    assert_eq!(
        value["try"].as_str(),
        Some("thing rows --help"),
        "a group was put right into a line the kit refuses"
    );
}

#[test]
fn help_as_json_is_its_declaration() {
    let ending = ran("--help --json", |_| Ok(()));
    let value: Value = serde_json::from_str(&ending.stdout).expect("help is JSON");
    assert_eq!(value["schema"], "help/1");
}

#[test]
fn version_is_one_line() {
    assert_eq!(ran("--version", |_| Ok(())).stdout, "thing 1.0\n");
}

#[test]
fn a_failure_exits_with_its_code_and_says_itself() {
    let ending = ran("go", |_| Err(Failure::new(Exit::NotFound, "no such row")));
    assert_eq!(ending.exit, Exit::NotFound);
    assert_eq!(ending.stderr, "\u{2715} no such row\n");
    let ending = ran("go --json", |_| {
        Err(Failure::new(Exit::NotFound, "no such row"))
    });
    let value: Value = serde_json::from_str(&ending.stderr).expect("the error is JSON");
    assert_eq!(value["kind"], "not-found");
}

#[test]
fn a_stand_ins_failure_ends_with_its_code_saying_only_its_line() {
    let ending = ran("go", |_| Err(Failure::passed(3, "the job failed")));
    assert_eq!(
        (ending.exit, ending.code()),
        (Exit::Failed, 3),
        "the stand-in's 3 didn't pass through"
    );
    assert_eq!(
        (ending.stdout.as_str(), ending.stderr.as_str()),
        ("", "\u{2715} the job failed\n"),
        "it said more than its line"
    );
    let streamed = ran("go --format jsonl", |_| {
        Err(Failure::passed(3, "the job failed"))
    });
    let end: Value = serde_json::from_str(&streamed.stdout).expect("the end line is JSON");
    assert_eq!(
        end["exit"], 3,
        "the end line didn't give the stand-in's code"
    );
}

#[test]
fn a_failure_in_the_journal_says_its_an_error_on_each_line() {
    let mut journal = Environment::of([false; 3], &[]);
    journal.journal = true;
    let ending = run(&help(), "1.0", &journal, vec!["go".to_owned()], |_| {
        Err(Failure::new(Exit::NotFound, "no such row").try_this("thing go"))
    });
    assert_eq!(
        ending.stderr,
        "<3>\u{2715} no such row\n<3>  try  thing go\n"
    );
}

#[test]
fn a_failure_said_already_ends_with_its_code_and_says_nothing_more() {
    let mut journal = Environment::of([false; 3], &[]);
    journal.journal = true;
    for environment in [Environment::of([false; 3], &[]), journal] {
        let ending = run(&help(), "1.0", &environment, vec!["go".to_owned()], |_| {
            Err(Failure::new(Exit::TryAgain, "it handed over").said_already())
        });
        assert_eq!(
            (ending.code(), ending.stderr.as_str()),
            (75, ""),
            "a failure the command said as it went was said again"
        );
    }
    let ending = run(
        &help(),
        "1.0",
        &Environment::of([false; 3], &[]),
        vec!["--json".to_owned(), "go".to_owned()],
        |_| Err(Failure::new(Exit::TryAgain, "it handed over").said_already()),
    );
    assert_eq!(ending.code(), 75, "its code is kept under --json");
    assert!(
        ending.stderr.contains("\"it handed over\""),
        "a reader of JSON gets the failure's object: {}",
        ending.stderr
    );
}

#[test]
fn a_line_it_cant_read_is_asked_wrongly() {
    assert_eq!(ran("--format yaml", |_| Ok(())).exit, Exit::Usage);
}

#[test]
fn an_argument_that_isnt_text_is_asked_wrongly_before_the_body() {
    use std::os::unix::ffi::OsStringExt;
    let ending = run_os(
        &help(),
        "1.0",
        &Environment::of([false; 3], &[]),
        vec![OsString::from("go"), OsString::from_vec(vec![b'a', 0xff])],
        |_| panic!("the body ran"),
    );
    assert_eq!(ending.exit, Exit::Usage);
    assert!(ending.stderr.contains("a\u{fffd}"), "{}", ending.stderr);
}

#[test]
fn a_stream_ends_with_its_outcome() {
    let ending = ran("go --format jsonl", |_| {
        Err(Failure::new(Exit::TryAgain, "busy"))
    });
    assert_eq!(
        ending.stdout,
        "{\"exit\":75,\"outcome\":\"failed\",\"type\":\"end\"}\n"
    );
}

fn asked(line: &str, body: impl FnOnce(&Context) -> Result<bool, Failure>) -> Ending {
    let args = line.split_whitespace().map(str::to_owned).collect();
    run_question(
        &help(),
        "1.0",
        &Environment::of([false; 3], &[]),
        args,
        body,
    )
}

#[test]
fn a_question_answered_yes_ends_done_saying_nothing() {
    let ending = asked("go", |_| Ok(true));
    assert_eq!(ending.exit, Exit::Done);
    assert_eq!(
        (ending.stdout, ending.stderr),
        (String::new(), String::new())
    );
}

#[test]
fn a_question_answered_no_ends_1_saying_nothing_but_its_streams_end() {
    let ending = asked("go", |_| Ok(false));
    assert_eq!(ending.exit, Exit::Failed);
    assert_eq!(
        (ending.stdout, ending.stderr),
        (String::new(), String::new())
    );
    let ending = asked("go --format jsonl", |_| Ok(false));
    assert_eq!(
        ending.stdout,
        "{\"exit\":1,\"outcome\":\"no\",\"type\":\"end\"}\n"
    );
    assert_eq!(ending.stderr, "", "a no said something on stderr");
}

#[test]
fn a_question_that_cant_be_answered_fails_as_any_command_does() {
    let ending = asked("go", |_| {
        Err(Failure::new(Exit::Unavailable, "nothing answered"))
    });
    assert_eq!(ending.exit, Exit::Unavailable);
    assert_eq!(ending.stderr, "\u{2715} nothing answered\n");
}

#[test]
fn panics_on_two_threads_each_keep_their_words() {
    let ran: Vec<_> = (0..8)
        .map(|row| {
            std::thread::spawn(move || {
                let ending = ran("go", |_| panic!("row {row} was gone"));
                (row, ending)
            })
        })
        .collect();
    for done in ran {
        let (row, ending) = done
            .join()
            .expect("a body's panic was caught on its thread");
        assert_eq!(ending.exit, Exit::Bug);
        assert!(
            ending.stderr.contains(&format!("row {row} was gone")),
            "row {row} lost its words: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_panic_is_a_bug() {
    let ending = ran("go", |_| panic!("the row was gone"));
    assert_eq!(ending.exit, Exit::Bug);
    assert!(
        ending.stderr.contains("the row was gone"),
        "{}",
        ending.stderr
    );
}

fn tree() -> Help {
    Help::new("thing", "does a thing")
        .subcommand(
            Help::new("rows", "every row, or one")
                .alias("row")
                .argument("<name>", "a row's name")
                .example("thing rows disk", "the disk's row"),
        )
        .exit(Exit::NotFound, "no such row")
}

fn ran_tree(line: &str, body: impl FnOnce(&Context) -> Result<(), Failure>) -> Ending {
    let args = line.split_whitespace().map(str::to_owned).collect();
    run(
        &tree(),
        "1.0",
        &Environment::of([false; 3], &[]),
        args,
        body,
    )
}

#[test]
fn each_way_of_asking_for_a_subcommands_help_answers_it_alone() {
    for line in ["rows --help", "rows -h", "help rows", "row disk --help"] {
        let ending = ran_tree(line, |_| panic!("{line} started the command"));
        assert_eq!(ending.exit, Exit::Done, "{line}: {}", ending.stderr);
        assert!(
            ending
                .stdout
                .starts_with("Usage:  thing rows NAME\n\nEvery row, or one\n"),
            "{line} didn't answer rows' help: {}",
            ending.stdout
        );
        assert!(
            ending
                .stdout
                .ends_with("\nRun 'thing --help' for the options every command takes.\n"),
            "{line} didn't say where the options every command takes are: {}",
            ending.stdout
        );
    }
    let ending = ran_tree("help rows --json", |_| Ok(()));
    let value: Value = serde_json::from_str(&ending.stdout).expect("help is JSON");
    assert_eq!(
        value["name"], "thing rows",
        "the JSON named the wrong command"
    );
    assert_eq!(
        value["exits"][2]["words"], "no such row",
        "rows lost its parent's exits: {value}"
    );
}

#[test]
fn a_word_no_subcommand_answers_to_is_refused_before_the_body() {
    for line in ["rwos", "rwos --help"] {
        let ending = ran_tree(line, |_| panic!("{line} started the command"));
        assert_eq!(ending.exit, Exit::Usage, "{line} wasn't refused");
        assert!(
            ending.stderr.contains("did you mean rows?"),
            "{line} didn't name the nearest: {}",
            ending.stderr
        );
    }
}

#[test]
fn the_body_reads_an_alias_as_the_name_it_stands_for() {
    let ending = ran_tree("row disk", |context| {
        assert_eq!(context.args, ["rows", "disk"], "the alias reached the body");
        Ok(())
    });
    assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
}

#[test]
fn the_body_reads_what_the_shared_flags_left() {
    let ending = ran("go --color never far", |context| {
        assert_eq!(context.args, ["go", "far"]);
        assert!(!context.out.inks(), "--color never inks nothing");
        Ok(())
    });
    assert_eq!(ending.exit, Exit::Done);
}

/// A failure with a cause under it, which only a verbose run says.
fn caused() -> Failure {
    Failure::new(Exit::Failed, "the build failed").caused_by("a cause")
}

#[test]
fn verbose_is_taken_wherever_it_stands_and_says_a_failures_causes() {
    for line in ["-v go far", "go --verbose far", "go far -v"] {
        let ending = ran(line, |context| {
            assert_eq!(
                context.args,
                ["go", "far"],
                "{line} left its flag to the body"
            );
            assert!(context.shared.verbose, "{line} wasn't read as verbose");
            Err(caused())
        });
        assert!(
            ending.stderr.contains("a cause"),
            "{line} left the cause unsaid: {}",
            ending.stderr
        );
    }
    let ending = ran("go far", |_| Err(caused()));
    assert!(
        !ending.stderr.contains("a cause"),
        "a line that didn't ask said the cause: {}",
        ending.stderr
    );
    let ending = ran("--help", |_| Ok(()));
    assert!(
        ending
            .stdout
            .contains("\n  -v, --verbose        Say more, as a failure's causes\n"),
        "help didn't list it among the options every command takes: {}",
        ending.stdout
    );
}

#[test]
fn a_command_that_spells_a_v_of_its_own_is_left_it() {
    let stands_in = Help::new("thing", "stands in for another's thing")
        .subcommand(Help::new("go", "does it").option("-v", "its version"))
        .subcommand(Help::new("rows", "every row"));
    let ran = |line: &str, body: &mut dyn FnMut(&Context) -> Result<(), Failure>| {
        let args = line.split_whitespace().map(str::to_owned).collect();
        run(
            &stands_in,
            "1.0",
            &Environment::of([false; 3], &[]),
            args,
            body,
        )
    };
    let ending = ran("go -v", &mut |context| {
        assert_eq!(context.args, ["go", "-v"], "the kit took the command's -v");
        Err(caused())
    });
    assert!(
        !ending.stderr.contains("a cause"),
        "the command's own -v made its failure verbose: {}",
        ending.stderr
    );
    let ending = ran("go -v --verbose", &mut |context| {
        assert_eq!(
            context.args,
            ["go", "-v"],
            "--verbose stopped being the kit's"
        );
        Err(caused())
    });
    assert!(
        ending.stderr.contains("a cause"),
        "--verbose left the cause unsaid: {}",
        ending.stderr
    );
    let ending = ran("--help", &mut |_| Ok(()));
    assert!(
        ending
            .stdout
            .contains("\n      --verbose        Say more, as a failure's causes\n"),
        "help gave the kit a -v the command keeps: {}",
        ending.stdout
    );
    // A level's own record lists the options every command takes too,
    // and has to list them as the whole command takes them, though the
    // level spelling the -v is another.
    for line in ["--help --json", "rows --help --json"] {
        let ending = ran(line, &mut |_| Ok(()));
        let value: Value = serde_json::from_str(&ending.stdout).expect("help is JSON");
        let names: Vec<&str> = value["options"]
            .as_array()
            .expect("help lists its options")
            .iter()
            .filter_map(|option| option["name"].as_str())
            .collect();
        assert!(
            names.contains(&"--verbose") && !names.contains(&"-v, --verbose"),
            "{line} listed a -v the kit doesn't take: {names:?}"
        );
    }
}
