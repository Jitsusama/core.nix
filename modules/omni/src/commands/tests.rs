use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;

use serde_json::Value;
use terminal_kit::{Environment, Exit, run, run_os};

use super::{Answer, answer, help_for};
use crate::testing::{core, words};

/// What the kit answers a line, never starting omni's body, given the
/// help omni gives it for that line.
fn helped(line: &str) -> terminal_kit::Ending {
    let table = core();
    run(
        &help_for(&table, &typed(line)),
        "1.0",
        &Environment::of([false; 3], &[]),
        words(line),
        |_| panic!("{line} started omni's body"),
    )
}

/// A line as the system gives omni its words.
fn typed(line: &str) -> Vec<OsString> {
    words(line).into_iter().map(OsString::from).collect()
}

/// What omni's body answers a line the kit has read, typed by a script.
fn answered(line: &str) -> Result<Answer, (Exit, String)> {
    answered_in(line, &Environment::of([false; 3], &[]))
}

/// What omni's body answers a line the kit has read, typed where
/// `environment` says.
fn answered_in(line: &str, environment: &Environment) -> Result<Answer, (Exit, String)> {
    let table = core();
    let help = help_for(&table, &typed(line));
    let mut seen = None;
    let ending = run(&help, "1.0", environment, words(line), |context| {
        seen = Some(answer(&table, &help, context)?);
        Ok(())
    });
    seen.ok_or((ending.exit, ending.stderr))
}

#[test]
fn every_action_answers_help_under_its_path_saying_what_it_runs() {
    let table = core();
    for part in &table.parts {
        for noun in &part.nouns {
            let path = if noun.name == part.name {
                part.name.clone()
            } else {
                format!("{} {}", part.name, noun.name)
            };
            for action in &noun.actions {
                let line = format!("{path} {} --help --format json", action.name);
                let ending = helped(&line);
                let json: Value = serde_json::from_str(&ending.stdout)
                    .unwrap_or_else(|error| panic!("{line} answered no JSON: {error}"));
                assert_eq!(
                    json["name"],
                    format!("omni {path} {}", action.name),
                    "{line}"
                );
                let says = format!("runs {}", action.runs.join(" "));
                assert!(
                    json["examples"]
                        .as_array()
                        .is_some_and(|examples| examples.iter().any(|e| e["words"] == says)),
                    "{line} doesn't say it {says}: {json}"
                );
            }
        }
    }
}

#[test]
fn omnis_help_lists_every_noun_with_the_actions_it_takes() {
    let ending = helped("--help --format json");
    let json: Value = serde_json::from_str(&ending.stdout).expect("omni's help as JSON");
    let listed = json["commands"].as_array().expect("omni's commands");
    for part in &core().parts {
        assert_eq!(
            listed
                .iter()
                .filter(|entry| entry["name"] == part.name.as_str())
                .count(),
            1,
            "omni's help lists the part {} once: {json}",
            part.name
        );
        for noun in &part.nouns {
            let entry = listed
                .iter()
                .find(|entry| entry["name"] == noun.name.as_str())
                .unwrap_or_else(|| panic!("omni's help lists no {}: {json}", noun.name));
            let words = entry["words"].as_str().unwrap_or_default();
            let takes: Vec<&str> = match &noun.whole {
                Some(whole) => vec![whole[0].as_str()],
                None => noun
                    .actions
                    .iter()
                    .map(|action| action.name.as_str())
                    .collect(),
            };
            for word in takes {
                assert!(
                    words.split([',', ' ']).any(|said| said == word),
                    "{} is listed without {word}: {words:?}",
                    noun.name
                );
            }
        }
    }
}

#[test]
fn every_help_of_omnis_says_the_code_it_passes_on_once() {
    // A noun with actions runs nothing of its own, so its help passes no
    // code on; each that becomes a command says that command's once. Codes
    // are in help's record, not its text, so the record is what's read.
    for (line, passed) in [
        ("--help", 1),
        ("cell --help", 0),
        ("cell list --help", 1),
        ("eero --help", 1),
    ] {
        let ending = helped(&format!("{line} --json"));
        assert_eq!(
            ending.stdout.matches("own code").count(),
            passed,
            "{line} says the code it passes on {passed} times: {}",
            ending.stdout
        );
    }
}

#[test]
fn a_word_that_isnt_one_of_a_nouns_actions_is_refused_with_the_nearest() {
    let ending = helped("cell lst");
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stderr);
    assert!(
        ending.stderr.contains("list"),
        "no nearest action: {}",
        ending.stderr
    );
}

#[test]
fn a_word_cut_short_at_a_terminal_runs_what_the_whole_word_runs() {
    // The kit spells a cut whole, so the line reaches omni's body naming
    // an action resolve.rs would have sent on had it been typed whole.
    // Without the plan made again there, the body had no route for it.
    let terminal = Environment::of([true, false, false], &[]);
    for (line, runs) in [
        ("cell lis", "mycelium cells"),
        ("so ma li", "mycelium machines"),
        ("solum machine li --all", "mycelium machines --all"),
        ("cell lis --json", "mycelium cells --format json"),
        ("cell lis -- --help", "mycelium cells --help"),
    ] {
        assert_eq!(
            answered_in(line, &terminal),
            Ok(Answer::Run(words(runs))),
            "{line}"
        );
    }
    let (exit, said) = answered_in("-n cell lis", &terminal).expect_err("-n is refused");
    assert_eq!(exit, Exit::Usage);
    assert!(
        said.contains("omni won't take -n before the action"),
        "a flag omni won't pass on reached the command after a cut: {said}"
    );
    let (exit, said) = answered("cell lis").expect_err("a cut typed by a script");
    assert_eq!(exit, Exit::Usage);
    assert!(said.contains("lis is short for list"), "{said}");
    assert!(said.contains("try  omni cell list"), "{said}");
}

