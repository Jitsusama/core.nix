//! `cadence axes`: the ten axes Joel holds the machine to (resources,
//! time to done, quality, collaboration, security, organization, scale,
//! polish, responsiveness and his stress), each read now against its bar, so he sees in
//! one page which are out of spec and who has each. `cadence axes <axis>`
//! steps into one and says where each reading comes from.
//!
//! Every reading is a script's, from a record the machine already keeps
//! (readings.rs): cadence's card and day, the daily measure, the journal,
//! the mesh, the notices and niri. No model runs, and the page draws in
//! under a second. A reading nothing measures yet says so and names its
//! owner, rather than leave the axis looking fine. Only a reading taken
//! from Joel's side (his key, his screen, his time) can show an axis in
//! spec: one read from ours is a stand-in, and an axis read on one is
//! marked not judged, since what we measure is what we fix. The bars are first
//! guesses from docs/delivery.md and the research behind this view
//! (RSCH-20261111-I1QC91); they only ever tighten.

mod asked;
mod counted;
mod faults;
mod kept;
pub mod landings;
mod launcher;
mod measure;
mod messages;
mod network;
mod open;
pub(crate) mod plans;
mod readings;
pub(crate) mod repository;
mod responds;
pub mod review;
mod served;
mod spec;
mod words;

use std::fmt::Write;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use terminal_kit::ink::Pen;
use terminal_kit::{Exit, Failure};

use crate::{failed, folders, now_ms, wrongly};
use readings::{gather, read};

/// `cadence axes [AXIS | --served WORDS | --asked WORDS [--rank RANK]...]`:
/// prints the ten axes, or the one named, or Spec's rows (spec.rs), or
/// Asked For's (asked.rs), drawn with the kit's `pen`.
pub fn run(mut args: impl Iterator<Item = String>, pen: &Pen) -> Result<(), Failure> {
    let asked = args.next();
    if asked.as_deref() == Some("--served") {
        return spec::run(args);
    }
    if asked.as_deref() == Some("--asked") {
        return asked::run(args);
    }
    // No axis's name opens with a dash, so a word that does is a flag
    // another command takes: refused here, it never reads as an axis
    // nobody has.
    if let Some(flag) = asked.as_deref().filter(|word| word.starts_with('-')) {
        return Err(wrongly("axes", format!("{flag} isn't a flag it takes")));
    }
    if args.next().is_some() {
        return Err(wrongly("axes", "cadence axes takes one axis at most"));
    }
    let (_, state_home, folder) = folders().map_err(failed)?;
    let now = now_ms() / 1000;
    let mut axes = read(&gather(&folder, &state_home, now));
    let sep = format!(" {} ", pen.mark("separator"));
    open::attach(&mut axes, &open::gather(&folder), now, &sep);
    let zoned = Timestamp::from_second(now).map(|t| t.to_zoned(TimeZone::system()));
    let read_at = zoned
        .as_ref()
        .map(|z| format!("read {}", z.strftime("%H:%M")))
        .unwrap_or_default();
    match asked {
        None => {
            let day = zoned
                .map(|z| z.strftime("%A %-d %B").to_string())
                .unwrap_or_default();
            let heading = format!("{day} {} {read_at}", pen.mark("separator"));
            print!("{}", page(&axes, &heading, pen));
        }
        Some(asked) => {
            let Some(one) = find(&axes, &asked) else {
                let names: Vec<&str> = axes.iter().map(|a| a.name).collect();
                return Err(Failure::new(Exit::NotFound, format!("no axis is {asked}"))
                    .because(format!("the axes are {}", names.join(", ")))
                    .try_this("cadence axes"));
            };
            print!("{}", axis_page(one, &read_at, pen));
        }
    }
    Ok(())
}

/// Where a reading's bar is: a figure past it is out of spec.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bar {
    AtMost(f64),
    AtLeast(f64),
}

/// One figure an axis is judged by.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// What it is, with `{}` where its figure goes: "{} pi windows".
    pub says: &'static str,
    /// The figure, or none when nothing measures it yet.
    pub now: Option<f64>,
    /// What it's counted in: "%", " min", "", or "$", which goes before.
    pub unit: &'static str,
    pub bar: Option<Bar>,
    /// The mesh address that owns its bar and its fix.
    pub owner: &'static str,
    /// What more there is to say of it, on the axis's own page.
    pub detail: Option<String>,
    /// Where it's read from, so it can be read again by hand.
    pub from: &'static str,
    /// Whether it's read from Joel's side rather than from what we built.
    pub his: bool,
    /// Why its figure is held back, when its sources disagree on it.
    pub held: Option<&'static str>,
    /// Whether nothing counts it yet: it has no figure and no source
    /// that could fail, so it isn't one of his that could have been read.
    pub uncounted: bool,
}

