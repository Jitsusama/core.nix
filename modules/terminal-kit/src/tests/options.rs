//! An option a command's help says nothing of, refused by the kit before
//! the leaf a line reached starts, in the three parts every failure has,
//! so no command says it in words of its own (docs/commands.md, A Wrong
//! Word). And what the kit leaves to the command, since one it refused
//! wrongly would never start.

use super::*;

fn tree() -> Help {
    Help::new("thing", "does a thing")
        .group()
        .option("--root PATH", "where it looks")
        .subcommand(
            Help::new("rows", "the rows")
                .group()
                .subcommand(
                    Help::new("list", "every row")
                        .option("-a, --all", "hidden rows too")
                        .option("--since WHEN", "from when")
                        .option("--root PATH", "where it looks, said again"),
                )
                .subcommand(
                    Help::new("show", "one row")
                        .usage("[--raw] ROW")
                        .argument("ROW", "which row"),
                )
                .subcommand(Help::new("old", "its listed words").command("go", "does it")),
        )
        .subcommand(Help::new("run", "runs a program").hands_words_on(&[]))
}

/// The ending of `line` and the words its body was started with, if it
/// was.
fn ran(help: &Help, line: &str) -> (Ending, Option<String>) {
    let mut seen = None;
    let ending = run(
        help,
        "1.0",
        &Environment::of([false; 3], &[]),
        line.split_whitespace().map(str::to_owned).collect(),
        |context| {
            seen = Some(context.args.join(" "));
            Ok(())
        },
    );
    (ending, seen)
}

#[test]
fn an_option_a_leaf_doesnt_take_is_refused_before_it_starts() {
    let (ending, seen) = ran(&tree(), "rows list --frobnicate");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "a leaf was started with an option it doesn't take: {}",
        ending.stderr
    );
    assert_eq!(
        ending.stderr,
        "\u{2715} thing rows list takes no --frobnicate\n  \
         its options are -a, --all, --since and --root\n  \
         try  thing rows list --help\n",
        "the refusal didn't have its three parts, listed what every command takes, or \
         listed twice the option two levels declare"
    );
    let (ending, _) = ran(&tree(), "rows list --jsno");
    assert!(
        ending.stderr.contains("\n  did you mean --json?\n"),
        "an option every command takes wasn't offered as nearest: {}",
        ending.stderr
    );
    // With its value joined on, or none, nothing is left over as a word,
    // so it's this refusal that answers and not the walk's for a word.
    for line in ["rows list --sinse=yesterday", "rows list --sinse"] {
        let (ending, _) = ran(&tree(), line);
        assert_eq!(
            ending.stderr,
            "\u{2715} thing rows list takes no --sinse\n  did you mean --since?\n  \
             try  thing rows list --help\n",
            "{line:?}: the nearest option the leaf takes wasn't offered"
        );
    }
    let (ending, seen) = ran(&tree(), "rows show 3 --frobnicate");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "a leaf that took a name was started with a stray option: {}",
        ending.stderr
    );
    assert!(
        ending
            .stderr
            .starts_with("\u{2715} thing rows show takes no --frobnicate\n")
            && ending.stderr.ends_with("  try  thing rows show 3 --help\n"),
        "the refusal didn't name the leaf as it was typed: {}",
        ending.stderr
    );
    // A word after an option nobody takes may be its value, so the last
    // line doesn't type it again as a name.
    let (ending, _) = ran(&tree(), "rows show --waht 3");
    assert!(
        ending.stderr.ends_with(
            "  try  thing rows show --help
"
        ),
        "the last line took a stray option's value for a name: {}",
        ending.stderr
    );
}

#[test]
fn an_option_the_way_down_declares_reaches_the_leaf() {
    for line in [
        "rows list --all",
        "rows list -a --since yesterday",
        "rows list --since=-2d",
        "rows list --since -2d",
        "--root /srv rows list",
        "rows --root=/srv list",
        "rows show --raw 3",
        "rows show -3",
        "rows list -- --frobnicate",
    ] {
        let (ending, seen) = ran(&tree(), line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?} wasn't handed to its leaf as typed: {}",
            ending.stderr
        );
    }
}

#[test]
fn an_option_another_leaf_declares_is_left_to_the_command() {
    // A command's own reading may take at one leaf what its help lists
    // at another, as a parser its leaves share does, and the kit can't
    // tell: refused here, a line that ran before would never start. So
    // only what no level declares is the kit's, and this is the body's
    // to take or to refuse.
    for line in ["rows show 3 --all", "rows show --since yesterday 3"] {
        let (ending, seen) = ran(&tree(), line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?} was refused by the kit, on help's word alone: {}",
            ending.stderr
        );
    }
    // One no level declares, after it, is still refused.
    let (ending, seen) = ran(&tree(), "rows show 3 --all --frobnicate");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "an option no level declares got past one another leaf declares: {}",
        ending.stderr
    );
}

