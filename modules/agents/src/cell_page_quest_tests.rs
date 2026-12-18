//! The cases of a cell's AI Spend read by its own quest (`cell_page.rs`,
//! `cell_spend.rs`'s `Who`), in a file of their own beside the spend
//! cases whose helpers they share: what a cell says where spend-watch's
//! book by quest names its quest and where it doesn't, what a sum over
//! sessions of one quest counts, and whose word of the watch's last
//! whole read is taken.

use serde_json::{Value, json};

use super::spend_tests::{amounts, page, spend};
use crate::contract;

/// What the watch's book by quest says REEF02's quest spent: more than
/// its session's id did over each span.
fn reefs_quest() -> (&'static str, Value) {
    let over =
        |dollars: f64, said: &str| json!({"dollars": dollars, "estimated": false, "said": said});
    let spans = json!({
        "hour": over(3.0, "$3.00"), "today": over(20.0, "$20"),
        "week": over(140.0, "$140"), "month": over(500.0, "$500")});
    ("QEST-20261204-REEF02", spans)
}

// A cell was read by its newest session's id, so its spans were that
// session's alone; the watch now keeps a book by quest, which sums a
// quest's own spend whatever ids spent it.
#[test]
fn a_cell_on_its_own_quest_is_read_by_that_quest_whatever_ids_spent() {
    const HALF_HOUR: i64 = 30 * 60 * 1000;
    let inputs = contract::inputs_but(|realm| {
        contract::resumed(realm, "s-reef02", contract::now_ms() - HALF_HOUR);
        contract::by_quest(realm, &[reefs_quest()]);
        // A helper on the reef's quest keeps its own id's figure.
        realm["session"]["s-nets01"]["presence"]["questInfo"]["id"] = json!(reefs_quest().0);
    });
    assert_eq!(
        (
            spend(&inputs, "REEF02"),
            page(&inputs, "REEF02")("spend:month")["drawer"].clone()
        ),
        (
            vec![
                json!(["$20 today"]),
                json!(["$20"]),
                json!(["$140"]),
                json!(["$500"]),
                json!(["\u{2026}"]),
                json!(["\u{2026}"])
            ],
            Value::Null
        ),
        "its quest's figures, whole, though its id began today after an earlier one; its \
         own and its runs, which the watch says by its id alone, are unread, its book of \
         today naming no such session"
    );
    let now = u128::try_from(contract::now_ms()).unwrap_or(0);
    let id = contract::id_begun(contract::now_ms() - HALF_HOUR);
    let said = || Some("$20".to_owned());
    assert_eq!(
        (
            amounts(&inputs, "lens/costliest", "REEF02"),
            inputs.knowing(now, |known| (known.spent)(&id))
        ),
        ([said(), said(), said()], said()),
        "its row, its drawer and what every row is made knowing it spent say the quest's too"
    );
    assert_eq!(
        spend(&inputs, "NETS01")[..2].to_vec(),
        vec![json!(["$11 today"]), json!(["$11"])],
        "a cell on another's quest is read by its own id"
    );
    let with_runs = contract::inputs_but(|realm| {
        let id = contract::resumed(realm, "s-tide01", contract::now_ms() - HALF_HOUR);
        realm["spend"]["helpers"][&id] = realm["spend"]["helpers"]["s-tide01"].clone();
        contract::by_quest(realm, &[("QEST-20261203-TIDE01", reefs_quest().1)]);
    });
    assert_eq!(
        amounts(&with_runs, "lens/costliest", "TIDE01")[1],
        Some("$20 \u{b7} councils $1.86+".to_owned()),
        "a drawer's Spent Today is the quest's, whole, and its runs the id's, a floor"
    );
    let made = contract::made_of(&inputs, "machine/heron", &[]);
    let row = |id: &str| made[&format!("row:machine/heron:{id}")]["row"].clone();
    let side = |id: &str| row(id)["side"].clone();
    let last = |side: Value| side.as_array().and_then(|side| side.last()).cloned();
    assert_eq!(
        (
            [side("spend:hour"), side("spend:week"), side("spend:month")],
            row("spend:month")["drawer"].clone(),
            last(side("spend")).map(|item| item["said"].clone()),
            side("spend:cell:REEF02")
        ),
        (
            [
                json!([{"said": "$7.10"}]),
                json!([{"said": "$424"}]),
                json!([{"said": "$1,780"}])
            ],
            Value::Null,
            Some(json!("its cells $39")),
            json!([{"said": "$20"}])
        ),
        "and each sum over it is whole, summed by its quest, as its figure among the \
         machine's costliest is"
    );
}

