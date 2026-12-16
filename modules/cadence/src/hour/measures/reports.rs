//! The finished reports and reviews no one put to Joel: on 16 November
//! 9ZI7PR's review sat nine hours behind a look that asked nothing and
//! cleared once seen, and the hour saw none of it. A look is read from
//! this machine's look folder and from the presences of the sessions the
//! node names, since one laid on another machine is only there
//! (`with_carried`).

use std::collections::BTreeMap;

use serde_json::Value;

use super::cells::{Quest, short_id};
use super::{Class, Measure, count, seconds};
use crate::axes::plans::{field, front};

/// A report or review a quest wrote, as its frontmatter says it, and when
/// its file was last written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    pub quest: String,
    pub stage: String,
    pub written: i64,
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

/// The looks sessions carry in their presences, as each realm's node
/// names its sessions (`{"Ok": {"Sessions": [...]}}`, each with its
/// `presence.looks`), each given its session's quest where it names none.
/// A look laid on another machine is on Joel's list by its session's
/// presence and never reaches this machine's look folder: on 16 December
/// a worker machine's report, put to him with four choices since 10:30Z,
/// was counted as asked nothing, and no look laid on a worker had reached
/// home's folder since 1 December. A realm whose node gave no such answer
/// carries none, so its sessions' reports are judged by the folder alone,
/// as every report was before.
fn carried_looks(sessions: &[(String, String)]) -> Vec<Value> {
    sessions
        .iter()
        .filter_map(|(_, answer)| serde_json::from_str::<Value>(answer).ok())
        .flat_map(|answer| {
            let all = answer["Ok"]["Sessions"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            all.into_iter().flat_map(|session| {
                let quest = session["quest"].clone();
                let looks = session["presence"]["looks"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                looks
                    .into_iter()
                    .filter(Value::is_object)
                    .map(move |mut look| {
                        if look["quest"].is_null() {
                            look["quest"] = quest.clone();
                        }
                        look
                    })
            })
        })
        .collect()
}

/// This machine's looks, `here`, with those the sessions carry that it
/// doesn't hold, by their `id`: a session of this machine carries the look
/// its folder holds, and the folder's says what became of it, answered or
/// taken back, where a presence may still say it waits. A carried look
/// with no `id` is added, as nothing says it is one held here.
#[must_use]
pub fn with_carried(mut here: Vec<Value>, sessions: &[(String, String)]) -> Vec<Value> {
    let carried: Vec<Value> = carried_looks(sessions)
        .into_iter()
        .filter(|look| {
            look["id"]
                .as_str()
                .is_none_or(|id| !here.iter().any(|held| held["id"].as_str() == Some(id)))
        })
        .collect();
    here.extend(carried);
    here
}

/// Reports and reviews still in draft, written at least 2 hours ago and in
/// the last 3 days, by a quest still active, that no look on Joel's list
/// asks him about. `looks` and `quests` are none where the look list or
/// the quests' store couldn't be read.
#[must_use]
pub fn unasked(
    reports: &[Report],
    looks: Option<&[Value]>,
    quests: Option<&[Quest]>,
    now: i64,
    fallback: &str,
) -> Measure {
    let says = "drafted reports and reviews no look on Joel's list asks him about \
                within 2 hours (a post on the change itself isn't read)";
    let unread = |why: &str| Measure {
        key: "reports-unasked".to_owned(),
        class: Class::Cells,
        says: format!("{says} ({why})"),
        now: 0.0,
        target: None,
        owner: fallback.to_owned(),
        behind: Vec::new(),
    };
    let Some(looks) = looks else {
        return unread("the look list couldn't be read");
    };
    let Some(quests) = quests else {
        return unread("the quests' READMEs couldn't be read");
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
    let behind: Vec<String> = reports
        .iter()
        .filter(|r| matches!(r.stage.as_str(), "draft" | "build"))
        .filter(|r| (ASKED_WITHIN..=REPORTS_SINCE).contains(&(now - r.written)))
        .filter_map(|r| {
            let quest = readme.get(r.quest.as_str())?;
            (quest.status == "active" && !asked(r)).then(|| {
                let owner = quest.parent.as_deref().map_or(fallback, short_id);
                format!(
                    "{}'s {}, drafted {} h ago, asked nothing · {owner}",
                    short_id(&r.quest),
                    r.id,
                    (now - r.written) / 3600
                )
            })
        })
        .collect();
    Measure {
        key: "reports-unasked".to_owned(),
        class: Class::Cells,
        says: says.to_owned(),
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
        assert_eq!(
            report(text, NOW),
            Some(Report {
                id: "RPRT-1".to_owned(),
                quest: "QEST-20261116-AAAAAA".to_owned(),
                stage: "draft".to_owned(),
                written: NOW,
            }),
            "a report's fields were lost"
        );
        assert_eq!(
            report(&text.replace("kind: report", "kind: plan"), NOW),
            None,
            "a plan was read as a report"
        );
    }

    #[test]
    fn a_drafted_report_counts_until_a_look_asks_joel_about_it() {
        let drafted = |short: &str, hours_ago: i64, stage: &str| Report {
            id: format!("RPRT-{short}"),
            quest: format!("QEST-20261116-{short}"),
            stage: stage.to_owned(),
            written: NOW - hours_ago * 3600,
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
             concluded, of a done quest or too old counted"
        );
        assert_eq!(unasked.target, Some(0.0), "a read list went unjudged");
        assert_eq!(
            super::unasked(&reports, None, Some(&quests), NOW, "F").target,
            None,
            "an unread list judged the reports"
        );
        assert_eq!(
            super::unasked(&reports, Some(&looks), None, NOW, "F").target,
            None,
            "with no quest store the reports read a judged 0"
        );
    }

    #[test]
    fn a_look_a_session_on_another_machine_carries_asks_joel_as_one_in_the_folder_does() {
        let drafted = |short: &str| Report {
            id: format!("RPRT-{short}"),
            quest: format!("QEST-20261116-{short}"),
            stage: "draft".to_owned(),
            written: NOW - 9 * 3600,
        };
        let reports = [drafted("MMMMMM"), drafted("NNNNNN"), drafted("PPPPPP")];
        let quests = [
            quest_of("MMMMMM", "active", "driving", None),
            quest_of("NNNNNN", "active", "driving", None),
            quest_of("PPPPPP", "active", "driving", None),
        ];
        // NW0KRT's look of 16 December as home's node named it: under its
        // session's presence, its target the report's file as the worker
        // machine holds it, and no quest of its own.
        let work = json!({"Ok": {"Sessions": [
            {"address": "MMMMMM", "machine": "a-worker", "quest": "QEST-20261116-MMMMMM",
             "presence": {"looks": [
                 {"act": "Read and Decide", "asks": true, "at": at(30 * 60), "kind": "file",
                  "state": "waiting", "choices": [{"value": "yes"}],
                  "target": "/world/node/share/quests/QEST-20261116-MMMMMM/reports/RPRT-MMMMMM.md"}]}},
            // A look about the quest's pull request, laid after the report
            // was written: it is its session's quest's.
            {"address": "NNNNNN", "quest": "QEST-20261116-NNNNNN",
             "presence": {"looks": [
                 {"asks": true, "at": at(8 * 60), "kind": "pr", "state": "waiting",
                  "target": "https://a/pr/3"},
                 7, "a look"]}},
            // One that names a quest keeps it, whatever its session's is.
            {"address": "OTHERS", "quest": "QEST-20261116-PPPPPP",
             "presence": {"looks": [
                 {"asks": true, "at": at(8 * 60), "kind": "pr", "state": "waiting",
                  "quest": "QEST-20261116-OTHERS", "target": "https://a/pr/4"}]}},
            // One that asked nothing and was seen puts nothing to him,
            // carried or held here.
            {"address": "SEENIT", "quest": "QEST-20261116-PPPPPP",
             "presence": {"looks": [
                 {"asks": false, "at": at(8 * 60), "kind": "file", "state": "resolved",
                  "target": "/r/RPRT-PPPPPP.md"}]}},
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
        let carried = carried_looks(&sessions);
        assert_eq!(
            carried
                .iter()
                .map(|look| (look["quest"].as_str(), look["target"].as_str()))
                .collect::<Vec<_>>(),
            [
                (
                    Some("QEST-20261116-MMMMMM"),
                    Some("/world/node/share/quests/QEST-20261116-MMMMMM/reports/RPRT-MMMMMM.md")
                ),
                (Some("QEST-20261116-NNNNNN"), Some("https://a/pr/3")),
                (Some("QEST-20261116-OTHERS"), Some("https://a/pr/4")),
                (Some("QEST-20261116-PPPPPP"), Some("/r/RPRT-PPPPPP.md")),
            ],
            "a carried look was lost, one that is no look was kept, or a look's quest \
             isn't its own where it names one and its session's where it names none"
        );
        let asked_nothing =
            |looks: &[Value]| unasked(&reports, Some(looks), Some(&quests), NOW, "FALLBACK").behind;
        assert_eq!(
            asked_nothing(&carried),
            ["PPPPPP's RPRT-PPPPPP, drafted 9 h ago, asked nothing · FALLBACK"],
            "a report a carried look names, or one whose quest's session carries a look \
             laid since it was written, still counted, or the one whose only look asked \
             nothing and was seen didn't"
        );
        assert_eq!(
            asked_nothing(&[]).len(),
            3,
            "by the folder alone, which holds none of them, each of the three counts"
        );
    }

    #[test]
    fn a_look_held_here_and_carried_is_one_look_as_the_folder_says_it() {
        let drafted = |short: &str| Report {
            id: format!("RPRT-{short}"),
            quest: format!("QEST-20261116-{short}"),
            stage: "draft".to_owned(),
            written: NOW - 9 * 3600,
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
        let look = |id: Option<&str>, report: &str, asks: bool, state: &str| {
            let mut said = json!({"target": format!("/r/RPRT-{report}.md"), "at": at(8 * 60),
                                  "asks": asks, "state": state});
            if let Some(id) = id {
                said["id"] = json!(id);
            }
            said
        };
        // The folder says the first was seen and asked nothing; its
        // session's presence, written before, still says it waits.
        let here = vec![
            look(Some("l-1"), "QQQQQQ", false, "resolved"),
            look(Some("l-4"), "TTTTTT", true, "resolved"),
        ];
        let work = json!({"Ok": {"Sessions": [
            {"address": "QQQQQQ", "quest": "QEST-20261116-QQQQQQ", "presence": {"looks": [
                look(Some("l-1"), "QQQQQQ", false, "waiting")]}},
            {"address": "RRRRRR", "quest": "QEST-20261116-RRRRRR", "presence": {"looks": [
                look(Some("l-2"), "RRRRRR", true, "waiting")]}},
            {"address": "SSSSSS", "quest": "QEST-20261116-SSSSSS", "presence": {"looks": [
                look(None, "SSSSSS", true, "waiting")]}}]}});
        let sessions = [
            ("work".to_owned(), work.to_string()),
            ("personal".to_owned(), "the node didn't answer".to_owned()),
        ];
        let all = with_carried(here.clone(), &sessions);
        assert_eq!(
            all.iter()
                .map(|look| (look["id"].as_str(), look["state"].as_str()))
                .collect::<Vec<_>>(),
            [
                (Some("l-1"), Some("resolved")),
                (Some("l-4"), Some("resolved")),
                (Some("l-2"), Some("waiting")),
                (None, Some("waiting")),
            ],
            "a look held here was added again from its session's presence, or the \
             presence's word of it was taken over the folder's, or a carried look was lost"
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
        let alone = with_carried(here.clone(), &unanswered);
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
