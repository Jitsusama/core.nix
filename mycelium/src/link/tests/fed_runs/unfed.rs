//! A run and the input it comes with that disagree: one that doesn't
//! say it is fed, asked of a machine with input, and what the log
//! says of a run refused so or for saying it is fed with none.
//!
//! Only the node's own code can ask a run so, and each is answered
//! where it is asked, before a link is looked for. The log says it
//! once for a machine and a kind, of sixteen machines a kind, and
//! what it has said is kept for as long as the process runs: every
//! case in this program shares it. So the one case here that reads
//! those lines asks of machines no other case is refused for, and
//! first of tern, the one machine the other cases are.

use super::*;

/// What the log says of a run refused where it was to be asked of
/// `machine`, because `how`.
fn line(machine: &str, how: &str) -> String {
    format!(
        "a run to be asked of {machine} was refused here and nothing was asked of it: {how}, \
         which only this node's own code can make; said once of {machine} while this process \
         runs"
    )
}

/// How the log says a run that says it is fed and came with none.
const NO_INPUT: &str = "it says it is fed and came with no input";

/// How the log says a run that doesn't say it is fed and came with
/// input.
const NOT_FED: &str = "it does not say it is fed and came with input";

/// What the log says once, of the seventeenth machine of a kind.
const NO_MORE: &str = "runs asked of more machines were refused here so; no more is said of \
                       them while this process runs";

/// The lines the log said on this thread of a run refused where it
/// was to be asked of `machine`.
fn said_of(machine: &str) -> Vec<String> {
    crate::lines::said_holding(&format!("a run to be asked of {machine} was refused here"))
}

/// Asks `machine` a run that doesn't say it is fed, with input, and
/// holds that it is refused.
async fn asked_with_input(asks: &starts::Asks, machine: &str) {
    let (_feeder, pieces) = fed::pieces();
    let refused = asks.run_fed(machine, a_run(), Some(pieces)).await;
    assert!(
        refused.is_err(),
        "a run that doesn't say it is fed is refused where it comes with input"
    );
}

// A run that doesn't say it is fed names no command to read input,
// so one that comes with input was made wrongly, and its asker is
// answered before a frame leaves: the far end is asked nothing.
#[tokio::test]
async fn a_run_that_doesnt_say_it_is_fed_and_comes_with_input_is_asked_of_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, _far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (_feeder, pieces) = fed::pieces();
    let refused = asks.run_fed("tern", a_run(), Some(pieces)).await;
    assert_eq!(
        refused.map(drop),
        Err(format!(
            "a run that does not say it is fed was asked of tern with input to feed it, so \
             nothing was asked of tern and nothing started: {TELLS}"
        )),
        "its asker is told that it came with input, and that nothing went"
    );
    let heard = heard_to_a_steer(&asks, &mut lines).await;
    let of_it = |frame: &&Frame| matches!(frame, Frame::Run { .. } | Frame::Feed { .. });
    assert_eq!(
        heard.iter().filter(of_it).count(),
        0,
        "no frame left for it: {heard:?}"
    );
}

// The log says each refusal once for a machine and a kind, however
// often it is made, and the other kind's first of that machine all
// the same. A name is said by its first 64 bytes. Of the seventeenth
// machine of a kind it says one closing line and of those after it
// nothing, so an asker that names machines without end writes 17
// lines a kind and no more. Tern is asked first: the other cases
// are refused for it, in whatever order they run, so it is one of
// the sixteen either way and the count here is the same.
#[tokio::test]
async fn the_log_says_a_refused_run_once_a_machine_and_a_kind_and_of_sixteen_machines_a_kind() {
    let asks = starts::Asks::default();
    asked_with_input(&asks, "tern").await;
    asked_with_input(&asks, "gull-01").await;
    asked_with_input(&asks, "gull-01").await;
    assert_eq!(
        said_of("gull-01"),
        [line("gull-01", NOT_FED)],
        "refused twice for one machine, it is said once"
    );
    let no_input = asks.run("gull-01", fed_run(3)).await;
    assert!(no_input.is_err(), "a fed run with no input is refused");
    assert_eq!(
        said_of("gull-01"),
        [line("gull-01", NOT_FED), line("gull-01", NO_INPUT)],
        "the other kind's first of that machine is said too"
    );
    let long = format!("heron-{}", "n".repeat(70));
    asked_with_input(&asks, &long).await;
    let cut = long.get(..64).expect("a name of more than 64 bytes");
    assert_eq!(
        said_of(cut),
        [line(cut, NOT_FED)],
        "a long name is said by its first 64 bytes"
    );
    for at in 2..=14 {
        let machine = format!("gull-{at:02}");
        asked_with_input(&asks, &machine).await;
        assert_eq!(
            said_of(&machine),
            [line(&machine, NOT_FED)],
            "each of the first sixteen machines is said by name"
        );
    }
    assert_eq!(
        crate::lines::said_holding(NO_MORE),
        Vec::<String>::new(),
        "sixteen machines in, no closing line is said"
    );
    asked_with_input(&asks, "gull-15").await;
    assert_eq!(
        (said_of("gull-15"), crate::lines::said_holding(NO_MORE)),
        (Vec::new(), vec![NO_MORE.to_owned()]),
        "the seventeenth machine is said by the closing line alone"
    );
    asked_with_input(&asks, "gull-16").await;
    asked_with_input(&asks, "gull-01").await;
    assert_eq!(
        (
            said_of("gull-16"),
            said_of("gull-01").len(),
            crate::lines::said_holding(NO_MORE).len()
        ),
        (Vec::new(), 2, 1),
        "the eighteenth machine is said by nothing, nor is one said before said again"
    );
}
