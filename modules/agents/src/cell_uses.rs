//! What a cell uses of its machine, worded once for every place that
//! says it: its page's Footprint, its row where a list is ordered by
//! it, and its drawer. All three read the one reading (uses.rs)
//! through here, so none says other than another.
//!
//! One rule holds each figure. One that exists and can't be said yet
//! says the unread mark: a rate of one reading, a cell on another
//! machine while nothing shows it, a node that hasn't answered, that
//! is from before it counted or that refused the ask, whose own words
//! are then the cause.
//! One that doesn't exist says so in words, never nought: a cell a pi
//! host runs, one no hold keeps, a count the kernel says none of. Why
//! is said in a drawer, where there is room for it.

use serde_json::{Value, json};

use crate::realm::{Cell, Realm};
use crate::row::Words;
use crate::spoken::Spoken;
use crate::uses::{Absent, Failed, Figure, Unread, Use, Uses};

/// The figures a cell's page says of it, by the id of each.
pub const FIGURES: [&str; 4] = ["processor", "memory", "disk", "processes"];

/// What a cell uses, in words.
#[derive(Debug, Default)]
pub struct Worded {
    /// What its row and its page's part say at their right, the first
    /// kept longest: its processor then its memory, the unread mark, or
    /// that nothing counts it.
    pub side: Vec<String>,
    /// What each of [`FIGURES`] says, in its parts: none where it can't
    /// be said yet.
    pub figures: [Option<Vec<String>>; 4],
    /// Why a figure isn't said, where one isn't.
    pub cause: Option<String>,
    /// How many processes it runs, where they're counted.
    pub processes: Option<String>,
    /// How long its rates span, and when its counts began.
    pub span: Option<String>,
    pub since: Option<i64>,
    /// Whether a reading of it is in hand, so its side says a figure.
    pub read: bool,
    /// How much it takes, as a list orders by it: processors busy, as
    /// cores, then memory.
    pub much: Option<(f64, u64)>,
}

/// What `cell` uses, as its node last said it.
#[must_use]
pub fn worded(realm: &Realm, cell: &Cell) -> Worded {
    let words = &realm.inputs.words;
    let said = |key: &str| words.footprint.word(key).to_owned();
    let unsaid = |row: String, cause: Option<String>| Worded {
        side: vec![row.clone()],
        figures: FIGURES.map(|_| Some(vec![row.clone()])),
        cause,
        ..Worded::default()
    };
    match realm.uses(cell) {
        Uses::Said(used) => read(words, &used),
        // One ended runs nothing, and holds nothing to count.
        _ if !cell.stands.lives() => unsaid(words.places.none(), None),
        Uses::Unread(why) => Worded {
            side: vec![words.places.unread()],
            cause: Some(said(match why {
                Unread::Far => "usesFar",
                Unread::Asked => "usesAsked",
                Unread::Unnamed => "usesUnnamed",
                Unread::Failed(Failed::Unreached) => "usesUnreached",
                Unread::Failed(Failed::Silent) => "usesSilent",
                Unread::Failed(Failed::Misshapen) => "usesMisshapen",
                Unread::Older => "usesOlder",
                Unread::Misread => "usesMisread",
            })),
            ..Worded::default()
        },
        // The node's own words, which open with the machine's name.
        Uses::Refused(why) => Worded {
            side: vec![words.places.unread()],
            cause: Some(why),
            ..Worded::default()
        },
        Uses::Absent(Absent::Hosted(shares)) => {
            // How many others share its process, where the realm says
            // any: never a split of what they take together.
            let cause = if shares > 1 {
                let others = words.places.whole(shares - 1);
                (words.footprint).fill("usesHostedWith", &[("count", &others)])
            } else {
                said("usesHosted")
            };
            unsaid(said("countedWithOthers"), Some(cause))
        }
        Uses::Absent(Absent::Unheld) => unsaid(said("notCounted"), Some(said("usesUnheld"))),
        Uses::Absent(Absent::Unscoped) => unsaid(said("notCounted"), Some(said("usesUnscoped"))),
    }
}

