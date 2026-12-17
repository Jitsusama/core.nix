//! A program started held, as a node answers the start that began it;
//! what a node's book of starts is asked to do, as the socket is
//! asked it of this machine's node and of a machine it made; and
//! the words a link's end opens with where an arrival started
//! nothing.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A program started held. What builds one names its machine, its held
/// id and the words that join it, which every node says
/// ([`Started::held_on`]), and what else it knows; each field it
/// doesn't name is left as a node from before that field leaves it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    /// The machine it runs on.
    pub machine: String,
    /// Its held id there.
    pub held: String,
    /// The folder it began in there, which is its home when the one
    /// asked for isn't a folder there; or, of a sprout asked for no
    /// repository where the machine's launcher makes its own folder,
    /// that folder, answered before the launcher has made it.
    #[serde(default)]
    pub folder: PathBuf,
    /// The words that join it, run from a terminal on this machine.
    pub attach: Vec<String>,
    /// The address a session of it was present as when the node that
    /// answers proved one present, as a sprout's answer does; left
    /// out where none was proved, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Whether a launcher this machine declares began it as another
    /// account: `folder` is then the folder that launcher was asked to
    /// begin it in, or, where `tree` is said, the checkout that tree
    /// was cut from, and where it began the node cannot read. Left out
    /// where the node began the program itself, as a node from before
    /// it leaves it whichever began it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub launched: bool,
    /// The tree its launcher's cut made for it, by `name` and what it
    /// was cut of: it begins in that tree and not in `folder`. Left
    /// out where none was cut, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<CutTree>,
    /// Whether the book of the node that counted the start names no
    /// starter of it: an agent asked it, and no session is proved to
    /// have, so no cell's later ask ends its hold. Left out where the
    /// book names one or the person asked, and by a machine a start
    /// was relayed to, since the node that counted it says; a node
    /// from before it leaves it out whichever is so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_starter: bool,
    /// The fence the node that began its hold began it in, by the word
    /// that node says beside the hold: `none`, `fence` or `strict`,
    /// and `none` is said where it began in no fence. Left out it is
    /// not said, and never means no fence: a node from before it
    /// leaves it out, and so does an answer that came through one.
    /// Only the node that began the hold says it; a node that hands
    /// the answer on hands it on as it came and never fills it in. A
    /// word this build doesn't know reads as not said, and the rest of
    /// the answer reads whole ([`crate::record::word_or_none`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub fence: Option<crate::declared::Kind>,
}

/// The tree a launcher's cut made for a start, as the hold's lines
/// keep one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutTree {
    /// The name it was cut by.
    pub name: String,
    /// The zone checked out in it, a path within its checkout. Always
    /// said, since a build from before reads no tree without it. Of
    /// a tree cut of a repository it is the empty path, which joins
    /// onto a folder as nothing: that tree is the repository whole,
    /// and a repository is no path to join. An empty zone with no
    /// `repository` is a zone's tree at its checkout's root, so the
    /// two are told apart by `repository` alone.
    pub zone: PathBuf,
    /// The repository it was cut of, where it was cut of one the
    /// machine has a checkout of and of no zone: as a start carries
    /// one ([`crate::sprout::carried`]), `<host>:<owner>/<repo>` in
    /// small letters, [`crate::sprout::MOST_CARRIED`] bytes at most.
    /// Left out of a zone's tree, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
}

impl CutTree {
    /// The tree called `name` cut of the zone `zone`.
    #[must_use]
    pub const fn of_zone(name: String, zone: PathBuf) -> Self {
        let repository = None;
        Self {
            name,
            zone,
            repository,
        }
    }

    /// The tree called `name` cut of the repository a start carries
    /// as `spelled`: its zone is the empty path.
    #[must_use]
    pub fn of_repository(name: String, spelled: String) -> Self {
        Self {
            name,
            zone: PathBuf::new(),
            repository: Some(spelled),
        }
    }

    /// What it was cut of as a start asks for it and a cut is given
    /// it, the word in the start's `zone`: its repository, or its
    /// zone where it says none. None where it says a repository and a
    /// zone that isn't empty, which no node writes: that is a tree
    /// this build doesn't know, and never one joined of the two.
    #[must_use]
    pub fn asked(&self) -> Option<PathBuf> {
        match &self.repository {
            None => Some(self.zone.clone()),
            Some(spelled) if self.zone == Path::new("") => Some(PathBuf::from(spelled)),
            Some(_) => None,
        }
    }

