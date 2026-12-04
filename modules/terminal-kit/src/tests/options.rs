//! An option the leaf a line reached doesn't take, refused by the kit
//! before the command starts, in the three parts every failure has, so
//! no command says it in words of its own (docs/commands.md, A Wrong
//! Word).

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
                        .option("--since WHEN", "from when"),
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
        "the refusal didn't have its three parts, or listed what every command takes"
    );
    let (ending, _) = ran(&tree(), "rows list --jsno");
    assert!(
        ending.stderr.contains("\n  did you mean --json?\n"),
        "an option every command takes wasn't offered as nearest: {}",
        ending.stderr
    );
    let (ending, _) = ran(&tree(), "rows list --sinse yesterday");
    assert_eq!(
        ending.stderr,
        "\u{2715} thing rows list takes no --sinse\n  did you mean --since?\n  \
         try  thing rows list --help\n",
        "the nearest option the leaf takes wasn't offered"
    );
    // Another leaf's option is no more this one's than a word nobody
    // declares.
    let (ending, seen) = ran(&tree(), "rows show 3 --all");
    assert_eq!(
        (ending.exit, seen),
        (Exit::Usage, None),
        "a leaf was started with another leaf's option: {}",
        ending.stderr
    );
    assert!(
        ending
            .stderr
            .starts_with("\u{2715} thing rows show takes no --all\n")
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
    let (ending, _) = ran(&help, "show 3 --wyh because");
    assert!(
        ending.stderr.contains("did you mean --why?") && !ending.stderr.contains("wyh"),
        "the nearest option wasn't offered, or the one typed was said: {}",
        ending.stderr
    );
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