/// A reading in words: each count as it stands, each rate once two
/// readings make it.
fn read(words: &Words, used: &Use) -> Worded {
    let (spoken, footprint) = (&words.places, &words.footprint);
    let uncounted = || vec![footprint.word("notCounted").to_owned()];
    let size = |key: &str, bytes: u64| footprint.fill(key, &[("size", &spoken.bytes(bytes))]);
    let processor = match used.cores {
        Figure::Said(share) => {
            let share = spoken.figure(share * 100.0);
            Some(vec![footprint.fill("nodeCore", &[("share", &share)])])
        }
        Figure::Pending => None,
        Figure::Uncounted => Some(uncounted()),
    };
    let memory = match used.memory {
        Figure::Said(now) => {
            let peak = used.peak.said().map(|peak| size("atPeak", peak));
            Some(std::iter::once(spoken.bytes(now)).chain(peak).collect())
        }
        Figure::Pending | Figure::Uncounted => Some(uncounted()),
    };
    let rates = [(used.read, "nodeRead"), (used.written, "nodeWritten")];
    let moved: Vec<String> = rates
        .iter()
        .filter_map(|(rate, key)| Some(size(key, rate.said()?)))
        .collect();
    let pending = |rate: &Figure<u64>| matches!(rate, Figure::Pending);
    let waits = pending(&used.read) || pending(&used.written);
    // What its rates are measured over is said where it says one.
    let measured = used.cores.said().is_some() || !moved.is_empty();
    let disk = match (moved.is_empty(), waits) {
        (false, _) => Some(moved),
        (true, true) => None,
        (true, false) => Some(uncounted()),
    };
    let counted = used.processes.said().map(|count| grouped(spoken, count));
    let processes = Some(counted.clone().map_or_else(uncounted, |count| vec![count]));
    let first = |parts: &Option<Vec<String>>| match parts {
        Some(parts) => parts.first().cloned().unwrap_or_default(),
        None => spoken.unread(),
    };
    // A rate waits on a reading more: with no two that make one, this
    // is the first; with two, a count of it fell and began again.
    let cause = (matches!(used.cores, Figure::Pending) || waits).then(|| {
        let why = used.span.map_or("usesOnce", |_| "usesAnew");
        footprint.word(why).to_owned()
    });
    let span = used.span.filter(|_| measured).map(|span| {
        let seconds = (span.as_millis() + 500) / 1000;
        let count = grouped(spoken, u64::try_from(seconds).unwrap_or(u64::MAX));
        footprint.fill("nodeSpan", &[("count", &count)])
    });
    // Two that say the same words say them once.
    let mut beside = vec![first(&processor), first(&memory)];
    beside.dedup();
    Worded {
        side: beside,
        figures: [processor, memory, disk, processes],
        cause,
        processes: counted,
        span,
        since: used.since,
        read: true,
        much: used.hold().map(|hold| (hold.cores, hold.memory)),
    }
}

/// A count as it's said, its thousands apart.
fn grouped(spoken: &Spoken, count: u64) -> String {
    spoken.whole(usize::try_from(count).unwrap_or(usize::MAX))
}

impl Worded {
    /// The drawer of its page's part, titled `title`: why a figure
    /// isn't said and what its rates span, then its processes and when
    /// its counts began behind the fold. None where it would say
    /// nothing.
    #[must_use]
    pub fn drawer(&self, words: &Words, title: &str) -> Option<Value> {
        let name = |id: &str| words.names.word(&format!("footprint:{id}")).to_owned();
        let cause = self.cause.as_ref();
        let cause = cause.map(|cause| json!({"name": title, "said": cause}));
        let span = self.span.as_ref();
        let span = span.map(|span| json!({"name": name("node-span"), "said": span}));
        let facts: Vec<Value> = cause.into_iter().chain(span).collect();
        let since = self
            .since
            .map(|at| json!({"name": name("since"), "said": "{time}", "at": at, "as": "moment"}));
        let counted = self.processes.as_ref();
        let counted = counted.map(|count| json!({"name": name("processes"), "said": count}));
        let nerd: Vec<Value> = counted.into_iter().chain(since).collect();
        if facts.is_empty() && nerd.is_empty() {
            return None;
        }
        let mut drawer = json!({"title": title, "facts": facts});
        if !nerd.is_empty() {
            drawer["nerd"] = json!(nerd);
        }
        Some(drawer)
    }

