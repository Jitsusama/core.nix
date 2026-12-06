//! `cadence landed`: what landed in the last day, what each change gave
//! Joel to see, and each session's run of landings that gave him nothing,
//! so he can see for himself whether plumbing comes mixed with things he
//! can work with, as he asked on 6 December. A look: it keeps nothing.
//! The hour holds the longest run to his rule (hour/measures/to_see.rs),
//! and this reads the same landings by the same rule.

use jiff::Timestamp;
use serde_json::{Value, json};
use terminal_kit::ink::Pen;
use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Context, Exit, Failure};

use crate::hour::measures::to_see::{self, IN_A_ROW, Landing, Run};
use crate::mesh::Mesh;
use crate::{failed, folders, now_ms, wrongly};

/// `cadence landed`: prints the last day's landings as text, or as JSON
/// where the kit's `--format` asks.
pub fn run(context: &Context, mut args: impl Iterator<Item = String>) -> Result<(), Failure> {
    if let Some(word) = args.next() {
        return Err(wrongly(
            "landed",
            format!("{word} isn't something it takes"),
        ));
    }
    let (_, state_home, _) = folders().map_err(failed)?;
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let now = now_ms() / 1000;
    let landed = to_see::read(&mesh, now);
    let answer = Answer {
        runs: to_see::runs(&landed),
        landed: &landed,
        now,
    };
    if context.format().is_json() {
        context.answer(&answer.json())
    } else {
        context.say(&answer.said(&context.out, context.room))
    }
    .map_err(|error| {
        Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
    })
}

/// What the look answers with: the landings, oldest first, each
/// session's run, longest first, and when it was read, in seconds.
struct Answer<'a> {
    landed: &'a [Landing],
    runs: Vec<Run>,
    now: i64,
}

/// So many changes, as a person counts them.
fn changes(count: usize) -> String {
    if count == 1 {
        "1 change".to_owned()
    } else {
        format!("{count} changes")
    }
}