impl Reading {
    fn new(says: &'static str, now: Option<f64>, unit: &'static str, owner: &'static str) -> Self {
        Self {
            says,
            now,
            unit,
            bar: None,
            owner,
            detail: None,
            from: "",
            his: false,
            held: None,
            uncounted: false,
        }
    }

    /// A reading nothing counts yet, its own page saying `why`. It has
    /// no figure whatever it was or comes to be given ([`Self::figure`]),
    /// so it is never out.
    fn uncounted(mut self, why: &str) -> Self {
        self.uncounted = true;
        self.now = None;
        self.detail = Some(why.to_owned());
        self
    }

    fn his(mut self) -> Self {
        self.his = true;
        self
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "nothing is held today; kept so a figure whose sources disagree is \
                      held back rather than shown, as no spend figure reaches Joel until \
                      QCXZEB agrees it"
        )
    )]
    fn held(mut self, why: &'static str) -> Self {
        self.held = Some(why);
        self
    }

    /// The figure as it may be shown: none while it's held back, and
    /// none of one nothing counts yet.
    fn figure(&self) -> Option<f64> {
        self.now.filter(|_| self.held.is_none() && !self.uncounted)
    }

    /// Whether it can say its axis is in spec: read, shown, and from his
    /// side.
    fn judges(&self) -> bool {
        self.his && self.figure().is_some()
    }

    fn bar(mut self, bar: Bar) -> Self {
        self.bar = Some(bar);
        self
    }

    fn from(mut self, from: &'static str) -> Self {
        self.from = from;
        self
    }

    fn detail(mut self, detail: Option<String>) -> Self {
        self.detail = detail;
        self
    }

    /// Whether its figure is past its bar; a reading with no figure, a
    /// held one or no bar is never out.
    #[must_use]
    pub fn out(&self) -> bool {
        match (self.figure(), self.bar) {
            (Some(now), Some(Bar::AtMost(bar))) => now > bar,
            (Some(now), Some(Bar::AtLeast(bar))) => now < bar,
            _ => false,
        }
    }

    /// The reading as a line says it: "85 pi windows, at most 12".
    #[must_use]
    pub fn words(&self) -> String {
        let Some(now) = self.figure() else {
            let named = self.says.replace(" {}", "").replace("{} ", "");
            let why = if self.held.is_some() {
                "not agreed yet"
            } else {
                "no reading yet"
            };
            return format!("{named}: {why}");
        };
        let says = if (now - 1.0).abs() < f64::EPSILON && self.unit.is_empty() {
            one(self.says)
        } else {
            self.says.to_owned()
        };
        let said = says.replacen("{}", &self.finely(now), 1);
        match self.bar {
            Some(Bar::AtMost(bar)) => format!("{said}, at most {}", shown(bar, self.unit)),
            Some(Bar::AtLeast(bar)) => format!("{said}, at least {}", shown(bar, self.unit)),
            None => said,
        }
    }
}

impl Reading {
    /// The figure as `shown` says it, unless that rounds it onto its bar
    /// though it isn't there: then with as many decimals as tell them
    /// apart, up to six, so a figure marked out never reads as the bar.
    /// A whole bar is said with no decimals and a small figure with one,
    /// so they are told apart by what each says, not by its letters:
    /// «0.0 min» is «0 min».
    fn finely(&self, now: f64) -> String {
        let plain = shown(now, self.unit);
        let Some(Bar::AtMost(bar) | Bar::AtLeast(bar)) = self.bar else {
            return plain;
        };
        let places = usize::from(now.abs() < 10.0 && now.fract() != 0.0);
        let reads_as_bar = plain == shown(bar, self.unit)
            || format!("{now:.places$}")
                .parse::<f64>()
                .is_ok_and(|said| (said - bar).abs() < f64::EPSILON);
        if !reads_as_bar || (now - bar).abs() < f64::EPSILON {
            return plain;
        }
        let unit = self.unit;
        (1..=6)
            .map(|places| format!("{now:.places$}"))
            .find(|fine| {
                fine.parse::<f64>()
                    .is_ok_and(|f| (f - bar).abs() >= f64::EPSILON)
            })
            .map_or(plain, |fine| match unit {
                "$" => format!("${fine}"),
                _ => format!("{fine}{unit}"),
            })
    }
}