    /// What its own drawer folds away of it, `title` naming its
    /// Footprint and `processes` its processes: what its row says, or
    /// why it says no figure, and its processes where they're counted.
    #[must_use]
    pub fn folded(&self, title: &str, processes: &str) -> Vec<Value> {
        let said = match &self.cause {
            Some(cause) if !self.read => cause.clone(),
            _ => Spoken::dotted(&self.side),
        };
        let counted = self.processes.as_ref();
        let counted = counted.map(|count| json!({"name": processes, "said": count}));
        std::iter::once(json!({"name": title, "said": said}))
            .chain(counted)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use serde_json::{Value, json};

    use crate::contract;
    use crate::inputs::Inputs;
    use crate::uses::Failed;

    const PAGE: &str = "cell/TIDE01";
    const LENS: &str = "lens/heaviest";
    const DRAWN: &str = "drawer:cell:TIDE01";

    /// What each place says TIDE01 uses: its page's part's side, each of
    /// the figures under it, the facts of the part's drawer, what its
    /// row in the heaviest says after how it stands, and what its own
    /// drawer folds away of it.
    fn said(inputs: &Inputs) -> [Vec<Value>; 5] {
        let page = contract::made_of(inputs, PAGE, &[DRAWN]);
        let part = &page["row:cell/TIDE01:footprint"]["row"];
        let all = |listed: &Value, key: &str| -> Vec<Value> {
            let listed = listed.as_array().into_iter().flatten();
            listed.map(|item| item[key].clone()).collect()
        };
        let figures = super::FIGURES.map(|id| {
            let row = &page[&format!("row:cell/TIDE01:footprint:{id}")]["row"];
            json!(all(&row["side"], "said"))
        });
        // Its row says it after how long it has stood so, and ahead of
        // what it spent.
        let lens = contract::made_of(inputs, LENS, &[]);
        let side = lens["row:lens/heaviest:cell:TIDE01"]["row"]["side"].as_array();
        let after = side.into_iter().flatten();
        let after = after.skip_while(|item| item["as"] != "lasted").skip(1);
        let money = |item: &&Value| item["said"].as_str().is_some_and(|said| said.contains('$'));
        let row = after
            .filter(|item| !money(item))
            .map(|item| item["said"].clone());
        let fold = page[DRAWN]["drawer"]["nerd"]
            .as_array()
            .into_iter()
            .flatten();
        let fold = fold.filter(|fact| fact["name"] == "Footprint" || fact["name"] == "Processes");
        [
            all(&part["side"], "said"),
            figures.to_vec(),
            all(&part["drawer"]["facts"], "said"),
            row.collect(),
            fold.map(|fact| fact["said"].clone()).collect(),
        ]
    }

    /// The contract's realm with TIDE01's record and readings changed:
    /// `record` set on it, and its reading dropped from the node's
    /// answers from the one at `from` on.
    fn but(record: &Value, from: usize) -> Inputs {
        contract::inputs_but(|realm| {
            for (key, value) in record.as_object().into_iter().flatten() {
                realm["session"]["s-tide01"][key] = value.clone();
            }
            for answer in realm["uses"]
                .as_array_mut()
                .into_iter()
                .flatten()
                .skip(from)
            {
                answer
                    .as_object_mut()
                    .expect("an answer")
                    .remove("s-tide01");
            }
        })
    }

    /// The contract's realm with TIDE01 held on this machine, and each
    /// of the node's answers changed by `answered`.
    fn here_but(answered: impl Fn(&mut Value)) -> Inputs {
        contract::inputs_but(|realm| {
            realm["session"]["s-tide01"]["held"] = json!("h-tide01");
            realm["session"]["s-tide01"]["here"] = json!(true);
            let answers = realm["uses"].as_array_mut().into_iter().flatten();
            answers.for_each(&answered);
        })
    }

    #[test]
    fn every_place_says_the_one_reading_of_what_a_cell_uses() {
        let [part, figures, facts, row, fold] = said(&contract::inputs());
        assert_eq!(part, [json!("200% of a core"), json!("2.00 GB")]);
        assert_eq!(row, part, "its row says what its page's part does");
        assert_eq!(
            figures,
            [
                json!(["200% of a core"]),
                json!(["2.00 GB", "3.50 GB at its peak"]),
                json!(["12.0 MB read a minute", "3.00 MB written a minute"]),
                json!(["19"]),
            ]
        );
        assert_eq!(facts, [json!("the last 5 seconds")]);
        assert_eq!(
            fold,
            [json!("200% of a core \u{b7} 2.00 GB"), json!("19")],
            "and its drawer folds the same away, with its processes"
        );
    }

    #[test]
    fn a_rate_of_one_reading_is_unread_and_its_counts_are_said() {
        // Its reading is in the node's second answer alone.
        let once = contract::inputs_but(|realm| {
            let first = realm["uses"][0].as_object_mut().expect("an answer");
            first.remove("s-tide01");
        });
        let [part, figures, facts, row, fold] = said(&once);
        assert_eq!(part, [json!("\u{2026}"), json!("2.00 GB")]);
        assert_eq!(row, part);
        assert_eq!(
            figures,
            [
                json!(["\u{2026}"]),
                json!(["2.00 GB", "3.50 GB at its peak"]),
                json!(["\u{2026}"]),
                json!(["19"]),
            ],
            "never nought for a rate two readings haven't made yet"
        );
        assert_eq!(
            facts,
            [json!("a rate takes two readings, and this is the first")]
        );
        assert_eq!(fold, [json!("\u{2026} \u{b7} 2.00 GB"), json!("19")]);
    }

    #[test]
    fn a_count_that_fell_or_that_the_kernel_says_none_of_is_never_nought() {
        // Its processor time began again between the two readings.
        let fell = contract::inputs_but(|realm| {
            realm["uses"][1]["s-tide01"]["cpu_usec"] = json!(5);
        });
        let [part, figures, facts, ..] = said(&fell);
        assert_eq!(part, [json!("\u{2026}"), json!("2.00 GB")]);
        assert_eq!(
            (&figures[0], &figures[2]),
            (
                &json!(["\u{2026}"]),
                &json!(["12.0 MB read a minute", "3.00 MB written a minute"])
            ),
            "the count that fell says no rate, and the others say theirs"
        );
        assert_eq!(
            facts,
            [
                json!("a count of it began again, and its rate takes a reading more"),
                json!("the last 5 seconds")
            ],
            "and its drawer says why, and what the others are measured over"
        );
        let uncounted = contract::inputs_but(|realm| {
            for answer in realm["uses"].as_array_mut().into_iter().flatten() {
                let counts = ["cpu_usec", "memory_bytes", "read_bytes", "written_bytes"];
                for count in counts.into_iter().chain(["processes"]) {
                    answer["s-tide01"][count] = Value::Null;
                }
            }
        });
        let [part, figures, facts, row, fold] = said(&uncounted);
        assert_eq!(part, [json!("not counted")], "said once, not of each");
        assert_eq!(row, part);
        assert_eq!(
            figures,
            vec![json!(["not counted"]); 4],
            "what the kernel says none of is said so in words"
        );
        assert!(
            facts.is_empty(),
            "with no rate to wait for or to span: {facts:?}"
        );
        assert_eq!(fold, [json!("not counted")]);
    }

    #[test]
    fn a_figure_that_cant_be_read_yet_is_unread_and_its_drawer_says_why() {
        let unread = vec![json!("\u{2026}")];
        let far = "its machine's node is asked only while its page is open";
        let awaited = "its machine's node was asked a moment ago, and its answer follows";
        let unnamed = "its machine's node lists no such session yet, as of one begun since";
        let unreached = "this machine's node couldn't be reached when last asked";
        let late = "this machine's node didn't answer in time when last asked";
        let misshapen = "the last ask's answer came in a shape that isn't read here";
        let older = "its machine's node says no cell's, as one from before it counted them does";
        let misread = "its machine's node says it in a shape that isn't read here";
        // Held here, with a node that has said nothing at all yet.
        let silent = contract::inputs_but(|realm| {
            realm["session"]["s-tide01"]["held"] = json!("h-tide01");
            realm["session"]["s-tide01"]["here"] = json!(true);
            realm["uses"] = json!([]);
        });
        // Held here, by a node that lists every session with no figure.
        let bare = |answer: &mut Value| {
            let listed = answer.as_object_mut().into_iter().flatten();
            listed.for_each(|(_, said)| *said = Value::Null);
        };
        // Held elsewhere and asked of, on a machine whose node refused
        // the ask.
        let machine = contract::realm()["session"]["s-tide01"]["machine"].clone();
        let machine = machine.as_str().expect("TIDE01's machine").to_owned();
        let refusal = format!("{machine} is reached by no link here now");
        let mut refused = but(&json!({"held": "h-tide01"}), 0);
        let reply = json!({"Err": refusal});
        let asked = ["s-tide01".to_owned()];
        let shown = [(machine.clone(), asked.to_vec())].into();
        let pace = crate::holds::PACE;
        refused.measured.uses.asked(&shown, Instant::now(), pace);
        let answer = crate::uses_far::answer(&machine, &asked, Some(&reply), Instant::now());
        refused.measured.uses.hear(answer);
        // Held here, by a node whose last ask brought no list.
        let held_here = || but(&json!({"held": "h-tide01", "here": true}), 0);
        let unheard = |failed: Failed| {
            let mut inputs = held_here();
            let mut answer = crate::uses::Answer::of(None, Instant::now());
            answer.failed = Some(failed);
            inputs.measured.uses.hear(answer);
            inputs
        };
        // Held elsewhere and asked of, as its machine's node answers of
        // another cell there.
        let mut other = but(&json!({"held": "h-tide01"}), 0);
        other.measured.uses.asked(&shown, Instant::now(), pace);
        let reply = json!({"Ok": {"Uses": {"s-elsewhere": null}}});
        let of_other = ["s-elsewhere".to_owned()];
        let answer = crate::uses_far::answer(&machine, &of_other, Some(&reply), Instant::now());
        other.measured.uses.hear(answer);
        let cases = vec![
            (but(&json!({"held": "h-tide01"}), 0), far),
            (refused, refusal.as_str()),
            (silent, awaited),
            (held_here(), unnamed),
            (other, awaited),
            (unheard(Failed::Unreached), unreached),
            (unheard(Failed::Silent), late),
            (unheard(Failed::Misshapen), misshapen),
            (here_but(bare), older),
            (
                here_but(|answer| answer["s-tide01"] = json!({"at": 5})),
                misread,
            ),
        ];
        for (inputs, why) in cases {
            let [part, figures, facts, row, fold] = said(&inputs);
            assert_eq!((&part, &row), (&unread, &unread), "{why}");
            assert_eq!(figures, vec![json!(["\u{2026}"]); 4], "{why}");
            assert_eq!(facts, [json!(why)], "its part's drawer says why");
            assert_eq!(
                fold,
                [json!(why)],
                "its drawer says why in the mark's place"
            );
        }
        // Listed with no figure: by a node that counts others, and by
        // one that counts none on a Mac, where no hold runs in a group.
        let mac = contract::inputs_but(|realm| {
            realm["session"]["s-tide01"]["held"] = json!("h-tide01");
            realm["session"]["s-tide01"]["here"] = json!(true);
            realm["machine"]["harbour"]["system"] = json!("macos");
            realm["uses"]
                .as_array_mut()
                .into_iter()
                .flatten()
                .for_each(bare);
        });
        let groupless = vec![here_but(|answer| answer["s-tide01"] = Value::Null), mac];
        for inputs in groupless {
            let unscoped = said(&inputs);
            assert_eq!(
                (&unscoped[0], &unscoped[2]),
                (
                    &vec![json!("not counted")],
                    &vec![json!("what holds it runs in no group of its own to count")]
                ),
                "its hold has no group of its own to count"
            );
        }
    }

    #[test]
    fn an_ended_cell_with_no_reading_says_none() {
        let ended = but(&json!({"standing": "closed"}), 0);
        let page = contract::made_of(&ended, PAGE, &[]);
        let side = &page["row:cell/TIDE01:footprint"]["row"]["side"];
        assert_eq!(
            side.as_array().map(Vec::len),
            Some(1),
            "one word, not a figure each: {side}"
        );
        assert_eq!(side[0]["said"], "none", "it runs nothing to count");
    }

    #[test]
    fn a_cell_nothing_counts_says_so_in_words_and_never_nought() {
        let hosted = "it runs in one process with others, which is counted as one";
        let shared = "it runs in one process with 1 more, which is counted as one";
        let cases = [
            (json!({"host": "7f"}), "counted with others", hosted),
            (
                json!({}),
                "not counted",
                "it runs under nothing that counts it",
            ),
        ];
        for (record, words, why) in cases {
            let [part, figures, facts, row, fold] = said(&but(&record, 0));
            assert_eq!(
                (part, row),
                (vec![json!(words)], vec![json!(words)]),
                "{record}"
            );
            assert_eq!(figures, vec![json!([words]); 4], "{record}");
            assert_eq!(facts, [json!(why)], "{record}");
            assert_eq!(fold, [json!(why)], "{record}");
        }
        let two = contract::inputs_but(|realm| {
            for id in ["s-tide01", "s-nets01"] {
                realm["session"][id]["host"] = json!("7f");
            }
            for answer in realm["uses"].as_array_mut().into_iter().flatten() {
                answer
                    .as_object_mut()
                    .expect("an answer")
                    .remove("s-tide01");
            }
        });
        assert_eq!(said(&two)[2], [json!(shared)], "how many share its process");
    }
}
