//! What the script makes of what mycelium says there: on its error
//! output beside its answer, and of an answer it can't read.

use std::fs;
use std::time::Duration;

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
             for fd in 3 4; do\n\
             ( : >&\"$fd\" ) 2>/dev/null && echo \"holds $fd\" >>\"$HOME/there\"\ndone\n\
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
        let there = fs::read_to_string(home.join("there")).expect("what stood there");
        let (turn, rest): (Vec<&str>, Vec<&str>) = there
            .lines()
            .partition(|name| name.starts_with("stop-all-1.asking."));
        assert_eq!(
            (turn.len(), rest),
            (
                1,
                vec![
                    "stop-all-1.json",
                    "stop-all-1.realms-noted",
                    "stop-all-1.stopped"
                ]
            ),
            "and what it says is kept in no file while it is asked, so a run killed as \
             it asks leaves behind only the mark of its turn, which keeps a resume \
             waiting no longer than a minute after its stop was said; nor is mycelium \
             left a copy of either pipe the script hears it through beyond its own \
             output and error output, which whatever it left running could keep the \
             script waiting on"
        );
        let _ = fs::remove_dir_all(home);
    }
}

/// The answer that says agents' starts are refused.
const TOOK: &str = r#"{"Ok":{"Starts":{"stopped":true}}}"#;

/// A mycelium that lists agents' starts as open, and asked to stop them
/// runs `says`, which is sh, and ends as `ends`.
fn stopping(says: &str, ends: u8) -> String {
    format!(
        "#!/bin/sh\ncase \"$2\" in\n\
         list) echo '{{\"Ok\":{{\"Starts\":{{\"stopped\":false}}}}}}';;\n\
         *) {says}\nexit {ends};;\nesac\n"
    )
}

/// How a stop ends and what it says where `mycelium` is the one found,
/// in a home of its own under `name`.
fn stop(name: &str, mycelium: &str) -> (Option<i32>, String) {
    let (ended, said, _) = timed(name, mycelium);
    (ended, said)
}

/// What an idle host allows a stop that hears much: it takes a tenth of
/// a second here. One that looked through what it heard once for each
/// byte of it took dash 57 s, and bash and busybox's sh longer.
const HEARD: Duration = Duration::from_secs(5);
const LOOKED_THROUGH: Duration = Duration::from_secs(50);

/// As [`stop`], with whether its sh ran no longer than [`HEARD`] allows
/// on this host, and how that was judged.
fn timed(name: &str, mycelium: &str) -> (Option<i32>, String, (bool, String)) {
    let home = scratch(name);
    let said = pause::record("stop-all-1", "here", 1);
    let stop = script_bare(&home, &said, "stop", Some(mycelium));
    let began = stop.began.short_of(LOOKED_THROUGH);
    let judged = (began.within(HEARD), began.said(HEARD));
    let _ = fs::remove_dir_all(&home);
    (stop.ended, stop.said, judged)
}

#[test]
fn nothing_mycelium_says_on_its_error_output_is_read_as_its_answer() {
    // What it says there, what it answers and how it ends, with no quote
    // of sh's own in either.
    let fake = |says: &str, answers: &str, ends: u8| {
        stopping(
            &format!("printf %s '{says}' >&2\nprintf %s '{answers}'"),
            ends,
        )
    };
    // As the script itself writes a good end and then an answer that
    // took, should mycelium ever say them.
    let parted = format!("0\n{TOOK}\n");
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
            "pineapple: begun there\nmycelium ended 3 having said nothing on its error \
             output\n"
                .to_owned()
        ),
        "nor does it take where it says so in its answer: the answer of one that ends \
         badly goes unheard, and how it ended is said for one that said nothing"
    );
    assert_eq!(
        stop("script-blank-badly", &fake(" \n\t\n\n", TOOK, 9)),
        (
            Some(70),
            "pineapple: begun there\nmycelium ended 9 having said nothing on its error \
             output\n"
                .to_owned()
        ),
        "so too for one that said only blanks there, which would leave Joel no line of \
         a cause at all"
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
    // What sh would read as a pattern, or as something to run.
    let odd = "warn: [x] a\\b * ? $HOME `id` $(id)\n";
    assert_eq!(
        stop("script-odd-well", &fake(odd, TOOK, 0)),
        (Some(0), "pineapple: begun there\n".to_owned()),
        "whatever it says beside that answer"
    );
    assert_eq!(
        stop("script-odd-badly", &fake(odd, TOOK, 3)),
        (Some(70), format!("pineapple: begun there\n{odd}")),
        "and what it says is told as it wrote it, none of it read as sh"
    );
}

#[test]
fn however_much_mycelium_says_is_heard_in_time() {
    // Ten bytes doubled fourteen times over, with only what sh itself
    // does: more than a run's few seconds allowed a script that looked
    // through what it heard once for each byte of it.
    const MUCH: usize = 10 << 14;
    let much = "much=xxxxxxxxx:\nnth=0\nwhile [ \"$nth\" -lt 14 ]; do\n\
                much=$much$much\nnth=$((nth + 1))\ndone\n";
    let (ended, said, badly) = timed(
        "script-much-badly",
        &stopping(&format!("{much}printf %s \"$much\" >&2\necho '{TOOK}'"), 3),
    );
    assert_eq!(
        (ended, said.len(), said.ends_with("xxx:\n")),
        (Some(70), "pineapple: begun there\n".len() + MUCH + 1, true),
        "what a mycelium that ends badly said is told whole, however much of it"
    );
    let (ended, said, beside) = timed(
        "script-much-beside",
        &stopping(&format!("{much}printf %s \"$much\" >&2\necho '{TOOK}'"), 0),
    );
    assert_eq!(
        (ended, said.as_str()),
        (Some(0), "pineapple: begun there\n"),
        "and where it ends well its answer is read past as much said beside it"
    );
    let (ended, said, answered) = timed(
        "script-much-answered",
        &stopping(&format!("{much}printf %s \"$much\""), 0),
    );
    assert_eq!(
        (
            ended,
            said.len() < 1024,
            said.contains("mycelium answered xxxxxxxxx:xxx")
        ),
        (Some(70), true, true),
        "as an answer of as much is read and told by its start: {said:?}"
    );
    for (name, (within, judged)) in [("badly", badly), ("beside", beside), ("answered", answered)] {
        assert!(
            within,
            "each is heard within what its length costs, not its square, once its turn \
             among the cases came: the one that {name} {judged}"
        );
    }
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
