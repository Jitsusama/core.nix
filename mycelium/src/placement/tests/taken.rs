//! What is taken of the cores of a machine that costs money: what it
//! measures busy, and none free past its line.

use super::{
    Because, Machine, Starts, because, cores, cores_free, cores_taken, machine, now, with_runs,
};

mod asked;
mod placed;

/// Kestrel, of eight cores and costing money, whose one run in hand
/// said `said` cores and whose run waiting, where one does, `waiting`,
/// with `busy` of its cores busy where it says.
fn paid(said: u32, waiting: Option<u32>, busy: Option<f64>) -> Machine {
    let mut kestrel = with_runs(machine("kestrel", "linux", 60, &[]), said, waiting, busy);
    kestrel.declared.as_mut().expect("declared").costs_money = true;
    kestrel
}

/// `machine` lent whole to a bench, so its queue takes no run beside.
fn lent_whole(mut machine: Machine) -> Machine {
    machine.room.as_mut().expect("a room").lent = Some(crate::room::Lent {
        to: "bench".to_owned(),
        until: "2026-10-29T07:00:00Z".to_owned(),
    });
    machine
}

/// `machine` last heard at `at`.
pub(crate) fn heard_at(mut machine: Machine, at: jiff::Timestamp) -> Machine {
    machine.room.as_mut().expect("a room").said_at = at.to_string();
    machine
}

/// `machine` with no run in hand, running or waiting.
fn idle(mut machine: Machine) -> Machine {
    let room = machine.room.as_mut().expect("a room");
    let in_hand = room.in_hand.as_mut().expect("its runs in hand");
    in_hand.running = 0;
    in_hand.waiting = 0;
    machine
}

/// What a run asking `asked` cores lacks on `machine`, or isn't known
/// to have there, [`FITS`] where nothing. That a machine that costs
/// money takes only work that names it is left out: it is so of every
/// run here, and says nothing of the cores.
fn lacks(machine: &Machine, asked: u32) -> Vec<Because> {
    because(machine, asked, now())
        .unwrap_or_default()
        .into_iter()
        .filter(|why| matches!(why, Because::Lacks(_) | Because::Unknown(_)))
        .collect()
}

/// What a run that fits lacks.
const FITS: Vec<Because> = Vec::new();

/// What a run asking `asked` cores lacks where it lacks them.
fn short(asked: u32) -> Vec<Because> {
    vec![Because::Lacks(cores(asked))]
}

#[test]
fn a_paid_machine_has_taken_what_it_measures_busy_whatever_its_runs_said() {
    let asked_all = paid(8, None, Some(0.25));
    assert_eq!(
        cores_taken(&asked_all, now()),
        Some((8, 2.0)),
        "a run that said every core and is busy on two has taken two"
    );
    assert_eq!(
        (lacks(&asked_all, 6), lacks(&asked_all, 7)),
        (FITS, short(7)),
        "so six more are free there, and no seventh"
    );
    let mut free = asked_all.clone();
    free.declared.as_mut().expect("declared").costs_money = false;
    assert_eq!(
        (cores_taken(&free, now()), lacks(&free, 1)),
        (Some((8, 8.0)), short(1)),
        "where a machine that costs nothing counts what its runs said, as its queue does"
    );

    let mut unsaid = paid(4, None, Some(0.25));
    let room = unsaid.room.as_mut().expect("a room");
    room.in_hand
        .as_mut()
        .expect("its runs in hand")
        .cores
        .unsaid = 1;
    assert_eq!(
        cores_taken(&unsaid, now()),
        Some((8, 2.0)),
        "a run that said no cores is in what is busy, and what the others said isn't added"
    );
}

#[test]
fn a_run_placed_on_a_paid_machine_counts_what_it_asked_until_its_use_shows() {
    let kestrel = paid(0, None, Some(0.0));
    let mut free = kestrel.clone();
    free.name = "osprey".to_owned();
    free.declared.as_mut().expect("declared").costs_money = false;
    let realm = [kestrel, free];
    // Each machine said its runs thirty seconds before now.
    let before_it_said = |seconds: i64| {
        let ago = jiff::SignedDuration::from_secs(seconds + 30);
        now().checked_sub(ago).expect("a time")
    };
    let counted = |seconds| {
        let mut starts = Starts::default();
        starts.ran("kestrel", 4, before_it_said(seconds));
        starts.ran("osprey", 4, before_it_said(seconds));
        let loads = starts.loads(&realm, std::iter::empty(), now());
        (loads["kestrel"].cores, loads["osprey"].cores)
    };
    assert_eq!(
        (counted(29), counted(30), counted(179), counted(180)),
        ((4, 4), (4, 0), (4, 0), (0, 0)),
        "a machine says what a run asked in thirty seconds, and what it uses only in 180"
    );
}