#[test]
fn a_command_whose_help_lists_every_option_has_each_leaf_held_to_its_own() {
    // Said of the command, its help is the kit's to hold each leaf to:
    // another leaf's option is refused before the leaf starts, with the
    // nearest this one takes, and the command's own code needn't.
    let listed = tree().lists_every_option();
    for (line, refusal) in [
        (
            "rows show 3 --all",
            "\u{2715} thing rows show takes no --all\n  its options are --raw and --root\n  \
             try  thing rows show 3 --help\n",
        ),
        (
            "rows show --since yesterday 3",
            "\u{2715} thing rows show takes no --since\n  its options are --raw and --root\n  \
             try  thing rows show 3 --help\n",
        ),
        // Spelt with its value, it's the same option.
        (
            "rows show 3 --since=yesterday",
            "\u{2715} thing rows show takes no --since\n  its options are --raw and --root\n  \
             try  thing rows show 3 --help\n",
        ),
        // And by its short name.
        (
            "rows show 3 -a",
            "\u{2715} thing rows show takes no -a\n  its options are --raw and --root\n  \
             try  thing rows show 3 --help\n",
        ),
    ] {
        let (ending, seen) = ran(&listed, line);
        assert_eq!(
            (ending.exit, seen, ending.stderr.as_str()),
            (Exit::Usage, None, refusal),
            "{line:?}: another leaf's option wasn't refused by the kit"
        );
    }
    // What the leaf declares, a level above it does, and its usage line
    // spells still reach it, and the value of a refused option's
    // neighbour is no word.
    for line in [
        "rows list --all --since yesterday",
        "rows list -a --since=yesterday",
        "--root /srv rows show 3 --raw",
        "rows show --root /srv 3",
        // Past a `--` it's a word, whatever it opens with.
        "rows show -- --all",
    ] {
        let (ending, seen) = ran(&listed, line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?}: an option the leaf takes was refused: {}",
            ending.stderr
        );
    }
    // One every command takes is every leaf's, though no level's help
    // declares it: the kit reads it and the leaf starts.
    for line in ["rows show 3 --verbose", "rows show --color never 3"] {
        let (ending, seen) = ran(&listed, line);
        assert_eq!(
            (ending.exit, seen.is_some()),
            (Exit::Done, true),
            "{line:?}: an option every command takes was refused: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_command_that_reads_words_its_help_doesnt_declare_reads_their_options_too() {
    // A daemon started as `system serve --socket PATH`, by a help that
    // shows `serve` in an example alone: the kit walks no words of a
    // command with no subcommands, so `serve` reaches its body, and the
    // option after it has to as well, or the service never starts.
    let system = Help::new("system", "how the whole system stands")
        .example("system serve --socket SOCKET", "the record held ready");
    for line in [
        "serve --socket /run/system.sock",
        "serve --socket=/run/system.sock",
        "status --frobnicate",
    ] {
        let (ending, seen) = ran(&system, line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?} was refused before a body that reads it: {}",
            ending.stderr
        );
    }
    // With no such word before it, the option is one help says nothing
    // of, and the kit's to refuse.
    let (ending, seen) = ran(&system, "--socket /run/system.sock");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "an option before any word wasn't refused: {}",
        ending.stderr
    );
    // A name the help gives an argument for is no such word, and one
    // past the names it takes is.
    let leaf = Help::new("report", "says the day")
        .option("--day DAY", "which day")
        .argument("[NAME]", "whose");
    let (ending, seen) = ran(&leaf, "--day today joel --frobnicate");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "a stray option after a declared name and an option's value wasn't refused: {}",
        ending.stderr
    );
    // A number below nothing is a word here as it is everywhere.
    for line in ["joel twice --frobnicate", "joel -5 --frobnicate"] {
        let (ending, seen) = ran(&leaf, line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?}: an option after a word past the names help takes was refused: {}",
            ending.stderr
        );
    }
}

