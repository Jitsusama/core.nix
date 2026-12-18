//! The place Cells: the cells that need Joel, the ones he starred, the
//! ones he was with lately, then every other cell as seven counts by how
//! it stands, each stepping in to its lens. It never lists every cell: a
//! thousand of them are still at most fifty rows here, and the rest are
//! a count he steps in to or a name he types.
//!
//! Each group follows a gap, and a cell said in an earlier group isn't
//! said again. The counts always stand, so the place keeps its shape
//! whatever runs, and with the cells that need him they sum to every
//! cell there is.

use std::collections::HashSet;

use serde_json::{Value, json};

use crate::cell_row;
use crate::clock;
use crate::desk::LATELY_MOST;
use crate::ready::{self, Made};
use crate::realm::{Cell, Realm};
use crate::standing::{STANDINGS, Standing};
use crate::tally::Tally;

/// The place's name.
pub const PLACE: &str = "cells";

/// How many of the cells that need Joel the place lists before it folds
/// the rest in to their lens, and how many he starred it lists: with
/// those he was with lately, the fold and the counts, fifty rows at the
/// most.
const NEED_MOST: usize = 12;
const FAVOURITES_MOST: usize = 10;

/// The place of the lens holding the cells that stand as `stands`.
pub fn lens(stands: Standing) -> String {
    ready::named(&["lens", "standing", stands.id()])
}

/// A step in to `place`.
pub fn step(place: &str) -> Value {
    json!({"key": "verb:more", "step": "rows", "to": place})
}

/// What the part Cells says at its right, at the top and as this place's
/// headline: how many need Joel, in the alert's role and left out at
/// none, how many are moving, and how many there are that haven't ended.
pub fn side(tally: &Tally, realm: &Realm) -> Vec<Value> {
    let words = &realm.inputs.words.agents;
    let needs = tally
        .counted(Standing::Needs, words)
        .map(|said| json!({"said": said, "hue": "alert", "keep": 3}));
    let moving = tally.count(Standing::Moving).to_string();
    needs
        .into_iter()
        .chain([
            json!({"said": words.fill("movingCount", &[("count", &moving)]), "keep": 2}),
            json!({"said": tally.live().to_string(), "keep": 1}),
        ])
        .collect()
}

/// How many ended cells wait to be reopened, from the last boot or apart
/// from it, and how many ended today where Joel is.
fn ended(realm: &Realm) -> (usize, usize) {
    let today = clock::date_of(realm.now_ms);
    let today = realm
        .standing(Standing::Ended)
        .filter_map(|cell| cell_row::since(cell, realm))
        .filter(|at| clock::date_of(*at) == today)
        .count();
    // Beside the sessions to reopen comes the record of their place.
    let to_reopen = realm
        .inputs
        .reopens()
        .iter()
        .filter(|record| record["kind"] == "reopen")
        .count();
    (to_reopen, today)
}

/// What a count's row says at its right: how many, in the warning's role
/// where they're stuck; for the ended, how many wait to be reopened and
/// how many ended today, each where some did; and "none" at none, the row
/// keeping its place.
fn counted(stands: Standing, tally: &Tally, realm: &Realm) -> Vec<Value> {
    let words = &realm.inputs.words;
    let count = tally.count(stands);
    if stands == Standing::Ended {
        let (to_reopen, today) = ended(realm);
        let said: Vec<String> = [
            (to_reopen, &words.cells, "toReopen"),
            (today, &words.agents, "todayCount"),
        ]
        .into_iter()
        .filter(|(count, _, _)| *count > 0)
        .map(|(count, said, key)| said.fill(key, &[("count", &count.to_string())]))
        .collect();
        if !said.is_empty() {
            let most = said.len();
            return said
                .into_iter()
                .enumerate()
                .map(|(at, said)| json!({"said": said, "keep": most - at}))
                .collect();
        }
    }
    if count == 0 {
        return vec![json!({"said": words.agents.word("none")})];
    }
    let mut item = json!({"said": count.to_string()});
    if stands == Standing::Stuck {
        item["hue"] = json!("warning");
    }
    vec![item]
}

