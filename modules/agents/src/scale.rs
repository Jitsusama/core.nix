//! The places at the size they were rebuilt for: a thousand cells, and
//! five thousand, made up here in every standing, on a handful of
//! machines and in one network, a tenth of them needing Joel. A list of
//! them all was what he couldn't read (Joel, 2026-12-14: "we have so
//! many sessions now that giving me a list of them is not helpful"), so
//! each case holds a place to the rows it may answer with however many
//! cells there are: the top its eight, Cells its groups and counts, a
//! lens its twelve and a fold, a fold's place and a search their fifty,
//! and a cell's page the same rows as in a realm of thirteen.

use serde_json::{Value, json};

use crate::cells_search;
use crate::contract;
use crate::desk::Desk;
use crate::lens::{REST_MOST, SHOWN_MOST};
use crate::ready::{Ready, Watched};
use crate::realm::Realm;

/// How many cells Joel's own mycelium held as a search was bounded
/// (2026-12-15).
const HOME: usize = 161;

/// The sizes every case is held at.
const SIZES: [usize; 2] = [1_000, 5_000];

/// The network that holds every made-up cell.
const NETWORK: &str = "repo.shoal";

/// The `at`th made-up cell's address, of an address's shape.
fn address(at: usize) -> String {
    format!("C{at:05}")
}

/// The `at`th made-up cell's record, its standing by its place in ten:
/// one needs Joel, one is stuck, one is paused, two move, two are quiet,
/// one is dormant, one is out of reach and one has ended.
fn cell(at: usize, now_ms: i64) -> Value {
    let address = address(at);
    let since = now_ms - i64::try_from(at).unwrap_or(0) * 1000;
    let mut record = json!({
        "key": format!("session:s-{at}"),
        "standing": "running",
        "state": "idle",
        "here": true,
        "machine": format!("m{}", at % 7),
        "changed": since,
        "presence": {
            "addresses": [address],
            "session": format!("s-{at}"),
            "machine": format!("m{}", at % 7),
            "cwd": "/srv/shoal",
            "title": format!("Shoal {at}"),
            "busy": false,
            "state": "listening",
            "changed": since,
            "worksOn": "counts the shoal",
            "groups": ["#repo/shoal"],
        },
    });
    let presence = &mut record["presence"];
    match at % 10 {
        0 => {
            presence["state"] = json!("waiting");
            presence["wants"] = json!({"kind": "question", "said": "which way", "since": since});
        }
        1 => record["stuck"] = json!({"why": "gone", "since": since, "by": "node"}),
        2 => {
            presence["state"] = json!("paused");
            presence["paused"] = json!(true);
        }
        3 | 4 => {
            presence["busy"] = json!(true);
            presence["state"] = json!("busy");
            presence["since"] = json!(since);
        }
        7 => {
            presence["state"] = json!("parked");
            record["standing"] = json!("parked");
        }
        8 => record["standing"] = json!("unreachable"),
        9 => record["standing"] = json!("closed"),
        _ => {}
    }
    // One in a hundred says it stands at the top, far more than do.
    if at % 100 == 5 {
        record["presence"]["standsAtTop"] = json!({"name": "The Shoal"});
    }
    record
}

/// What the realm holds at `size` cells: the contract's words and
/// moment, the cells, their network, and what each fifth of them spent.
fn held(size: usize) -> (crate::inputs::Inputs, i64) {
    let now = contract::now_ms();
    let mut inputs = contract::inputs();
    let cells: Vec<Value> = (0..size).map(|at| cell(at, now)).collect();
    inputs.sessions.took(&json!({ "records": cells }));
    let addresses: Vec<String> = (0..size).map(address).collect();
    // Every cell in one repository's network and in one of ties, so a
    // page's list of whom its cell talks with has the whole realm to hold.
    inputs.networks.took(&json!({"records": [{
        "key": format!("network:{NETWORK}"), "name": NETWORK, "shape": "repo",
        "title": "shoal", "cells": addresses,
    }, {
        "key": "network:ties.shoal", "name": "ties.shoal", "shape": "ties",
        "title": "The Shoal", "cells": addresses,
    }]}));
    let spent: serde_json::Map<String, Value> = (0..size)
        .step_by(5)
        .map(|at| {
            let dollars = f64::from(u32::try_from(at % 400).unwrap_or(0)) / 4.0;
            let said = ready_rows::money::dollars(dollars);
            let today = json!({"dollars": dollars, "estimated": false, "said": said});
            (format!("s-{at}"), json!({ "today": today }))
        })
        .collect();
    // One cell in ten, each quiet, holds an answer he hasn't read, so
    // every bound here is held with answers to count, order and say.
    let talks: Vec<Value> = (6..size)
        .step_by(10)
        .map(|at| {
            let address = address(at);
            json!({"key": format!("talk:{address}/talk-1"), "kind": "talk",
                "address": address, "id": "talk-1", "lines": [
                    {"stage": "delivered", "from": "joel", "text": "how many?",
                        "at": "2026-12-14T11:50:00.000Z"},
                    {"stage": "replied", "text": "a shoal's worth",
                        "at": "2026-12-14T11:52:00.000Z"}]})
        })
        .collect();
    inputs.talks.took(&json!({ "records": talks }));
    inputs.spend = Some(json!({"today": "$412 today", "sessionsOver": spent}));
    inputs.restore = None;
    (inputs, now)
}

