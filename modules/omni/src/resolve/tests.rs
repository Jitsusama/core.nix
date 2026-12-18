use std::ffi::OsString;

use terminal_kit::{Environment, Exit, Failure, run};

use super::{Plan, help_asked_of, plan, plan_typed, tab_handed_on};
use crate::commands::help_for;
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
fn a_word_cut_short_at_a_terminal_runs_what_the_whole_word_runs() {
    // Each pair is planned as main plans it, so the words after a cut
    // action reach its command as they would after the whole word, and
    // omni's help, version and refusals answer it just the same.
    let table = core();
    let terminal = Environment::of([true, false, false], &[]);
    for (cut, whole) in [
        ("cell lis", "cell list"),
        ("so ma li", "solum machine list"),
        ("solum machine li --all", "solum machine list --all"),
        ("cell lis --json", "cell list --json"),
        ("cell lis --format markdown", "cell list --format markdown"),
        ("cell lis --version", "cell list --version"),
        ("cell lis --help", "cell list --help"),
        ("cell lis -- --help", "cell list -- --help"),
        ("-v cell lis", "-v cell list"),
        ("-v so ma li", "-v solum machine list"),
        ("-n cell lis", "-n cell list"),
        // A cut straight after a flag omni holds back is still a cut,
        // so the line reaches omni's own refusal of the flag.
        ("-n so ma li", "-n solum machine list"),
        ("cell -n lis", "cell -n list"),
        (
            "--dry-run so -y ma --no-input li",
            "--dry-run solum -y machine --no-input list",
        ),
        ("-n ra ee", "-n radix eero"),
        // One run together with the -v omni reads is held back as well.
        ("-vn so ma li", "-vn solum machine list"),
        ("cell -vvy lis", "cell -vvy list"),
        // So is one given a value, which omni refuses by its name.
        ("--yes=x so ma li", "--yes=x solum machine list"),
        // After the action a held flag is the command's, as typed.
        ("cell lis -n", "cell list -n"),
        // Past `--` nothing is omni's to set aside.
        ("so ma li -- -n", "solum machine list -- -n"),
    ] {
        let typed: Vec<OsString> = words(cut).into_iter().map(OsString::from).collect();
        let help = help_for(&table, &typed);
        assert_eq!(
            plan_typed(&table, &help, &words(cut), &terminal),
            (planned(whole), words(whole)),
            "{cut}: not planned, or not spelt, as the whole line"
        );
    }
    let script = Environment::of([false; 3], &[]);
    let help = help_for(&table, &[]);
    assert_eq!(
        plan_typed(&table, &help, &words("cell lis"), &script),
        (Plan::Kit, words("cell lis")),
        "a script's cut went past the kit, which refuses it"
    );
}

#[test]
fn a_cut_after_a_flag_omni_holds_back_is_refused_in_omnis_words() {
    // The kit's own refusal there would say omni takes no -n at all,
    // and point at omni's help, away from the line that works.
    let table = core();
    let terminal = Environment::of([true, false, false], &[]);
    for (line, flag) in [
        ("-n so ma li", "-n"),
        ("cell --yes lis", "--yes"),
        ("--no-input ra ee", "--no-input"),
        ("-vn so ma li", "-n"),
        ("cell -hvy lis", "-y"),
        ("--yes=x so ma li", "--yes"),
    ] {
        let typed: Vec<OsString> = words(line).into_iter().map(OsString::from).collect();
        let help = help_for(&table, &typed);
        let (Plan::Refuse { flag: refused, end }, spelt) =
            plan_typed(&table, &help, &words(line), &terminal)
        else {
            panic!("{line} wasn't planned as omni's refusal");
        };
        assert_eq!(refused, flag, "{line}");
        let ending = run(
            &crate::handing(&[end.as_str()]),
            "1.0",
            &terminal,
            spelt,
            |_| Err(super::refusal(&refused)),
        );
        assert_eq!(ending.exit, Exit::Usage, "{line}");
        assert_eq!(
            ending.stderr,
            format!(
                "\u{2715} omni won't take {flag} before the action\n  \
                 there it would seem to hold for the command, which would never hear it, so \
                 nothing ran\n  \
                 try  put {flag} after the action, where it's the command's\n"
            ),
            "{line}"
        );
    }
    // A flag the kit doesn't know and omni doesn't hold back by name may
    // take the next word as its value, so that word is still no cut.
    let help = help_for(&table, &[]);
    assert_eq!(
        plan_typed(&table, &help, &words("--why so ma li"), &terminal),
        (Plan::Kit, words("--why so ma li")),
    );
    // Nor is one after a run of letters whose first past -v and -h omni
    // doesn't hold back: the line is the kit's, as typed.
    assert_eq!(
        plan_typed(&table, &help, &words("-vw so ma li"), &terminal),
        (Plan::Kit, words("-vw so ma li")),
    );
}

