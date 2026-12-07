//! What the script makes of what mycelium says there: on its error
//! output beside its answer, and of an answer it can't read.

use std::fs;

use pineapple::pause;

use super::super::scratch;
use super::super::shell::{script_bare, script_bare_with};

#[test]
fn what_mycelium_says_beside_its_answer_is_told_only_where_it_ends_badly() {
    let said = pause::record("stop-all-1", "here", 1);
    let fake = |ends: u8| {
        format!(
            "#!/bin/sh\ncase \"$2\" in\n\
             list) echo '{{\"Ok\":{{\"Starts\":{{\"stopped\":false}}}}}}';;\n\
             *) for f in \"$HOME\"/.local/state/pineapple/stops/*; do\n\
             echo \"${{f##*/}}\" >>\"$HOME/there\"\ndone\n\
             echo 'mycelium: its node answered late' >&2\n\
             printf 'and was asked again' >&2\n\
             echo '{{\"Err\":\"read-only\"}}'\nexit {ends};;\nesac\n"
        )
    };
    let well = scratch("script-complaint-well");
    let stop = script_bare(&well, &said, "stop", Some(&fake(0)));
    assert_eq!(
        (stop.ended, stop.told()),
        (
            Some(70),
            Some(r#"agents' starts weren't refused: mycelium answered {"Err":"read-only"}"#)
        ),
        "where mycelium ends well Joel is told what became of its answer, not what it \
         said beside it: {:?}",
        stop.said
    );
    let badly = scratch("script-complaint-badly");
    let stop = script_bare(&badly, &said, "stop", Some(&fake(3)));
    assert_eq!(
        (stop.ended, stop.said.as_str()),
        (
            Some(70),
            "pineapple: begun there\nmycelium: its node answered late\nand was asked again\n"
        ),
        "where it ends badly what it said is the cause, told whole and in its order with \
         only what sh itself does"
    );
    for home in [&well, &badly] {
        assert_eq!(
            fs::read_to_string(home.join("there")).ok().as_deref(),
            Some("stop-all-1.json\nstop-all-1.realms-noted\nstop-all-1.stopped\n"),
            "and what it says is kept in no file while it is asked, so a run killed as \
             it asks leaves none behind and no two runs share one"
        );
        let _ = fs::remove_dir_all(home);
    }
}

#[test]
fn nothing_mycelium_says_on_its_error_output_is_read_as_its_answer() {
    const TOOK: &str = r#"{"Ok":{"Starts":{"stopped":true}}}"#;
    let said = pause::record("stop-all-1", "here", 1);
    // What it says there, what it answers and how it ends, with no quote
    // of sh's own in either.
    let fake = |says: &str, answers: &str, ends: u8| {
        format!(
            "#!/bin/sh\ncase \"$2\" in\n\
             list) echo '{{\"Ok\":{{\"Starts\":{{\"stopped\":false}}}}}}';;\n\
             *) printf %s '{says}' >&2\nprintf %s '{answers}'\nexit {ends};;\nesac\n"
        )
    };
    let stop = |name: &str, mycelium: &str| {
        let home = scratch(name);
        let stop = script_bare(&home, &said, "stop", Some(mycelium));
        let _ = fs::remove_dir_all(&home);
        (stop.ended, stop.said)
    };
    // As the script's own line between the two reads, should mycelium
    // ever say it.
    let parted = format!("mycelium: its node is gone\npineapple: mycelium ended 0\n{TOOK}\n");
    assert_eq!(
        stop("script-parted-badly", &fake(&parted, "", 3)),
        (Some(70), format!("pineapple: begun there\n{parted}")),
        "a mycelium that ends badly failed, whatever it said of an end or an answer on \
         its error output, and what it said is told whole"
    );
    assert_eq!(
        stop(
            "script-parted-well",
            &fake(&parted, "{\"Err\":\"read-only\"}\n", 0)
        ),
        (
            Some(70),
            "pineapple: begun there\nagents' starts weren't refused: mycelium answered \
             {\"Err\":\"read-only\"}\n"
                .to_owned()
        ),
        "and one that ends well is read by its answer alone"
    );
    assert_eq!(
        stop("script-answered-badly", &fake("", &parted, 3)),
        (
            Some(70),
            "pineapple: begun there\nmycelium ended 3 having said nothing\n".to_owned()
        ),
        "nor does it take where it says so in its answer: the answer of one that ends \
         badly goes unheard, and how it ended is said for one that said nothing"
    );
    assert_eq!(
        stop("script-silent-well", &fake("", "", 0)),
        (
            Some(70),
            "pineapple: begun there\nagents' starts weren't refused: mycelium answered \
             nothing\n"
                .to_owned()
        ),
        "and one that ends well having answered nothing is told so, its end not read as \
         its answer"
    );
    assert_eq!(
        stop(
            "script-took",
            &fake("mycelium: slow\n", &TOOK.replacen(':', ":\n", 1), 0)
        ),
        (Some(0), "pineapple: begun there\n".to_owned()),
        "while an answer that says the starts are refused, on however many lines, is a \
         stop that took"
    );
}

#[test]
fn a_stop_that_can_read_no_answer_there_still_asks_its_hold() {
    let home = scratch("script-unread");
    let said = pause::record("stop-all-1", "here", 1);
    let fake = "#!/bin/sh\necho \"$@\" >>\"$HOME/asked\"\n\
                echo '{\"Ok\":{\"Starts\":{\"stopped\":true}}}'\n";
    let made = [("mycelium", fake), ("tr", "#!/bin/sh\nexit 3\n")];
    let stop = script_bare_with(&home, &said, "stop", None, &made);
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told()),
        (
            "starts list\nstarts stop\n",
            Some(70),
            Some(
                "agents' starts weren't refused: mycelium answered \
                 {\"Ok\":{\"Starts\":{\"stopped\":true}}}"
            )
        ),
        "a list that can't be read where tr fails is one that doesn't say, so the hold is \
         asked before the stop fails on the answer it can't read either, saying it as it \
         came and ending with the script's own code, not tr's: {:?}",
        stop.said
    );
    assert!(
        home.join(".local/state/pineapple/stops/stop-all-1.stopped")
            .exists(),
        "and its mark stays for a resume to let go"
    );
    let _ = fs::remove_dir_all(&home);
}