/// The rows `place` is answered with at `size` cells, at `desk`, with
/// what one making of it took.
fn made(size: usize, place: &str, desk: &Desk) -> (Vec<Value>, std::time::Duration) {
    let (inputs, now) = held(size);
    let mut watched = Watched::default();
    watched.add(place.to_owned());
    let began = std::time::Instant::now();
    let moved = inputs.knowing(u128::try_from(now).unwrap_or(0), |known| {
        let realm = Realm::of(&inputs, known, now).at(desk).named("shoal");
        Ready::default().take(&realm, &watched)
    });
    let took = began.elapsed();
    let mut rows: Vec<Value> = moved
        .changed
        .into_iter()
        .filter(|record| record["kind"] == "row")
        .collect();
    rows.sort_by_key(|record| record["row"]["order"].as_i64());
    (rows, took)
}

/// How many rows `place` is answered with at `size` cells, at a desk
/// that knows of none, with what one making of it took.
fn rows(size: usize, place: &str) -> (usize, std::time::Duration) {
    let (rows, took) = made(size, place, &Desk::default());
    (rows.len(), took)
}

#[test]
fn the_top_is_eight_rows_however_many_cells_there_are() {
    for size in SIZES {
        let (rows, took) = rows(size, "mycelium");
        println!("the top at {size} cells: {rows} rows in {took:?}");
        assert_eq!(rows, 8, "the top at {size} cells");
    }
}

#[test]
fn cells_with_nothing_typed_answers_within_fifty_rows() {
    for size in SIZES {
        let (rows, took) = rows(size, "cells");
        println!("Cells at {size} cells: {rows} rows in {took:?}");
        assert!(
            rows <= 50,
            "Cells listed {rows} rows at {size} cells, past its fifty"
        );
        // Twelve that need him, their fold, three of the many that say
        // they stand at the top, twenty of the hundreds holding an
        // answer he hasn't read, and the seven counts.
        let lately = crate::desk::LATELY_MOST;
        assert_eq!(
            rows,
            SHOWN_MOST + 1 + 3 + lately + 7,
            "Cells at {size} cells"
        );
        let (made, _) = made(size, "cells", &Desk::default());
        // No made-up cell says a usage, so nothing leads the word.
        let answered = |row: &&Value| row["row"]["side"][0]["said"] == "answered";
        assert_eq!(
            made.iter().filter(answered).count(),
            lately,
            "each of those twenty says first that it answered, at {size} cells"
        );
    }
}

#[test]
fn cells_at_a_full_desk_is_fifty_rows_and_no_more() {
    let now = contract::now_ms();
    let mut desk = Desk::default();
    // Thirty starred, all moving, and sixty-four more he was with: more
    // than Cells lists of either, and none said in an earlier group.
    for at in 0..30 {
        desk.favourite(&address(at * 10 + 4));
    }
    for at in 0..64 {
        desk.was_with(&address(at * 10 + 3), now - 60_000);
    }
    for size in SIZES {
        let (rows, _) = made(size, "cells", &desk);
        assert_eq!(
            rows.len(),
            50,
            "Cells at {size} cells: twelve needing him and their fold, ten favourites, \
             twenty lately and seven counts"
        );
        let top = |row: &Value| row["row"]["acts"][0]["key"] == "verb:agent:talk";
        let starred = |row: &&Value| row["row"]["held"]["favourite"] == true;
        let favourites: Vec<&Value> = rows.iter().filter(starred).collect();
        assert!(
            !favourites.is_empty() && favourites.iter().any(|row| !top(row)),
            "those saying they stand at the top left none of his own stars shown"
        );
    }
}