/// One of the ten axes and what it's read by.
#[derive(Debug, Clone, PartialEq)]
pub struct Axis {
    pub name: &'static str,
    pub readings: Vec<Reading>,
    /// What the daily run found worse on it and hasn't seen fixed.
    pub findings: Vec<open::Open>,
}

/// Where an axis stands: past a bar, in spec on his side's readings
/// alone, read only on stand-ins or in part, or not read at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    Out,
    InSpec,
    StandIn,
    Unread,
}

impl Axis {
    fn out(&self) -> Vec<&Reading> {
        self.readings.iter().filter(|r| r.out()).collect()
    }

    fn standing(&self) -> Standing {
        if self.readings.iter().any(Reading::out) {
            Standing::Out
        } else if self.readings.iter().all(|r| r.figure().is_none()) {
            Standing::Unread
        } else if self.judged() {
            Standing::InSpec
        } else {
            Standing::StandIn
        }
    }

    /// Whether every reading says the axis is in spec. One nothing
    /// counts yet says nothing, so it keeps its axis from in spec, as
    /// one of his whose source failed does: a reading nothing measures
    /// doesn't leave its axis looking fine. For an hour (core#11453) it
    /// was left out, as the headline leaves it out of how many could be
    /// read, and polish, whose design reading nothing counts, said in
    /// spec on the launcher's miss rate alone (round 000385, F14). An
    /// axis with nothing read is asked before this, and is unread.
    fn judged(&self) -> bool {
        self.readings.iter().all(Reading::judges)
    }
}

/// A count's words for one of it: the first plural among the three words
/// after its figure goes singular, so "{} core changes" says "1 core
/// change" and "{} crashes" says "1 crash". Words with no plural there,
/// like "{} a day", stay as they are.
fn one(says: &str) -> String {
    let Some((before, after)) = says.split_once("{}") else {
        return says.to_owned();
    };
    let mut words: Vec<String> = after.split(' ').map(str::to_owned).collect();
    if let Some(word) = words
        .iter_mut()
        .skip(1)
        .take(3)
        .find(|w| w.len() > 2 && w.ends_with('s'))
    {
        let cut = if ["ches", "shes", "sses", "xes"]
            .iter()
            .any(|end| word.ends_with(end))
        {
            2
        } else {
            1
        };
        word.truncate(word.len() - cut);
    }
    format!("{before}{{}}{}", words.join(" "))
}

/// A figure as a line says it: whole from ten, else to one place, with
/// thousands set apart.
#[must_use]
pub fn shown(x: f64, unit: &str) -> String {
    let number = if x.abs() >= 10.0 || x.fract() == 0.0 {
        let whole = format!("{:.0}", x.abs());
        let mut grouped = String::new();
        for (at, digit) in whole.chars().enumerate() {
            if at > 0 && (whole.len() - at) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        format!("{}{grouped}", if x < 0.0 { "-" } else { "" })
    } else {
        format!("{x:.1}")
    };
    if unit == "$" {
        format!("${number}")
    } else {
        format!("{number}{unit}")
    }
}

/// The marks a page draws: an axis out of spec takes the failed mark in
/// the theme's alert, and one not yet judged from his side the pending
/// mark, both as the kit's pen draws them on this terminal.
fn marks(pen: &Pen) -> (String, String) {
    (
        pen.role("alert", pen.mark("failed")),
        pen.mark("pending").to_owned(),
    )
}

/// The axis `asked` names, by the start of its name: `time` is time to
/// done.
#[must_use]
pub fn find<'a>(axes: &'a [Axis], asked: &str) -> Option<&'a Axis> {
    let asked = asked.to_lowercase();
    axes.iter()
        .find(|a| !asked.is_empty() && a.name.starts_with(&asked))
}