    /// What it was cut of, for a person to read.
    #[must_use]
    pub fn cut_of(&self) -> String {
        match (&self.repository, self.asked()) {
            (None, _) => self.zone.display().to_string(),
            (Some(spelled), Some(_)) => format!("the repository {spelled}"),
            (Some(_), None) => "what this build doesn't know".to_owned(),
        }
    }
}

impl Started {
    /// A program started held on `machine` as `held`, joined by the
    /// words `attach`: the three every node says, and each other field
    /// as a node from before it leaves it out.
    #[must_use]
    pub fn held_on(machine: String, held: String, attach: Vec<String>) -> Self {
        Self {
            machine,
            held,
            folder: PathBuf::new(),
            attach,
            fence: None,
            address: None,
            launched: false,
            tree: None,
            no_starter: false,
        }
    }
}

/// What is asked of a node's book of starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartsAct {
    /// Refuse every agent's start till the person resumes them.
    Stop,
    /// Let agents start again, within their limits.
    Resume,
    /// Only say how they stand.
    List,
}

/// What a link's end opens its refusal of a carried session's arrival
/// with, to an end that said it reads this (`seats` in its hello):
/// that ask started nothing and never will, since the end refused it
/// before it handed anything to its machine's node. Why follows. No
/// other failure of an end that says `seats` opens so: what its node
/// answers of a start handed on is never worded this way by the end
/// that sends it back, to any end, and an end older than these words
/// refuses in others and sends its node's words back as they came.
/// The words speak for the one ask they answer: a start asked before
/// under the same name, with no answer heard, may have been handed
/// on then. So the asker may start its session again where it was
/// only where every ask it made of that start was answered in these
/// words by an end that said `seats`, and on no other failure, after
/// which the session may have started there.
pub const NOTHING_STARTED: &str = "nothing started: ";

/// Whether `why`, a start's failure as another machine's end of a
/// link answered it, says that the ask started nothing there
/// ([`NOTHING_STARTED`]). It reads the words alone: that the end
/// which answered said `seats`, and that no earlier ask of that start
/// went unanswered, are the caller's to hold before it goes by them.
#[must_use]
pub fn nothing_started(why: &str) -> bool {
    why.starts_with(NOTHING_STARTED)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::Started;

    /// A start's answer as a node says it, naming its machine, its
    /// hold and the words that join it, and `more` beside them.
    fn answered(more: &Value) -> Value {
        let mut said = json!({
            "machine": "tern",
            "held": "5e55aa01",
            "folder": "/work",
            "attach": ["mycelium", "attach", "5e55aa01"],
        });
        for (key, value) in more.as_object().expect("the keys said beside them") {
            said[key.as_str()] = value.clone();
        }
        said
    }

    /// `said` read as a start's answer and written again, as a node
    /// that passes another's answer on writes it.
    fn passed_on(said: &Value) -> Value {
        let read: Started = serde_json::from_value(said.clone()).expect("a start's answer reads");
        serde_json::to_value(&read).expect("it writes")
    }

    // A node from before the word says nothing of a start's starter,
    // and most starts have one: the key is left out wherever it isn't
    // true, so an answer reads the same from either node.
    #[test]
    fn a_start_answered_with_no_word_of_its_starter_is_written_with_none() {
        let bare = answered(&json!({}));
        assert_eq!(
            passed_on(&bare),
            bare,
            "an answer that says nothing of its starter is written as it was said"
        );
        assert_eq!(
            passed_on(&answered(&json!({"no_starter": false}))),
            bare,
            "one saying it has a starter is written with the key left out"
        );
    }

    // An agent no session is proved to stand behind asks a start, and
    // the book names it no starter: no cell ends it after. The node
    // says so in the start's answer, where its asker reads it.
    #[test]
    fn a_start_answered_as_having_no_starter_is_read_and_written_so() {
        let said = answered(&json!({"no_starter": true}));
        assert_eq!(
            passed_on(&said),
            said,
            "an answer saying its start has no starter keeps the word as it is passed on"
        );
    }

    // The word is a yes or nothing. An answer that says it as
    // anything else is no answer.
    #[test]
    fn a_start_answered_with_a_starter_word_that_is_no_yes_does_not_read() {
        for other in [json!("yes"), json!(1), json!(null), json!({})] {
            let said = answered(&json!({"no_starter": other}));
            assert!(
                serde_json::from_value::<Started>(said).is_err(),
                "an answer whose `no_starter` is {other} is read as no answer"
            );
        }
    }
}
