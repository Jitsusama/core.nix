//! The axes as the launcher's Spec place shows them, in Y2YBTS's ready-row
//! form (QEST-20261023-Y2YBTS attachments/speed/ready-rows.md): a row an
//! axis in cadence's order, a row a reading under it with his side's
//! first, and the place's headline. Everything Spec says is worked out
//! here, so the shell only draws it (Y2YBTS, 2026-11-14, 489bd79e).
//!
//! Only his side's readings count toward what's out of spec, since no
//! axis is in spec on a stand-in (Joel, 2026-11-11 21:39), and colour goes
//! on a mark, never on text (the ink ruling, df110a81): a row with one of
//! his out wears the failed mark, a stand-in the pending one. So does an
//! axis in spec by all that can be counted beside readings nothing
//! counts yet, whose words say how many those are. A reading's
//! owner is served by address, for Return to open the owner's quest in
//! Agents, a step the shell is to take (6632bb36); until it does, Return
//! copies the reading.
//!
//! The headline says how many of his are out as a number too (`out`),
//! for what judges by it and reads no words, as the agents' Health does,
//! and how many of his stand behind that count (`read`) of how many
//! could (`of`): one whose source failed this time has no figure, so it
//! isn't out, and a count short of readings is no judgement that all is
//! in spec: with none out its words say how many were read, under the
//! mark a stand-in wears, and not that all is in spec. One nothing
//! counts yet could never be read and is left out of both. Where none
//! of his was read the headline is no reading at all, and says so as
//! data (`unread`, with `why`: `none read`) and in its words, with no
//! count beside them, since an unread one carries none. cadence-spec
//! says the same of a headline it kept over a read that failed, or
//! that nothing watches any more.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::words::Words;
use super::{Axis, Bar, Reading, Standing};

/// The place the rows are served in.
pub const PLACE: &str = "spec";

/// What Spec shows: its rows in the order shown, without the order Kept
/// gives them, and its headline beside them.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub rows: Vec<Value>,
    pub head: Value,
}

/// Spec's rows and headline from `axes`, each owner named by the title of
/// its quest in `titles` (by address), or said to have none, since an
/// address on his screen names nothing he knows (VKCF3Z, 694b965f).
#[must_use]
pub fn made(axes: &[Axis], titles: &BTreeMap<String, String>, words: &Words) -> Made {
    let mut rows = Vec::new();
    let mut out = 0;
    for axis in axes {
        out += axis.readings.iter().filter(|r| r.his && r.out()).count();
        rows.push(axis_row(axis, words));
        let mut readings: Vec<(usize, &Reading)> = axis.readings.iter().enumerate().collect();
        readings.sort_by_key(|(_, reading)| !reading.his);
        for (n, reading) in readings {
            rows.push(reading_row(axis, n, reading, titles, words));
        }
    }
    let count = out.to_string();
    // His readings that could be read, and those of them that were.
    let his = || {
        axes.iter()
            .flat_map(|axis| &axis.readings)
            .filter(|r| r.his && !r.uncounted)
    };
    let (read, of) = (
        his().filter(|r| r.figure().is_some()).count(),
        his().count(),
    );
    let (reads, could) = (read.to_string(), of.to_string());
    // Readings nothing counts yet, his or not: each row says its own.
    let uncounted: usize = axes.iter().map(Axis::uncounted).sum();
    let left = uncounted.to_string();
    let mut head = json!({
        "key": format!("head:{PLACE}"),
        "place": PLACE,
        // It counts readings, not axes, and says so: "14 out of spec"
        // beside ten axes read as 14 of 10 (VKCF3Z, 694b965f). With none
        // of his read it says that, as an axis unread does, and with
        // none out of fewer than could be read, how many were: not that
        // all is in spec. With each of his read and none out beside
        // readings nothing counts yet, it says how many those are, since
        // «all in spec» vouched for what nothing takes.
        "said": if read == 0 {
            words.said("spec:axis", "unread", &[])
        } else if out == 0 && read < of {
            words.said("spec:head", "short", &[("read", &reads), ("of", &could)])
        } else if out == 0 && uncounted > 0 {
            words.said("spec:head", "uncounted", &[("count", &left)])
        } else if out == 0 {
            words.said("spec:head", "none", &[])
        } else if out == 1 {
            words.said("spec:head", "one", &[])
        } else {
            words.said("spec:head", "head", &[("count", &count)])
        },
        "unread": read == 0,
    });
    if read == 0 {
        head["why"] = json!("none read");
        return Made { rows, head };
    }
    // The count as a number, so what judges by it parses no words, and
    // how many readings of his stand behind it, of how many could.
    head["out"] = json!(out);
    head["read"] = json!(read);
    head["of"] = json!(of);
    // How many readings nothing counts yet, which are none of `of`.
    head["uncounted"] = json!(uncounted);
    if out > 0 {
        head["glyph"] = json!("failed");
    } else if read < of || uncounted > 0 {
        head["glyph"] = json!("pending");
    }
    Made { rows, head }
}

