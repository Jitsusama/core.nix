//! What changed-checks and keep-main say they are, take and end with, as
//! `--help` shows it (docs/commands.md), and the option names a mistyped
//! one is matched against.

use terminal_kit::{Exit, Help};

/// The options a run that compares takes, each with its value, and what
/// it does.
const OPTIONS: [(&str, &str); 8] = [
    (
        "--base REF",
        "compares with REF's merge base; origin's main unless named",
    ),
    (
        "--system SYSTEM",
        "compares that system's checks; the one with the most unless named",
    ),
    ("--build", "builds the VM tests that moved too"),
    ("--no-vm", "with --build, still leaves the VM tests out"),
    ("--name-only", "names what moved and builds nothing"),
    (
        "--keep-base",
        "only keeps the base's derivations, on a builder that stands",
    ),
    (
        "--here",
        "runs on this machine, rather than sending the run elsewhere",
    ),
    (
        "--first",
        "goes ahead of runs waiting for a builder; the net's alone",
    ),
];

/// What a run that builds, VM tests aside, says as it starts. Until 11
/// December a writer asked `merge-net needs` only once this run was
/// green, and started the VM tests it named then, so a landing waited
/// on tests it could have run while the gate went. The ask it names
/// evaluates nothing, so it takes no turn from this run or another's.
/// It never says `beside`, the word a run keeps for a base evaluated
/// with its tree. A machine's own merge-net may be older than the
/// tree's and refuse the option, as a worker room's did on 11
/// December, the day one change waited 40 minutes after its gate on a
/// test the ask names; so the line names the tree's own too, which
/// the flake offers. That one is no ask made at once: nix evaluates the
/// flake's one attribute and, where its store lacks the program, builds
/// merge-net and this crate first, which the line says.
const NEEDS_BESIDE: &str = "changed-checks: this run builds no VM test. Asked now in this \
     tree, `merge-net needs --touched` names at once, with no evaluation, the VM tests the \
     change may owe a pass of before it merges, so any can run while this run goes rather \
     than after it. Where this machine's merge-net is older and refuses --touched, `nix \
     run .#merge-net -- needs --touched` asks the tree's own, which nix builds first where \
     its store lacks it.";

/// Say that a comparison of `system`'s checks with the base `short`
/// begins and, of a `gate`, a run that builds with the VM tests left
/// aside, where their names are had early.
pub fn say_begun(system: &str, short: &str, gate: bool) {
    eprintln!("comparing {system}'s checks at {short} with the working tree");
    if gate {
        eprintln!("{NEEDS_BESIDE}");
    }
}

/// The options' names, as typed: each without its value.
pub fn option_names() -> Vec<&'static str> {
    OPTIONS
        .iter()
        .filter_map(|(name, _)| name.split(' ').next())
        .collect()
}

/// changed-checks' help, with keep-main's under it.
pub fn help() -> Help {
    let help = Help::new(
        "changed-checks",
        "names the checks a change touches, by their derivations, and builds those",
    )
    .example(
        "changed-checks",
        "builds what the committed change moved, VM tests aside, on a builder",
    )
    .example(
        "changed-checks --name-only",
        "names what moved, building nothing",
    )
    .example(
        "changed-checks --base origin/main --system x86_64-linux",
        "compares Linux's checks with main's",
    );
    OPTIONS
        .iter()
        .fold(help, |help, (name, words)| help.option(name, words))
        .exit(
            Exit::Failed,
            "a check it touched failed, or no longer evaluates",
        )
        .exit(Exit::Usage, "asked wrongly, or the base shares no history")
        .exit(
            Exit::Unavailable,
            "a build of it never began, so no check passed or failed; ask again later",
        )
        .exit(
            Exit::TryAgain,
            "nowhere took the run, so nothing ran; ask again later",
        )
        .passes("the far side's own code, when the run sent there fails")
        .subcommand(keep_main())
}

fn keep_main() -> Help {
    Help::new(
        "keep-main",
        "keeps each head of origin's main where runs are sent, until stopped",
    )
    .example(
        "changed-checks keep-main --follow ~/.nix-profile/bin/changed-checks",
        "ends between keeps once another build is installed there",
    )
    .example(
        "changed-checks keep-main --here",
        "keeps each head on a machine that builds for itself, for its gates",
    )
    .option(
        "--follow PATH",
        "ends between keeps once PATH is another changed-checks",
    )
    .option(
        "--here",
        "keeps each head on this machine, in its turn, where it builds for itself",
    )
    .exit(Exit::Done, "another changed-checks was installed at PATH")
}
