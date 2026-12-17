//! A person's arrangement with an author on a host, as a node keeps
//! it: the author's requests for their review in one repository are
//! answered in their name.

use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize, de};

use super::letters::{spelled, within};

/// The most letters of the person, the host or the author. A longer
/// one is no arrangement: each is part of the key, and one cut would
/// stand for another that begins the same.
const NAME_MOST: usize = 100;

/// The most letters of the repository, part of the key as a name is.
const REPOSITORY_MOST: usize = 200;

/// The most paths an arrangement narrows a repository to.
const PATHS_MOST: usize = 32;

/// The most letters of one path.
const PATH_MOST: usize = 300;

/// The most letters of a word an arrangement says of how it was made,
/// kept as said, known here or not.
const WORD_MOST: usize = 64;

/// The most letters of the machine a link brought one from: a
/// machine's name is a file's wherever the mesh keeps one by it.
pub const FROM_MOST: usize = 255;

/// A person's arrangement with one author for one repository of a
/// host. It bears no session and no request: what is asked of the
/// person there later is held against it by whatever answers for them.
///
/// One that can't be read whole is none, and so is one that says more
/// than this node reads. A reader that took what it could would post
/// in the person's name where a newer writer narrowed the arrangement,
/// or by one no surface was proved for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arrangement {
    /// Who arranged it. Never empty, and at most [`NAME_MOST`] letters.
    #[serde(deserialize_with = "person")]
    pub person: String,
    /// The host the author asks on, as the newest write said it.
    #[serde(deserialize_with = "host")]
    pub host: String,
    /// The author's login on that host, as the newest write said it.
    #[serde(deserialize_with = "author")]
    pub author: String,
    /// The one repository it covers, as its host names it and as the
    /// newest write said it. No arrangement covers every repository.
    #[serde(deserialize_with = "repository")]
    pub repository: String,
    /// The paths it narrows the repository to, each as its repository
    /// says a path from its top; empty for the whole repository. Whether
    /// a request falls under them is for whatever reads this to judge.
    #[serde(deserialize_with = "paths")]
    pub paths: Vec<String>,
    /// What the person bid of a post under it.
    pub mode: Mode,
    /// Whether it stands.
    pub state: State,
    /// What made it, in its writer's word, such as `press`.
    #[serde(deserialize_with = "by")]
    pub by: String,
    /// The surface of theirs it was made at, as the node that took it
    /// proved. One that names none is none: the person's own login
    /// proves nothing, since each of their sessions runs under it.
    #[serde(deserialize_with = "surface")]
    pub surface: String,
    /// When they made it: since when it stands, or when it ended.
    pub at: Timestamp,
    /// The machine whose link brought it to the node that keeps it,
    /// which that node writes itself; none on one made at the node
    /// that keeps it, which is all a node tells another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "from")]
    pub from: Option<String>,
}

/// What a person bids of a post in their name under an arrangement,
/// the one that holds less back first. An arrangement they no longer
/// want is ended, so it has no word to decline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// It goes.
    Post,
    /// The review is done whole and held for one press of theirs.
    Show,
}

/// Whether an arrangement stands. One ended is kept as a record, so
/// an older one that reaches a node late raises nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// It covers what it says.
    Stands,
    /// It covers nothing more.
    Ended,
}

/// What an arrangement is kept by: its person as said, then its host,
/// its author and its repository with their ASCII letters made small.
pub type Key = (String, String, String, String);

impl Arrangement {
    /// What it is kept by: a node holds one arrangement of a person
    /// with an author for a repository of a host. A host's names take
    /// no heed of case, so two that differ only by it are one here,
    /// and ending one written `Wren` ends the one written `wren`.
    #[must_use]
    pub fn key(&self) -> Key {
        (
            self.person.clone(),
            self.host.to_ascii_lowercase(),
            self.author.to_ascii_lowercase(),
            self.repository.to_ascii_lowercase(),
        )
    }

    /// Whether this one takes the place of `held`, an arrangement by
    /// the same key: where it was made later, and of two made at the
    /// same instant, where it is ended, then where it holds more back,
    /// a show over a post and one narrowed to paths over the whole
    /// repository's, then by the greater `by`, `surface`, `paths` and
    /// names as said, by their bytes. One that is none of these
    /// writes over nothing, so whatever order arrangements reach a node
    /// in, it ends holding the same one.
    #[must_use]
    pub fn replaces(&self, held: &Self) -> bool {
        self.order() > held.order()
    }

    /// Whether whatever answers for the person posts under this one:
    /// only where it stands and they bid a post.
    #[must_use]
    pub fn posts(&self) -> bool {
        self.state == State::Stands && self.mode == Mode::Post
    }

    /// What two arrangements by one key are told apart by, the
    /// weightiest first.
    fn order(&self) -> impl PartialOrd + '_ {
        let made = (self.at, self.state, self.mode, !self.paths.is_empty());
        let said = (&self.host, &self.author, &self.repository);
        (made, &self.by, &self.surface, &self.paths, said)
    }
}

