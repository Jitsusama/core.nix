//! What a cell here is told of a line its maker read for a looser
//! cell: nothing, until the maker has answered an ask of the line's
//! unit at that cell's own fence or a stricter one.
//!
//! The maker judges a unit by the fence it is asked at, the strictest
//! of the cells here that sense it as the ask is made, and the tray
//! kept what it answered by the unit alone. A stricter cell that came
//! to sense the unit after was told how it stood from that line, and
//! every move of it from then on, though the maker keeps the unit to
//! looser cells: its ask stood as it was made, since a cell that
//! comes to sense what another senses moves no cover. So each case
//! here has a looser cell's ask answered and reads what a stricter
//! cell's record tells.

use super::unread::{line, made_by_wren};
use super::*;
use crate::declared::Kind;
use crate::node::asker::Proof;
use crate::node::sensing::Cell;

/// A change's repository, which a sense may be of whole.
const REPOSITORY: &str = "changes/git.example/jsama/tern";

/// A change of it.
const CHANGE: &str = "changes/git.example/jsama/tern/12";

/// How long a case under a paused clock waits on the node's next
/// ask: past the minute the link keeps between two asks of a source,
/// and no time of the wall's, since a paused clock steps as the node
/// waits.
const PACED: Duration = Duration::from_secs(5 * 60);

/// Has `skiff` hold each of `cells` as sensing its units: a cell by
/// its address, kept by a session of the same letters, held to its
/// fence.
fn sense(skiff: &Shared<Memory>, cells: &[(&str, Kind, &[&str])]) {
    let held = |(address, fence, units): &(&str, Kind, &[&str])| {
        let wanting: Vec<Value> = units
            .iter()
            .enumerate()
            .map(|(at, unit)| json!({"id": format!("sense@{at}"), "kind": "sense", "said": unit}))
            .collect();
        let asked = crate::sense::asked(&json!({"wanting": wanting}));
        assert_eq!(asked.taken.len(), units.len(), "each sense is sound");
        let cell = Cell {
            address: (*address).to_owned(),
            taken: asked.taken,
            fence: *fence,
            ..Cell::default()
        };
        (address.to_ascii_lowercase(), cell)
    };
    let now = jiff::Timestamp::now().as_millisecond();
    let _ = skiff.sensing.keep(cells.iter().map(held).collect(), now);
}

/// Each unit the senses of the cell at `address` are told of, with
/// the fields it is told moved, every one of its senses taken.
fn told(skiff: &Shared<Memory>, address: &str) -> Vec<(String, Value)> {
    let session = address.to_ascii_lowercase();
    let records = skiff.sensing.tray.of(&session, address, 0, Proof::Alone);
    assert!(!records.is_empty(), "{address} holds a sense");
    let mut units = Vec::new();
    for record in &records {
        assert_eq!(record["state"], "taken", "{address} senses it: {record}");
        let told = record["told"].as_array().expect("what it is told");
        let said = |told: &Value| {
            let unit = told["unit"].as_str().expect("a unit").to_owned();
            (unit, told["changed"].clone())
        };
        units.extend(told.iter().map(said));
    }
    units
}

/// Whether the cell at `address` is told anything of `unit`.
fn is_told(skiff: &Shared<Memory>, address: &str, unit: &str) -> bool {
    told(skiff, address).iter().any(|(told, _)| told == unit)
}

/// Waits until the cell at `address` is told of `unit`.
async fn told_of(skiff: &Shared<Memory>, address: &str, unit: &str) {
    let mut moves = skiff.sensing.tray.moves();
    let told = async {
        while !is_told(skiff, address, unit) {
            moves.changed().await.expect("the tray stands");
        }
    };
    let told = tokio::time::timeout(PATIENCE, told).await;
    told.unwrap_or_else(|_| panic!("{address} was never told of {unit}"));
}