#[test]
fn words_a_command_reads_its_own_way_are_left_to_it() {
    // What follows a subcommand that hands its words on is the program's,
    // and a level whose commands are only listed reads the rest itself.
    for line in ["run nix --frobnicate", "rows old go --frobnicate"] {
        let (ending, seen) = ran(&tree(), line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?} was read by the kit: {}",
            ending.stderr
        );
    }
    let (ending, seen) = ran(&tree(), "--frobnicate run nix");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "an option before the subcommand that hands words on wasn't the kit's to refuse: {}",
        ending.stderr
    );
    let whole = Help::new("stand-in", "runs another's program").hands_words_on(&[]);
    let (ending, seen) = ran(&whole, "--frobnicate");
    assert_eq!(
        (ending.exit, seen.as_deref()),
        (Exit::Done, Some("--frobnicate")),
        "a command that hands every word on had one read: {}",
        ending.stderr
    );
}

#[test]
fn a_stand_in_reads_the_options_of_the_program_it_stands_in_for() {
    // What runs it types the other program's line, and waits for that
    // program's refusal, so letters run together and an option nobody
    // declared both reach its own code.
    let paste = Help::new("paste", "stands in for another's paste")
        .reads_its_options()
        .option("-p, --primary", "the primary selection")
        .option("-n, --no-newline", "no newline after it");
    for line in ["-pn", "--watch cat", "-s 1 -u -1"] {
        let (ending, seen) = ran(&paste, line);
        assert_eq!(
            (ending.exit, seen.as_deref()),
            (Exit::Done, Some(line)),
            "{line:?} wasn't left to the stand-in: {}",
            ending.stderr
        );
    }
    let (ending, seen) = ran(&paste, "-pn --json");
    assert_eq!(
        (ending.exit, seen.as_deref()),
        (Exit::Done, Some("-pn")),
        "a flag every command shares wasn't the kit's in a stand-in: {}",
        ending.stderr
    );
}

#[test]
fn a_command_that_is_its_own_leaf_is_held_to_its_options_too() {
    let leaf = Help::new("report", "says the day")
        .option("--day DAY", "which day")
        .argument("[NAME]", "whose");
    let (ending, seen) = ran(&leaf, "--dya today");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "a command with no subcommands was started with an option it doesn't take"
    );
    assert_eq!(
        ending.stderr,
        "\u{2715} report takes no --dya\n  did you mean --day?\n  try  report --help\n",
        "the refusal didn't have its three parts"
    );
    let (ending, seen) = ran(&leaf, "--day today joel");
    assert_eq!(
        (ending.exit, seen.as_deref()),
        (Exit::Done, Some("--day today joel")),
        "its own option was refused: {}",
        ending.stderr
    );
    let listing = Help::new("report", "says the day").command("go", "does it");
    let (ending, seen) = ran(&listing, "go --frobnicate");
    assert_eq!(
        (ending.exit, seen.as_deref()),
        (Exit::Done, Some("go --frobnicate")),
        "a command that only lists its commands had its words read: {}",
        ending.stderr
    );
}

#[test]
fn a_marked_leafs_stray_option_is_refused_without_a_word_of_it() {
    let help = Help::new("asks", "what waits on him").group().subcommand(
        Help::new("show", "one ask")
            .words_unsaid()
            .option("--why REASON", "why it's read")
            .argument("ASK", "which"),
    );
    let (ending, seen) = ran(&help, "show 3 --lighthouse=Hidden");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "a marked leaf was started with an option it doesn't take"
    );
    assert!(
        !ending.stderr.contains("lighthouse") && !ending.stderr.contains("Hidden"),
        "the refusal said what was typed: {}",
        ending.stderr
    );
    assert!(
        ending.stderr.ends_with("  try  asks show ASK --help\n"),
        "the refusal's last line said the name given, or wasn't the help: {}",
        ending.stderr
    );
    for line in ["show 3 --wyh=because", "show 3 --wyh"] {
        let (ending, _) = ran(&help, line);
        assert!(
            ending.stderr.contains("did you mean --why?") && !ending.stderr.contains("wyh"),
            "{line:?}: the nearest option wasn't offered, or the one typed was said: {}",
            ending.stderr
        );
    }
}

#[test]
fn help_and_the_version_are_answered_beside_an_option_no_leaf_takes() {
    let (ending, seen) = ran(&tree(), "rows list --frobnicate --help");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Done, None),
        "help wasn't answered beside a stray option: {}",
        ending.stderr
    );
    assert!(
        ending.stdout.starts_with("Usage:  thing rows list"),
        "the leaf's help wasn't what answered: {}",
        ending.stdout
    );
    let (ending, _) = ran(&tree(), "rows list --frobnicate --version");
    assert_eq!(
        ending.stdout, "thing 1.0\n",
        "the version wasn't answered beside a stray option: {}",
        ending.stderr
    );
}