#[test]
fn a_paid_machine_at_its_line_has_no_core_free_for_a_run() {
    let under = idle(paid(0, None, Some(0.49)));
    assert_eq!(
        (lacks(&under, 5), lacks(&under, 6)),
        (FITS, short(6)),
        "three of eight busy leave five, as the cores alone say"
    );
    let half = idle(paid(0, None, Some(0.5)));
    assert_eq!(
        (lacks(&half, 2), lacks(&half, 4)),
        (short(2), short(4)),
        "at half busy a run of two is sent elsewhere though four are idle"
    );
    assert_eq!(
        lacks(&half, 1),
        FITS,
        "a run of one core still goes there: its line is five sixths"
    );
    let most = idle(paid(0, None, Some(0.75)));
    assert_eq!(
        (lacks(&idle(paid(0, None, Some(0.625))), 1), lacks(&most, 1)),
        (FITS, short(1)),
        "at five of eight busy it goes there yet, and at six, five sixths rounded down, elsewhere"
    );
    let twelve = |busy: f64| {
        let mut twelve = idle(paid(0, None, Some(busy)));
        twelve.cpu.cores = Some(12);
        twelve
    };
    assert_eq!(
        (lacks(&twelve(0.76), 1), lacks(&twelve(0.84), 1)),
        (FITS, short(1)),
        "of twelve cores nine busy leave room for a run of one, and ten, five sixths, none"
    );
    let nine = |busy: f64| {
        let mut nine = idle(paid(0, None, Some(busy)));
        nine.cpu.cores = Some(9);
        nine
    };
    assert_eq!(
        (lacks(&nine(0.34), 2), lacks(&nine(0.45), 2)),
        (FITS, short(2)),
        "of nine cores half is four, rounded down: three busy take a run of two, four none"
    );

    let mut unpaid = half.clone();
    unpaid.declared.as_mut().expect("declared").costs_money = false;
    assert_eq!(
        lacks(&unpaid, 4),
        FITS,
        "a machine that costs nothing has no such line"
    );

    let mut single = idle(paid(0, None, Some(0.0)));
    single.cpu.cores = Some(1);
    assert_eq!(
        lacks(&single, 1),
        FITS,
        "a machine of one core takes a run while idle: its line is one core, never none"
    );
}

#[test]
fn a_paid_machine_counts_its_runs_waiting_and_one_core_for_a_run_in_hand() {
    let waited = paid(0, Some(3), Some(0.25));
    assert_eq!(
        cores_taken(&waited, now()),
        Some((8, 5.0)),
        "a run waiting is busy on nothing yet, so what it said is taken beside what is busy"
    );
    assert_eq!(
        (lacks(&waited, 1), lacks(&waited, 2)),
        (FITS, short(2)),
        "its door lets no wider run in while one waits, so only a run of one core goes there"
    );
    assert_eq!(
        lacks(&paid(0, Some(6), Some(0.25)), 1),
        short(1),
        "and that one only for what the cores busy and those waiting leave"
    );
    // F40 of council 000009 of #12755: six taken, three of them busy.
    assert_eq!(
        lacks(&paid(0, Some(3), Some(0.4)), 1),
        FITS,
        "its line is on the cores busy, three, and not on the six taken: its own is six"
    );
    let mut only_waiting = paid(0, Some(0), Some(0.0));
    let room = only_waiting.room.as_mut().expect("a room");
    room.in_hand.as_mut().expect("its runs in hand").running = 0;
    assert_eq!(
        cores_taken(&only_waiting, now()),
        Some((8, 1.0)),
        "a room whose counts part, a run waiting and no cores for it, still holds a run"
    );

    let asleep = paid(8, None, Some(0.0));
    assert_eq!(
        cores_taken(&asleep, now()),
        Some((8, 1.0)),
        "a run in hand that is busy on nothing still takes a core, so its machine holds work"
    );
    assert_eq!(
        cores_taken(&idle(asleep), now()),
        Some((8, 0.0)),
        "and a machine with no run in hand and nothing busy has taken none"
    );
}
