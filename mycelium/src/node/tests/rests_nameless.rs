//! An agents' machine's dial of a machine beside it over a way that never
//! keeps the name of the machine it reaches, as the node's own `--ssh`
//! doesn't: it rests on the machine whose newer link took its own link
//! over.

use super::*;

// Two rooms' journals on 11 December 2026, ten minutes of each: 15
// links taken over on one and 32 on the other, and the line that
// says a dial rests said by neither. The first was given its six
// neighbours as `--ssh`, a way that keeps no name, and the rest
// looked only at a way that names its machine, so that room dialled
// each neighbour whose name sorts first about once a minute though
// the neighbour's own dial stood here.
#[tokio::test(start_paused = true)]
async fn a_way_that_keeps_no_name_rests_on_the_machine_beside_whose_link_took_its_own_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = machine_beside(dir.path(), "wrentit", Wren::Nameless);
    // Wren's own dial is down as this node starts, so its way to
    // wren is dialled and its link stands.
    machine.theirs = None;
    assert_eq!(machine.dialled_within(Duration::from_secs(60)).await, 1);
    machine.theirs_comes_again().await;
    assert_eq!(
        machine.dialled_within(Duration::from_secs(600)).await,
        0,
        "taken over by wren's own dial, the way rests on it though it keeps no name"
    );
    // It rests and hasn't stopped: wren's dial drops once more.
    machine.theirs = None;
    assert_eq!(
        machine.dialled_within(Duration::from_millis(1500)).await,
        1,
        "and dials within a second of wren's link dropping again"
    );
}

// The rest is the greater name's alone, over such a way too: the
// machine whose name sorts first dials on, whoever took its link over.
#[tokio::test(start_paused = true)]
async fn a_way_that_keeps_no_name_is_dialled_on_by_the_worker_machine_whose_name_sorts_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = machine_beside(dir.path(), "skiff", Wren::Nameless);
    machine.theirs = None;
    assert_eq!(machine.dialled_within(Duration::from_secs(60)).await, 1);
    machine.theirs_comes_again().await;
    assert!(
        machine.dialled_within(Duration::from_secs(120)).await >= 1,
        "skiff sorts before wren, so it dials again though wren's own dial took its link over"
    );
}
