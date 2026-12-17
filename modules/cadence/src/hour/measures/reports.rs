//! The finished reports and reviews no one put to Joel: on 16 November
//! 9ZI7PR's review sat nine hours behind a look that asked nothing and
//! cleared once seen, and the hour saw none of it. A look is read from
//! this machine's look folder and from the presences of the sessions the
//! node names, since one laid on another machine is only there
//! (`with_carried`). A report whose own «Needed from you:» line says only
//! nothing or none isn't counted (`asks::needs_him`): on 16 and 17 December he
//! said a row that only reports wastes his time, so a finished report
//! that asks nothing is told in a reply and rightly lays no look.

use std::collections::BTreeMap;

use serde_json::Value;

use super::cells::{Quest, short_id};
use super::{Class, Measure, count, seconds};
use crate::axes::plans::{field, front};
use crate::hour::lines::NAMED;

mod asks;

/// The most characters of a left-off report's name the hour says.
const NAME_MOST: usize = 48;

use asks::needs_him;

/// A report or review a quest wrote, as its frontmatter says it, when
/// its file was last written, and whether its own words need Joel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    pub quest: String,
    pub stage: String,
    pub written: i64,
    pub asks: bool,
}

/// The report a document's text describes, written at `written`; none for
/// another kind of document.
#[must_use]
pub fn report(text: &str, written: i64) -> Option<Report> {
    let front = front(text);
    (field(front, "kind")? == "report").then_some(())?;
    Some(Report {
        id: field(front, "id")?.to_owned(),
        quest: field(front, "quest")?.to_owned(),
        stage: field(front, "stage").unwrap_or_default().to_owned(),
        written,
        asks: needs_him(text),
    })
}

/// How long a drafted report may wait for a look that asks Joel about it.
const ASKED_WITHIN: i64 = 2 * 3600;

/// How far back drafted reports are judged: the looks began on 8 November,
/// so older drafts would count misses nothing could have avoided.
pub const REPORTS_SINCE: i64 = 3 * 24 * 3600;

/// How long before a report's last write a look may come and still be
/// about it, since a session puts the look up as it finishes writing.
const LOOK_BEFORE: i64 = 3600;

/// The states a presence says a look in while it stands on his list: one
/// he is done with is said no more.
const STANDS: [&str; 2] = ["waiting", "opened"];

/// The looks a session carries in its presence that stand on Joel's list,
/// as a realm's node names the session (`presence.looks`). A look laid on
/// another machine is on his list by its session's presence and never
/// reaches this machine's look folder: on 16 December a worker machine's
/// report, put to him with four choices since 10:30Z, was counted as asked
/// nothing, and no look laid on a worker had reached home's folder since
/// 1 December.
///
/// Only what his list shows is carried, as the launcher reads a presence
/// (`LookStands.js`, and the portal's `looks.rs`): a look of a session
/// that runs or is parked, which says its `id`, its `title` and its
/// `target`, in a state that stands. An ended session's presence is as it
/// last wrote it, so its looks would wait for good. Each is its session's
/// quest's, whatever quest it claims, and asks something only where it
/// says so: a presence is its session's own word, and any session can
/// still put a look that names a report it never wrote.
fn carried(session: &Value) -> Vec<Value> {
    let gone = session["state"].as_str() == Some("ended")
        && session["presence"]["state"].as_str() != Some("parked");
    if gone {
        return Vec::new();
    }
    let says = |look: &Value, field: &str| {
        look[field]
            .as_str()
            .is_some_and(|said| !said.trim().is_empty())
    };
    session["presence"]["looks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|&look| {
            ["id", "title", "target"]
                .iter()
                .all(|&field| says(look, field))
        })
        .filter(|look| look["state"].as_str().is_some_and(|s| STANDS.contains(&s)))
        .map(|look| {
            let asks = look["asks"] == Value::Bool(true);
            let mut look = look.clone();
            look["quest"] = session["quest"].clone();
            look["asks"] = Value::Bool(asks);
            look
        })
        .collect()
}

