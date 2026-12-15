//! What a closed orchestrator's row says at its right. The row is the
//! one Networks rests under
//! Orchestrations and a search finds by name (`networks_place.rs`'s
//! `rested`), made from its record (`closed.rs`). Where the folder its
//! session ran in is gone the row says so before Return, as the tree of
//! sessions' Closed row did until the launcher took the served places
//! and the words were left unread: that folder is gone and where a new
//! session would start, or that it is gone alone where its quest's start
//! folder is gone too, when the shell gives it no act of its own and
//! Return can only list what he said to it. The folders are said from
//! home, as one to reopen says its own (`reopen.rs`). Its row names
//! only the folder it ran in, so where its quest named a start folder
//! and that is gone too, a drawer says each of the two gone: which
//! folder to put back is then read without reopening anything. Any
//! other closed row has no drawer, which would say its row over again.

use serde_json::{Value, json};

use crate::page::{hued, kept};
use crate::reopen::from_home;
use crate::said::Said;
use crate::spoken::Spoken;

/// The act whose words say a folder gone: Start Afresh, which the shell
/// leads the row with where there is somewhere to start.
const AFRESH: &str = "verb:orchestrator:afresh";

/// A closed orchestrator's `record` with the folders its row names laid
/// beside what the shell reopens it from, under `folders`, each said
/// from `home`: the one it ran in (`cwd`), the one a new session would
/// start in or "" with nowhere (`start`), and the one its quest names
/// to start in, there or not (`quest`). A record whose folder is there
/// gains nothing.
/// They are words for a row and no folder to start in, so they go by a
/// name of their own: `closed.gone` keeps the folders whole, since the
/// shell starts in them.
pub fn homely(mut record: Value, home: &str) -> Value {
    let (gone, quest) = (&record["closed"]["gone"], &record["closed"]["start"]);
    let from = |folder: &Value| from_home(folder.as_str().unwrap_or_default(), home);
    let said = (gone.is_object()).then(
        || json!({"cwd": from(&gone["cwd"]), "start": from(&gone["start"]), "quest": from(quest)}),
    );
    if let Some(said) = said {
        record["folders"] = said;
    }
    record
}

/// What `record` says of a folder gone, and the folder it ran in as
/// those words say it; none while its folder is there, or where the
/// launcher's words hold none for it. Whether it is gone is read where
/// the shell reads it, so the row and the shell's act never part; a
/// record nothing said from home says its folders whole.
fn gone(spoken: &Spoken, record: &Value) -> Option<(String, String)> {
    let whole = record["closed"]["gone"].as_object()?;
    let folders = record["folders"].as_object().unwrap_or(whole);
    let folder = |field: &str| folders.get(field).and_then(Value::as_str).unwrap_or("");
    let (cwd, start) = (folder("cwd"), folder("start"));
    let key = if start.is_empty() { "nowhere" } else { "gone" };
    let parts = [("cwd", cwd), ("folder", start)];
    let said = spoken.say(&format!("{AFRESH}/{key}"), &parts);
    (!said.is_empty()).then(|| (said, cwd.to_owned()))
}

/// The drawer of a closed orchestrator with nowhere to start whose quest
/// named a start folder: the folder it ran in and that one, each said
/// gone under a name of its own, which its row has room for one of.
/// None where a new session has somewhere to start, where its quest
/// named no start folder or the one it ran in, or where the launcher's
/// words hold no name or saying for either fact. Titled by what the
/// orchestrator goes by, as every drawer this daemon serves in a row
/// is by its row's name.
pub fn drawer(spoken: &Spoken, record: &Value) -> Option<Value> {
    let closed = &record["closed"];
    let whole = closed["gone"].as_object()?;
    let said = record["folders"].as_object();
    let folder = |field: &str, whole: &Value| {
        let homely = said
            .and_then(|said| said.get(field))
            .and_then(Value::as_str);
        homely.or(whole.as_str()).unwrap_or("").to_owned()
    };
    let cwd = folder("cwd", whole.get("cwd").unwrap_or(&Value::Null));
    let quest = folder("quest", &closed["start"]);
    let starts = whole.get("start").and_then(Value::as_str).unwrap_or("");
    // One folder written with and without its last stroke is one.
    let same = quest.trim_end_matches('/') == cwd.trim_end_matches('/');
    if !starts.is_empty() || quest.is_empty() || same {
        return None;
    }
    let fact = |name: &str, folder: &str| {
        let name = spoken.name(name);
        let said = spoken.say(&format!("{AFRESH}/nowhere"), &[("cwd", folder)]);
        (!name.is_empty() && !said.is_empty()).then(|| json!({"name": name, "said": said}))
    };
    let facts = [
        fact("agents:folder", &cwd)?,
        fact("agents:starts-in", &quest)?,
    ];
    let mut drawer = json!({"facts": facts});
    if let Some(name) = closed["name"].as_str().filter(|name| !name.is_empty()) {
        drawer["title"] = json!(name);
    }
    Some(drawer)
}