#[test]
fn a_cut_actions_own_help_flag_reaches_its_command() {
    // main hands the kit the words spelt, so the kit meets the action's
    // whole word, past which a -h among the command's words is its own.
    let table = core();
    let terminal = Environment::of([true, false, false], &[]);
    for line in [
        "cell lis ABC -h",
        "cell lis --all -h",
        "so ma li ABC --help",
    ] {
        let typed: Vec<OsString> = words(line).into_iter().map(OsString::from).collect();
        let help = help_for(&table, &typed);
        let (Plan::Run { end, .. }, spelt) = plan_typed(&table, &help, &words(line), &terminal)
        else {
            panic!("{line} wasn't planned as a run");
        };
        let ending = run(
            &crate::handing(&[end.as_str()]),
            "1.0",
            &terminal,
            spelt,
            |_| Err(Failure::new(Exit::Failed, "ran")),
        );
        assert!(
            ending.stderr.contains("ran"),
            "{line}: the kit answered rather than running the command: {}{}",
            ending.stdout,
            ending.stderr
        );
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
fn a_renamed_noun_or_action_runs_the_same_by_its_old_word() {
    for line in [
        "session list",
        "sessions list",
        "mycelium session list",
        "cell list",
        "cells list",
        "mycelium cell list",
    ] {
        assert_eq!(planned(line), runs("mycelium cells", "list"), "{line}");
    }
    assert_eq!(
        planned("vita call-load"),
        runs("call-under-load", "call-load")
    );
    assert_eq!(planned("vita call"), runs("call-under-load", "call"));
}

#[test]
fn the_networks_and_keys_are_radixs() {
    // The leaf, since net typed bare is to answer its help one day
    // (docs/commands.md, Only a Leaf Acts), and each reader moves first.
    assert_eq!(planned("radix lan show"), runs("net status", "show"));
    assert_eq!(
        planned("radix wifi sign-in"),
        runs("wifid-sign-in", "sign-in")
    );
    assert_eq!(planned("radix key list"), runs("passwords keys", "list"));
}

#[test]
fn a_noun_a_part_held_before_still_runs_through_it() {
    // lan, wifi and key were solum's until 2 December 2026, so a line
    // typed through solum then still runs.
    assert_eq!(planned("solum lan show"), runs("net status", "show"));
    assert_eq!(
        planned("solum wifi sign-in"),
        runs("wifid-sign-in", "sign-in")
    );
    for line in ["solum key list", "solum keys list"] {
        assert_eq!(planned(line), runs("passwords keys", "list"), "{line}");
    }
    assert_eq!(
        planned("arboretum lan show"),
        Plan::Kit,
        "held only by solum"
    );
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
fn an_answer_to_an_ask_runs_send_as_a_proposal_before_any_word_typed() {
    // Joel's Return in the launcher is what answers; this action offers
    // him the answer. The route's words come first, so a word typed
    // after them can't stand in for them: mycelium refuses a second
    // --intent, and a mycelium command older than --proposes refuses
    // the flag. A newer command whose node is still older sends it
    // plain and then reports the send failed, which mycelium owns.
    assert_eq!(
        planned("ask answer --from peer.f0bko3 --re 2b8589e1 --text - peer.wcjqsg"),
        runs(
            "mycelium send --intent fyi --proposes --from peer.f0bko3 --re 2b8589e1 \
             --text - peer.wcjqsg",
            "answer"
        ),
        "an answer to an ask went out as more than a proposal"
    );
}

#[test]
fn a_hypha_is_listed_shown_and_started_by_myceliums_own_words() {
    // The help test reads the table back, so only this pins the words
    // each action runs, and that quest still answers. That mycelium
    // takes them is the check omni-runs-only-what-mycelium-takes's to
    // say, of the locked program. A node started before it answered
    // these refuses in mycelium's words, which say to restart it.
    for noun in ["hypha", "hyphae", "mycelium hypha", "quest", "quests"] {
        assert_eq!(
            planned(&format!("{noun} list --json")),
            runs("mycelium hyphae list --json", "list"),
            "{noun} list"
        );
    }
    assert_eq!(
        planned("hypha show F0BKO3 README --json"),
        runs("mycelium hyphae show F0BKO3 README --json", "show"),
        "showing a hypha ran something other than mycelium's hyphae show"
    );
    assert_eq!(
        planned("hypha new https://example.com/pull/1"),
        runs("mycelium sprout https://example.com/pull/1", "new"),
        "starting a hypha ran something other than mycelium's sprout"
    );
}

#[test]
fn watching_the_flumen_runs_myceliums_watch() {
    // The help test reads the table back, so only this pins the command
    // itself: a misspelt word in the route would fail here.
    assert_eq!(
        planned("flumen watch"),
        runs("mycelium watch", "watch"),
        "watching the flumen ran something other than mycelium's watch"
    );
}

#[test]
fn holding_a_machines_link_off_runs_myceliums_hold_off() {
    // The help test reads the table back, so only this pins the command
    // itself, under the machine noun and through its part. What
    // mycelium takes after it is mycelium's to say, and that it takes
    // the command the check omni-runs-only-what-mycelium-takes's, of
    // the locked program. The hold is a file a node's links read: a
    // node started before it read one refuses no link, and the hold
    // lapses at its time unread.
    for line in [
        "machine hold-off osprey --minutes 10",
        "solum machines hold-off osprey --minutes 10",
    ] {
        assert_eq!(
            planned(line),
            runs("mycelium hold-off osprey --minutes 10", "hold-off"),
            "{line}"
        );
    }
}

#[test]
fn going_to_a_session_runs_the_portal_with_no_word_of_omnis_own() {
    // The portal is the one window into a session, and nothing omni
    // routed reached it. The help test reads the table back, so only
    // this pins the command itself, and that the route adds no word to
    // it: no session named leaves the choice to the portal, which goes
    // to the first that needs Joel or opens its finder. What the portal
    // makes of the words after it is the portal's to say.
    for (line, command) in [
        ("session go", "portal"),
        ("mycelium sessions go ABC", "portal ABC"),
        ("cell go gate room", "portal gate room"),
    ] {
        assert_eq!(planned(line), runs(command, "go"), "{line}");
    }
}

#[test]
fn open_work_is_shown_and_listed_by_open_works_own_words() {
    // The help test reads the table back, so only this pins the program
    // and the word each action runs: a misspelt one, or the two swapped,
    // would fail here. That open-work takes them is the check
    // omni-runs-only-what-open-work-takes's to say, of the one built
    // here. The noun is the glossary's word for the record, the
    // program's own name, so no other word is learnt for it.
    for (line, command, action) in [
        ("open-work show", "open-work show", "show"),
        (
            "mycelium open-work show --json",
            "open-work show --json",
            "show",
        ),
        ("open-work list", "open-work list", "list"),
        (
            "mycelium open-work list --json",
            "open-work list --json",
            "list",
        ),
    ] {
        assert_eq!(planned(line), runs(command, action), "{line}");
    }
    // The route's first word, which no machine came to carry, is no old
    // word of it: whatever is next named so, it never runs open-work.
    for line in ["work show", "mycelium work list"] {
        let plan = planned(line);
        let runs_it = matches!(
            &plan,
            Plan::Run { words, .. } if words.first().is_some_and(|word| word == "open-work")
        );
        assert!(!runs_it, "{line} runs open-work: {plan:?}");
    }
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
    // Help and version are omni's own, so they hold nothing private.
    for (line, says) in [
        ("--json -v cell lst --format json", true),
        ("cell lst -- -wREASON", true),
        ("-h cell lst", true),
        ("--help cell lst", true),
        ("--version", true),
        ("secret -wREASON akk", false),
        ("cell --why=REASON lst", false),
    ] {
        assert_eq!(super::says_words(&words(line)), says, "{line}");
    }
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

/// What omni becomes on Tab after `typed`, the line's words with the
/// one being typed last, which a space at the end leaves empty.
fn handed(typed: &str) -> Option<String> {
    let table = core();
    let mut line = words(&format!("__complete -- {typed}"));
    if typed.is_empty() || typed.ends_with(' ') {
        line.push(String::new());
    }
    let asked: Vec<OsString> = line.iter().map(OsString::from).collect();
    tab_handed_on(&table, &help_for(&table, &asked), &line).map(|words| words.join(" "))
}

#[test]
fn tab_past_going_to_a_session_is_asked_of_the_portal() {
    // The portal knows the sessions, so it is asked about the words a
    // run would give it, the one being typed last: none of omni's own.
    for (typed, asked) in [
        ("mycelium session go ", "portal __complete -- "),
        ("sessions go MIR", "portal __complete -- MIR"),
        (
            "cell go --socket /run/node.sock ",
            "portal __complete -- --socket /run/node.sock ",
        ),
        // A word cut short goes where it would once the line is entered.
        ("session g ", "portal __complete -- "),
        // A shared flag before the action reaches the portal as a run
        // hands it on.
        (
            "--color never session go ",
            "portal __complete -- --color never ",
        ),
    ] {
        assert_eq!(handed(typed).as_deref(), Some(asked), "{typed}");
    }
}

#[test]
fn tab_anywhere_but_past_a_command_that_completes_is_omni_s_to_answer() {
    for typed in [
        "",
        "mycelium session ",
        // The action is still being typed, and its words are omni's.
        "session g",
        // mycelium's cells answers no asking of the kit's script.
        "session list ",
        // Help after an action alone is omni's.
        "session go --help ",
        // A flag omni won't pass on is refused once the line is entered.
        "-n session go ",
        // Past the dashes the portal offers nothing, and the help a
        // line ended there asks for is no word of a line going on.
        "session go -- ",
        "session go -- --help ",
    ] {
        assert_eq!(handed(typed), None, "{typed}");
    }
    // A line entered is no asking, though the words after its first
    // route to the portal as an asking's do.
    let table = core();
    let line = words("mycelium session go MIRROR");
    let asked: Vec<OsString> = line.iter().map(OsString::from).collect();
    assert_eq!(
        tab_handed_on(&table, &help_for(&table, &asked), &line),
        None
    );
}

/// The command whose own help a line's help would draw, as its words.
fn asked_of(line: &str) -> Option<String> {
    help_asked_of(&core(), &words(line)).map(|runs| runs.join(" "))
}

#[test]
fn help_at_a_leaf_as_text_names_the_command_to_ask() {
    for (line, runs) in [
        ("mycelium session list --help", "mycelium cells"),
        ("mycelium session list -h", "mycelium cells"),
        ("--help mycelium session list", "mycelium cells"),
        ("mycelium -h session list", "mycelium cells"),
        ("help mycelium session list", "mycelium cells"),
        // A word it went by before, and a noun typed without its part.
        ("cell list --help", "mycelium cells"),
        ("mycelium hypha list --help", "mycelium hyphae list"),
        // Colour and -v change how the help is drawn, not what it is.
        (
            "-v mycelium session list --help --color never",
            "mycelium cells",
        ),
        // A noun that is a command whole, and a part's own action.
        ("radix eero --help", "eero"),
        ("help radix eero", "eero"),
        ("vita memory -h", "health memory"),
        // A route with words of its own is asked with them.
        ("mycelium ask list --help", "launcher show now for-you"),
    ] {
        assert_eq!(asked_of(line).as_deref(), Some(runs), "omni {line}");
    }
}

#[test]
fn no_command_is_asked_where_help_isnt_a_leafs_or_isnt_text() {
    for line in [
        // A group's help lists the table's words, and status is omni's.
        "",
        "--help",
        "help",
        "mycelium --help",
        "mycelium session --help",
        "help mycelium session",
        "status --help",
        // A line that runs asks nothing of its command first.
        "mycelium session list",
        "mycelium session list --all",
        // Help among the command's own words is the command's to answer.
        "mycelium session list --all --help",
        "mycelium session list -- --help",
        "help mycelium session list --all",
        // A record is the table's alone, so a script reads one answer
        // on every machine, whatever commands it holds.
        "mycelium session list --help --json",
        "mycelium session list --help --format json",
        "mycelium session list --help --format=jsonl",
        "--json mycelium session list --help",
        "--format json help mycelium session list",
        // The version and a mistyped word are the kit's.
        "--version mycelium session list",
        "mycelium session lst --help",
    ] {
        assert_eq!(asked_of(line), None, "omni {line}");
    }
}