/// An axis's slug, as its key names it: "time to done" is time-to-done.
fn slug(axis: &Axis) -> String {
    axis.name.replace(' ', "-")
}

/// An axis's name as a row shows it, in Title Case: "Time to Done".
fn titled(name: &str) -> String {
    const SMALL: [&str; 6] = ["to", "of", "and", "a", "the", "in"];
    name.split(' ')
        .enumerate()
        .map(|(n, word)| {
            if n > 0 && SMALL.contains(&word) {
                return word.to_owned();
            }
            let mut letters = word.chars();
            letters.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(letters).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// How many of `readings` are out, of how many are read and shown.
fn tally<'a>(readings: impl Iterator<Item = &'a Reading>) -> (usize, usize) {
    readings.fold((0, 0), |(out, of), reading| {
        let read = reading.figure().is_some();
        (out + usize::from(reading.out()), of + usize::from(read))
    })
}

fn axis_row(axis: &Axis, words: &Words) -> Value {
    let (yours_out, yours) = tally(axis.readings.iter().filter(|r| r.his));
    let (ours_out, ours) = tally(axis.readings.iter().filter(|r| !r.his));
    let unread = yours + ours == 0;
    let (said, glyph) = if yours_out > 0 {
        let count = yours_out.to_string();
        (
            words.said("spec:axis", "out", &[("count", &count)]),
            "failed",
        )
    } else if unread {
        (words.said("spec:axis", "unread", &[]), "")
    } else if axis.judged() {
        (words.said("spec:axis", "in", &[]), "")
    } else if axis.standing() == Standing::Uncounted {
        let count = axis.uncounted().to_string();
        let fill = [("count", count.as_str())];
        (words.said("spec:axis", "uncounted", &fill), "pending")
    } else {
        (words.said("spec:axis", "stand-ins", &[]), "pending")
    };
    let of = |out: usize, of: usize| {
        let (out, of) = (out.to_string(), of.to_string());
        words.said("spec:axis:drawer", "of", &[("out", &out), ("of", &of)])
    };
    let name = titled(axis.name);
    let mut row = json!({
        "key": format!("row:{PLACE}:{}", slug(axis)),
        "thing": format!("axis:{}", slug(axis)),
        "place": PLACE,
        "kind": "axis",
        "depth": 0,
        "name": name,
        "side": [{"said": said}],
        "acts": [{"key": "verb:more", "step": "rows"}],
        "drawer": {
            "eyebrow": words.said("spec:axis:drawer", "eyebrow", &[("axis", axis.name)]),
            "title": name,
            "facts": [
                {"name": words.name("spec:yours-out"), "said": of(yours_out, yours)},
                {"name": words.name("spec:ours-out"), "said": of(ours_out, ours)},
            ],
        },
    });
    if !glyph.is_empty() {
        row["glyph"] = json!(glyph);
    }
    row
}

/// A figure as the nerd facts give it: to three places at most, trailing
/// zeros dropped, ungrouped, so 4.1402777 h reads 4.14 h.
fn raw(figure: f64, unit: &str) -> String {
    let fixed = format!("{figure:.3}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed}{unit}")
}

fn reading_row(
    axis: &Axis,
    n: usize,
    reading: &Reading,
    titles: &BTreeMap<String, String>,
    words: &Words,
) -> Value {
    let owner = titles
        .get(reading.owner)
        .cloned()
        .unwrap_or_else(|| words.said("spec:reading:owner", "untitled", &[]));
    let on = if reading.his { "yours" } else { "ours" };
    let mut facts = vec![json!({"name": words.name("spec:reading:owner"), "said": owner})];
    if !reading.from.is_empty() {
        facts.push(json!({"name": words.name("spec:reading:from"), "said": reading.from}));
    }
    facts.push(json!({
        "name": words.name("spec:reading:on"),
        "said": words.said("spec:reading:on", on, &[]),
    }));
    let mut nerd = vec![json!({"label": "owner", "value": reading.owner})];
    if let Some(figure) = reading.figure() {
        nerd.push(json!({"label": "figure", "value": raw(figure, reading.unit)}));
    }
    if let Some(Bar::AtMost(bar) | Bar::AtLeast(bar)) = reading.bar {
        nerd.push(json!({"label": "bar", "value": raw(bar, reading.unit)}));
    }
    let said = reading.words();
    let mut drawer = json!({
        "eyebrow": words.said("spec:axis:drawer", "eyebrow", &[("axis", axis.name)]),
        "title": said,
        "facts": facts,
        "nerd": nerd,
    });
    if let Some(detail) = &reading.detail {
        drawer["body"] = json!(detail);
    }
    let parent = format!("row:{PLACE}:{}", slug(axis));
    let mut row = json!({
        "key": format!("{parent}:{n}"),
        "thing": format!("axis:{}:{n}", slug(axis)),
        "place": PLACE,
        "kind": "reading",
        "parent": parent,
        "depth": 1,
        "name": said,
        // The owner is the note, which gives way before the name is cut,
        // rather than the side, whose last item never does: a quest's
        // whole title there cut the reading to a word (Y2YBTS's shots,
        // 2026-11-15). The drawer still names them.
        "note": owner,
        "owner": reading.owner,
        // Return copies the reading, to say to its owner, until the shell
        // opens the owner's quest (6632bb36); with no act the foot named
        // the reading's first word as its verb.
        "acts": [{"key": "verb:copy", "copy": said}],
        "drawer": drawer,
    });
    if reading.his && reading.out() {
        row["glyph"] = json!("failed");
    } else if !reading.his {
        row["glyph"] = json!("pending");
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::axes::words::tested as words;

    fn axes() -> Vec<Axis> {
        vec![
            Axis {
                name: "time to done",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("VM wait {}", Some(3.0), " min", "5FWIUS")
                        .bar(Bar::AtMost(2.0))
                        .from("the builders' queue"),
                    Reading::new("{} asks past their date", Some(2.0), "", "WCJQSG")
                        .bar(Bar::AtMost(0.0))
                        .from("the asks ledger")
                        .detail(Some("4 owners".into()))
                        .his(),
                ],
            },
            Axis {
                name: "scale",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("{} pi windows", Some(10.0), "", "OSPHT4")
                        .bar(Bar::AtMost(12.0))
                        .his(),
                ],
            },
            Axis {
                name: "security",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("{} holes", Some(1.0), "", "ISXEG8").bar(Bar::AtMost(0.0)),
                ],
            },
            Axis {
                name: "polish",
                findings: Vec::new(),
                readings: vec![Reading::new("{} slow keys", None, "", "Y2YBTS").his()],
            },
        ]
    }

    fn titles() -> BTreeMap<String, String> {
        BTreeMap::from([("WCJQSG".to_owned(), "Joel's Orchestration".to_owned())])
    }

    fn row<'a>(made: &'a Made, key: &str) -> &'a Value {
        made.rows
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("no row {key} among {:?}", made.rows))
    }

    #[test]
    fn the_headline_counts_only_his_readings_out() {
        let made = made(&axes(), &titles(), &words());
        assert_eq!(made.head["key"], "head:spec");
        assert_eq!(made.head["said"], "1 reading out of spec");
        assert_eq!(made.head["glyph"], "failed");
        assert!(
            made.head.get("hue").is_none(),
            "the headline's text takes no hue"
        );
    }

    #[test]
    fn the_headline_says_it_counts_readings_not_axes() {
        let mut axes = axes();
        axes[1].readings[0] = Reading::new("{} pi windows", Some(14.0), "", "OSPHT4")
            .bar(Bar::AtMost(12.0))
            .his();
        let made = made(&axes, &titles(), &words());
        assert_eq!(made.head["said"], "2 readings out of spec");
    }

    // With every one of his read: polish's, which has no figure, is left
    // out too, since a headline short of readings says that instead.
    #[test]
    fn a_spec_with_none_of_his_out_says_so_and_wears_no_mark() {
        let mut axes = axes();
        axes.retain(|axis| axis.name != "time to done" && axis.name != "polish");
        let made = made(&axes, &titles(), &words());
        assert_eq!(made.head["said"], "all in spec");
        assert!(
            made.head.get("glyph").is_none(),
            "no mark while none of his is out"
        );
    }

    // The headline says its count as a number too, so what reads it for
    // a judgement, as the agents' Health does, parses no words.
    #[test]
    fn the_headline_says_how_many_of_his_are_out_as_a_number() {
        let mut two = axes();
        two[1].readings[0] = Reading::new("{} pi windows", Some(14.0), "", "OSPHT4")
            .bar(Bar::AtMost(12.0))
            .his();
        let mut none = axes();
        none.retain(|axis| axis.name != "time to done");
        // Two of his out under the one axis are two, as readings are
        // counted and not axes.
        let mut both = axes();
        both[0].readings.push(
            Reading::new("{} asks nobody is on", Some(3.0), "", "WCJQSG")
                .bar(Bar::AtMost(0.0))
                .his(),
        );
        let out = |axes: &[Axis]| made(axes, &titles(), &words()).head["out"].clone();
        assert_eq!(
            [out(&axes()), out(&two), out(&none), out(&both)],
            [json!(1), json!(2), json!(0), json!(2)],
            "the headline didn't say how many of his readings are out as a number"
        );
    }

    // A headline says whether it is a reading at all, as data and in
    // its words: unread, with why, where none of his readings was read,
    // though a stand-in was, since nothing of his out is then no
    // judgement of his side and «all in spec» would say it were, and
    // with no count beside the word, a nothing out least of all; and
    // read, in so many words, where one of his was.
    #[test]
    fn the_headline_says_it_is_unread_where_none_of_his_was_read() {
        let mut unjudged = axes();
        unjudged.retain(|axis| axis.name == "security" || axis.name == "polish");
        let said = |axes: &[Axis]| {
            let head = made(axes, &titles(), &words()).head;
            ["unread", "why", "out", "read", "of", "said"].map(|fact| head[fact].clone())
        };
        let none = [
            true.into(),
            "none read".into(),
            Value::Null,
            Value::Null,
            Value::Null,
            "not read yet".into(),
        ];
        let one = [
            false.into(),
            Value::Null,
            1.into(),
            2.into(),
            3.into(),
            "1 reading out of spec".into(),
        ];
        assert_eq!(
            [said(&unjudged), said(&axes())],
            [none, one],
            "a headline with none of his readings read didn't say it is unread, or one read did"
        );
    }

    // A headline says how many of his readings stand behind its count,
    // of how many could: one of his whose source failed this time has no
    // figure and so isn't out, and without this the headline said none
    // out as a reading of now. One nothing counts yet could never be
    // read, so it is left out of how many could, and of how many are
    // out whatever figure it was given. A headline short of readings
    // with none out says so in its words, under the mark a stand-in
    // wears, where «all in spec» vouched for the ones not read.
    #[test]
    fn the_headline_says_how_many_of_his_were_read_of_how_many_could_be() {
        let mut lost = axes();
        lost[0].readings[1].now = None;
        let mut uncounted = axes();
        uncounted[3].readings[0] = Reading::new("{} surfaces", None, "", "Y2YBTS")
            .bar(Bar::AtMost(1.0))
            .uncounted("nothing counts this yet")
            .his();
        // Given a figure after it was said uncounted, it still has none.
        uncounted[3].readings[0].now = Some(9.0);
        let said = |axes: &[Axis]| {
            let head = made(axes, &titles(), &words()).head;
            ["out", "read", "of", "unread"].map(|fact| head[fact].clone())
        };
        let counts =
            |out: u64, read: u64, of: u64| [out.into(), read.into(), of.into(), json!(false)];
        assert_eq!(
            [said(&axes()), said(&lost), said(&uncounted)],
            [counts(1, 2, 3), counts(0, 1, 3), counts(1, 2, 2)],
            "the headline didn't say how many of his were read, of how many could be"
        );
        let short = made(&lost, &titles(), &words()).head;
        assert_eq!(
            (&short["said"], &short["glyph"]),
            (&json!("1 of 3 read, none out"), &json!("pending")),
            "a headline short of readings with none out said all is in spec"
        );
        assert_eq!(
            uncounted[3].readings[0].detail.as_deref(),
            Some("nothing counts this yet"),
            "a reading nothing counts yet didn't say so on its own page"
        );
        // Its rows go by the same: its axis isn't read by it, and its
        // own row shows no figure.
        let made = made(&uncounted, &titles(), &words());
        let own = row(&made, "row:spec:polish:0");
        let figures = own["drawer"]["nerd"].as_array().map(|nerd| {
            let figure = |fact: &&Value| fact["label"] == "figure";
            nerd.iter().filter(figure).count()
        });
        assert_eq!(
            (
                &row(&made, "row:spec:polish")["side"][0]["said"],
                figures,
                &own["glyph"]
            ),
            (&json!("not read yet"), Some(0), &Value::Null),
            "a reading nothing counts yet, given a figure, read its axis as in spec or \
             showed the figure on its own row"
        );
    }

    // A headline with none of his out and each of his that could be
    // read, read, says how many readings nothing counts yet, under the
    // mark a stand-in wears and as a number: «all in spec» over an
    // axis marked for one, Polish's today, vouched for a reading
    // nothing takes. With one out, or short of readings, it says that
    // as before, and the number still; with none uncounted it is «all
    // in spec» and bears no mark. One said unread says no such count.
    #[test]
    fn the_headline_says_how_many_readings_nothing_counts_yet() {
        let uncounted = || {
            Reading::new("{} surfaces", None, "", "Y2YBTS")
                .bar(Bar::AtMost(1.0))
                .uncounted("nothing counts this yet")
        };
        let read = |now: Option<f64>| {
            Reading::new("{} rough edges", now, "", "Y2YBTS")
                .bar(Bar::AtMost(1.0))
                .his()
        };
        let his = |now: f64| read(Some(now));
        let under = |readings: Vec<Reading>| {
            let mut axes = axes();
            axes.retain(|axis| axis.name != "time to done");
            axes[2].readings = readings;
            let head = made(&axes, &titles(), &words()).head;
            ["said", "glyph", "uncounted", "out"].map(|fact| head[fact].clone())
        };
        let says = |said: &str, glyph: Value, uncounted: u64, out: u64| {
            [json!(said), glyph, json!(uncounted), json!(out)]
        };
        let pending = || json!("pending");
        assert_eq!(
            [
                under(vec![his(0.0), uncounted().his()]),
                under(vec![his(0.0), uncounted().his(), uncounted()]),
                under(vec![his(2.0), uncounted().his()]),
                under(vec![his(0.0), read(None), uncounted().his()]),
                under(vec![his(0.0)]),
            ],
            [
                says("all counted in spec, 1 not counted yet", pending(), 1, 0),
                says("all counted in spec, 2 not counted yet", pending(), 2, 0),
                says("1 reading out of spec", json!("failed"), 1, 1),
                says("2 of 3 read, none out", pending(), 1, 0),
                says("all in spec", Value::Null, 0, 0),
            ],
            "a headline over readings nothing counts yet said all is in spec, or didn't \
             say how many as a number, or one over none said some"
        );
        let mut unjudged = axes();
        unjudged.retain(|axis| axis.name == "security");
        unjudged[0].readings.push(uncounted().his());
        assert_eq!(
            made(&unjudged, &titles(), &words()).head.get("uncounted"),
            None,
            "a headline said unread kept a count of what nothing counts yet"
        );
    }

    // An axis is said in spec only when every reading under it says so:
    // one nothing counts yet, beside one of his read and in spec, keeps
    // its axis marked, as one of his whose source failed does, and the
    // headline, which counts neither among those read, says how many
    // aren't counted where it would say all is in spec. Its words say how
    // many readings nothing counts, where every reading that can be
    // counted is his and in spec: of stand-ins they speak only where a
    // stand-in or one of his unread is under it, as they did of every
    // marked axis before the launcher's words had these.
    #[test]
    fn an_axis_with_readings_nothing_counts_says_how_many_and_is_marked() {
        let uncounted = || {
            Reading::new("{} surfaces", None, "", "Y2YBTS")
                .bar(Bar::AtMost(1.0))
                .uncounted("nothing counts this yet")
                .his()
        };
        let his = |now: Option<f64>| {
            Reading::new("{} rough edges", now, "", "Y2YBTS")
                .bar(Bar::AtMost(1.0))
                .his()
        };
        let ours = Reading::new("{} ghosts", Some(0.0), "", "85PKB2").bar(Bar::AtMost(0.0));
        let under = |readings: Vec<Reading>| {
            let mut axes = axes();
            axes.retain(|axis| axis.name != "time to done");
            axes[2].readings = readings;
            let made = made(&axes, &titles(), &words());
            let polish = row(&made, "row:spec:polish");
            (
                polish["side"][0]["said"].clone(),
                polish["glyph"].clone(),
                made.head["said"].clone(),
            )
        };
        let marked = |said: &str, head: &str| (json!(said), json!("pending"), json!(head));
        assert_eq!(
            [
                under(vec![uncounted(), his(Some(0.0))]),
                under(vec![his(Some(0.0)), uncounted(), uncounted()]),
                under(vec![his(None), his(Some(0.0))]),
                under(vec![his(Some(0.0)), his(None), uncounted()]),
                under(vec![ours, uncounted()]),
            ],
            [
                marked(
                    "1 not counted yet",
                    "all counted in spec, 1 not counted yet",
                ),
                marked(
                    "2 not counted yet",
                    "all counted in spec, 2 not counted yet",
                ),
                marked("read on stand-ins", "2 of 3 read, none out"),
                marked("read on stand-ins", "2 of 3 read, none out"),
                marked(
                    "read on stand-ins",
                    "all counted in spec, 1 not counted yet",
                ),
            ],
            "an axis holding readings nothing counts yet didn't say how many beside all \
             else of his in spec, or spoke of them where a stand-in or one of his \
             unread is under it, or bore no mark"
        );
        assert_eq!(
            under(vec![his(Some(2.0)), uncounted()]).0,
            json!("1 out"),
            "one of his out beside a reading nothing counts yet wasn't said out"
        );
    }

    #[test]
    fn each_axis_says_where_it_stands_marking_only_his_out() {
        let made = made(&axes(), &titles(), &words());
        let standing = |key: &str| {
            let row = row(&made, key);
            (row["side"][0]["said"].clone(), row["glyph"].clone())
        };
        assert_eq!(
            standing("row:spec:time-to-done"),
            (json!("1 out"), json!("failed"))
        );
        assert_eq!(standing("row:spec:scale"), (json!("in spec"), Value::Null));
        assert_eq!(
            standing("row:spec:security"),
            (json!("read on stand-ins"), json!("pending"))
        );
        assert_eq!(
            standing("row:spec:polish"),
            (json!("not read yet"), Value::Null)
        );
        assert_eq!(row(&made, "row:spec:time-to-done")["name"], "Time to Done");
    }

    #[test]
    fn an_axis_drawer_counts_his_and_ours_apart() {
        let made = made(&axes(), &titles(), &words());
        let drawer = &row(&made, "row:spec:time-to-done")["drawer"];
        assert_eq!(drawer["eyebrow"], "from cadence · time to done");
        assert_eq!(
            drawer["facts"],
            json!([
                {"name": "Your Use Out", "said": "1 of 1"},
                {"name": "Stand-ins Out", "said": "1 of 1"},
            ])
        );
    }

    #[test]
    fn his_readings_come_first_under_their_axis_keeping_their_keys() {
        let made = made(&axes(), &titles(), &words());
        let keys: Vec<&str> = made.rows.iter().filter_map(|r| r["key"].as_str()).collect();
        assert_eq!(
            keys[..3],
            [
                "row:spec:time-to-done",
                "row:spec:time-to-done:1",
                "row:spec:time-to-done:0"
            ]
        );
        let his = row(&made, "row:spec:time-to-done:1");
        assert_eq!(his["parent"], "row:spec:time-to-done");
        assert_eq!(his["depth"], 1);
        assert_eq!(his["name"], "2 asks past their date, at most 0");
        assert_eq!(his["glyph"], "failed");
        assert_eq!(row(&made, "row:spec:time-to-done:0")["glyph"], "pending");
    }

    #[test]
    fn a_reading_serves_its_owner_by_address_and_names_their_quest() {
        let made = made(&axes(), &titles(), &words());
        let his = row(&made, "row:spec:time-to-done:1");
        assert_eq!(his["owner"], "WCJQSG");
        assert_eq!(his["note"], "Joel's Orchestration");
        assert!(
            his.get("side").is_none(),
            "the owner gives way before the name"
        );
        assert_eq!(
            his["acts"],
            json!([{"key": "verb:copy", "copy": "2 asks past their date, at most 0"}]),
            "Return copies the reading"
        );
        assert_eq!(
            his["drawer"]["facts"],
            json!([
                {"name": "Owner", "said": "Joel's Orchestration"},
                {"name": "Read From", "said": "the asks ledger"},
                {"name": "Read On", "said": "your own use"},
            ])
        );
        assert_eq!(his["drawer"]["body"], "4 owners");
        assert_eq!(raw(4.140_277_7, " h"), "4.14 h");
        assert_eq!(raw(20.0, " min"), "20 min");
        let untitled = row(&made, "row:spec:time-to-done:0");
        assert_eq!(untitled["note"], "a session with no hypha");
        assert_eq!(
            untitled["drawer"]["facts"][0]["said"],
            "a session with no hypha"
        );
        assert_eq!(untitled["drawer"]["facts"][2]["said"], "a stand-in");
        assert_eq!(
            untitled["owner"], "5FWIUS",
            "Return still finds it by address"
        );
    }
}