// A book by quest that leaves a quest out says nothing of it: its cell
// is read by its id as before, and is none only where that book too
// says it names the month's spenders.
#[test]
fn a_quest_the_book_by_quest_leaves_out_is_read_by_its_sessions_id() {
    const HALF_HOUR: i64 = 30 * 60 * 1000;
    let resumed = |quests: bool| {
        contract::inputs_but(|realm| {
            contract::resumed(realm, "s-reef02", contract::now_ms() - HALF_HOUR);
            if quests {
                contract::by_quest(realm, &[]);
            }
        })
    };
    assert_eq!(
        (
            spend(&resumed(true), "REEF02"),
            spend(&resumed(true), "REEF02")[1].clone()
        ),
        (spend(&resumed(false), "REEF02"), json!(["$12+"])),
        "its id's figures, a floor of each span the id began inside, as under a watch \
         that keeps no book by quest"
    );
    let quiet = |change: fn(&mut Value)| {
        let mut inputs = contract::inputs_but(|realm| {
            let began = contract::now_ms() - 2 * HALF_HOUR;
            realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
            change(realm);
        });
        contract::vouching(&mut inputs);
        spend(&inputs, "SKIF01")[1].clone()
    };
    assert_eq!(
        [
            quiet(|_| {}),
            quiet(|realm| contract::by_quest(realm, &[])),
            quiet(|realm| {
                contract::by_quest(realm, &[]);
                realm["spend"]["questsOverNames"] = Value::Null;
            }),
            quiet(|realm| {
                contract::by_quest(realm, &[]);
                realm["spend"]["questsOverNames"] = Value::Null;
                let presence = &mut realm["session"]["s-skif01"]["presence"];
                presence["questInfo"]["id"] = json!("QEST-20261204-REEF02");
            }),
            quiet(|realm| contract::by_quest(realm, &[("QEST-20261208-SKIF01", reefs_quest().1)])),
        ],
        [
            json!(["none"]),
            json!(["none"]),
            json!(["\u{2026}"]),
            json!(["none"]),
            json!(["\u{2026}"])
        ],
        "a cell no book names, whose log the watch surely read, spent none; under a \
         book by quest that doesn't say it names the month's spenders that is unread, \
         unless the cell is on another's quest, which that book says nothing of; and \
         where the book by quest names its quest, some session spent on it, so its \
         spend is unread, never none"
    );
    let read_of = |change: fn(&mut Value)| {
        let mut inputs = contract::inputs_but(|realm| {
            let began = contract::now_ms() - 2 * HALF_HOUR;
            realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
            change(realm);
        });
        contract::vouching(&mut inputs);
        let made = contract::made_of(&inputs, "machine/harbour", &[]);
        made["row:machine/harbour:spend:month"]["row"]["drawer"]["facts"][0]["said"].clone()
    };
    assert_eq!(
        [
            read_of(|realm| contract::by_quest(realm, &[])),
            read_of(|realm| {
                contract::by_quest(realm, &[]);
                realm["spend"]["questsOverNames"] = Value::Null;
            }),
        ],
        [
            json!("of the cells here, the spend watch has read 2 of 5"),
            json!("of the cells here, the spend watch has read 1 of 5")
        ],
        "and a sum over it counts it read only where its own page says none"
    );
    let unread =
        |cell: &str, change: fn(&mut Value)| spend(&contract::inputs_but(change), cell)[1].clone();
    assert_eq!(
        [
            unread("REEF02", |realm| {
                contract::by_quest(realm, &[reefs_quest()]);
                for book in ["sessionsOver", "sessions"] {
                    realm["spend"][book]["s-reef02"] = Value::Null;
                }
            }),
            unread("TIDE01", |realm| {
                contract::by_quest(realm, &[("QEST-20261203-TIDE01", json!({}))]);
            }),
        ],
        [json!(["\u{2026}"]), json!(["$7.88+"])],
        "a quest named from another session's log says nothing of a session no book \
         by session names, whose log the watch may never be brought; and a quest \
         named with no figure says what its session spent, a floor, never that as \
         the quest's whole"
    );
}

// The watch said when it last read every log in its collection, which
// it then wrote again at every pass; it says so in its status, and a
// collection that still says it is read for it no longer.
#[test]
fn the_watchs_last_whole_read_is_its_statuss_alone() {
    let today = |status: Value, collection: Value| {
        let mut inputs = contract::inputs_but(|realm| {
            let began = contract::now_ms() - 60 * 60 * 1000;
            realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
            realm["spend"]["logsReadAt"] = collection;
        });
        contract::vouching_read(&mut inputs, status);
        spend(&inputs, "SKIF01")[1].clone()
    };
    let (fresh, stale) = (json!("2026-12-14T11:58:30Z"), json!("2026-12-14T11:00:00Z"));
    let (none, unread) = (json!(["none"]), json!(["\u{2026}"]));
    assert_eq!(
        [
            today(fresh.clone(), Value::Null),
            today(fresh.clone(), stale.clone()),
            today(stale, fresh.clone()),
            today(Value::Null, fresh.clone()),
            today(json!(1_797_249_510), fresh),
            today(Value::Null, Value::Null),
        ],
        [
            none.clone(),
            none,
            unread.clone(),
            unread.clone(),
            unread.clone(),
            unread
        ],
        "a cell no book names is none by the status's read, whatever the collection \
         says beside it, and unread where the status says none in text, though the \
         collection says a fresh one"
    );
}

