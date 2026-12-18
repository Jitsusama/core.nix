//! A chemosense: which of the swarm's own quest records say a need's
//! words, as a session asks its node and as each node answers of its
//! own records. It asks the records the swarm keeps and watches
//! nothing, so it is no sense of a source outside
//! ([`super::Request::Sense`]).

use serde::{Deserialize, Serialize};

/// The ask ([`super::Request::Chemosense`]), whose bounds are its own:
/// 1 to [`Self::WORDS`] words, each 1 to [`Self::LETTERS`] characters,
/// which is [`Self::BYTES`] bytes at the most, of letters, digits,
/// `-` and `_` with a letter or a digit among them, and 1 to
/// [`Self::ROWS`] rows a machine. One past a bound is refused whole
/// and never cut ([`Self::bounded`]), and a key this build doesn't
/// know refuses the ask whole, so no word an asker rests on is
/// passed by. A node answers of its own records inside twenty
/// seconds, ten for its turn and ten for its reading, or says to ask
/// again (RETRIES.md). One that says `of_realm` is answered of the
/// hyphae that say they are of the answering node's realm and of no
/// other, and is passed on to no machine: a link says it to its own
/// node for an end it proves alone, and no node says it in a frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chemosense {
    /// The words of the need, matched without case. A word of parts
    /// joined by `-` or `_` is said where its parts stand one after
    /// another, joined so or a blank apart.
    pub words: Vec<String>,
    /// The most rows a machine answers, one a quest. Never left out.
    pub most: u64,
    /// Whether only the hyphae whose README names the answering
    /// node's realm, and surely bears no mark that keeps its
    /// documents home, are read. Left out where not.
    #[serde(default, skip_serializing_if = "is_none")]
    pub of_realm: bool,
}

impl Chemosense {
    /// The most words one ask says.
    pub const WORDS: usize = 12;
    /// The most characters one word holds.
    pub const LETTERS: usize = 32;
    /// The most bytes one word holds, a character being four at most.
    pub const BYTES: usize = 4 * Self::LETTERS;
    /// The most rows a machine is asked.
    pub const ROWS: u64 = 5;

    /// That the ask keeps its bounds.
    ///
    /// # Errors
    ///
    /// Where it is past one, in words that name the bound and end on
    /// the ask that keeps it.
    pub fn bounded(&self) -> Result<(), String> {
        let (words, letters, rows) = (Self::WORDS, Self::LETTERS, Self::ROWS);
        if self.words.is_empty() || self.words.len() > words {
            return Err(format!(
                "a chemosense asks 1 to {words} words, and this one asks {}: ask again with \
                 the {words} at most that say the need",
                self.words.len()
            ));
        }
        if let Some(at) = self.words.iter().position(|word| !Self::is_word(word)) {
            return Err(format!(
                "a chemosense's word is 1 to {letters} letters, digits, `-` and `_`, with a \
                 letter or a digit among them, and word {} of this one isn't: ask again with \
                 it spelled so or left out",
                at + 1
            ));
        }
        if self.most == 0 || self.most > rows {
            return Err(format!(
                "a chemosense asks 1 to {rows} rows as `most`, and this one asks {}: ask again \
                 with `most` from 1 to {rows}",
                self.most
            ));
        }
        Ok(())
    }

    /// Whether `word` is one an ask may say.
    fn is_word(word: &str) -> bool {
        let plain = |each: char| each.is_alphanumeric() || matches!(each, '-' | '_');
        word.chars().count() <= Self::LETTERS
            && word.chars().all(plain)
            && word.chars().any(char::is_alphanumeric)
    }

    /// Each word's parts, in lower case: what stands between its `-`
    /// and `_`.
    #[must_use]
    pub fn parts(&self) -> Vec<Vec<String>> {
        let parts = |word: &String| -> Vec<String> {
            word.split(['-', '_'])
                .filter(|part| !part.is_empty())
                .map(str::to_lowercase)
                .collect()
        };
        self.words.iter().map(parts).collect()
    }
}

/// The answer ([`super::Response::Chemosense`]): each machine asked,
/// the asking node's own first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chemosensed {
    /// One for each machine asked.
    pub machines: Vec<OneMachine>,
}

