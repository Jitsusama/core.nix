//! A keep that holds no ask of the person's: the same keep over a file
//! of its own, for what a rehearsal asks (wants/rehearsed.rs).
//!
//! Three things a keep holds beside its asks are his by name, one of
//! each for the daemon: the store the service manager holds of his
//! answers, the file of his answers that reached nobody and the file
//! of his yeses that passed. A second keep that read or wrote them
//! would take his answers out of the manager's hands and write its
//! own in their files. So a keep apart is handed nothing back, hands
//! the manager nothing (`owed::Store::apart`), and holds what reached
//! nobody and what passed in memory alone, under no file.
//!
//! What that costs it: an answer it owes does not outlive a start of
//! the daemon. Its ask is read back saying it was answered and when,
//! as his own is past a log-out, and stands to be answered again.

use std::path::Path;

use super::{Kept, owed, passed, ungiven};

impl Kept {
    /// What `path` keeps, as `read` reads it, for a keep apart: each
    /// ask with no answer, and the journal's lines of reading them.
    #[must_use = "its lines are the journal's"]
    pub fn read_apart(path: &Path) -> (Self, Vec<String>) {
        let none = (ungiven::Ungiven::default(), passed::Passed::default());
        let (mut kept, lines) = Self::read_beside(path, None, none.0, &none.1);
        kept.stored = owed::Store::apart();
        (kept, lines)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use serde_json::json;

    use super::super::tests::{AT, NOON, answered_unheard, asks, served};
    use super::super::{FILE, Heard, Kept, left, ungiven};

    /// An empty folder of the case `name`'s own.
    fn scratch(name: &str) -> PathBuf {
        let named = format!("agents-apart-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the case");
        folder
    }

    /// Every way the keep says an ask left has words of its own where
    /// the ask is a rehearsal's, none of them words a line of his is
    /// found by: the counts of his day look for those anywhere in a
    /// line, so a rehearsal's leaving said in them is counted as a
    /// row of his gone, or as his answer.
    #[test]
    fn every_way_an_ask_leaves_is_said_of_a_rehearsals_in_words_of_its_own() {
        let said = |how: &str| {
            let line = format!("agents: SKIFF's question at {AT} left: {how}");
            crate::rehearsal::during(|| crate::rehearsal::worded(&line))
        };
        let went = |how: &str| {
            format!(
                "agents: of a rehearsal's want, the person read as its hand: SKIFF's question \
                 at {AT} went: {how}; proved to the daemon's serving; the drawing and the bell \
                 by real asks"
            )
        };
        assert_eq!(
            left::HOWS.map(said),
            [
                went("answered by its hand and taken"),
                went("its session asks it no more"),
                went("its session returned without it"),
                went("its session asks something else now"),
            ],
            "as the keep says an ask left: taken, asked no more, back without it, another \
             asked in its place"
        );
        for (how, (his, _)) in left::HOWS
            .iter()
            .flat_map(|how| crate::rehearsal::FOUND_BY.map(|found| (how, found)))
        {
            assert!(
                !said(how).contains(his),
                "{his:?} stands in a rehearsal's line of an ask that left as {how:?}"
            );
        }
    }

    /// His keep's file of answers that reached nobody and its file of
    /// yeses passed stand beside the keep's own by fixed names. A keep
    /// apart in the same folder reads neither and writes neither: read
    /// as his keep reads them, his answer that reached nobody was held
    /// by both keeps and written back by whichever wrote last.
    #[test]
    fn a_keep_apart_reads_and_writes_no_file_of_his_answers() {
        let folder = scratch("files");
        let his = json!({"v": 1, "answers": [{"address": "KELP", "ask": {"address": "KELP",
            "wants": "question", "since": AT}, "answeredAt": NOON,
            "answerRefused": "its session ended", "letGoAt": NOON}]});
        let ungiven = folder.join(ungiven::FILE);
        fs::write(&ungiven, his.to_string()).expect("his file written");
        let path = folder.join("wants-rehearsed.json");
        let (mut kept, lines) = Kept::read_apart(&path);
        assert_eq!(
            lines,
            Vec::<String>::new(),
            "a keep with no file yet says nothing"
        );
        assert_eq!(
            kept.ungiven().records().len(),
            0,
            "a keep apart holds his answers that reached nobody"
        );
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        kept.write(&path).expect("the keep apart written");
        let after = fs::read_to_string(&ungiven).expect("his file still there");
        let names = |folder: &PathBuf| {
            let mut names: Vec<String> = fs::read_dir(folder)
                .expect("the folder read")
                .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
                .collect();
            names.sort();
            names
        };
        assert_eq!(
            (after, names(&folder)),
            (
                his.to_string(),
                vec![
                    "answers-ungiven.json".to_owned(),
                    "wants-rehearsed.json".to_owned()
                ]
            ),
            "his file as it was, and the keep's own the one file written beside it"
        );
        let (read, _) = Kept::read_apart(&path);
        let stand: Vec<_> = read.records().map(|one| one["address"].clone()).collect();
        assert_eq!(
            stand,
            [json!("SKIFF")],
            "what it kept is read back from its own file"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// An answer a keep apart owes is in memory alone: read back it is
    /// an ask that says it was answered, with no answer to hand on.
    #[test]
    fn an_answer_a_keep_apart_owes_is_read_back_as_answered_and_lost() {
        let folder = scratch("owed");
        let path = folder.join(FILE);
        let mut kept = answered_unheard("aa");
        kept.write(&path).expect("the asks written");
        let (mut read, lines) = Kept::read_apart(&path);
        let stand = served(&mut read, &[], Heard::Unheard, NOON + 4);
        assert_eq!(
            (lines.len(), stand.len(), read.to_give(NOON + 4).len()),
            (1, 1, 0),
            "as (the journal's line of the loss, the asks that stand again, the answers \
             it would hand on)"
        );
        assert!(
            stand[0]["answeredAt"].is_number(),
            "the ask read back says no time it was answered: {}",
            stand[0]
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
