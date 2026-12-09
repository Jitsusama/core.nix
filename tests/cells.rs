//! The node's cell records built for ten thousand cells within the bar
//! `realm` holds them to, as a program of its own, since only one may hold
//! the allocator counting its memory.

mod realm;

/// Half the cells to all of them at most three times as long, and all of
/// them within a second of the processor's time, a stop for the worst
/// only, since a busy builder took 188 ms to 510 ms for the same records.
/// The target, 100 ms on the machine the bar is set for, is said, not
/// held: the growth is what holds the time to the cells. Ten thousand
/// cells' records are past any cache, a thousand's are not, so the time
/// is first taken where both are: work growing with the cells takes twice
/// as long, and with their square four times.
///
/// The second is an optimised build's: the `mycelium` check builds these
/// tests in Cargo.toml's `tested` profile, release in sixteen units with
/// no link-time optimisation, which nix/checks.nix holds it to. A debug
/// build, as plain `cargo test` makes, is held by its growth alone: its
/// unoptimised code took 1.5 s for the same records on a cloud builder
/// on 25 November 2026, on main as on every branch. tests/ties.rs holds its bar the same way.
#[cfg(not(target_env = "musl"))]
const GROWTH: realm::Growth = realm::Growth {
    from: realm::CELLS / 2,
    times: 3,
    within: if cfg!(debug_assertions) {
        None
    } else {
        Some(std::time::Duration::from_secs(1))
    },
};

/// Under musl, whose allocator slows as the heap grows, held as the
/// networks are there: a tenth of the cells to all of them at most fifty
/// times as long, since how musl grows from half of them is not measured.
#[cfg(target_env = "musl")]
const GROWTH: realm::Growth = realm::Growth {
    from: realm::CELLS / 10,
    times: 50,
    within: None,
};

#[test]
fn ten_thousand_cells_make_their_cell_records_within_the_bar() {
    let records = realm::holds_the_bar(
        realm::CELLS,
        "every session, machine and receptor is a cell",
        // Each record held as the bytes it is sent as, while each cell
        // holds two trees and three in ten say subjects (realm's
        // `subjects`), and every session is woven in a network of ties
        // of sixteen, which it names and is named by: 31.6 MB so, where
        // a realm with none woven held 29.6 MB (6 December 2026). That
        // is past the 30 MB the map and the launcher are held to, by
        // what a weaving of every cell adds; the bar stands as near
        // over what was measured as it stood before. With none woven
        // it was held to that 30 MB still. The realm's sessions work on
        // a quest in fives, all living, so each now names the other four
        // as its doubles: 34.4 MB woven and 32.7 MB with none (9 December
        // 2026), the most a realm of doubles costs, and each bar stands
        // as near over that as before.
        [35_000_000, 33_000_000],
        &GROWTH,
        |holding| mycelium::node::cell_records(holding, &|_| None),
    );
    // The bar is held with every session woven in a network of ties, as
    // those of a live realm that talk are, so what saying it costs each
    // cell is within the memory and the time above.
    let woven = records
        .values()
        .filter(|record| record.as_str().contains(r#""woven":""#))
        .count();
    assert_eq!(
        woven,
        realm::CELLS,
        "every session's cell says the network of ties it is woven in"
    );
}