/// One machine asked. `machine` and `silent` are the asking node's
/// words; what stands under `said` is the answering node's. Exactly
/// one of `said` and `silent` is there, and one read with both or
/// with neither is no answer: neither wins ([`Self::only_said`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneMachine {
    /// The machine, by the name the link that answered knows it by,
    /// or the asking node's own name.
    pub machine: String,
    /// What its node said of its own records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<OneSaid>,
    /// Why it said nothing, on one line: no answer inside the wait,
    /// a node from before the ask, its refusal, or an answer past a
    /// bound, which is never cut and never passed on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub silent: Option<String>,
}

impl OneMachine {
    /// `machine`, which said `said`.
    #[must_use]
    pub const fn said(machine: String, said: OneSaid) -> Self {
        Self {
            machine,
            said: Some(said),
            silent: None,
        }
    }

    /// What it said, where it says that and no why beside it. One
    /// that says both would have its rows read as a machine's records
    /// by the answer that calls it silent, so it says nothing here.
    #[must_use]
    pub fn only_said(self) -> Option<OneSaid> {
        self.said.filter(|_| self.silent.is_none())
    }

    /// `machine`, which said nothing, and `why`.
    #[must_use]
    pub const fn silent(machine: String, why: String) -> Self {
        Self {
            machine,
            said: None,
            silent: Some(why),
        }
    }
}

/// What one node says of its own records to one asker. A later node
/// may say a key more, which a reader passes over.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneSaid {
    /// At most the ask's `most`, one a quest: those whose document
    /// says the most of the words first.
    #[serde(default)]
    pub rows: Vec<Row>,
    /// How many more quests hold a document that says two or more of
    /// the words, or the one where one was asked, than `rows` say.
    /// Left out where none.
    #[serde(default, skip_serializing_if = "is_none")]
    pub more: u64,
    /// How many quests this node holds and reads for nobody, since
    /// they keep their documents home: the same whatever was asked,
    /// so no ask reads one out by it.
    #[serde(default)]
    pub kept_home: u64,
    /// How many documents of the quests it reads this node passed
    /// over: not text, too long, shaped like a token, or yet to be
    /// read. The same whatever was asked.
    #[serde(default)]
    pub unread: u64,
    /// How many quests it read.
    #[serde(default)]
    pub quests: u64,
    /// For each word, in the order asked, how many of those quests
    /// say it.
    #[serde(default)]
    pub saying: Vec<u64>,
}

impl OneSaid {
    /// This with `other`, what the same node says of a second store
    /// of its records, as one answer: this one's rows first and the
    /// other's after them, each of a quest not named so far, `most`
    /// rows at the most and each row past them one more it doesn't
    /// say; and every count the two's together. Rows stand in no
    /// order of their own across the two, since no row says how much
    /// of the words it says.
    #[must_use]
    pub fn with(mut self, other: Self, most: u64) -> Self {
        let most = usize::try_from(most).unwrap_or(usize::MAX);
        let mut past = 0_u64;
        for row in other.rows {
            if self.rows.iter().any(|said| said.quest == row.quest) {
                continue;
            }
            if self.rows.len() < most {
                self.rows.push(row);
            } else {
                past += 1;
            }
        }
        let together = |one: u64, more: u64| one.saturating_add(more);
        self.more = together(together(self.more, other.more), past);
        self.kept_home = together(self.kept_home, other.kept_home);
        self.unread = together(self.unread, other.unread);
        self.quests = together(self.quests, other.quests);
        let mut saying = other.saying.into_iter();
        for said in &mut self.saying {
            *said = together(*said, saying.next().unwrap_or(0));
        }
        self.saying.extend(saying);
        self
    }
}

/// Whether `count` is nought, and so left out.
fn is_none<T: Default + PartialEq>(count: &T) -> bool {
    *count == T::default()
}

/// One quest whose record says the words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// The quest's id, as its record says it.
    pub quest: String,
    /// Its title as its hypha says it, at most [`Row::TITLE`]
    /// characters of it on one line, or null.
    pub title: Option<String>,
    /// The document, by the name the quest's hypha names it or its
    /// attachments' list does.
    pub document: String,
    /// At most [`Row::PASSAGE`] characters of that document on one
    /// line: the stretch where the most of the words stand together.
    pub passage: String,
}

impl Row {
    /// The most characters a passage holds.
    pub const PASSAGE: usize = 360;
    /// The most characters a title holds.
    pub const TITLE: usize = 200;
}
