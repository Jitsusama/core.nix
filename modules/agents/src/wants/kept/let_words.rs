//! His own words of an answer let go, never given (`let_go.rs`),
//! kept so the ask that stands again can lay them before him to send
//! as they are or change, where he would else type them anew.
//!
//! They are kept only where he answered in words, and only on the
//! ask he gave them to: said on the record served of it
//! (`answerWords`) beside when he answered and why it could not be
//! given, and on nothing else. No session is handed them and no
//! other machine is. They live where his answers owed do, in memory
//! and in what the service manager is handed sealed (`owed.rs`),
//! never in the file, which says that he answered and never what: so
//! past a log-out the ask says when and why, and he types anew. They
//! go when he answers that ask again and when its session asks it no
//! more, and by no clock: an undelivered thing is not closed without
//! his say (the person, 2026-12-17).
//!
//! They are kept whole, his own words being dropped for no count
//! (VV0WMB, 2026-12-17): the answer they were is held whole while
//! it is owed, in the same two places, and nothing here or in the
//! launcher bounds what he types. The record says beside them that
//! they are not cut (`answerWordsCut`, false), since a row lays
//! them before him to send as his answer. A daemon from before this
//! cut them at six hundred characters and said nothing of it, so
//! words it handed over are served with no word of their cut, which
//! a reader takes as not known to be whole.

use serde_json::{Value, json};

/// His own words of an answer let go.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Words {
    said: String,
    /// Whether they are known to be all he typed: not so only of
    /// words a daemon from before this handed over.
    whole: bool,
}

impl Words {
    /// His own words in `answer`, whole, as they are kept once it
    /// is let go: none of an answer by a choice, which the row
    /// offers him still, and none of words that say nothing.
    pub(super) fn of(answer: Option<&Value>) -> Option<Self> {
        let said = answer?["other"].as_str()?;
        (!said.trim().is_empty()).then(|| Self {
            said: said.to_owned(),
            whole: true,
        })
    }

    /// The words the hand-over's entry `kept` bears, whole only
    /// where it says so; none where it bears none.
    pub(super) fn handed(kept: &Value) -> Option<Self> {
        let said = kept["words"].as_str()?;
        (!said.trim().is_empty()).then(|| Self {
            said: said.to_owned(),
            whole: kept["whole"] == true,
        })
    }

    /// Says them on `entry`, one of the hand-over's, as `handed`
    /// reads them.
    pub(super) fn hand(&self, entry: &mut Value) {
        entry["words"] = json!(self.said);
        if self.whole {
            entry["whole"] = json!(true);
        }
    }

    /// Says them on `record`, the one served of their ask, and that
    /// they are not cut where that is known.
    pub(super) fn say(&self, record: &mut Value) {
        record["answerWords"] = json!(self.said);
        if self.whole {
            record["answerWordsCut"] = json!(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use serde_json::{Value, json};

    use super::super::let_go::REWORDED;
    use super::super::tests::{AT, NOON, asks, served, started_again};
    use super::super::{FILE, Heard, Kept};

    const WORDS: &str = "the blue key";
    const HALF_DAY: i64 = 12 * 3_600_000;

    /// SKIFF's ask kept, its session gone unheard, and his answer to
    /// it in his own `words` kept two milliseconds past noon.
    fn answered_in(words: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "other": words});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his words weren't kept"
        );
        kept
    }

    /// SKIFF's ask as its session says it under another sum, which
    /// lets an answer to the first go as given to what changed.
    fn anew(sum: &str) -> [Value; 1] {
        [asks("SKIFF", AT, sum)]
    }

    /// His words kept as above and let go a millisecond on, their
    /// ask saying otherwise now, with that ask as it is said.
    fn let_go_in(words: &str) -> (Kept, [Value; 1]) {
        let mut kept = answered_in(words);
        let other = anew("bb");
        let _ = kept.heard(&other, |_| Heard::Unheard, NOON + 3);
        (kept, other)
    }

    /// What the one ask served of `made` says of an answer let go:
    /// his words, and why it could not be given.
    fn says(kept: &Kept, made: &[Value]) -> (Option<String>, Option<String>) {
        let shown = kept.standing(made.to_vec());
        let said = |field: &str| {
            shown
                .first()
                .filter(|_| shown.len() == 1)
                .and_then(|row| row[field].as_str())
                .map(str::to_owned)
        };
        (said("answerWords"), said("answerRefused"))
    }

    /// What the one ask served of `made` bears of his words: the
    /// words, and what it says of their cut, each none where the
    /// record has no such key.
    fn borne(kept: &Kept, made: &[Value]) -> (Option<Value>, Option<Value>) {
        let shown = kept.standing(made.to_vec());
        let said = |field: &str| {
            let row = shown.first().filter(|_| shown.len() == 1)?;
            row.get(field).cloned()
        };
        (said("answerWords"), said("answerWordsCut"))
    }