// Sessions of one quest share its address, and each was summed by its
// own id; read by the quest, each says the quest's whole figure.
#[test]
fn sessions_of_one_quest_read_by_it_are_summed_and_listed_once() {
    let inputs = contract::inputs_but(|realm| {
        contract::by_quest(realm, &[reefs_quest()]);
        let addresses = realm["session"]["s-reef02"]["presence"]["addresses"].clone();
        let presence = &mut realm["session"]["s-nets01"]["presence"];
        presence["questInfo"]["id"] = json!(reefs_quest().0);
        presence["addresses"] = addresses;
    });
    let made = contract::made_of(&inputs, "machine/heron", &[]);
    let row = |id: &str| made[&format!("row:machine/heron:{id}")].clone();
    let side = |id: &str| row(id)["row"]["side"].clone();
    let last = |side: Value| side.as_array().and_then(|side| side.last()).cloned();
    let order = |id: &str| row(id)["row"]["order"].as_i64();
    // Two rows of one key are one record, so the list's length is read
    // from where its last row stands under the part.
    let (tide, reef) = (order("spend:cell:TIDE01"), order("spend"));
    assert_eq!(
        (
            [side("spend:hour"), side("spend:week"), side("spend:month")],
            last(side("spend")).map(|item| item["said"].clone()),
            tide.zip(reef).map(|(tide, reef)| tide - reef)
        ),
        (
            [
                json!([{"said": "$7.10"}]),
                json!([{"said": "$352"}]),
                json!([{"said": "$1,540"}])
            ],
            Some(json!("its cells $28")),
            Some(10240)
        ),
        "the quest's figure once in each sum, and once among the costliest, so the \
         next cell stands where the list's second row does"
    );
}

// A cell read by its quest said the quest's spans beside its own
// session's Its Own: Today none over Its Own $3.98, where its session
// had spent the week off its quest (a live machine, 2026-12-18).
#[test]
fn a_cell_read_by_its_quest_says_no_span_below_what_its_session_spent() {
    let over =
        |dollars: f64, said: &str| json!({"dollars": dollars, "estimated": false, "said": said});
    let none = || over(0.0, "");
    let inputs_of = |month: Value, today: Value| {
        contract::inputs_but(|realm| {
            let spans = json!({"hour": none(), "today": today, "week": none(), "month": month});
            contract::by_quest(realm, &[(reefs_quest().0, spans)]);
            let own =
                json!({"dollars": 12.4, "estimated": false, "floor": false, "said": "$12.40"});
            let runs = json!({"dollars": 0.0, "estimated": false, "said": "", "kinds": {}});
            realm["spend"]["sessionsToday"]["s-reef02"] = json!({"own": own, "runs": runs});
        })
    };
    let inputs = inputs_of(over(31.0, "$31"), none());
    let row = page(&inputs, "REEF02");
    let why = |id: &str| why_of(&row, id);
    let cause = |span: &str| {
        json!(format!(
            "this is what its session spent {span}; the spend watch counts less on its own \
             hypha, so part was spent on another or on none"
        ))
    };
    assert_eq!(
        (
            spend(&inputs, "REEF02"),
            row("spend:hour")["side"][0]["said"].clone(),
            [why("spend:today"), why("spend:month"), why("spend")]
        ),
        (
            vec![
                json!(["$12+ today"]),
                json!(["$12+"]),
                json!(["$96+"]),
                json!(["$310+"]),
                json!(["$12.40"]),
                json!(["\u{2026}"])
            ],
            json!("$2.05+"),
            [cause("today"), cause("this month"), cause("today")]
        ),
        "each span says what its session spent over it, a floor, where that is more than \
         its quest's book holds, and why; its own is no longer over a Today that says \
         none, and its runs, a far cell's, are recorded on its own machine alone"
    );
    let said = || Some("$12+".to_owned());
    assert_eq!(
        amounts(&inputs, "lens/costliest", "REEF02"),
        [said(), said(), said()],
        "its row and its drawer's Spent Today say the floor its page's Today does"
    );
    let whole = inputs_of(over(310.004, "$310"), over(20.0, "$20"));
    let row = page(&whole, "REEF02");
    assert_eq!(
        (
            spend(&whole, "REEF02")[1..4].to_vec(),
            [why_of(&row, "spend:today"), why_of(&row, "spend:month")]
        ),
        (
            vec![json!(["$20"]), json!(["$96+"]), json!(["$310"])],
            [Value::Null, Value::Null]
        ),
        "a span its quest's book holds as much of, or more, is the quest's, whole: more \
         than its session spent today, and its session's month to the cent"
    );
    let made = contract::made_of(&inputs, "machine/heron", &[]);
    let side = |id: &str| made[&format!("row:machine/heron:{id}")]["row"]["side"].clone();
    let last = |side: Value| side.as_array().and_then(|side| side.last()).cloned();
    assert_eq!(
        last(side("spend")).map(|item| item["said"].clone()),
        Some(json!("its cells $19")),
        "a sum over it still counts its quest's figure, since what its session spent off \
         its quest may be another cell's quest's, which the sum counts there"
    );
}

/// Why the figure `id` of a page's `row` says less than a whole one.
fn why_of(row: &impl Fn(&str) -> Value, id: &str) -> Value {
    row(id)["drawer"]["facts"][0]["said"].clone()
}
