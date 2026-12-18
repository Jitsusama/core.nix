//! A unit its maker shut, let go while a cell here is refused it,
//! stays shut to that cell until the maker answers, each a case of
//! `super`.
//!
//! A cell's harness keeps its refused sense said, as a refusal that
//! says `shut` asks of it. Were a unit let go for every cell as a
//! second cell of the room comes to sense it, the first cell's record
//! would turn taken, its wait tell it the unit is open, and its
//! maker's next word refuse it again and wake it a second time, the
//! maker having opened nothing. A let-go is there to ask the maker
//! again, which the ask ten minutes on already does with its cells
//! refused all along.

use super::*;

/// A change of tern, open to every cell under [`open`]'s table.
pub(super) const TWELVE: &str = "changes/git.example/jsama/tern/12";

/// The hour a unit stays named as refused after a cell was last
/// refused it, as the protocol's page says it.
pub(super) const HOUR: Duration = Duration::from_secs(60 * 60);

/// The cell `address`, held as `fence`, sensing [`TWELVE`], by its
/// session.
pub(super) fn sensing_it(address: &str, fence: Kind) -> (String, Cell) {
    (
        address.to_ascii_lowercase(),
        taken(address, &[TWELVE], fence),
    )
}

/// Whether each of `cells`, in the order of their sessions, is taken
/// to sense [`TWELVE`].
fn senses_it(cells: &BTreeMap<String, Cell>) -> Vec<bool> {
    cells.values().map(|cell| units(cell) == [TWELVE]).collect()
}

/// Gathers `cells` on `sensing` as a gathering does, their maker's
/// word heard, and keeps them: whether each senses [`TWELVE`].
pub(super) fn gathered(sensing: &Sensing, cells: Vec<(String, Cell)>, now: i64) -> Vec<bool> {
    let judged = refused_by(sensing, cells.into_iter().collect());
    let senses = senses_it(&judged);
    sensing.keep(judged, now);
    senses
}

/// What the maker is asked of changes: each unit and the fence it is
/// asked at, none where it is asked of none.
pub(super) fn asked_of_changes(sensing: &Sensing) -> Option<(Vec<String>, BTreeMap<String, Kind>)> {
    let to = sensing.asked_of_maker().remove("changes")?;
    Some((to.units, to.fences))
}

#[test]
fn a_cell_refused_a_unit_stays_refused_as_a_stricter_one_comes_to_sense_it() {
    let sensing = Sensing::at(None);
    let first = || sensing_it("AAAAAA", Kind::Fence);
    let alone = |now| gathered(&sensing, vec![first()], now);
    assert_eq!(alone(1_000), [true], "the gathering asked");
    let fenced = BTreeMap::from([(TWELVE.to_owned(), Kind::Fence)]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &fenced),
        "its maker's word is kept"
    );
    assert_eq!(alone(2_000), [false], "so its cell is refused");
    assert_eq!(
        asked_of_changes(&sensing),
        None,
        "and its maker is asked of it no more for now"
    );
    let both = vec![first(), sensing_it("BBBBBB", Kind::Strict)];
    assert_eq!(
        gathered(&sensing, both, 3_000),
        [false, false],
        "a stricter cell that comes to sense it is refused at once, and the first is \
         refused still: neither is told it is taken on a word its maker never gave"
    );
    let strict = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    assert_eq!(
        asked_of_changes(&sensing),
        Some((vec![TWELVE.to_owned()], strict)),
        "and its maker is asked of it again at once, at the stricter cell's fence"
    );
}