#[test]
fn a_lens_folds_at_twelve_and_its_fold_lists_fifty() {
    let lenses = [
        "lens/standing/quiet",
        "lens/standing/needs",
        "lens/standing/ended",
        "lens/machine/m3",
        "lens/network/repo.shoal",
        "lens/costliest",
        "lens/heaviest",
    ];
    for size in SIZES {
        for lens in lenses {
            let (shown, took) = rows(size, lens);
            println!("{lens} at {size} cells: {shown} rows in {took:?}");
            assert_eq!(
                shown,
                SHOWN_MOST + 1,
                "{lens} at {size} cells shows twelve and its fold"
            );
            // Fifty of them, and the line that says how many more.
            let (rest, _) = rows(size, &format!("{lens}/rest"));
            assert_eq!(rest, REST_MOST + 1, "{lens}'s fold at {size} cells");
        }
        let fold = |lens: &str| {
            let (rows, _) = made(size, lens, &Desk::default());
            rows.last().expect("a lens has rows")["row"].clone()
        };
        let needing = fold("lens/standing/needs");
        assert_eq!(
            (needing["name"].as_str(), needing["hue"].as_str()),
            (
                Some(format!("{} More", size / 10 - SHOWN_MOST).as_str()),
                Some("alert")
            ),
            "a fold of cells that need him says so, and is no At Rest"
        );
        let quiet = fold("lens/standing/quiet");
        assert_eq!(
            (quiet["name"].as_str(), quiet["hue"].as_str()),
            (Some("At Rest"), Some("muted")),
            "a fold of cells at rest is At Rest"
        );
    }
}

/// The addresses of the cells `lens` lists at `size` cells, in the order
/// shown, and each one's machine.
fn listed(size: usize, lens: &str) -> Vec<(String, String)> {
    let (rows, _) = made(size, lens, &Desk::default());
    let said = |row: &Value, field: &str| row["row"]["held"][field].as_str().map(str::to_owned);
    let cells = rows.iter().filter(|row| row["row"]["kind"] == "cell");
    cells
        .filter_map(|row| said(row, "address").zip(said(row, "machine")))
        .collect()
}

/// A lens asked for a filter or an order is bounded as any: the row
/// that says what it was asked for, twelve and its fold, and fifty in
/// its fold's place, of the cells it kept in the order asked; its
/// headline offers fifty values at the most.
#[test]
fn a_lens_filtered_or_ordered_folds_at_twelve_too() {
    let lenses = [
        "lens/costliest/filter/m3",
        "lens/costliest/filter/shoal moving",
        "lens/machine/m3/sort/spend!",
        "lens/network/repo.shoal/filter/m2/sort/age",
    ];
    for size in SIZES {
        for lens in lenses {
            let (shown, took) = rows(size, lens);
            println!("{lens} at {size} cells: {shown} rows in {took:?}");
            assert_eq!(
                shown,
                SHOWN_MOST + 2,
                "{lens} at {size} cells shows what it was asked for, twelve and its fold"
            );
            let (rest, _) = rows(size, &format!("{lens}/rest"));
            assert_eq!(rest, REST_MOST + 1, "{lens}'s fold at {size} cells");
        }
        // The fold's place is of the lens as asked: the cells the filter
        // kept, going on in the order asked from where the lens stopped.
        // Of the lens unasked, it listed the cells he had filtered away.
        let fold = listed(size, "lens/costliest/filter/m3/rest");
        assert!(
            fold.len() == REST_MOST && fold.iter().all(|(_, machine)| machine == "m3"),
            "a filtered lens's fold at {size} cells holds only what the filter kept"
        );
        let whole = |lens: &str| {
            let mut cells = listed(size, lens);
            cells.extend(listed(size, &format!("{lens}/rest")));
            cells
        };
        let (asked, own) = (
            whole("lens/machine/m3/sort/spend!"),
            whole("lens/machine/m3"),
        );
        // What a made-up cell spent, as `held` books it for each fifth,
        // in quarters of a dollar; one with no amount comes after all.
        let spent = |(address, _): &(String, String)| {
            let at = address[1..].parse::<usize>().unwrap_or(0);
            let quarters = if at % 5 == 0 { at % 400 } else { 0 };
            if quarters == 0 { usize::MAX } else { quarters }
        };
        let fold = &asked[SHOWN_MOST..];
        assert!(
            fold.len() == REST_MOST
                && asked.is_sorted_by(|one, other| spent(one) <= spent(other))
                && spent(&fold[0]) < usize::MAX
                && fold != &own[SHOWN_MOST..],
            "an ordered lens's fold at {size} cells goes on in the order asked, the \
             cheapest first: {fold:?}"
        );
    }
}