    /// An empty folder of the case `name`'s own.
    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("agents-words-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the case");
        folder
    }

    /// What he typed is his to send again, not to type again: the ask
    /// that stands again bears his words beside why they could not be
    /// given. The file keeps that he answered, never what, and no
    /// session is handed words he gave to what it asked before.
    #[test]
    fn his_words_let_go_come_back_on_the_ask_that_stands_again_and_in_no_file() {
        let (mut kept, other) = let_go_in(WORDS);
        let said = says(&kept, &other);
        let given = kept.to_give(NOON + 3).len();
        let (.., entry) = started_again(&mut kept, "wants-words-file");
        assert_eq!(
            (said, given, entry.to_string().contains(WORDS)),
            (
                (Some(WORDS.to_owned()), Some(REWORDED.to_owned())),
                0,
                false
            ),
            "words of his let go as (what the ask standing again says of them and why, \
             how many answers are handed the node, whether the file holds them)"
        );
    }

    /// His words outlast a start of the daemon where the service
    /// manager hands them back, as his answers owed do, and by that
    /// road alone: a daemon started from the file, as past a
    /// log-out, serves the ask saying why and bearing no words.
    #[test]
    fn his_words_let_go_outlast_a_start_only_in_what_the_manager_hands_back() {
        let (mut kept, other) = let_go_in(WORDS);
        let said = kept.answers_said();
        let path = scratch("outlast").join(FILE);
        kept.write(&path).expect("the asks written");
        let after = |answers: Option<&Value>| {
            let (read, lines) = Kept::read_with(&path, answers);
            (lines.len(), says(&read, &other))
        };
        let why = Some(REWORDED.to_owned());
        assert_eq!(
            (after(Some(&said)), after(None)),
            ((0, (Some(WORDS.to_owned()), why.clone())), (0, (None, why))),
            "a daemon started again, handed his words back and handed nothing, each as \
             (the start's lines, what the ask standing again says of his words and why)"
        );
    }

    /// Words handed back are laid only on the ask they were given
    /// to: kept for another sum, they are dropped and said with the
    /// answers that match no ask, and the ask bears none.
    #[test]
    fn his_words_kept_for_another_asking_are_dropped_and_said() {
        let (mut kept, other) = let_go_in(WORDS);
        let mut said = kept.answers_said();
        if let Some(one) = said["answers"].get_mut(0) {
            one["sum"] = json!("zz");
        }
        let path = scratch("another").join(FILE);
        kept.write(&path).expect("the asks written");
        let (read, lines) = Kept::read_with(&path, Some(&said));
        let dropped = |line: &&String| line.contains("match no ask kept as it was asked");
        assert_eq!(
            (lines.iter().filter(dropped).count(), says(&read, &other).0),
            (1, None),
            "words kept for an ask of another sum as (the lines saying one dropped, the \
             words the ask standing again bears)"
        );
    }

    /// His own words are never dropped for a count (VV0WMB,
    /// 2026-12-17): however long, they come back whole, and the
    /// record says so. It says it both ways, a key left out reading
    /// on this wire as a daemon from before the key (KP0L6A): so an
    /// answer by a choice, which bears no words, bears no word of
    /// their cut either.
    #[test]
    fn his_words_let_go_come_back_whole_and_the_record_says_so() {
        let long = "é".repeat(5_000);
        let (kept, other) = let_go_in(&long);
        let mut chose = Kept::default();
        let _ = served(&mut chose, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut chose, &[], Heard::Unheard, NOON + 1);
        let yes = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            chose.answered("SKIFF", &yes, NOON + 2),
            "his choice wasn't kept"
        );
        let _ = chose.heard(&other, |_| Heard::Unheard, NOON + 3);
        let (words, cut) = borne(&kept, &other);
        assert_eq!(
            (words == Some(json!(long)), cut, borne(&chose, &other)),
            (true, Some(json!(false)), (None, None)),
            "five thousand characters of his let go as (whether the ask standing again \
             bears them all, what it says of their cut), and a choice let go as (the \
             words its ask bears, what it says of their cut)"
        );
    }

    /// Past a start his words are whole where this daemon handed
    /// them over, and the record says so. Words a daemon from before
    /// this handed over, which cut them at six hundred characters
    /// and said nothing of it, are laid back as not known to be
    /// whole: the record bears them and no word of their cut, never
    /// a «whole» nobody can stand behind.
    #[test]
    fn words_handed_over_say_they_are_whole_only_where_the_hand_over_did() {
        let (mut kept, other) = let_go_in(WORDS);
        let said = kept.answers_said();
        let mut earlier = said.clone();
        if let Some(one) = earlier["answers"].get_mut(0).and_then(Value::as_object_mut) {
            one.remove("whole");
        }
        let path = scratch("whole").join(FILE);
        kept.write(&path).expect("the asks written");
        let after = |answers: &Value| borne(&Kept::read_with(&path, Some(answers)).0, &other);
        assert_eq!(
            (after(&said), after(&earlier)),
            (
                (Some(json!(WORDS)), Some(json!(false))),
                (Some(json!(WORDS)), None)
            ),
            "his words past a start, handed over by this daemon and by one from before \
             it, each as (the words the ask bears, what it says of their cut)"
        );
    }

    /// His words stand by no clock: half a day on the ask still lays
    /// them before him, an undelivered thing not being closed without
    /// his say (the person, 2026-12-17). They go when he answers that
    /// ask again: it then says when he answered and why, and lays
    /// nothing before him.
    #[test]
    fn his_words_let_go_stand_half_a_day_on_and_leave_once_he_answers_again() {
        let (kept, other) = let_go_in(WORDS);
        let why = Some(REWORDED.to_owned());
        let mut aged = kept.clone();
        let _ = aged.heard(&other, |_| Heard::Unheard, NOON + 2 + HALF_DAY);
        let mut again = kept.clone();
        let _ = served(&mut again, &[], Heard::Unheard, NOON + 4);
        let yes = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            again.answered("SKIFF", &yes, NOON + 10),
            "his second answer wasn't kept"
        );
        let third = anew("cc");
        let _ = again.heard(&third, |_| Heard::Unheard, NOON + 11);
        assert_eq!(
            (
                says(&kept, &other),
                says(&aged, &other),
                says(&again, &third)
            ),
            (
                (Some(WORDS.to_owned()), why.clone()),
                (Some(WORDS.to_owned()), why.clone()),
                (None, why)
            ),
            "what the ask standing again says of his words and why: as they are let go, \
             half a day after he gave them, and once a later answer of his, a choice, is \
             let go in its turn"
        );
    }
}