#[test]
fn a_cell_refused_a_unit_stays_refused_as_a_looser_one_comes_to_sense_it() {
    let sensing = Sensing::at(None);
    let (strict, loose) = (
        || sensing_it("BBBBBB", Kind::Strict),
        || sensing_it("AAAAAA", Kind::None),
    );
    assert_eq!(
        gathered(&sensing, vec![strict()], 1_000),
        [true],
        "the gathering asked"
    );
    let at = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &at),
        "shut at the strict fence, it is kept"
    );
    assert_eq!(
        gathered(&sensing, vec![strict()], 2_000),
        [false],
        "so the strict cell is refused"
    );
    assert_eq!(
        gathered(&sensing, vec![loose(), strict()], 3_000),
        [true, false],
        "a looser cell that comes to sense it was never shut out and senses it, and the \
         strict one is refused still"
    );
}

// The maker answering again after asks of it failed, and a new link
// reaching it, let go of every unit it shut: it may have started
// again and read its table anew. One a cell here is refused is asked
// of again at once and its cell told nothing till the answer; one no
// cell is refused is forgotten, as it always was.
#[tokio::test(start_paused = true)]
async fn a_cell_refused_a_unit_stays_refused_as_its_maker_answers_again() {
    let sensing = Sensing::at(None);
    let three = format!("{TERN}/3");
    let cells = || vec![sensing_it("AAAAAA", Kind::Strict)];
    assert_eq!(gathered(&sensing, cells(), 1_000), [true]);
    let strict = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    let at = BTreeMap::from([
        (TWELVE.to_owned(), Kind::Strict),
        (three.clone(), Kind::Strict),
    ]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &at),
        "the unit a cell senses is kept as shut"
    );
    assert_eq!(
        gathered(&sensing, cells(), 2_000),
        [false],
        "and its cell is refused"
    );
    assert!(
        sensing.shut_by_maker("osprey", std::slice::from_ref(&three), &at),
        "one no cell here is refused is kept too"
    );
    assert_eq!(asked_of_changes(&sensing), None, "neither is asked of now");
    assert_eq!(
        sensing.let_go_of_maker("osprey"),
        2,
        "its maker answering again has both asked of once more"
    );
    let woke = tokio::time::timeout(Duration::ZERO, sensing.shut_said_again());
    assert!(
        woke.await.is_ok(),
        "what asks the maker is woken, since no gathering need move for it"
    );
    assert_eq!(
        asked_of_changes(&sensing),
        Some((vec![TWELVE.to_owned()], strict)),
        "the one its cell is refused is asked of at once, before any gathering"
    );
    assert_eq!(
        gathered(&sensing, cells(), 3_000),
        [false],
        "and its cell is refused still, told nothing till its maker answers"
    );
    assert_eq!(
        sensing.opened_by_maker("osprey", &[TWELVE.to_owned()], &at),
        1,
        "its maker's answer without that word opens it"
    );
    assert_eq!(
        gathered(&sensing, cells(), 4_000),
        [true],
        "so its cell senses it once more"
    );
    assert_eq!(
        sensing.let_go_of_maker("osprey"),
        0,
        "and the one no cell was refused was forgotten at the first let-go"
    );
}

// A cell goes and comes back as its session starts again on a new
// harness, and as a node starts before its sessions have said their
// presence. The gatherings between find no cell refused the unit, and
// the cell that comes back senses it anew. Were the unit forgotten
// for that, the cell would be taken on no word of its maker's, told
// its unit is open, and refused again within the minute.
#[test]
fn a_cell_refused_a_unit_stays_refused_as_it_goes_and_comes_back() {
    let sensing = Sensing::at(None);
    let cell = || vec![sensing_it("AAAAAA", Kind::Strict)];
    assert_eq!(gathered(&sensing, cell(), 1_000), [true], "asked");
    let strict = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &strict),
        "its maker's word is kept"
    );
    assert_eq!(
        gathered(&sensing, cell(), 2_000),
        [false],
        "so its cell is refused"
    );
    assert_eq!(
        gathered(&sensing, Vec::new(), 3_000),
        [false; 0],
        "its cell is away, so a gathering finds none refused it"
    );
    assert_eq!(
        gathered(&sensing, cell(), 4_000),
        [false],
        "come back, it is refused as it was, on no word of its maker's that the unit is \
         open"
    );
    assert_eq!(
        asked_of_changes(&sensing),
        Some((vec![TWELVE.to_owned()], strict)),
        "and its maker is asked of the unit at once"
    );
}