/// The row's side: that it's closed, then what its quests spent today.
/// Where its folder is gone that leads, in plain ink so it reads on a
/// muted row that needs nothing of him, and keeps its place the longest:
/// that it's closed gives way before it, and the spend before both.
/// The item names the folder it ran in as its `path`, so a shell that
/// reads it folds the folder from its middle on a row short of room
/// and still says it gone.
pub fn side(words: &Said, spoken: &Spoken, record: &Value) -> Vec<Value> {
    let spent = record["closed"]["spent"].as_str();
    let spent = spent.filter(|spent| !spent.is_empty());
    let spent = spent.map(|spent| words.fill("allOf", &[("spent", spent)]));
    let lost = gone(spoken, record).map(|(said, folder)| {
        let mut item = hued(said, "text", Some(4));
        item["path"] = json!(folder);
        item
    });
    let under = u8::from(lost.is_some());
    let closed = kept(words.word("closed"), 4 - under);
    let spent = spent.map(|spent| kept(spent, 3 - under));
    lost.into_iter().chain([closed]).chain(spent).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::networks_place::rested;
    use crate::spoken::spoken;

    /// The row of an orchestrator closed under `/home/skiff`, its record
    /// saying `gone` of its folders and what its quests `spent`.
    fn row(gone: &Value, spent: Option<&str>) -> Value {
        started(gone, spent, "", &spoken())
    }

    /// The same, its quest naming `start` to start in, as `spoken` has
    /// the launcher's words.
    fn started(gone: &Value, spent: Option<&str>, start: &str, spoken: &Spoken) -> Value {
        let closed = json!({"address": "MOORNG", "name": "Moorings", "title": "Winter Moorings",
            "spent": spent, "cwd": "/home/skiff/trees/moorings", "start": start, "gone": gone});
        let record = homely(json!({"closed": closed}), "/home/skiff");
        let words = Said::of_thing(crate::said::LAUNCHERS, "agents").expect("Agents' words");
        rested(&words, spoken, "cells", &record)
    }

    #[test]
    fn one_whose_start_folder_is_gone_too_says_both_gone_in_its_drawer() {
        let ran = "/home/skiff/trees/moorings";
        let nowhere = json!({"cwd": ran, "start": ""});
        let made = started(&nowhere, None, "/home/skiff/moorings", &spoken());
        assert_eq!(
            (&made["drawer"], &made["acts"], &made["side"][0]["said"]),
            (
                &json!({"title": "Moorings", "facts": [
                    {"name": "Folder", "said": "~/trees/moorings is gone"},
                    {"name": "Starts In", "said": "~/moorings is gone"},
                ]}),
                &json!([]),
                &json!("~/trees/moorings is gone")
            ),
            "its drawer, titled as its row is named, says each folder gone, the one it ran \
             in and the one its quest starts in, beside a row that has room for the first \
             alone and still no act"
        );
        // A launcher's words older than this drawer's: all but the one
        // thing its second fact is named by, and all but the act whose
        // words say a folder gone.
        let without = |id: &str| {
            let mut older: Value = serde_json::from_str(crate::said::LAUNCHERS).expect("the words");
            let things = older["things"].as_array_mut().expect("its things");
            things.retain(|thing| thing["id"] != id);
            Spoken::from_vocabulary(&older.to_string()).expect("words read")
        };
        let (unnamed, unsaid) = (without("agents:starts-in"), without(AFRESH));
        let somewhere = json!({"cwd": ran, "start": "/home/skiff/moorings"});
        let drawers = [
            started(&somewhere, None, "/home/skiff/moorings", &spoken()),
            started(&nowhere, None, ran, &spoken()),
            started(&nowhere, None, &format!("{ran}/"), &spoken()),
            started(&nowhere, None, "", &spoken()),
            started(&Value::Null, None, "/home/skiff/moorings", &spoken()),
            started(&nowhere, None, "/home/skiff/moorings", &Spoken::default()),
            started(&nowhere, None, "/home/skiff/moorings", &unnamed),
            started(&nowhere, None, "/home/skiff/moorings", &unsaid),
        ]
        .map(|made| made.get("drawer").cloned());
        assert_eq!(
            drawers,
            [None, None, None, None, None, None, None, None],
            "no drawer where a new session has somewhere to start, where its quest starts \
             in the folder it ran in, however written, or names none, where its folder is \
             there, or where the launcher's words name no such fact, name only the first, \
             or say no folder gone"
        );
    }

    #[test]
    fn one_whose_folder_is_gone_says_so_first_and_where_it_would_start() {
        let gone = json!({"cwd": "/home/skiff/trees/moorings", "start": "/home/skiff/moorings"});
        let made = row(&gone, Some("$14.20"));
        assert_eq!(
            (&made["side"], &made["hue"], made.get("drawer")),
            (
                &json!([
                    {"said": "~/trees/moorings is gone \u{b7} starts in ~/moorings",
                     "hue": "text", "keep": 4, "path": "~/trees/moorings"},
                    {"said": "closed", "keep": 3},
                    {"said": "$14.20 in all", "keep": 2},
                ]),
                &json!("muted"),
                None
            ),
            "the folder gone leads in plain ink on its muted row, naming the folder it ran in \
             as the path to fold, closed giving way before it and the spend before both"
        );
        assert_eq!(
            made["held"]["closed"]["gone"], gone,
            "and what the shell starts it from keeps the folders whole"
        );
    }

    #[test]
    fn one_with_nowhere_to_start_says_its_folder_gone_alone_and_has_no_drawer() {
        let gone = json!({"cwd": "/home/skiff/trees/moorings", "start": ""});
        let made = row(&gone, None);
        assert_eq!(
            (&made["side"], made.get("drawer")),
            (
                &json!([
                    {"said": "~/trees/moorings is gone", "hue": "text", "keep": 4,
                     "path": "~/trees/moorings"},
                    {"said": "closed", "keep": 3},
                ]),
                None
            ),
            "with nowhere to start and no start folder its quest named, its row names no \
             folder to start in and has no drawer to say its row over again"
        );
    }

    #[test]
    fn networks_rests_one_the_daemon_lists_with_its_folder_said_from_its_own_home() {
        // Nothing is at this home, so the daemon's own look finds the
        // folder it ran in gone and its quest's start folder gone too.
        let mut inputs = crate::contract::inputs();
        inputs.home = "/tide/no-such-home".to_owned();
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-MOORNG", "address": "MOORNG", "title": "Winter Moorings"}]}));
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-MOORNG", "id": "QEST-MOORNG",
                "start": "/tide/no-such-home/moorings",
                "resume": {"id": "01b4-moorng", "cwd": "/tide/no-such-home/trees/moorings",
                    "at": "2026-12-13T09:00:00.000Z"}},
        ]}));
        let place = "networks/rest/orchestration";
        let made = crate::contract::made_of(&inputs, place, &[]);
        let made = &made["row:networks/rest/orchestration:closed:MOORNG"]["row"];
        assert_eq!(
            (&made["side"][0]["said"], &made["side"][0]["path"]),
            (
                &json!("~/trees/moorings is gone"),
                &json!("~/trees/moorings")
            ),
            "the row Networks rests, of a record the daemon lists itself, says its folders \
             from the daemon's home"
        );
        assert_eq!(
            made["drawer"]["facts"],
            json!([
                {"name": "Folder", "said": "~/trees/moorings is gone"},
                {"name": "Starts In", "said": "~/moorings is gone"},
            ]),
            "and its drawer says both gone, the start folder from its home too"
        );
    }

    #[test]
    fn one_whose_folder_is_there_says_what_it_said() {
        let made = row(&Value::Null, Some("$14.20"));
        assert_eq!(
            (&made["side"], made.get("drawer")),
            (
                &json!([{"said": "closed", "keep": 4}, {"said": "$14.20 in all", "keep": 3}]),
                None
            ),
            "a folder still there changes nothing its row says, and adds no drawer"
        );
    }

    #[test]
    fn a_folder_is_said_from_home_only_where_it_is_under_it_and_whole_with_no_words() {
        let outside = json!({"cwd": "/home/skiffle/moorings", "start": "/home/skiff"});
        assert_eq!(
            row(&outside, None)["side"][0]["said"],
            "/home/skiffle/moorings is gone \u{b7} starts in ~",
            "a folder beside home, its name opening as home's does, is said whole, and home \
             itself as ~"
        );
        // A record nothing said from home, as a maker handing `rested`
        // what `closed.rs` made would: the row still says the folder gone.
        let whole = json!({"cwd": "/home/skiff/trees/moorings", "start": ""});
        let record = json!({"closed": {"address": "MOORNG", "name": "Moorings", "gone": whole}});
        let words = Said::of_thing(crate::said::LAUNCHERS, "agents").expect("Agents' words");
        let made = rested(&words, &spoken(), "cells", &record);
        assert_eq!(
            made["side"][0]["said"], "/home/skiff/trees/moorings is gone",
            "a record with no folders said from home says them whole, never only closed"
        );
        // A launcher's words older than Start Afresh's leave nothing to
        // say it with: the row says what it said, with no empty item.
        let made = rested(&words, &Spoken::default(), "cells", &record);
        assert_eq!(
            (&made["side"], made.get("drawer")),
            (&json!([{"said": "closed", "keep": 4}]), None),
            "with no words for a folder gone the row says only that it is closed"
        );
    }
}