impl Answer<'_> {
    /// The landings and runs for a script, as they were read.
    fn json(&self) -> Value {
        let landings: Vec<Value> = self
            .landed
            .iter()
            .map(|one| json!({"change": one.change, "by": one.by, "at": one.at, "gave": one.gave}))
            .collect();
        let runs: Vec<Value> = self
            .runs
            .iter()
            .map(|run| json!({"by": run.by, "repository": run.repository, "changes": run.changes}))
            .collect();
        json!({
            "schema": "cadence.landed/1",
            "since_s": to_see::SINCE,
            "in_a_row_at_most": IN_A_ROW,
            "landings": landings,
            "runs": runs,
        })
    }

    /// How long ago a landing's line was sent, or nothing where its time
    /// can't be read.
    fn ago(&self, at: &str) -> String {
        at.parse::<Timestamp>()
            .ok()
            .and_then(|sent| u64::try_from(self.now - sent.as_second()).ok())
            .map(terminal_kit::time::span)
            .unwrap_or_default()
    }

    /// The answer for a person: how many landed and how many gave him
    /// something; those that did, newest first, each with what it gave;
    /// then each run of one or more that gave him nothing.
    fn said(&self, pen: &Pen, room: Room) -> String {
        let title = pen.title("Landed in the last day");
        if self.landed.is_empty() {
            let none = pen.voice("nothing landed in the last day");
            return layout::joined(vec![vec![title, none]]);
        }
        let gave: Vec<Vec<String>> = self
            .landed
            .iter()
            .rev()
            .filter_map(|one| {
                let words = one.gave.clone()?;
                Some(vec![
                    one.change.clone(),
                    self.ago(&one.at),
                    one.by.clone(),
                    words,
                ])
            })
            .collect();
        let head = vec![
            title,
            format!(
                "{}, {} with something for you to see; at most {IN_A_ROW} in a row may give \
                 you none",
                changes(self.landed.len()),
                gave.len()
            ),
        ];
        let seen = if gave.is_empty() {
            vec![pen.voice("none of them gave you something to see")]
        } else {
            let columns = [
                ("Change", Align::Left),
                ("Ago", Align::Right),
                ("By", Align::Left),
                ("For you", Align::Left),
            ];
            layout::table_in(&columns, &gave, pen, room, &[2, 1])
        };
        let unseen: Vec<Vec<String>> = self
            .runs
            .iter()
            .filter(|run| !run.changes.is_empty())
            .map(|run| {
                vec![
                    run.by.clone(),
                    run.repository.clone(),
                    run.changes.len().to_string(),
                    run.named(),
                ]
            })
            .collect();
        let rows = if unseen.is_empty() {
            Vec::new()
        } else {
            let columns = [
                ("Session", Align::Left),
                ("Repository", Align::Left),
                ("In a row", Align::Right),
                ("Changes", Align::Left),
            ];
            layout::table_in(&columns, &unseen, pen, room, &[])
        };
        layout::joined(vec![head, seen, rows])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: &str = "2026-12-06T12:00:00Z";

    fn landing(at: &str, change: &str, gave: Option<&str>) -> Landing {
        Landing {
            at: at.to_owned(),
            by: "GATE01".to_owned(),
            change: change.to_owned(),
            gave: gave.map(str::to_owned),
        }
    }

    /// The answer read at noon over `landed`, as text for a pipe.
    fn said(landed: &[Landing]) -> String {
        let now = NOON
            .parse::<Timestamp>()
            .expect("noon reads as a time")
            .as_second();
        let answer = Answer {
            runs: to_see::runs(landed),
            landed,
            now,
        };
        answer.said(&Pen::plain(), Room::Unbounded)
    }

    #[test]
    fn the_look_lists_what_gave_him_something_then_each_run_that_gave_him_nothing() {
        let landed = [
            landing(
                "2026-12-06T10:00:00.000Z",
                "core.nix#1",
                Some("A page shows the rooms"),
            ),
            landing("2026-12-06T11:30:00.000Z", "core.nix#2", None),
            landing("2026-12-06T11:45:00.000Z", "core.nix#3", None),
            landing(
                "2026-12-06T11:50:00.000Z",
                "harness#9",
                Some("A key opens the list"),
            ),
        ];
        let lines = [
            "Landed in the last day".to_owned(),
            "4 changes, 2 with something for you to see; at most 2 in a row may give you none"
                .to_owned(),
            String::new(),
            format!("CHANGE{}AGO  BY      FOR YOU", " ".repeat(7)),
            "harness#9   10 m  GATE01  A key opens the list".to_owned(),
            "core.nix#1   2 h  GATE01  A page shows the rooms".to_owned(),
            String::new(),
            "SESSION  REPOSITORY  IN A ROW  CHANGES".to_owned(),
            format!("GATE01   core.nix  {}2  #3, #2", " ".repeat(9)),
            String::new(),
        ];
        assert_eq!(
            said(&landed),
            lines.join("\n"),
            "the look didn't say how many landed and gave him something, list those newest \
             first with what each gave and how long ago, or name each run that gave him \
             nothing and no run of none"
        );
    }

    #[test]
    fn the_look_says_so_where_nothing_landed_or_nothing_gave_him_anything() {
        assert_eq!(
            said(&[]),
            "Landed in the last day\nnothing landed in the last day\n",
            "a day with no landing wasn't said as one"
        );
        let one = [landing("2026-12-06T11:59:30.000Z", "core.nix#2", None)];
        let run = format!("GATE01   core.nix  {}1  #2", " ".repeat(9));
        let lines = [
            "Landed in the last day",
            "1 change, 0 with something for you to see; at most 2 in a row may give you none",
            "",
            "none of them gave you something to see",
            "",
            "SESSION  REPOSITORY  IN A ROW  CHANGES",
            run.as_str(),
            "",
        ];
        assert_eq!(
            said(&one),
            lines.join("\n"),
            "a day whose landings gave him nothing wasn't said as one, or its run not named"
        );
    }

    #[test]
    fn the_look_as_json_names_its_schema_each_landing_and_each_run() {
        let landed = [
            landing("2026-12-06T10:00:00.000Z", "core.nix#1", Some("A page")),
            landing("2026-12-06T11:30:00.000Z", "core.nix#2", None),
        ];
        let answer = Answer {
            runs: to_see::runs(&landed),
            landed: &landed,
            now: 0,
        };
        assert_eq!(
            answer.json(),
            json!({
                "schema": "cadence.landed/1",
                "since_s": 86_400,
                "in_a_row_at_most": 2,
                "landings": [
                    {"change": "core.nix#1", "by": "GATE01", "at": "2026-12-06T10:00:00.000Z",
                     "gave": "A page"},
                    {"change": "core.nix#2", "by": "GATE01", "at": "2026-12-06T11:30:00.000Z",
                     "gave": null},
                ],
                "runs": [{"by": "GATE01", "repository": "core.nix", "changes": ["core.nix#2"]}],
            }),
            "the JSON form lost its schema, a landing or a run, or a field of one"
        );
    }
}