// No name is carried for good: its maker would be asked of a unit no
// cell here wants every ten minutes for as long as the node stands.
// Past the time a name is carried the unit is forgotten as a cell
// comes to sense it, and asked of as any unit is.
#[tokio::test(start_paused = true)]
async fn a_unit_is_named_refused_for_an_hour_after_a_cell_was_last_refused_it() {
    let sensing = Sensing::at(None);
    let cell = || vec![sensing_it("AAAAAA", Kind::Strict)];
    assert_eq!(gathered(&sensing, cell(), 1_000), [true], "asked");
    let strict = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &strict),
        "its maker's word is kept"
    );
    assert_eq!(gathered(&sensing, cell(), 2_000), [false], "refused");
    assert_eq!(gathered(&sensing, Vec::new(), 3_000), [false; 0], "away");
    tokio::time::advance(HOUR * 9 / 10).await;
    assert_eq!(
        gathered(&sensing, cell(), 4_000),
        [false],
        "back within the hour, it is refused as it was"
    );
    assert_eq!(gathered(&sensing, Vec::new(), 5_000), [false; 0], "away");
    tokio::time::advance(HOUR * 9 / 10).await;
    assert_eq!(
        asked_of_changes(&sensing),
        Some((vec![TWELVE.to_owned()], strict)),
        "the hour runs from the gathering that last refused a cell, and its maker is \
         asked of the unit meanwhile, so one it opens is forgotten"
    );
    tokio::time::advance(HOUR / 10).await;
    assert_eq!(
        asked_of_changes(&sensing),
        None,
        "the hour past, its maker is asked of it for no cell"
    );
    assert_eq!(
        gathered(&sensing, cell(), 6_000),
        [true],
        "and the cell that comes senses it, as one that comes to any unit does, till \
         its maker says it is shut"
    );
}

// A unit is shut at a fence, and a cell held more loosely was never
// shut out. That a strict cell away was refused it refuses a looser
// one nothing its maker didn't.
#[test]
fn a_looser_cell_that_comes_while_the_one_refused_is_away_senses_the_unit() {
    let sensing = Sensing::at(None);
    let strict = || vec![sensing_it("AAAAAA", Kind::Strict)];
    assert_eq!(gathered(&sensing, strict(), 1_000), [true], "asked");
    let at = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &at),
        "shut at the strict fence, it is kept"
    );
    assert_eq!(
        gathered(&sensing, strict(), 2_000),
        [false],
        "so the strict cell is refused"
    );
    assert_eq!(
        gathered(&sensing, Vec::new(), 3_000),
        [false; 0],
        "the strict cell is away"
    );
    assert_eq!(
        gathered(&sensing, vec![sensing_it("BBBBBB", Kind::None)], 4_000),
        [true],
        "a looser cell that comes meanwhile senses it, and its maker is asked"
    );
}

#[test]
fn a_cell_refused_a_unit_stays_refused_as_it_comes_back_beside_a_looser_one() {
    let sensing = Sensing::at(None);
    let (strict, loose) = (
        || sensing_it("AAAAAA", Kind::Strict),
        || sensing_it("BBBBBB", Kind::None),
    );
    assert_eq!(gathered(&sensing, vec![strict()], 1_000), [true], "asked");
    let at = BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)]);
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &at),
        "shut at the strict fence, it is kept"
    );
    assert_eq!(
        gathered(&sensing, vec![strict()], 2_000),
        [false],
        "so the strict cell is refused"
    );
    assert_eq!(
        gathered(&sensing, vec![loose()], 3_000),
        [true],
        "a looser cell senses it while the strict one is away"
    );
    assert_eq!(
        gathered(&sensing, vec![strict(), loose()], 4_000),
        [false, true],
        "and the strict one, come back, is refused as it was"
    );
}