/// Who arranged it, where it is 1 to [`NAME_MOST`] letters.
fn person<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    within(String::deserialize(said)?, NAME_MOST, "person")
}

/// The host, where it is a name of 1 to [`NAME_MOST`] letters that
/// ends with no dot: with one it would be keyed apart from itself.
fn host<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    let host = name(String::deserialize(said)?, NAME_MOST, "host")?;
    if host.ends_with('.') {
        return Err(de::Error::custom("`host` ends with a dot"));
    }
    Ok(host)
}

/// The author, where it is a name of 1 to [`NAME_MOST`] letters.
fn author<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    name(String::deserialize(said)?, NAME_MOST, "author")
}

/// The repository, where it is a name of 1 to [`REPOSITORY_MOST`]
/// letters.
fn repository<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    name(String::deserialize(said)?, REPOSITORY_MOST, "repository")
}

/// `said`, where it is a name on a host of 1 to `most` letters, each
/// an ASCII letter that shows: the key folds ASCII case alone, so a
/// name in any other letters could be two here and one on its host.
/// None begins with `-` ([`undashed`]).
fn name<E: de::Error>(said: String, most: usize, what: &str) -> Result<String, E> {
    let said = within(said, most, what)?;
    if !said.chars().all(|letter| letter.is_ascii_graphic()) {
        return Err(E::custom(format_args!(
            "`{what}` holds a letter no name on a host does; a name is ASCII letters that show"
        )));
    }
    undashed(said, what)
}

/// `said`, where it doesn't begin with `-`: a tool handed one that
/// does reads it as other than a name.
fn undashed<E: de::Error>(said: String, what: &str) -> Result<String, E> {
    if said.starts_with('-') {
        return Err(E::custom(format_args!(
            "`{what}` begins with `-`, which a tool handed it reads as other than a name"
        )));
    }
    Ok(said)
}

/// How it was made, where it is 1 to [`WORD_MOST`] letters, each one
/// that shows, with no blank at either end and no `-` at its start.
fn by<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    let by = spelled(String::deserialize(said)?, WORD_MOST, "by")?;
    undashed(by, "by")
}

/// The surface it was made at, where it is 1 to [`WORD_MOST`] letters.
fn surface<'de, D: Deserializer<'de>>(said: D) -> Result<String, D::Error> {
    within(String::deserialize(said)?, WORD_MOST, "surface")
}

/// The machine a link brought it from, where it is one's name
/// ([`names_a_machine`]). One that says none in so many words, or
/// another thing than a name, is no arrangement.
fn from<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let from = String::deserialize(said)?;
    if !names_a_machine(&from) {
        return Err(de::Error::custom("`from` names no machine"));
    }
    Ok(Some(from))
}

/// Whether `from` is a machine's name: 1 to [`FROM_MOST`] letters,
/// each one a file's name on the mesh holds.
#[must_use]
pub fn names_a_machine(from: &str) -> bool {
    from.len() <= FROM_MOST && crate::store::folders::safe(from).is_ok()
}

/// The paths, where they are [`PATHS_MOST`] at the most and each is a
/// path from its repository's top ([`path`]).
fn paths<'de, D: Deserializer<'de>>(said: D) -> Result<Vec<String>, D::Error> {
    let said = Vec::<String>::deserialize(said)?;
    if said.len() > PATHS_MOST {
        return Err(de::Error::custom(format_args!(
            "`paths` are {PATHS_MOST} at the most"
        )));
    }
    said.into_iter()
        .enumerate()
        .map(|(before, said)| path(before + 1, said))
        .collect()
}

/// `said`, the path at `place` in its list counted from 1, where it is
/// said from its repository's top: 1 to [`PATH_MOST`] letters, none of
/// them one that draws nothing, in steps a slash parts, none empty,
/// `.` or `..`, which would name what lies outside the repository or
/// one path twice, and none begun by `-` or `:`, which a tool that is
/// handed a path reads as other than one. A refusal names the path by
/// its place, never by its letters, which may run past what a refusal
/// holds.
fn path<E: de::Error>(place: usize, said: String) -> Result<String, E> {
    let letters = said.chars().count();
    if letters == 0 || letters > PATH_MOST {
        return Err(E::custom(format_args!(
            "path {place} of `paths` is 1 to {PATH_MOST} letters"
        )));
    }
    if said.chars().any(crate::declared::escaped) {
        return Err(E::custom(format_args!(
            "path {place} of `paths` holds a letter that draws nothing"
        )));
    }
    let apart = |step: &str| matches!(step, "" | "." | "..") || step.starts_with(['-', ':']);
    if said.split('/').any(apart) {
        return Err(E::custom(format_args!(
            "path {place} of `paths` isn't said from its repository's top: a path is steps a \
             slash parts, none of them empty, `.` or `..` and none begun by `-` or `:`"
        )));
    }
    Ok(said)
}