/// The next ask of what skiff's cells sense that the link's end
/// hears: its number and what it asks.
async fn asked(hears: &mut Hears) -> (u64, Value) {
    let said = tokio::time::timeout(PACED, hears.next_line()).await;
    let said = said.expect("the node asks in time");
    let said = said.expect("its line is read").expect("a line");
    let asked: Value = serde_json::from_str(&said).expect("it reads");
    let ask = asked["ask"].as_u64().expect("the ask's number");
    (ask, asked["asked"]["Senses"].clone())
}

/// The next ask the link's end hears that asks of [`CHANGE`] at
/// `fence`, as the wire words a fence: one at another fence, as an
/// ask made again after its answer is, is passed over.
async fn asked_at(hears: &mut Hears, fence: &str) -> (u64, Value) {
    loop {
        let (ask, senses) = asked(hears).await;
        if senses["fences"][CHANGE] == fence {
            return (ask, senses);
        }
    }
}

/// Answers the ask `ask` as wren does: `lines`, each a line of what
/// a unit holds, and each unit of `shut` as open to no cell held as
/// strictly as it was asked for.
async fn answer(answering: &mut WriteHalf<DuplexStream>, ask: u64, lines: &[Value], shut: &[&str]) {
    let sensed = json!({"MachineSensed": {"lines": lines, "count": lines.len(), "shut": shut}});
    let line = format!("{}\n", json!({"ask": ask, "reply": {"Ok": sensed}}));
    let wrote = answering.write_all(line.as_bytes()).await;
    wrote.expect("the link answers");
}

/// Skiff's ask of wren for `units`, each at its fence, as its node
/// makes one of a source: asked until the task is let go.
fn asking(skiff: &Shared<Memory>, units: &[(&str, Kind)]) -> JoinHandle<()> {
    let to = ToMaker {
        units: units.iter().map(|(unit, _)| (*unit).to_owned()).collect(),
        fences: (units.iter())
            .map(|(unit, fence)| ((*unit).to_owned(), *fence))
            .collect(),
    };
    let (wren, changes) = ("wren".to_owned(), "changes".to_owned());
    let asks = (skiff.clone()).ask_maker_of(wren, changes, to, Failing::default());
    tokio::spawn(asks)
}

// The finding itself, through the node's own asking. A looser cell
// senses a change and wren tells its line; a strict cell then comes
// to sense it, and is told nothing of it for that: wren may keep the
// change to looser cells, and has answered no ask of it at a strict
// cell's fence. The node asks again at that fence, from the count 0,
// and what wren then answers the strict cell is told as a sense
// newly taken is, with nothing marked as moved, whether or not the
// change moved meanwhile.
#[tokio::test(start_paused = true)]
async fn a_stricter_cell_is_told_of_a_unit_only_once_its_maker_answers_at_its_fence() {
    for moved in [false, true] {
        let dir = tempfile::tempdir().expect("a folder");
        let skiff = made_by_wren(dir.path());
        sense(&skiff, &[("AAAAAA", Kind::None, &[CHANGE])]);
        let Carried {
            skiff,
            mut hears,
            mut answering,
            carrying: _carrying,
        } = carried_to_wren(skiff).await;
        let reading = tokio::spawn(skiff.clone().read_through_maker());
        let (ask, _) = asked_at(&mut hears, "none").await;
        answer(&mut answering, ask, &[line(CHANGE)], &[]).await;
        told_of(&skiff, "AAAAAA", CHANGE).await;

        let both: [(&str, Kind, &[&str]); 2] = [
            ("AAAAAA", Kind::None, &[CHANGE]),
            ("BBBBBB", Kind::Strict, &[CHANGE]),
        ];
        sense(&skiff, &both);
        let early = told(&skiff, "BBBBBB");
        assert!(
            early.is_empty(),
            "a strict cell that comes to sense the change is told nothing wren said of it \
             for an unfenced one, wren having answered no ask of it at a strict cell's \
             fence: {early:?}"
        );

        let (ask, again) = asked_at(&mut hears, "strict").await;
        assert_eq!(
            (&again["units"], &again["after"]),
            (&json!([CHANGE]), &json!(0)),
            "wren is asked of it again at the strict cell's fence, from the count 0: {again}"
        );
        let said = if moved {
            json!({"unit": CHANGE, "fields": {"draft": "no"}})
        } else {
            line(CHANGE)
        };
        answer(&mut answering, ask, &[said], &[]).await;
        told_of(&skiff, "BBBBBB", CHANGE).await;
        assert_eq!(
            told(&skiff, "BBBBBB"),
            [(CHANGE.to_owned(), json!([]))],
            "answered at its fence, the strict cell is told how the change stands, with \
             nothing marked as moved (the change moved meanwhile: {moved})"
        );
        reading.abort();
    }
}

