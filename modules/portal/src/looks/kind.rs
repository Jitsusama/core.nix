//! What a look points at, and the word the list says of it.

/// What a look points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A pull request, on the web.
    Pull,
    /// Any other page on the web, or one of this machine's own
    /// sites.
    Page,
    /// A file whose words the want carries.
    File,
    /// A file on the machine the portal runs on, where its session
    /// runs too: its path names the file itself.
    Here,
    /// Something on the session's own machine that the want carries
    /// nothing of: a path, a diff or a terminal there.
    There,
    /// The question its session asks him (asked.rs): it points at
    /// its own cell, and is listed among no looks.
    Asked,
    /// Something its session waits on him to do (todos.rs): it
    /// points at its own cell, and is listed among the looks.
    ToDo,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Pull => "pull request",
            Self::Page => "page",
            Self::File => "file",
            Self::Here => "file on this machine",
            Self::There => "on its machine",
            Self::Asked => "question",
            Self::ToDo => "to-do",
        }
    }
}
