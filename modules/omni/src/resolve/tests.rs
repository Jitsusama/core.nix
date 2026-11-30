use super::{Plan, plan};
use crate::testing::{core, words};

fn planned(line: &str) -> Plan {
    plan(&core(), &words(line))
}

fn runs(command: &str, end: &str) -> Plan {
    Plan::Run {
        words: words(command),
        end: end.to_owned(),
    }
}

#[test]
fn an_action_runs_its_command_with_every_word_after_it() {
    assert_eq!(
        planned("cell list ABC --json -n"),
        runs("mycelium cells ABC --json -n", "list")
    );
}

#[test]
fn a_noun_runs_the_same_by_its_plural_or_through_its_part() {
    for line in [
        "disk show",
        "disks show",
        "solum disk show",
        "solum disks show",
    ] {
        assert_eq!(planned(line), runs("disk-guard status", "show"), "{line}");
    }
}

#[test]
fn a_noun_sharing_its_parts_name_takes_its_action_either_way() {
    assert_eq!(planned("vita memory"), runs("health memory", "memory"));
    assert_eq!(planned("vita vita memory"), runs("health memory", "memory"));
}

#[test]
fn a_noun_run_whole_hands_on_every_word_after_it() {
    assert_eq!(
        planned("eero devices --json"),
        runs("eero devices --json", "eero")
    );
    assert_eq!(
        planned("radix onepassword keys"),
        runs("passwords keys", "onepassword")
    );
}

#[test]
fn help_alone_after_the_action_is_omnis_and_among_words_the_commands() {
    assert_eq!(planned("cell list --help --format json"), Plan::Kit);
    assert_eq!(planned("mycelium cell list -h"), Plan::Kit);
    assert_eq!(
        planned("cell list ABC --help"),
        runs("mycelium cells ABC --help", "list")
    );
    assert_eq!(
        planned("cell list -- --help"),
        runs("mycelium cells --help", "list")
    );
}

#[test]
fn any_other_dashes_after_the_action_are_the_commands_own() {
    assert_eq!(
        planned("secret ask --item REF -- run --why --help"),
        runs("secret-asks ask --item REF -- run --why --help", "ask")
    );
    assert_eq!(
        planned("secret ask -- run --help"),
        runs("secret-asks ask -- run --help", "ask")
    );
}

#[test]
fn the_shared_flags_before_the_action_are_passed_on() {
    assert_eq!(
        planned("--json cell --color never list ABC"),
        runs("mycelium cells --json --color never ABC", "list")
    );
}

#[test]
fn a_flag_before_the_action_that_would_seem_to_hold_is_refused() {
    for flag in ["-n", "--dry-run", "-y", "--yes", "--no-input", "--force"] {
        assert_eq!(
            planned(&format!("{flag} disk clear")),
            Plan::Refuse {
                flag: flag.to_owned(),
                end: "clear".to_owned()
            },
            "{flag} before disk clear wasn't refused"
        );
    }
}

#[test]
fn a_refused_flag_is_said_back_without_its_value() {
    assert_eq!(
        planned("secret --why=REASON ask"),
        Plan::Refuse {
            flag: "--why".to_owned(),
            end: "ask".to_owned()
        },
        "a refused flag's value was said back"
    );
    assert_eq!(
        planned("secret -wREASON ask"),
        Plan::Refuse {
            flag: "-w".to_owned(),
            end: "ask".to_owned()
        },
        "a short refused flag's joined value was said back"
    );
}

#[test]
fn short_flags_run_together_are_refused_by_the_one_omni_wont_take() {
    for (flag, refused) in [
        ("-vn", "-n"),
        ("-vvy", "-y"),
        ("-vv", "-vv"),
        ("-vh", "-vh"),
        ("-hvn", "-n"),
        ("-json", "-j"),
        ("-\u{e9}REASON", "-\u{e9}"),
    ] {
        assert_eq!(
            planned(&format!("{flag} disk clear")),
            Plan::Refuse {
                flag: refused.to_owned(),
                end: "clear".to_owned()
            },
            "{flag} before disk clear"
        );
    }
}

#[test]
fn the_kit_says_words_back_only_where_no_flag_is_refused() {
    assert!(super::says_words(&words(
        "--json -v cell lst --format json"
    )));
    assert!(super::says_words(&words("cell lst -- -wREASON")));
    // Help and version are omni's own, so they hold nothing private.
    for line in ["-h cell lst", "--help cell lst", "--version"] {
        assert!(super::says_words(&words(line)), "{line}");
    }
    assert!(!super::says_words(&words("secret -wREASON akk")));
    assert!(!super::says_words(&words("cell --why=REASON lst")));
}

#[test]
fn a_line_with_no_whole_route_is_the_kits() {
    for line in [
        "",
        "mycelium",
        "cell",
        "cell lst",
        "solum cell list",
        "launch",
        "help cell list",
    ] {
        assert_eq!(planned(line), Plan::Kit, "{line}");
    }
}

#[test]
fn a_refusal_says_where_the_flag_goes() {
    let refused = super::refusal("-n");
    assert_eq!(refused.code(), 64);
    assert_eq!(
        refused.then.as_deref(),
        Some("put -n after the action, where it's the command's")
    );
}