/// What the headline of the costliest offers to filter by at `size`
/// cells, with `groups` more networks each of a few of them.
fn offered(size: usize, groups: usize) -> Vec<Value> {
    let (mut inputs, now) = held(size);
    let more: Vec<Value> = (0..groups)
        .map(|group| {
            let cells: Vec<String> = (group..size).step_by(groups).map(address).collect();
            json!({"key": format!("network:group.g{group}"), "name": format!("group.g{group}"),
                "shape": "group", "short": format!("g{group}"), "cells": cells})
        })
        .collect();
    inputs.networks.took(&json!({ "records": more }));
    let mut watched = Watched::default();
    watched.add("lens/costliest".to_owned());
    let moved = inputs.knowing(u128::try_from(now).unwrap_or(0), |known| {
        let desk = Desk::default();
        let realm = Realm::of(&inputs, known, now).at(&desk).named("shoal");
        Ready::default().take(&realm, &watched)
    });
    let head = moved.changed.iter().find(|record| record["kind"] == "head");
    let filters = head.and_then(|head| head["head"]["filters"].as_array());
    filters.cloned().unwrap_or_default()
}

/// A realm of more things to filter by than an answer holds of anything
/// offers fifty of them, the standings and machines first; one past the
/// fifty is filtered by all the same, typed.
#[test]
fn a_lenss_headline_offers_fifty_values_at_the_most() {
    let most = crate::lens_asked::OFFERED_MOST;
    for size in SIZES {
        let few = offered(size, 0);
        assert!(
            !few.is_empty() && few.len() < most,
            "the made-up realm at {size} cells offers some values, fewer than fifty"
        );
        let many = offered(size, 60);
        let of = |field: &str| many.iter().filter(|one| one["field"] == field).count();
        assert_eq!(
            (many.len(), of("machine"), of("network")),
            (most, 7, most - few.len()),
            "with sixty networks more at {size} cells it offers fifty: what it offered \
             before, then the networks there is room for"
        );
    }
}

/// Fifty rows is the most a search makes, whatever it finds, at home's
/// size as at thousands: at 161 cells those fifty cost 3.2 ms, about 48
/// µs a row, where one making of today's rows costs 6 to 8 and the top
/// and Cells together 3.9 (a release build, 2026-12-15).
#[test]
fn a_search_lists_fifty_however_many_it_finds() {
    for size in [HOME, SIZES[0], SIZES[1]] {
        let (inputs, now) = held(size);
        let desk = Desk::default();
        let asked = json!({"ask": "search", "place": "cells", "words": "shoal"});
        let began = std::time::Instant::now();
        let answer = inputs.knowing(u128::try_from(now).unwrap_or(0), |known| {
            let realm = Realm::of(&inputs, known, now).at(&desk).named("shoal");
            cells_search::answer(&realm, &asked)
        });
        println!("a search of {size} cells in {:?}", began.elapsed());
        let listed = answer["keys"].as_array().map_or(0, Vec::len);
        assert_eq!(listed, 50, "a search that finds every one of {size} cells");
        assert_eq!(
            answer["found"], size,
            "it says how many it found, beyond those it lists"
        );
        let listing = |most: usize| {
            let mut asked = asked.clone();
            asked["most"] = json!(most);
            let answer = inputs.knowing(u128::try_from(now).unwrap_or(0), |known| {
                let realm = Realm::of(&inputs, known, now).at(&desk).named("shoal");
                cells_search::answer(&realm, &asked)
            });
            answer["keys"].as_array().map_or(0, Vec::len)
        };
        assert_eq!(listing(5), 5, "a `most` under fifty lists fewer");
        assert_eq!(listing(5000), 50, "and one over it still lists fifty");
    }
}