/// The seven rows that count every cell not needing Joel by how it
/// stands, each a step in to its lens.
fn counts(tally: &Tally, realm: &Realm) -> Vec<Value> {
    let words = &realm.inputs.words;
    STANDINGS
        .into_iter()
        .filter(|stands| *stands != Standing::Needs)
        .map(|stands| {
            let wrong = stands == Standing::Stuck && tally.count(stands) > 0;
            json!({
                "key": ready::key(PLACE, &format!("count:{}", stands.id())),
                "place": PLACE,
                "kind": "count",
                // The standing's own word, so what he typed for it
                // before («Working», «Parked») still finds its row.
                "thing": format!("agents:standing:{}", stands.id()),
                "name": words.names.word(&format!("standing:{}", stands.id())),
                "depth": 0,
                "glyph": words.part_glyphs.word("cells"),
                "hue": if wrong { "warning" } else { "muted" },
                "side": counted(stands, tally, realm),
                "acts": [step(&lens(stands))],
            })
        })
        .collect()
}

/// The row that stands for the cells needing Joel beyond those listed,
/// a step in to their lens.
fn more_need(beyond: usize, realm: &Realm) -> Value {
    let words = &realm.inputs.words;
    json!({
        "key": ready::key(PLACE, "need:rest"),
        "place": PLACE,
        "kind": "fold",
        "name": words.names.word("cells:need-you"),
        "depth": 0,
        "glyph": "waitsOnJoel",
        "hue": "alert",
        "side": [{"said": words.agents.fill("more", &[("count", &beyond.to_string())]),
            "hue": "alert"}],
        "acts": [step(&lens(Standing::Needs))],
    })
}

/// How many cells standing at the top lead the favourites, at the most.
/// A cell says of itself that it stands there, so however many say it,
/// most of the group stays his own stars.
const TOP_MOST: usize = 3;

/// The cells he starred that haven't ended: those standing at the top,
/// which lead always, `TOP_MOST` of them at the most, then each in the
/// order starred. Where more say they stand at the top than lead, the
/// ones that do are those on this machine, which the node says and no
/// cell of itself, then by the name each stands there as: the same
/// ones however each stands, so none takes another's place by coming
/// to need him.
fn favourites<'r, 'a>(realm: &'r Realm<'a>) -> Vec<&'r Cell<'a>> {
    let mut at_top: Vec<(bool, &str, &Cell)> = realm
        .live()
        .filter_map(|cell| {
            let (name, _) = cell.session.at_top()?;
            Some((!cell.session.here(), name, cell))
        })
        .collect();
    at_top.sort_by_key(|(elsewhere, name, cell)| (*elsewhere, *name, cell.session.address()));
    let at_top = at_top.into_iter().map(|(_, _, cell)| cell).take(TOP_MOST);
    let starred = realm
        .desk
        .favourites()
        .iter()
        .filter_map(|address| realm.cell(address))
        .filter(|cell| cell.stands.lives());
    at_top.chain(starred).collect()
}

/// The place's rows and headline.
pub fn made(realm: &Realm, rest: &[String]) -> Option<Made> {
    if !rest.is_empty() {
        return None;
    }
    let tally = Tally::of(realm.cells());
    let mut needing: Vec<&Cell> = realm.standing(Standing::Needs).collect();
    cell_row::in_order(&mut needing, realm);
    let beyond = needing.len().saturating_sub(NEED_MOST);
    needing.truncate(NEED_MOST);
    // Those holding an answer he hasn't read lead those he was with,
    // the newest answer first: a Talk puts its cell here, so an answer
    // is always one step from the top.
    let answered = realm
        .unread_all()
        .into_iter()
        .map(|one| one.address.as_str());
    let was_with = realm.desk.lately(realm.now_ms).map(|(address, _)| address);
    let lately = answered
        .chain(was_with)
        .filter_map(|address| realm.cell(address))
        .filter(|cell| cell.stands.lives());
    let mut shown: HashSet<&str> = HashSet::new();
    let mut rows: Vec<Value> = Vec::new();
    let groups: [(Vec<&Cell>, usize); 3] = [
        (needing, NEED_MOST),
        (favourites(realm), FAVOURITES_MOST),
        (lately.collect(), LATELY_MOST),
    ];
    for (at, (cells, most)) in groups.into_iter().enumerate() {
        let new: Vec<&Cell> = cells
            .into_iter()
            .filter(|cell| shown.insert(cell.session.address()))
            .take(most)
            .collect();
        let mut group: Vec<Value> = new
            .into_iter()
            .map(|cell| cell_row::row(realm, cell, PLACE, None))
            .collect();
        if at == 0 && beyond > 0 {
            group.push(more_need(beyond, realm));
        }
        rows.extend(spaced(group, rows.is_empty()));
    }
    let first = rows.is_empty();
    rows.extend(spaced(counts(&tally, realm), first));
    let side = side(&tally, realm);
    let mut head = json!({"said": Tally::said(&side), "graph": tally.strip()});
    // A cell found by typing is listed in none of these rows unless it
    // needs him, is starred or was lately with him, so nothing here would
    // tell the shell that such a cell reads otherwise now. The headline
    // says when what the realm is made from last moved, and the shell asks
    // its standing search again when that differs. No word, never drawn.
    if realm.inputs.heard_at > 0 {
        head["moved"] = json!(realm.inputs.heard_at);
    }
    Some(Made {
        rows,
        beside: vec![ready::head(PLACE, &head)],
    })
}

