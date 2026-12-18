//! The words a node asks no lay in, where it is told a session's
//! parts all landed, the lines its log says of a lay it asked, and
//! the line the landing end says where its node didn't take that
//! word. Each is named here and says nothing yet.

/// What `here`'s node says of a word whose `quest`, `session` or
/// `from` is no plain name.
#[must_use]
pub fn no_landing_said(_here: &str) -> String {
    String::new()
}

/// What `here`'s node says where it shares no hyphae.
#[must_use]
pub fn shares_none(_here: &str) -> String {
    String::new()
}

/// What `here`'s node says where it holds no done file of `session`
/// from `from` whose every part lies whole.
#[must_use]
pub fn not_whole(_here: &str, _from: &str, _session: &str) -> String {
    String::new()
}

/// The line a node says once the lay of `session`'s scratch is the
/// laid run `name`.
#[must_use]
pub fn laid_as(_session: &str, _name: &str) -> String {
    String::new()
}

/// How the laid run that lays a session's scratch stands once its
/// end was waited for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It ended with this code.
    Code(i32),
    /// It ended 0 and this many of its parts still lie where they
    /// landed.
    Left(u64),
    /// Its machine ended it as its life of this many seconds passed.
    ByLife(u64),
    /// It runs still, past its life of this many seconds.
    Runs(u64),
    /// It ended and nothing kept how.
    NotKept,
}

/// The line a node says of the lay of `session`'s scratch, the laid
/// run `name`, once it stands as `end` says, with the `last` line it
/// said where it said one.
#[must_use]
pub fn ended(_session: &str, _name: &str, _end: End, _last: Option<&str>) -> String {
    String::new()
}