/// The page of all ten: each axis's one line, marked when out of spec,
/// saying its first reading out with its owner; marked pending when it's
/// read only on stand-ins or in part, saying so; else its first reading.
#[must_use]
pub fn page(axes: &[Axis], heading: &str, pen: &Pen) -> String {
    let sep = format!(" {} ", pen.mark("separator"));
    let (failed, pending) = marks(pen);
    let width = axes.iter().map(|a| a.name.len()).max().unwrap_or(0);
    let mut out = format!("axes{sep}{heading}\n\n");
    for axis in axes {
        let off = axis.out();
        let shown = axis.readings.iter().find(|r| r.figure().is_some());
        let (mark, said) = match (axis.standing(), off.first(), shown) {
            (Standing::Out, Some(first), _) => {
                let more = match off.len() {
                    1 => String::new(),
                    n => format!("{sep}{} more out", n - 1),
                };
                (
                    failed.clone(),
                    format!("{}{sep}{}{more}", first.words(), first.owner),
                )
            }
            (Standing::InSpec, _, Some(first)) => (" ".to_owned(), first.words()),
            (Standing::StandIn, _, Some(first)) => {
                let why = if first.his {
                    let unread = axis.readings.iter().filter(|r| !r.judges()).count();
                    format!("{unread} more not read from your side")
                } else {
                    "read on a stand-in".to_owned()
                };
                (pending.clone(), format!("{}{sep}{why}", first.words()))
            }
            _ => {
                let first = axis.readings.first();
                let said = match first.and_then(|r| r.held) {
                    Some(_) => "not agreed yet",
                    None => "no reading yet",
                };
                let owner = first.map_or("", |r| r.owner);
                (pending.clone(), format!("{said}{sep}{owner}"))
            }
        };
        let findings = match axis.findings.len() {
            0 => String::new(),
            1 => format!("{sep}1 finding open"),
            n => format!("{sep}{n} findings open"),
        };
        let _ = writeln!(out, "{mark} {:width$}  {said}{findings}", axis.name);
    }
    let tally = |standing: Standing| axes.iter().filter(|a| a.standing() == standing).count();
    let _ = write!(
        out,
        "\n{} of {} out of spec",
        tally(Standing::Out),
        axes.len()
    );
    for (standing, said) in [
        (Standing::InSpec, "in spec"),
        (Standing::StandIn, "read on a stand-in"),
        (Standing::Unread, "not read yet"),
    ] {
        let n = tally(standing);
        if n > 0 {
            let _ = write!(out, "{sep}{n} {said}");
        }
    }
    let _ = writeln!(out, "{sep}cadence axes <axis> steps into one");
    out
}