#[test]
fn bare_omni_says_its_help_listing_status_first() {
    let Ok(Answer::Say(said)) = answered("") else {
        panic!("bare omni said no help");
    };
    // The commands follow their label, ahead of the examples, which name
    // status too.
    let (_, commands) = said
        .split_once("\nCommands:\n")
        .unwrap_or_else(|| panic!("bare omni lists no commands: {said}"));
    assert!(
        commands.trim_start().starts_with("status "),
        "status isn't the first command: {said}"
    );
}

#[test]
fn bare_omni_asked_for_json_points_at_status() {
    let refused = answered("--json");
    assert!(
        matches!(
            &refused,
            Err((Exit::Usage, said)) if said.contains("omni status --json")
        ),
        "bare omni --json wasn't pointed at status: {refused:?}"
    );
}

#[test]
fn a_part_or_noun_alone_asked_for_json_points_at_what_answers_it() {
    for (line, hint) in [
        ("disk --json", "omni disk show --json"),
        ("cells --json", "omni cell list --json"),
        ("radix --json", "omni radix --help"),
    ] {
        let refused = answered(line);
        assert!(
            matches!(&refused, Err((Exit::Usage, said)) if said.contains(hint)),
            "{line} wasn't pointed at {hint}: {refused:?}"
        );
    }
}

#[test]
fn omni_status_runs_system_status_and_passes_on_the_answers_form() {
    assert_eq!(answered("status"), Ok(Answer::Run(words("system status"))));
    assert_eq!(
        answered("status --json"),
        Ok(Answer::Run(words("system status --format json")))
    );
}

#[test]
fn a_noun_alone_says_its_actions_unless_it_runs_whole() {
    // Each says the noun's own help, opening with its path, never omni's.
    for (line, title) in [
        ("cells", "Usage:  omni cell "),
        ("mycelium cell", "Usage:  omni mycelium cell "),
        ("disk", "Usage:  omni disk "),
        ("vita", "Usage:  omni vita "),
    ] {
        let said = answered(line);
        assert!(
            matches!(&said, Ok(Answer::Say(help)) if help.starts_with(title)),
            "{line} alone didn't say its own help: {said:?}"
        );
    }
    assert_eq!(answered("eero"), Ok(Answer::Run(words("eero"))));
}

#[test]
fn a_part_alone_says_its_nouns() {
    let Ok(Answer::Say(said)) = answered("radix") else {
        panic!("radix alone said nothing");
    };
    assert!(
        said.contains("eero") && said.contains("onepassword"),
        "radix didn't list its nouns: {said}"
    );
}

#[test]
fn a_noun_with_no_list_or_show_says_its_actions() {
    let Ok(Answer::Say(said)) = answered("flumen") else {
        panic!("flumen alone said nothing");
    };
    assert!(
        said.contains("span"),
        "flumen didn't list its actions: {said}"
    );
}

#[test]
fn a_flag_that_would_seem_to_hold_before_a_bare_noun_is_refused() {
    let refused = answered("-n disk");
    assert!(
        matches!(
            &refused,
            Err((Exit::Usage, said)) if said.contains("omni won't take -n before the action")
        ),
        "-n disk wasn't refused by omni: {refused:?}"
    );
}

#[test]
fn a_refused_flag_before_a_bare_noun_is_said_back_without_its_value() {
    for line in ["-wREASON disk", "--why=REASON disk"] {
        let refused = answered(line);
        let by_name = |said: &str| said.contains("doesn't take -") && !said.contains("REASON");
        assert!(
            matches!(&refused, Err((Exit::Usage, said)) if by_name(said)),
            "{line} wasn't refused by name alone: {refused:?}"
        );
    }
}

#[test]
fn a_refused_flag_before_a_word_no_route_answers_goes_unsaid() {
    for line in ["secret -wREASON akk", "cell -wREASON lst", "-wREASON cll"] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && ending.stderr.contains("not said here"),
            "{line} said its value back: {}",
            ending.stderr
        );
    }
}

#[test]
fn words_past_two_dashes_after_a_mistyped_word_go_unsaid() {
    // They're for the command omni would have run, a reason among them,
    // so the line put right is the help of what was meant, never them.
    for line in [
        "secret akk -- --item REF --why REASON",
        "cll -- --why REASON",
    ] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && !ending.stderr.contains("REF"),
            "{line} said back what followed --: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_line_holding_a_word_that_isnt_text_says_none_back() {
    // No flag here is refused, so only the word that isn't text keeps the
    // line unsaid.
    let table = core();
    let line = vec![
        OsString::from("cell"),
        OsString::from("end"),
        OsString::from_vec(b"--why=caf\xe9".to_vec()),
    ];
    let ending = run_os(
        &help_for(&table, &line),
        "1.0",
        &Environment::of([false; 3], &[]),
        line.clone(),
        |_| panic!("a word that isn't text started omni's body"),
    );
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stderr);
    assert!(
        !ending.stderr.contains("caf") && !ending.stderr.contains("why="),
        "a line with a word that isn't text said its words: {}",
        ending.stderr
    );
}

#[test]
fn a_line_with_only_flags_omni_takes_still_says_the_word_it_refuses() {
    let ending = helped("--json cell lst");
    assert!(
        ending.stderr.contains("lst"),
        "the mistyped word went unsaid: {}",
        ending.stderr
    );
}