/// A group's rows, the first after a gap unless it's the place's `first`.
fn spaced(mut group: Vec<Value>, first: bool) -> Vec<Value> {
    if let Some(leads) = group.first_mut().filter(|_| !first) {
        leads["gap"] = json!(true);
    }
    group
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use serde_json::{Value, json};

    use crate::arrangement::Still;
    use crate::contract;
    use crate::floor::Floor;
    use crate::inputs::Inputs;
    use crate::sources::Heard;

    // A found cell outside Cells' rows that gained `usage` moved no
    // record of the place, so the shell kept its found row as first
    // answered until the next letter typed.
    #[test]
    fn the_headline_says_when_what_was_heard_moved_and_not_when_a_time_came_due() {
        let folder = std::env::temp_dir().join("agents-cells-say-moved");
        let paths = crate::sources::tests::paths_in(&folder);
        let mut inputs = contract::inputs();
        let (mut still, now, ms) = (Still::default(), Instant::now(), contract::now_ms());
        let made = |inputs: &Inputs| contract::made_of(inputs, super::PLACE, &[]);
        let moved = |inputs: &Inputs| made(inputs)["head:cells"]["head"]["moved"].clone();
        let rows = |inputs: &Inputs| {
            let mut rows = made(inputs);
            rows.remove("head:cells");
            rows
        };
        let mut turn = |inputs: &mut Inputs, said: Vec<Heard>, at: i64| {
            inputs.weighed(said, (&mut still, &mut Floor::default()), &paths, (now, at))
        };
        // Inputs never made owe a making whatever the moment, so they
        // are settled first and the minute below is what comes due.
        let _ = turn(&mut inputs, Vec::new(), ms);
        let before = (moved(&inputs), rows(&inputs));
        assert_eq!(before.0, json!(ms), "as the realm was heard");
        let soon = turn(&mut inputs, Vec::new(), ms + 59_000);
        assert_eq!(soon, None, "within the minute nothing is due");
        // A minute on with nothing heard the rows are made again, and
        // nothing a found row says moved.
        let due = turn(&mut inputs, Vec::new(), ms + 60_000);
        assert_eq!((due.is_some(), moved(&inputs)), (true, before.0.clone()));
        // Light the Beacon, in none of Cells' rows, says how full it is.
        let mut beacon: Value = contract::realm()["session"]["s-lamp02"].clone();
        beacon["key"] = json!("session:s-lamp02");
        beacon["presence"]["usage"] = json!({"context": {"used": 840_000, "limit": 1_000_000}});
        let heard = Heard::Sessions(json!({ "changed": [beacon] }));
        let _ = turn(&mut inputs, vec![heard], ms + 61_000);
        assert_eq!(
            (moved(&inputs), rows(&inputs) == before.1),
            (json!(ms + 61_000), true),
            "the stamp moves though no row of the place does"
        );
        // A watch beginning or ending wakes the loop as word that no file
        // landed. Were that to stamp, the shell would ask a standing
        // search again for a step that changed nothing it found.
        let _ = turn(&mut inputs, vec![Heard::Files(Vec::new())], ms + 61_500);
        assert_eq!(
            moved(&inputs),
            json!(ms + 61_000),
            "a search's wake stamps nothing"
        );
        // A screen share beginning takes today's spend off a cell's row,
        // and a found row is answered once, so only a search asked again
        // would take it off that one.
        let _ = turn(&mut inputs, vec![Heard::Sharing(true)], ms + 62_000);
        assert_eq!(moved(&inputs), json!(ms + 62_000), "and as a share begins");
        // Two things heard in one millisecond, or across a clock stepped
        // back, are two stamps: it is read only for whether it differs.
        let _ = turn(&mut inputs, vec![Heard::Sharing(false)], ms + 62_000);
        assert_eq!(moved(&inputs), json!(ms + 62_001), "later than the last");
        let _ = turn(&mut inputs, vec![Heard::Sharing(true)], ms);
        assert_eq!(
            moved(&inputs),
            json!(ms + 62_002),
            "whatever the clock says"
        );
    }

    #[test]
    fn the_headline_says_no_stamp_before_anything_was_heard() {
        let mut inputs = contract::inputs();
        inputs.heard_at = 0;
        let made = contract::made_of(&inputs, super::PLACE, &[]);
        assert_eq!(
            made["head:cells"]["head"].get("moved"),
            None,
            "which the shell reads as not moved"
        );
    }

    // The stamp tells nothing of a standing that changes by the clock
    // alone, as an ask he put off needing him again does. The shell asks
    // a standing search again when a row of Cells moves too, and such a
    // change always moves one: a count, and the row of one needing him.
    #[test]
    fn a_standing_that_changes_by_the_clock_alone_moves_rows_of_cells_and_no_stamp() {
        let mut inputs = contract::inputs();
        let ms = contract::now_ms();
        let now = u128::try_from(ms).expect("a moment after 1970");
        let _ = (inputs.put_off).put("LAMP01 approval 2026-12-14T11:56:00.000Z", "", now);
        let made = |at: i64| contract::made_at(&inputs, super::PLACE, &[], at);
        // His press holds for an hour.
        let (held, ended) = (made(ms), made(ms + 3_600_001));
        let stamp = |made: &std::collections::BTreeMap<String, Value>| {
            made["head:cells"]["head"]["moved"].clone()
        };
        let quiet = |made: &std::collections::BTreeMap<String, Value>| {
            made["row:cells:count:quiet"]["row"]["side"].clone()
        };
        let needs = "row:cells:cell:LAMP01";
        assert_eq!(
            (stamp(&held), stamp(&ended)),
            (json!(ms), json!(ms)),
            "nothing was heard, so the stamp stands"
        );
        assert_eq!(
            (
                held.contains_key(needs),
                &ended[needs]["row"]["held"]["standing"]
            ),
            (false, &json!("needs")),
            "its row joins those needing him"
        );
        assert_ne!(quiet(&held), quiet(&ended), "and the count it left moves");
    }

    #[test]
    fn cells_is_made_as_the_contract_writes_it() {
        // With the drawer of the one cell holding an answer he hasn't
        // read, so the shell draws its lead and its `reads` from the
        // same file.
        contract::holds(super::PLACE, &["drawer:cell:KELP01"]);
    }

    #[test]
    fn one_whose_ask_he_put_off_keeps_the_ask_as_its_note_and_shouts_no_longer() {
        let mut inputs = contract::inputs();
        let now = u128::try_from(contract::now_ms()).expect("a moment after 1970");
        let _ = (inputs.put_off).put("LAMP01 approval 2026-12-14T11:56:00.000Z", "", now);
        let quiet = super::lens(crate::standing::Standing::Quiet);
        let made = contract::made_of(&inputs, &quiet, &[]);
        let row = &made["row:lens/standing/quiet:cell:LAMP01"]["row"];
        assert_eq!(
            (&row["note"], &row["held"]["standing"], &row["hue"]),
            (
                &serde_json::json!([{"said": "relight at dusk?"}]),
                &serde_json::json!("quiet"),
                &serde_json::json!("program")
            ),
            "it stands quiet in its own role, and its row still says what it asks: {row}"
        );
        let acts: Vec<&str> = (row["acts"].as_array().into_iter().flatten())
            .filter_map(|act| act["key"].as_str())
            .collect();
        assert!(
            acts.contains(&"verb:agent:pause") && !acts.contains(&"verb:agent:park"),
            "an ask open for him holds it awake, so no Park is offered: {acts:?}"
        );
    }

    /// An ask he answered while its session was unheard, his answer
    /// kept: its session back and its presence asking it still, the
    /// cell stands as one whose ask he put off does, quiet in its own
    /// role with what it asked as its note, and is no row of those
    /// needing him; one whose ask was raised since is such a row.
    /// Before, the cell needed him again for the seconds its session
    /// took to read his answer (the laptop, 2026-12-18: 4.4 s).
    #[test]
    fn one_whose_ask_he_answered_needs_him_no_more_while_its_presence_asks_it_still() {
        use crate::wants::kept::Heard;
        let stands = |since: &str| {
            let mut inputs = contract::inputs();
            let ms = contract::now_ms();
            let asked = serde_json::json!({
                "key": "want:agents:LAMP01", "kind": "want", "address": "LAMP01",
                "wants": "approval", "since": since, "sum": "aa",
                "known": format!("LAMP01 approval@{since} raised:1"), "rings": true,
                "answers": {"want": format!("approval@{since}"), "raised": 1,
                    "choices": [{"value": "yes", "label": "Yes"}], "own": false},
                "also": [],
            });
            let unheard = |_: &str| Heard::Unheard;
            let _ = (inputs.kept_wants).heard(std::slice::from_ref(&asked), unheard, ms);
            let _ = inputs.kept_wants.heard(&[], unheard, ms + 1);
            let answer = serde_json::json!({"want": asked["answers"]["want"], "value": "yes"});
            assert!(
                inputs.kept_wants.answered("LAMP01", &answer, ms + 2),
                "his answer to LAMP01's ask of {since} wasn't kept"
            );
            let quiet = super::lens(crate::standing::Standing::Quiet);
            let needs = super::lens(crate::standing::Standing::Needs);
            let noted = contract::made_of(&inputs, &quiet, &[])
                .get("row:lens/standing/quiet:cell:LAMP01")
                .map(|row| row["row"]["note"].clone());
            let needing = contract::made_of(&inputs, &needs, &[])
                .contains_key("row:lens/standing/needs:cell:LAMP01");
            (noted, needing)
        };
        assert_eq!(
            (
                stands("2026-12-14T11:56:00.000Z"),
                stands("2026-12-14T11:00:00.000Z")
            ),
            (
                (
                    Some(serde_json::json!([{"said": "relight at dusk?"}])),
                    false
                ),
                (None, true)
            ),
            "as (its note among the quiet, whether it is among those needing him), his \
             answer kept to the ask its presence asks, then to one asked before it"
        );
    }

    #[test]
    fn an_ask_he_put_off_is_its_rows_note_but_where_the_cell_is_stuck_or_out_of_reach() {
        let noted = |change: &dyn Fn(&mut serde_json::Value), stands: &str| {
            let mut inputs =
                contract::inputs_but(|realm| change(&mut realm["session"]["s-lamp01"]));
            let now = u128::try_from(contract::now_ms()).expect("a moment after 1970");
            let _ = (inputs.put_off).put("LAMP01 approval 2026-12-14T11:56:00.000Z", "", now);
            let place = format!("lens/standing/{stands}");
            let made = contract::made_of(&inputs, &place, &[]);
            made[&format!("row:{place}:cell:LAMP01")]["row"]["note"][0]["said"].clone()
        };
        assert_eq!(
            noted(
                &|lamp| {
                    lamp["presence"]["busy"] = serde_json::json!(true);
                    lamp["presence"]["state"] = serde_json::json!("busy");
                },
                "moving"
            ),
            "relight at dusk?",
            "one moving past the ask he put off still says the ask"
        );
        assert_eq!(
            noted(
                &|lamp| {
                    lamp["stuck"] = serde_json::json!({"why": "gone", "by": "node",
                        "since": 1_797_249_480_000_i64});
                },
                "stuck"
            ),
            "its process went without saying it ended",
            "one stuck says why, which is what holds it now"
        );
        assert_eq!(
            noted(
                &|lamp| lamp["standing"] = serde_json::json!("unreachable"),
                "unreachable"
            ),
            "last asked: relight at dusk?",
            "one out of reach says it as what it last asked"
        );
    }

    /// What the one stuck cell's row notes where it is said stuck for
    /// `why` (no reason where that's empty), with `of` after it, laid
    /// where `by` says it: a node's word on the session's record, a
    /// session's in its presence.
    fn stuck_noted(why: &str, by: &str, of: Option<&str>) -> String {
        let mut stuck = serde_json::json!({"by": by, "since": 1_797_248_880_000_i64});
        if !why.is_empty() {
            stuck["why"] = serde_json::json!(why);
        }
        if let Some(of) = of {
            stuck["of"] = serde_json::json!(of);
        }
        let inputs = contract::inputs_but(|realm| {
            let session = &mut realm["session"]["s-nets01"];
            if by == "node" {
                session["presence"]["stuck"] = Value::Null;
                session["stuck"] = stuck;
            } else {
                session["presence"]["stuck"] = stuck;
            }
        });
        let place = "lens/standing/stuck";
        let made = contract::made_of(&inputs, place, &[]);
        let note = &made[&format!("row:{place}:cell:NETS01")]["row"]["note"];
        assert_eq!(
            note.as_array().map(Vec::len),
            Some(1),
            "{why} is noted in one item: {note}"
        );
        note[0]["said"].as_str().unwrap_or("").to_owned()
    }

    // The nine reasons said today: three by a node of a session
    // (mycelium's record/stuck.rs), six by a session of itself (the
    // harness's presence-stuck.ts and own-stuck.ts), each with the line
    // it may say after.
    #[test]
    fn a_stuck_cells_row_says_each_reason_in_words_and_never_its_key() {
        let cases = [
            (
                "gone",
                "node",
                None,
                "its process went without saying it ended",
            ),
            (
                "carry-stuck",
                "node",
                Some("tern never answered"),
                "its carry neither arrived nor came back \u{b7} tern never answered",
            ),
            (
                "gone",
                "node",
                Some("killed by signal 9"),
                "its process went without saying it ended \u{b7} killed by signal 9",
            ),
            (
                "not-presenting",
                "node",
                Some("the hold 7a0c68f0 has run a program 900 s with nothing presenting"),
                "its program still runs, but its session stopped answering \u{b7} the hold \
                 7a0c68f0 has run a program 900 s with nothing presenting",
            ),
            (
                "turn-failed",
                "session",
                Some("529 overloaded"),
                "its turn ended on a failed call \u{b7} 529 overloaded",
            ),
            (
                "calls-refused",
                "session",
                Some("fence: Write a Tracked File"),
                "its calls keep being refused \u{b7} fence: Write a Tracked File",
            ),
            (
                "call-held",
                "session",
                Some("#3 Push the Branch"),
                "a call of its is held for you \u{b7} #3 Push the Branch",
            ),
            (
                "peer-silent",
                "session",
                Some("[4c1d09aa] to TIDE01, REEF02"),
                "a question of its goes unanswered \u{b7} [4c1d09aa] to TIDE01, REEF02",
            ),
            (
                "job-late",
                "session",
                Some("cargo test --lib"),
                "a job it waits on is past its time \u{b7} cargo test --lib",
            ),
            (
                "step-silent",
                "session",
                Some("bash: mend the nets"),
                "its step has gone silent \u{b7} bash: mend the nets",
            ),
            ("step-silent", "session", None, "its step has gone silent"),
            (
                "lid-closed",
                "node",
                Some("since the lid closed"),
                "why is said in a word that isn't read here \u{b7} since the lid closed",
            ),
            (
                "lid-closed",
                "node",
                None,
                "why is said in a word that isn't read here",
            ),
            (
                "lid-closed",
                "session",
                None,
                "why is said in a word that isn't read here",
            ),
        ];
        for (why, by, of, want) in cases {
            assert_eq!(stuck_noted(why, by, of), want, "{why}, said by its {by}");
        }
    }

    #[test]
    fn a_stuck_with_no_reason_says_so_and_its_line_is_held_to_one() {
        // It noted what the cell would at rest, so a cell said stuck
        // read as one that lost its words (B3QV1X, 2026-12-17).
        for by in ["node", "session"] {
            assert_eq!(
                stuck_noted("", by, Some("left over")),
                "it says it is stuck, and not why \u{b7} left over",
                "one its {by} says is stuck for no reason said notes that, in words"
            );
        }
        // A session writes its own presence, so its line is held to one
        // as any word from outside is.
        let of = format!("first line\nsec\u{202e}ond {}", "x".repeat(220));
        assert_eq!(
            stuck_noted("step-silent", "session", Some(&of)),
            format!(
                "its step has gone silent \u{b7} first line second {}\u{2026}",
                "x".repeat(182)
            ),
            "a line that breaks, turns text round and runs on is said on one, cut"
        );
    }

    #[test]
    fn only_a_cell_that_listens_in_reach_is_offered_park() {
        let mut quiet = 0;
        for stands in crate::standing::STANDINGS {
            let place = super::lens(stands);
            for (key, record) in contract::made(&place, &[]) {
                let row = &record["row"];
                if row["kind"] != "cell" {
                    continue;
                }
                let acts: Vec<&str> = (row["acts"].as_array().into_iter().flatten())
                    .filter_map(|act| act["key"].as_str())
                    .collect();
                let park = acts.iter().position(|key| *key == "verb:agent:park");
                // The fixture's quiet cells ask nothing; one that does
                // is held by the case of an ask he put off.
                let listens = row["held"]["standing"] == "quiet";
                assert_eq!(park.is_some(), listens, "{key} offers {acts:?}");
                let Some(park) = park else { continue };
                quiet += 1;
                assert_eq!(
                    (acts[park - 1], &row["acts"][park]["ask"]),
                    (
                        "verb:agent:pause",
                        &serde_json::json!({"ask": "park", "address": row["held"]["address"]})
                    ),
                    "{key} offers it after Pause, asking the daemon to park that cell"
                );
            }
        }
        assert!(quiet > 0, "the contract's realm holds a cell that listens");
    }

    #[test]
    fn a_quiet_cell_with_a_want_put_to_another_is_offered_no_park() {
        // An action only its owner can take is no ask of his, so the
        // cell stands quiet; its prompt is open all the same.
        let inputs = contract::inputs_but(|realm| {
            realm["session"]["s-skif01"]["presence"]["wants"] = serde_json::json!({
                "kind": "action", "prompt": "sign the chart", "since": "2026-12-14T11:50:00.000Z"});
        });
        let quiet = super::lens(crate::standing::Standing::Quiet);
        let made = contract::made_of(&inputs, &quiet, &[]);
        let row = &made["row:lens/standing/quiet:cell:SKIF01"]["row"];
        let acts: Vec<&str> = (row["acts"].as_array().into_iter().flatten())
            .filter_map(|act| act["key"].as_str())
            .collect();
        assert!(
            acts.contains(&"verb:agent:pause") && !acts.contains(&"verb:agent:park"),
            "a want open holds it awake whoever it is put to, so no Park: {acts:?}"
        );
    }

    #[test]
    fn those_at_the_top_that_lead_are_this_machines_whatever_needs_him() {
        // Five say they stand at the top: two elsewhere, one of them
        // needing him, and three here, the void among them at rest.
        let stands = [
            ("s-reef01", "Aft"),
            ("s-kelp01", "Bow"),
            ("s-lamp01", "Beacon"),
            ("s-chan01", "Anchor"),
        ];
        let inputs = contract::inputs_but(|realm| {
            for (session, name) in stands {
                realm["session"][session]["presence"]["standsAtTop"] =
                    serde_json::json!({ "name": name });
            }
        });
        let made = contract::made_of(&inputs, super::PLACE, &[]);
        let mut cells: Vec<(i64, &str)> = made
            .values()
            .map(|record| &record["row"])
            .filter(|row| row["kind"] == "cell")
            .filter_map(|row| Some((row["order"].as_i64()?, row["held"]["address"].as_str()?)))
            .collect();
        cells.sort_unstable();
        let listed: Vec<&str> = cells.into_iter().map(|(_, address)| address).collect();
        assert_eq!(
            listed,
            [
                "REEF01", "LAMP01", "CHAN01", "VOID01", "TIDE01", "KELP01", "SKIF01", "REEF02"
            ],
            "after those that need him, the three at the top on this machine lead his \
             stars by the name each stands as (one of them said already, needing him), \
             and one elsewhere is listed only where he was with it, first among those \
             while it holds an answer he hasn't read"
        );
    }
}

#[cfg(test)]
#[path = "cells_place_afar_tests.rs"]
mod afar_tests;