/// One axis's page: every reading, marked when out of spec, with its
/// owner, what more there is to say and where it's read from.
#[must_use]
pub fn axis_page(axis: &Axis, heading: &str, pen: &Pen) -> String {
    let sep = format!(" {} ", pen.mark("separator"));
    let (failed, pending) = marks(pen);
    let mut out = format!("{}{sep}{heading}\n\n", axis.name);
    for reading in &axis.readings {
        let mark = if reading.out() {
            failed.clone()
        } else if reading.judges() {
            " ".to_owned()
        } else {
            pending.clone()
        };
        let _ = writeln!(out, "{mark} {}{sep}{}", reading.words(), reading.owner);
        // A held figure's detail says it too, so only why it's held shows.
        let detail = reading
            .held
            .map_or_else(|| reading.detail.clone(), |why| Some(why.into()));
        let side = (!reading.his && reading.figure().is_some())
            .then(|| "a stand-in, read from our side rather than yours".to_owned());
        let more: Vec<String> = detail
            .into_iter()
            .chain(side)
            .chain((!reading.from.is_empty()).then(|| format!("from {}", reading.from)))
            .collect();
        if !more.is_empty() {
            let _ = writeln!(out, "    {}", more.join(&sep));
        }
    }
    if !axis.findings.is_empty() {
        out.push_str("\nfound worse and not yet fixed\n");
    }
    for finding in &axis.findings {
        let mark = if finding.late {
            failed.clone()
        } else {
            pending.clone()
        };
        let _ = writeln!(out, "{mark} {}", finding.said);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::readings::Sources;
    use super::*;
    use terminal_kit::ink::Ink;

    #[test]
    fn figures_are_said_plainly() {
        assert_eq!(shown(7293.0, "$"), "$7,293");
        assert_eq!(shown(1_234_567.0, ""), "1,234,567");
        assert_eq!(shown(0.9, " min"), "0.9 min");
        assert_eq!(shown(56.4, "%"), "56%");
        assert_eq!(shown(3.0, ""), "3");
        let unread = Reading::new("turns making one tool call {}", None, "%", "QCXZEB");
        assert_eq!(unread.words(), "turns making one tool call: no reading yet");
    }

    #[test]
    fn a_reading_says_what_it_is_and_where_from_naming_no_session() {
        let axes = read(&Sources::default());
        let readings: Vec<&Reading> = axes.iter().flat_map(|a| &a.readings).collect();
        let owners: std::collections::BTreeSet<&str> = readings
            .iter()
            .map(|r| r.owner)
            .filter(|o| !o.is_empty())
            .collect();
        let named: Vec<String> = readings
            .iter()
            .flat_map(|r| {
                owners
                    .iter()
                    .filter(|o| r.says.contains(*o) || r.from.contains(*o))
                    .map(|o| format!("{} names {o}", r.says))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            named.is_empty(),
            "a session's address is in Joel's words, where the owner's title belongs: {named:?}"
        );
    }

    #[test]
    fn a_count_of_one_says_its_thing_once() {
        let said = |says, n: f64| Reading::new(says, Some(n), "", "WCJQSG").words();
        assert_eq!(
            said("{} quests worked on with no live plan", 1.0),
            "1 quest worked on with no live plan"
        );
        assert_eq!(said("{} crashes over the day", 1.0), "1 crash over the day");
        assert_eq!(
            said("{} core changes reached you", 1.0),
            "1 core change reached you"
        );
        assert_eq!(
            said("{} machine-wide out-of-memory kills", 1.0),
            "1 machine-wide out-of-memory kill"
        );
        assert_eq!(said("{} a day", 1.0), "1 a day");
        assert_eq!(
            said("{} crashes over the day", 2.0),
            "2 crashes over the day"
        );
        let share = Reading::new("{} of notices cleared", Some(1.0), "%", "2RCBOJ");
        assert_eq!(share.words(), "1% of notices cleared");
    }

    #[test]
    fn a_figure_just_past_its_bar_is_said_finely_enough_to_show_it() {
        let said = |now: f64, bar| {
            Reading::new("merge to on {}", Some(now), " min", "80ECO2")
                .bar(bar)
                .words()
        };
        assert_eq!(
            said(18.1, Bar::AtMost(18.0)),
            "merge to on 18.1 min, at most 18 min"
        );
        assert_eq!(
            said(17.96, Bar::AtLeast(18.0)),
            "merge to on 17.96 min, at least 18 min"
        );
        assert_eq!(
            said(18.0, Bar::AtMost(18.0)),
            "merge to on 18 min, at most 18 min"
        );
        assert_eq!(
            said(26.6, Bar::AtMost(18.0)),
            "merge to on 27 min, at most 18 min"
        );
    }

    /// On 13 December the Spec page said «time lost to pi in the day's
    /// worst moments 0.0 min, at most 0 min» and marked it out: under
    /// three seconds lost, said to one place, read as none lost.
    #[test]
    fn a_figure_past_a_whole_bar_never_reads_as_that_bar() {
        let lost = |now: f64| {
            Reading::new(
                "time lost to pi in the day's worst moments {}",
                Some(now),
                " min",
                "85PKB2",
            )
            .bar(Bar::AtMost(0.0))
        };
        assert!(lost(0.04).out(), "a little lost wasn't read as out of spec");
        for (now, said) in [
            (0.04, "0.04 min"),
            (0.004, "0.004 min"),
            (0.000_04, "0.00004 min"),
            (0.0, "0 min"),
            (0.06, "0.1 min"),
            (1.3, "1.3 min"),
        ] {
            assert_eq!(
                lost(now).words(),
                format!("time lost to pi in the day's worst moments {said}, at most 0 min"),
                "{now} minutes lost was said as its bar, or not as plainly as it can be"
            );
        }
    }

    #[test]
    fn an_axis_is_found_by_the_start_of_its_name() {
        let axes = read(&Sources::default());
        let found = |asked: &str| find(&axes, asked).map(|a| a.name);
        assert_eq!(found("time"), Some("time to done"));
        assert_eq!(found("Scale"), Some("scale"));
        assert_eq!(found(""), None);
        assert_eq!(found("nope"), None);
    }

    fn axes() -> Vec<Axis> {
        vec![
            Axis {
                name: "scale",
                findings: vec![open::Open {
                    late: true,
                    said: "ghosts rose · 85PKB2 · found 2026-11-11 · its owner not on it".into(),
                }],
                readings: vec![
                    Reading::new("{} pi windows", Some(85.0), "", "OSPHT4")
                        .bar(Bar::AtMost(12.0))
                        .from("niri's windows")
                        .his(),
                    Reading::new("{} ghosts", Some(3.0), "", "85PKB2").bar(Bar::AtMost(0.0)),
                ],
            },
            Axis {
                name: "time to done",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("VM wait {}", Some(0.4), " min", "5FWIUS")
                        .bar(Bar::AtMost(2.0))
                        .detail(Some("71 runs".into())),
                ],
            },
            Axis {
                name: "security",
                findings: Vec::new(),
                readings: vec![Reading::new("{} musts not on it", None, "", "ISXEG8")],
            },
            Axis {
                name: "polish",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("{} slow keys", Some(0.0), "", "Y2YBTS")
                        .bar(Bar::AtMost(0.0))
                        .his(),
                ],
            },
            Axis {
                name: "stress",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("{} asks waiting", Some(0.0), "", "WCJQSG")
                        .bar(Bar::AtMost(0.0))
                        .his(),
                    Reading::new("{} complaints", None, "%", crate::KEEPER).his(),
                ],
            },
            Axis {
                name: "resources",
                findings: Vec::new(),
                readings: vec![
                    Reading::new("{} a day", Some(9000.0), "$", "QCXZEB")
                        .bar(Bar::AtMost(1.0))
                        .detail(Some("yesterday $9,000".into()))
                        .held("its sources disagree"),
                ],
            },
        ]
    }

    #[test]
    fn the_page_marks_each_axis_out_and_names_its_owner() {
        let page = page(&axes(), "Wednesday 11 November · read 19:45", &Pen::plain());
        assert_eq!(
            page,
            "axes · Wednesday 11 November · read 19:45

✕ scale         85 pi windows, at most 12 · OSPHT4 · 1 more out · 1 finding open
◇ time to done  VM wait 0.4 min, at most 2 min · read on a stand-in
◇ security      no reading yet · ISXEG8
  polish        0 slow keys, at most 0
◇ stress        0 asks waiting, at most 0 · 1 more not read from your side
◇ resources     not agreed yet · QCXZEB

1 of 6 out of spec · 1 in spec · 2 read on a stand-in · 2 not read yet · cadence axes <axis> steps into one
"
        );
    }

    #[test]
    fn an_axis_page_says_every_reading_and_where_it_comes_from() {
        let axes = axes();
        assert_eq!(
            axis_page(&axes[0], "read 19:45", &Pen::plain()),
            "scale · read 19:45

✕ 85 pi windows, at most 12 · OSPHT4
    from niri's windows
✕ 3 ghosts, at most 0 · 85PKB2
    a stand-in, read from our side rather than yours

found worse and not yet fixed
✕ ghosts rose · 85PKB2 · found 2026-11-11 · its owner not on it
"
        );
        assert_eq!(
            axis_page(&axes[5], "read 19:45", &Pen::plain()),
            "resources · read 19:45

◇ a day: not agreed yet · QCXZEB
    its sources disagree
",
            "a held figure showed on its axis's page"
        );
        assert_eq!(
            axis_page(&axes[2], "read 19:45", &Pen::plain()),
            "security · read 19:45

◇ musts not on it: no reading yet · ISXEG8
"
        );
    }

    #[test]
    fn the_failed_mark_takes_the_slot_holding_the_alert_colour() {
        // The one theme cadence's tests name colours in, kept in a file of
        // its own since its colours are what's tested, not a look.
        let theme: serde_json::Value = serde_json::from_str(include_str!("../tests/theme.json"))
            .expect("the test theme reads");
        let axes = axes();
        let inked = axis_page(
            &axes[0],
            "read 19:45",
            &Pen::new(Ink::sixteen(), Some(&theme)),
        );
        // Its alert is nearest bright red's pigment, not red's slot.
        assert!(
            inked.starts_with("scale · read 19:45\n\n\u{1b}[91mx\u{1b}[0m 85 pi windows"),
            "the failed mark isn't the theme's, in its alert's slot:\n{inked:?}"
        );
        let plain = axis_page(
            &axes[0],
            "read 19:45",
            &Pen::new(Ink::plain(), Some(&theme)),
        );
        assert!(
            plain.contains("\nx 85 pi windows"),
            "a pipe's failed mark is inked:\n{plain:?}"
        );
    }
}