// An ask stands as it was made until the node makes it again, so its
// answer may come once a stricter cell senses its unit. Whatever
// fence the line was asked for, only a cell held no stricter is told
// it; one held stricter is told nothing, as of a unit that never
// moved.
#[tokio::test]
async fn a_line_its_maker_was_asked_for_a_looser_cell_is_told_to_no_stricter_cell() {
    let fences = [Kind::None, Kind::Fence, Kind::Strict];
    for (asked_for, held) in fences
        .iter()
        .flat_map(|one| fences.map(|other| (*one, other)))
    {
        let dir = tempfile::tempdir().expect("a folder");
        let Carried {
            skiff,
            mut hears,
            mut answering,
            carrying: _carrying,
        } = carrying_wren(dir.path()).await;
        let cells: [(&str, Kind, &[&str]); 2] = [
            ("AAAAAA", asked_for, &[CHANGE]),
            ("BBBBBB", held, &[CHANGE]),
        ];
        sense(&skiff, &cells);
        let task = asking(&skiff, &[(CHANGE, asked_for)]);
        let (ask, _) = asked(&mut hears).await;
        answer(&mut answering, ask, &[line(CHANGE)], &[]).await;
        told_of(&skiff, "AAAAAA", CHANGE).await;
        assert_eq!(
            is_told(&skiff, "BBBBBB", CHANGE),
            held <= asked_for,
            "a cell that runs {held} is told a line wren was asked for a cell that runs \
             {asked_for} only where it is held no stricter"
        );
        task.abort();
    }
}

// A sense of a repository takes each line of a change beneath it, and
// wren judges each unit asked of by itself. So a change asked for an
// unfenced cell's sense of it is no word to a strict cell's sense of
// its repository where wren shuts the repository to strict cells, and
// is one where wren answers the repository at the strict fence, which
// then holds the change.
#[tokio::test]
async fn a_change_asked_for_a_looser_cell_tells_a_stricter_ones_repository_only_where_open() {
    for shut in [true, false] {
        let dir = tempfile::tempdir().expect("a folder");
        let Carried {
            skiff,
            mut hears,
            mut answering,
            carrying: _carrying,
        } = carrying_wren(dir.path()).await;
        let cells: [(&str, Kind, &[&str]); 2] = [
            ("AAAAAA", Kind::None, &[CHANGE]),
            ("BBBBBB", Kind::Strict, &[REPOSITORY]),
        ];
        sense(&skiff, &cells);
        let task = asking(&skiff, &[(REPOSITORY, Kind::Strict), (CHANGE, Kind::None)]);
        let (ask, _) = asked(&mut hears).await;
        let shuts: &[&str] = if shut { &[REPOSITORY] } else { &[] };
        answer(&mut answering, ask, &[line(CHANGE)], shuts).await;
        told_of(&skiff, "AAAAAA", CHANGE).await;
        assert_eq!(
            is_told(&skiff, "BBBBBB", CHANGE),
            !shut,
            "a strict cell that senses the repository is told of the change only where wren \
             answers the repository at its fence (wren shuts it: {shut})"
        );
        task.abort();
    }
}