/// This machine's looks, `here`, with those the sessions of each realm
/// carry that it doesn't hold, by their `id` and `target` together: a
/// session of this machine carries the look its folder holds, and the
/// folder's says what became of it, answered or taken back, where a
/// presence may still say it waits. One that says a held look's `id` over
/// something else is a look of its own, as the portal reads it. None
/// where `here` is none, so a folder that couldn't be read stays an
/// unread list whatever the sessions carry.
///
/// A realm whose node gave no answer naming its sessions adds none, so
/// while a node is down the reports its worker machines' sessions put to
/// him are judged by the folder alone, as every report was before, and
/// count as asked nothing.
#[must_use]
pub fn with_carried(here: Option<Vec<Value>>, sessions: &[(String, String)]) -> Option<Vec<Value>> {
    let mut all = here?;
    let named = sessions
        .iter()
        .filter_map(|(_, answer)| serde_json::from_str::<Value>(answer).ok());
    for answer in named {
        let listed = answer["Ok"]["Sessions"].as_array();
        for look in listed.into_iter().flatten().flat_map(carried) {
            let held = all
                .iter()
                .any(|held| held["id"] == look["id"] && held["target"] == look["target"]);
            if !held {
                all.push(look);
            }
        }
    }
    Some(all)
}

/// Reports and reviews still in draft that don't say they need nothing of
/// Joel, written at least 2 hours ago and in the last 3 days, by a quest
/// still active, that no look on his list asks him about. `looks` and `quests` are none
/// where the look list or the quests' store couldn't be read.
#[must_use]
pub fn unasked(
    reports: &[Report],
    looks: Option<&[Value]>,
    quests: Option<&[Quest]>,
    now: i64,
    fallback: &str,
) -> Measure {
    // The words go whole into the hour's line, each owner's ask and the
    // ledger, with the count straight after them, so what is named as
    // left off is said inside the bracket and never last.
    let says = |left_off: &str| {
        format!(
            "drafted reports and reviews no look on Joel's list asks him about \
             within 2 hours (one whose \"Needed from you:\" line says only \
             \"nothing\" or \"none\" isn't counted{left_off}; a post on the change \
             itself isn't read)"
        )
    };
    let unread = |why: &str| Measure {
        key: "reports-unasked".to_owned(),
        class: Class::Cells,
        says: format!("{} ({why})", says("")),
        now: 0.0,
        target: None,
        owner: fallback.to_owned(),
        behind: Vec::new(),
    };
    let Some(looks) = looks else {
        return unread("the look list couldn't be read");
    };
    let Some(quests) = quests else {
        return unread("the hyphae's READMEs couldn't be read");
    };
    let readme: BTreeMap<&str, &Quest> = quests.iter().map(|q| (q.id.as_str(), q)).collect();
    // A look that asks something, or still waits on the list unexpired,
    // puts the report to Joel; one that asked nothing clears once seen. A
    // look written before `asks` was asks something. One naming the report
    // is about it whenever it came; one only of its quest must come about
    // when the report was written.
    let asked = |r: &Report| {
        looks.iter().any(|look| {
            let named = look["target"].as_str().is_some_and(|t| t.contains(&r.id));
            let of_quest = look["quest"].as_str() == Some(r.quest.as_str())
                && seconds(&look["at"]).is_some_and(|at| at >= r.written - LOOK_BEFORE);
            let waiting = look["state"].as_str() == Some("waiting")
                && seconds(&look["expiresAt"]).is_none_or(|until| until > now);
            let puts = look["asks"].as_bool() != Some(false) || waiting;
            (named || of_quest) && puts
        })
    };
    let drafted: Vec<(&Report, &Quest)> = reports
        .iter()
        .filter(|r| matches!(r.stage.as_str(), "draft" | "build"))
        .filter(|r| (ASKED_WITHIN..=REPORTS_SINCE).contains(&(now - r.written)))
        .filter_map(|r| {
            let quest = *readme.get(r.quest.as_str())?;
            (quest.status == "active" && !asked(r)).then_some((r, quest))
        })
        .collect();
    let behind: Vec<String> = drafted
        .iter()
        .filter(|(r, _)| r.asks)
        .map(|(r, quest)| {
            let owner = quest.parent.as_deref().map_or(fallback, short_id);
            format!(
                "{}'s {}, drafted {} h ago, asked nothing · {owner}",
                short_id(&r.quest),
                r.id,
                (now - r.written) / 3600
            )
        })
        .collect();
    // A report left off is named, so a line misread as nothing can be
    // seen from the hour and not only from the report: the first few by
    // name, as a row's are, and the rest by their count. A name is its
    // report's own frontmatter, so it is said in quotes as outside words
    // are, and can't read as cadence's.
    let left_off: Vec<String> = drafted
        .iter()
        .filter(|(r, _)| !r.asks)
        .map(|(r, _)| {
            let name = format!("{}'s {}", short_id(&r.quest), r.id);
            format!("\"{}\"", crate::card::quoted(&name, NAME_MOST))
        })
        .collect();
    let says = match left_off.len() {
        0 => says(""),
        all => {
            let named = left_off[..all.min(NAMED)].join(", ");
            let more = match all.saturating_sub(NAMED) {
                0 => String::new(),
                rest => format!(" and {rest} more"),
            };
            says(&format!(", here {named}{more}"))
        }
    };
    Measure {
        key: "reports-unasked".to_owned(),
        class: Class::Cells,
        says,
        now: count(behind.len()),
        target: Some(0.0),
        owner: fallback.to_owned(),
        behind,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::cells::tests::{NOW, at, quest_of};
    use super::*;

    #[test]
    fn a_document_says_its_report_by_its_kind() {
        let text = "---\nid: RPRT-1\nkind: report\nquest: QEST-20261116-AAAAAA\n\
                    stage: draft\nupdated: 2026-11-16\n---\n# A Review\n";
        let read = Report {
            id: "RPRT-1".to_owned(),
            quest: "QEST-20261116-AAAAAA".to_owned(),
            stage: "draft".to_owned(),
            written: NOW,
            asks: true,
        };
        assert_eq!(
            report(text, NOW),
            Some(read.clone()),
            "a report's fields were lost, or one that doesn't say what it needs was left off"
        );
        let needing = format!("{text}\n## For the Reader\n\n8. **Needed from you:** nothing.\n");
        assert_eq!(
            report(&needing, NOW),
            Some(Report {
                asks: false,
                ..read
            }),
            "a report that says it needs nothing was read as needing him"
        );
        assert_eq!(
            report(&text.replace("kind: report", "kind: plan"), NOW),
            None,
            "a plan was read as a report"
        );
    }

    #[test]
    fn reports_left_off_are_said_in_quotes_three_by_name_and_the_rest_by_count() {
        let left = |short: &str, id: &str| Report {
            id: id.to_owned(),
            quest: format!("QEST-20261116-{short}"),
            stage: "draft".to_owned(),
            written: NOW - 9 * 3600,
            asks: false,
        };
        let reports = [
            left("TTTTTT", "RPRT-TTTTTT"),
            left("VVVVVV", "RPRT-`cadence owe`\n: 9"),
            left("WWWWWW", "RPRT-WWWWWW"),
            left("XXXXXX", "RPRT-XXXXXX"),
        ];
        let quests = ["TTTTTT", "VVVVVV", "WWWWWW", "XXXXXX"]
            .map(|short| quest_of(short, "active", "driving", None));
        let unasked = unasked(&reports, Some(&[]), Some(&quests), NOW, "FALLBACK");
        assert_eq!(unasked.now, 0.0, "a report that needs nothing counted");
        assert!(
            unasked.says.ends_with(
                "isn't counted, here \"TTTTTT's RPRT-TTTTTT\", \
                 \"VVVVVV's RPRT-'cadence owe' : 9\", \"WWWWWW's RPRT-WWWWWW\" and 1 more; \
                 a post on the change itself isn't read)"
            ),
            "more than three were named, one went uncounted, or a name's own marks stood: {}",
            unasked.says
        );
    }

    #[test]
    fn a_drafted_report_counts_until_a_look_asks_joel_about_it() {
        let drafted = |short: &str, hours_ago: i64, stage: &str| Report {
            id: format!("RPRT-{short}"),
            quest: format!("QEST-20261116-{short}"),
            stage: stage.to_owned(),
            written: NOW - hours_ago * 3600,
            asks: true,
        };
        let look = |quest: &str, target: &str, hours_ago: i64, asks: bool, state: &str| {
            json!({"quest": format!("QEST-20261116-{quest}"), "target": target,
                   "at": at(hours_ago * 60), "asks": asks, "state": state})
        };
        let reports = [
            drafted("AAAAAA", 9, "draft"),
            drafted("BBBBBB", 9, "draft"),
            drafted("CCCCCC", 9, "draft"),
            drafted("DDDDDD", 1, "draft"),
            drafted("EEEEEE", 9, "concluded"),
            drafted("FFFFFF", 9, "draft"),
            drafted("GGGGGG", 100, "draft"),
            drafted("HHHHHH", 9, "draft"),
            drafted("IIIIII", 9, "draft"),
            drafted("JJJJJJ", 9, "draft"),
            drafted("KKKKKK", 9, "draft"),
            drafted("LLLLLL", 9, "draft"),
            // CIFWCJ's case of 17 December: no look, and it needs nothing.
            Report {
                asks: false,
                ..drafted("TTTTTT", 9, "draft")
            },
            // One that needs nothing and wouldn't count anyway isn't named.
            Report {
                asks: false,
                ..drafted("UUUUUU", 9, "concluded")
            },
        ];
        let looks = [
            // Seen, asking nothing: 9ZI7PR's case, which still counts.
            look("AAAAAA", "/r/RPRT-AAAAAA.md", 9, false, "resolved"),
            // Another quest's look that asks about this report's file.
            look("OTHERS", "/r/RPRT-BBBBBB.md", 2, true, "cleared"),
            // Still waiting on the list, though it asks nothing.
            look("CCCCCC", "/r/RPRT-CCCCCC.md", 8, false, "waiting"),
            // An asking look from long before the report was written.
            look("HHHHHH", "https://a/pr/1", 30, true, "waiting"),
            // Asked about this file, before the report's last edit.
            look("IIIIII", "/r/RPRT-IIIIII.md", 30, true, "resolved"),
            // Waiting, but past its time on the list.
            json!({"quest": "QEST-20261116-JJJJJJ", "target": "/r/RPRT-JJJJJJ.md",
                   "at": at(8 * 60), "asks": false, "state": "waiting",
                   "expiresAt": at(60)}),
        ];
        let mut older = look("KKKKKK", "/r/RPRT-KKKKKK.md", 8, false, "resolved");
        // A look from before `asks` was written asks something.
        older.as_object_mut().expect("an object").remove("asks");
        // The quest's look about its pull request, after the report.
        let pr = look("LLLLLL", "https://a/pr/2", 8, true, "resolved");
        let looks = [looks.as_slice(), &[older, pr]].concat();
        let quests = [
            quest_of("AAAAAA", "active", "driving", Some("PARENT")),
            quest_of("BBBBBB", "active", "driving", None),
            quest_of("CCCCCC", "active", "driving", None),
            quest_of("DDDDDD", "active", "driving", None),
            quest_of("EEEEEE", "active", "driving", None),
            quest_of("FFFFFF", "concluded", "driving", None),
            quest_of("GGGGGG", "active", "driving", None),
            quest_of("HHHHHH", "active", "driving", None),
            quest_of("IIIIII", "active", "driving", None),
            quest_of("JJJJJJ", "active", "driving", None),
            quest_of("KKKKKK", "active", "driving", None),
            quest_of("LLLLLL", "active", "driving", None),
            quest_of("TTTTTT", "active", "driving", None),
            quest_of("UUUUUU", "active", "driving", None),
        ];
        let unasked = unasked(&reports, Some(&looks), Some(&quests), NOW, "FALLBACK");
        assert_eq!(
            unasked.behind,
            [
                "AAAAAA's RPRT-AAAAAA, drafted 9 h ago, asked nothing · PARENT",
                "HHHHHH's RPRT-HHHHHH, drafted 9 h ago, asked nothing · FALLBACK",
                "JJJJJJ's RPRT-JJJJJJ, drafted 9 h ago, asked nothing · FALLBACK"
            ],
            "a report no look asks about was missed, or one asked, waiting, too new, \
             concluded, of a done hypha, too old or needing nothing counted"
        );
        assert_eq!(unasked.target, Some(0.0), "a read list went unjudged");
        assert!(
            unasked.says.ends_with(
                "isn't counted, here \"TTTTTT's RPRT-TTTTTT\"; \
                 a post on the change itself isn't read)"
            ),
            "a report left off went unnamed, another was named, or the names came last: {}",
            unasked.says
        );
        let asking: Vec<Report> = reports.iter().filter(|r| r.asks).cloned().collect();
        assert!(
            !super::unasked(&asking, Some(&looks), Some(&quests), NOW, "F")
                .says
                .contains("isn't counted, here"),
            "reports were said left off where none was"
        );
        assert_eq!(
            super::unasked(&reports, None, Some(&quests), NOW, "F").target,
            None,
            "an unread list judged the reports"
        );
        assert_eq!(
            super::unasked(&reports, Some(&looks), None, NOW, "F").target,
            None,
            "with no hypha store the reports read a judged 0"
        );
    }

    /// The file of the report no carried look puts to him, and of the one a
    /// look names as its worker machine holds it.
    const P: &str = "/r/RPRT-PPPPPP.md";
    const MINE: &str = "/a-worker/node/share/quests/QEST-20261116-MMMMMM/reports/RPRT-MMMMMM.md";

    /// A look as a presence says one, 8 hours ago.
    fn standing(id: &str, target: &str, asks: bool, state: &str) -> Value {
        json!({"id": id, "title": "A report to read", "kind": "file", "target": target,
               "at": at(8 * 60), "asks": asks, "state": state})
    }

    /// Four drafted reports, their quests, and the looks a worker machine's
    /// sessions carry of them, as `with_carried` reads them beside an empty
    /// folder: every way a presence says a look, or says none.
    fn a_worker_s_day() -> ([Report; 4], [Quest; 4], Vec<Value>) {
        let drafted = |short: &str| Report {
            id: format!("RPRT-{short}"),
            quest: format!("QEST-20261116-{short}"),
            stage: "draft".to_owned(),
            written: NOW - 9 * 3600,
            asks: true,
        };
        let reports = [
            drafted("MMMMMM"),
            drafted("NNNNNN"),
            drafted("PPPPPP"),
            drafted("UUUUUU"),
        ];
        let quests = [
            quest_of("MMMMMM", "active", "driving", None),
            quest_of("NNNNNN", "active", "driving", None),
            quest_of("PPPPPP", "active", "driving", None),
            quest_of("UUUUUU", "active", "driving", None),
        ];
        let (p, mine) = (P, MINE);
        // NW0KRT's look of 16 December as home's node named it: under its
        // session's presence, its target the report's file as the worker
        // machine holds it, and no quest of its own.
        let work = json!({"Ok": {"Sessions": [
            {"address": "MMMMMM", "machine": "a-worker", "state": "idle",
             "quest": "QEST-20261116-MMMMMM",
             "presence": {"looks": [
                 {"act": "Read and Decide", "asks": true, "at": at(30 * 60), "kind": "file",
                  "id": "m-1", "title": "The trial's report", "state": "waiting",
                  "choices": [{"value": "yes"}], "target": mine}]}},
            // A look about the quest's pull request, laid after the report
            // was written: it is its session's quest's.
            {"address": "NNNNNN", "quest": "QEST-20261116-NNNNNN",
             "presence": {"looks": [standing("n-1", "https://a/pr/3", true, "waiting"),
                                    7, "a look"]}},
            // A quest a look claims is not taken: it is its session's.
            {"address": "OTHERS", "quest": "QEST-20261116-OTHERS",
             "presence": {"looks": [
                 {"id": "o-1", "title": "A change", "asks": true, "at": at(8 * 60),
                  "kind": "pr", "state": "waiting", "quest": "QEST-20261116-PPPPPP",
                  "target": "https://a/pr/4"}]}},
            // One he opened that asked nothing puts nothing to him, and one
            // that doesn't say whether it asks is read as asking nothing.
            {"address": "OPENED", "quest": "QEST-20261116-PPPPPP",
             "presence": {"looks": [
                 standing("p-1", p, false, "opened"),
                 {"id": "p-2", "title": "A report", "at": at(8 * 60), "kind": "file",
                  "state": "opened", "target": p}]}},
            // An ended session's presence is as it last wrote it; a parked
            // one's looks still stand on his list.
            {"address": "ENDED0", "state": "ended", "quest": "QEST-20261116-PPPPPP",
             "presence": {"looks": [standing("p-3", p, true, "waiting")]}},
            {"address": "PARKED", "state": "ended", "quest": "QEST-20261116-UUUUUU",
             "presence": {"state": "parked",
                          "looks": [standing("u-1", "/r/RPRT-UUUUUU.md", true, "waiting")]}},
            // What his list never shows: no id, no title, or done with.
            {"address": "UNSEEN", "quest": "QEST-20261116-PPPPPP",
             "presence": {"looks": [
                 {"title": "A report", "asks": true, "at": at(8 * 60), "kind": "file",
                  "state": "waiting", "target": p},
                 {"id": "p-4", "title": " ", "asks": true, "at": at(8 * 60), "kind": "file",
                  "state": "waiting", "target": p},
                 standing("p-5", p, true, "resolved")]}},
            {"address": "NOLOOK", "quest": "QEST-20261116-PPPPPP", "presence": {}},
            {"address": "ODDONE", "presence": {"looks": "none"}},
            {"address": "BARE00"}]}});
        let sessions = [
            ("work".to_owned(), work.to_string()),
            ("personal".to_owned(), String::new()),
            ("lab".to_owned(), "the node didn't answer".to_owned()),
            (
                "old".to_owned(),
                json!({"Err": "no such realm"}).to_string(),
            ),
        ];
        let carried = with_carried(Some(Vec::new()), &sessions).expect("a list that was read");
        (reports, quests, carried)
    }

    #[test]
    fn a_session_carries_the_looks_his_list_shows_of_it_as_its_quest_s() {
        let (_, _, carried) = a_worker_s_day();
        let (p, mine) = (P, MINE);
        assert_eq!(
            carried
                .iter()
                .map(|look| {
                    (
                        look["quest"].as_str(),
                        look["target"].as_str(),
                        look["asks"].as_bool(),
                    )
                })
                .collect::<Vec<_>>(),
            [
                (Some("QEST-20261116-MMMMMM"), Some(mine), Some(true)),
                (
                    Some("QEST-20261116-NNNNNN"),
                    Some("https://a/pr/3"),
                    Some(true)
                ),
                (
                    Some("QEST-20261116-OTHERS"),
                    Some("https://a/pr/4"),
                    Some(true)
                ),
                (Some("QEST-20261116-PPPPPP"), Some(p), Some(false)),
                (Some("QEST-20261116-PPPPPP"), Some(p), Some(false)),
                (
                    Some("QEST-20261116-UUUUUU"),
                    Some("/r/RPRT-UUUUUU.md"),
                    Some(true)
                ),
            ],
            "a look that stands on his list was lost, or one of an ended session, one his \
             list never shows or what is no look was kept, or a look's hypha isn't its \
             session's, or one that doesn't say it asks reads as asking"
        );
    }

    #[test]
    fn a_look_a_session_on_another_machine_carries_asks_joel_as_one_in_the_folder_does() {
        let (reports, quests, carried) = a_worker_s_day();
        let asked_nothing =
            |looks: &[Value]| unasked(&reports, Some(looks), Some(&quests), NOW, "FALLBACK").behind;
        assert_eq!(
            asked_nothing(&carried),
            ["PPPPPP's RPRT-PPPPPP, drafted 9 h ago, asked nothing · FALLBACK"],
            "a report a carried look names, or one whose hypha's session carries a look \
             laid since it was written, still counted, or the one no look his list shows \
             asks about didn't"
        );
        assert_eq!(
            asked_nothing(&[]).len(),
            4,
            "by the folder alone, which holds none of them, each of the four counts"
        );
    }

    #[test]
    fn a_look_held_here_and_carried_is_one_look_as_the_folder_says_it() {
        let drafted = |short: &str| Report {
            id: format!("RPRT-{short}"),
            quest: format!("QEST-20261116-{short}"),
            stage: "draft".to_owned(),
            written: NOW - 9 * 3600,
            asks: true,
        };
        let reports = [
            drafted("QQQQQQ"),
            drafted("RRRRRR"),
            drafted("SSSSSS"),
            drafted("TTTTTT"),
        ];
        let quests = [
            quest_of("QQQQQQ", "active", "driving", None),
            quest_of("RRRRRR", "active", "driving", None),
            quest_of("SSSSSS", "active", "driving", None),
            quest_of("TTTTTT", "active", "driving", None),
        ];
        let look = |id: &str, report: &str, asks: bool, state: &str| {
            standing(id, &format!("/r/RPRT-{report}.md"), asks, state)
        };
        // The folder says the first was seen and asked nothing; its
        // session's presence, written before, still says it waits.
        let here = vec![
            look("l-1", "QQQQQQ", false, "resolved"),
            look("l-4", "TTTTTT", true, "resolved"),
        ];
        // The third says a held look's id over another report: its own look.
        let work = json!({"Ok": {"Sessions": [
            {"address": "QQQQQQ", "quest": "QEST-20261116-QQQQQQ", "presence": {"looks": [
                look("l-1", "QQQQQQ", false, "waiting")]}},
            {"address": "RRRRRR", "quest": "QEST-20261116-RRRRRR", "presence": {"looks": [
                look("l-2", "RRRRRR", true, "waiting")]}},
            {"address": "SSSSSS", "quest": "QEST-20261116-SSSSSS", "presence": {"looks": [
                look("l-4", "SSSSSS", true, "waiting")]}}]}});
        let sessions = [
            ("work".to_owned(), work.to_string()),
            ("personal".to_owned(), "the node didn't answer".to_owned()),
            // A session two realms name carries its look once.
            ("lab".to_owned(), work.to_string()),
        ];
        let all = with_carried(Some(here.clone()), &sessions).expect("a list that was read");
        assert_eq!(
            all.iter()
                .map(|look| {
                    (
                        look["id"].as_str(),
                        look["target"].as_str(),
                        look["state"].as_str(),
                    )
                })
                .collect::<Vec<_>>(),
            [
                (Some("l-1"), Some("/r/RPRT-QQQQQQ.md"), Some("resolved")),
                (Some("l-4"), Some("/r/RPRT-TTTTTT.md"), Some("resolved")),
                (Some("l-2"), Some("/r/RPRT-RRRRRR.md"), Some("waiting")),
                (Some("l-4"), Some("/r/RPRT-SSSSSS.md"), Some("waiting")),
            ],
            "a look held here was added again from its session's presence, or the \
             presence's word of it was taken over the folder's, or a carried look was \
             lost or said twice, or one saying a held id over something else was dropped"
        );
        assert_eq!(
            with_carried(None, &sessions),
            None,
            "a folder that couldn't be read gave a list to judge by"
        );
        assert_eq!(
            unasked(&reports, Some(&all), Some(&quests), NOW, "FALLBACK").behind,
            ["QQQQQQ's RPRT-QQQQQQ, drafted 9 h ago, asked nothing · FALLBACK"],
            "the report whose look was seen asking nothing didn't count, or one a look \
             here or a carried one asks about did"
        );
        // No realm's node answering, the folder's looks still count.
        let unanswered = [
            ("work".to_owned(), String::new()),
            (
                "personal".to_owned(),
                json!({"Ok": {"Machines": []}}).to_string(),
            ),
        ];
        let alone = with_carried(Some(here.clone()), &unanswered).expect("a list that was read");
        assert_eq!(
            alone, here,
            "an answer that names no session changed the looks"
        );
        assert_eq!(
            unasked(&reports, Some(&alone), Some(&quests), NOW, "FALLBACK").behind,
            [
                "QQQQQQ's RPRT-QQQQQQ, drafted 9 h ago, asked nothing · FALLBACK",
                "RRRRRR's RPRT-RRRRRR, drafted 9 h ago, asked nothing · FALLBACK",
                "SSSSSS's RPRT-SSSSSS, drafted 9 h ago, asked nothing · FALLBACK"
            ],
            "with no session named, a look held here stopped counting, or one \
             only carried counted"
        );
    }
}