/// A search asked on the daemon's socket at five thousand cells costs
/// a small share of one making of today's rows, which is why it is
/// answered beside the loop and never by it (watching.rs's `holding`,
/// whose own case holds that it waits for no making): about 40 ms
/// against 465 in a release build (2026-12-15), an eleventh.
/// Held as the quickest of three asks against half of one making timed
/// in the same case, so the bound means the same however the case is
/// built, and a busy builder that slows an ask, or each of them
/// several times over, fails nothing. It holds what a search costs and
/// not when it is answered: its loop owes no making.
#[test]
fn a_search_at_five_thousand_cells_costs_a_small_share_of_a_making_of_the_rows() {
    let (measured, making) = std::sync::mpsc::channel();
    let (mut asked, folder) = crate::watching::tests::daemon("scale-search", move || {
        let (inputs, now) = held(5_000);
        let began = std::time::Instant::now();
        drop(inputs.made_as(u128::try_from(now).unwrap_or(0)));
        let _ = measured.send(began.elapsed());
        inputs
    });
    let making = making.recv().expect("the loop says what a making took");
    let mut quickest = making;
    for words in ["s", "shoal 4999", "c04999"] {
        let began = std::time::Instant::now();
        let answer = asked(json!({"id": words, "ask": "search", "place": "cells",
            "words": words}));
        let took = began.elapsed();
        println!(
            "a search for {words:?} of 5000 cells on the socket in {took:?}; a making {making:?}"
        );
        assert!(
            answer["found"].as_u64().is_some_and(|found| found > 0),
            "{words:?} finds a cell: {answer}"
        );
        quickest = quickest.min(took);
    }
    assert!(
        quickest < making / 2,
        "the quickest search answered took {quickest:?}, where one making of the rows \
         takes {making:?}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// A letter typed after another makes no cell's texts ready again at
/// five thousand cells: only the first does (`cells_search`'s
/// readied.rs), which took 45 ms where one after it took 23.5 as the
/// keep was written (2026-12-18), the rest the realm's own making. At
/// 472 cells the texts were 9 ms of the 16 an ask that finds nothing
/// took, past the 8 ms a key's list waits (a profile of a running
/// daemon, 2026-12-17). Counted, never timed: held as two times, one
/// under two thirds of the other, it read red once on a builder at
/// load 39 of its 32 cores (43.7 ms against 59.5), in a head that
/// moved none of it. The times are said for whoever reads the run.
#[test]
fn a_letter_after_the_first_makes_no_text_ready_again_at_five_thousand_cells() {
    let (inputs, now) = held(SIZES[1]);
    let desk = Desk::default();
    let asked = json!({"ask": "search", "place": "cells", "words": "zzqx"});
    let readied = std::sync::Mutex::new(cells_search::Readied::default());
    let made = || {
        let kept = readied.lock();
        kept.unwrap_or_else(std::sync::PoisonError::into_inner)
            .made()
    };
    let ask = || {
        let began = std::time::Instant::now();
        let answer = inputs.knowing(u128::try_from(now).unwrap_or(0), |known| {
            let realm = Realm::of(&inputs, known, now).at(&desk).named("shoal");
            cells_search::answer_keeping(&realm, &asked, &readied)
        });
        assert_eq!(answer["found"], 0, "no cell is found by those letters");
        began.elapsed()
    };
    let first = ask();
    let once = made();
    let after: Vec<std::time::Duration> = (0..4).map(|_| ask()).collect();
    println!("a first letter of 5000 cells in {first:?}; those after it in {after:?}");
    assert!(
        once >= SIZES[1],
        "the first letter made {once} texts ready, fewer than the realm's {} cells",
        SIZES[1]
    );
    assert_eq!(
        made(),
        once,
        "a letter after the first made a cell's texts ready again"
    );
}

#[test]
fn a_cells_page_holds_the_same_rows_in_a_realm_of_thousands() {
    let pages: Vec<usize> = SIZES
        .into_iter()
        .map(|size| rows(size, "cell/C00003").0)
        .collect();
    assert_eq!(
        pages[0], pages[1],
        "a cell's page grew with the realm it's in"
    );
    assert!(
        pages[0] <= 80,
        "a cell's page holds {} rows, more than its parts and figures come to",
        pages[0]
    );
    let (page, _) = made(SIZES[1], "cell/C00003", &Desk::default());
    let talks = page
        .iter()
        .filter(|record| record["row"]["kind"] == "cell")
        .count();
    assert_eq!(
        talks, SHOWN_MOST,
        "whom it talks with is twelve at the most, of a network of thousands"
    );
}