// A cell that comes to sense a unit another senses moves no cover,
// so nothing told the node's asking that the fence it asks at had
// moved: the ask stood at the looser fence, and the stricter cell
// waited on wren's answer for as long as nothing else made it again.
#[tokio::test(start_paused = true)]
async fn the_maker_is_asked_again_as_a_stricter_cell_comes_to_sense_what_a_looser_one_does() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    sense(&skiff, &[("AAAAAA", Kind::None, &[CHANGE])]);
    let Carried {
        skiff,
        mut hears,
        answering: _answering,
        carrying: _carrying,
    } = carried_to_wren(skiff).await;
    let reading = tokio::spawn(skiff.clone().read_through_maker());
    // Left unanswered, as wren holds an ask nothing moved for.
    let (_, first) = asked_at(&mut hears, "none").await;
    assert_eq!(
        first["units"],
        json!([CHANGE]),
        "wren is asked of it: {first}"
    );

    let both: [(&str, Kind, &[&str]); 2] = [
        ("AAAAAA", Kind::None, &[CHANGE]),
        ("BBBBBB", Kind::Strict, &[CHANGE]),
    ];
    sense(&skiff, &both);

    let (_, again) = asked_at(&mut hears, "strict").await;
    assert_eq!(
        (&again["units"], &again["after"]),
        (&json!([CHANGE]), &json!(0)),
        "wren is asked of it again at the strict cell's fence, from the count 0: {again}"
    );
    reading.abort();
}

// What wren held back from a strict cell is no secret of this
// machine's own reading: once a reader here says the unit, the cell
// is told it as the table here judged its sense.
#[tokio::test]
async fn a_reading_made_here_tells_a_stricter_cell_what_its_makers_looser_line_held_back() {
    let dir = tempfile::tempdir().expect("a folder");
    let Carried {
        skiff,
        mut hears,
        mut answering,
        carrying: _carrying,
    } = carrying_wren(dir.path()).await;
    sense(&skiff, &[("AAAAAA", Kind::None, &[CHANGE])]);
    let task = asking(&skiff, &[(CHANGE, Kind::None)]);
    let (ask, _) = asked(&mut hears).await;
    answer(&mut answering, ask, &[line(CHANGE)], &[]).await;
    told_of(&skiff, "AAAAAA", CHANGE).await;
    task.abort();
    let both: [(&str, Kind, &[&str]); 2] = [
        ("AAAAAA", Kind::None, &[CHANGE]),
        ("BBBBBB", Kind::Strict, &[CHANGE]),
    ];
    sense(&skiff, &both);
    let early = told(&skiff, "BBBBBB");
    assert!(
        early.is_empty(),
        "a strict cell that comes to sense the change is told nothing wren said of it for \
         an unfenced one: {early:?}"
    );

    let now = jiff::Timestamp::now().as_millisecond();
    let found = skiff.sensing.tray.found("changes", &[line(CHANGE)], now);
    assert_eq!(
        found.map(|found| found.same),
        Ok(1),
        "a reader here says what wren said"
    );
    assert_eq!(
        told(&skiff, "BBBBBB"),
        [(CHANGE.to_owned(), json!([]))],
        "and the strict cell is told how the change stands, by a reading made here"
    );
}

// A line a reader on this machine said bears no fence of an ask: the
// table here judged each cell's sense as it was taken. So a strict
// cell that comes to sense a unit a looser one senses, which a reader
// here said, is told at once how it stands.
#[tokio::test]
async fn a_line_read_on_this_machine_is_told_to_a_stricter_cell_that_comes_to_sense_its_unit() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    sense(&skiff, &[("AAAAAA", Kind::None, &[CHANGE])]);
    let now = jiff::Timestamp::now().as_millisecond();
    let found = skiff.sensing.tray.found("changes", &[line(CHANGE)], now);
    assert_eq!(
        found.map(|found| found.moved),
        Ok(1),
        "a reader here says the change"
    );
    let both: [(&str, Kind, &[&str]); 2] = [
        ("AAAAAA", Kind::None, &[CHANGE]),
        ("BBBBBB", Kind::Strict, &[CHANGE]),
    ];
    sense(&skiff, &both);
    assert_eq!(
        told(&skiff, "BBBBBB"),
        [(CHANGE.to_owned(), json!([]))],
        "a strict cell that comes to sense it is told how it stands, a reading made here"
    );
}
