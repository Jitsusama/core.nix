//! What a hypha's README says of the hypha above its own, as its
//! front matter's `parent` words it.

use std::io;

use super::super::{Places, parent, readme_at};

#[cfg(test)]
thread_local! {
    /// How many times this thread has read a hypha's README to ask
    /// which hypha it names above its own, so a test can tell an ask
    /// that read one from one that didn't.
    pub(in crate::share::exchange) static NAMED_READ: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// The hypha a README names above its own, as the README words it:
/// its front matter's `parent`, and none where it names none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::share::exchange) struct Named(pub(in crate::share::exchange) Option<String>);

impl Places {
    /// The hypha the README of hypha `id` names above its own, as
    /// the README words it ([`Named`]), with no record asked for
    /// ([`Self::named_here`]): none where no README is there.
    ///
    /// # Errors
    ///
    /// When the README is there and can't be read ([`readme_at`]).
    pub(in crate::share::exchange) fn parent_word(&self, id: &str) -> io::Result<Option<Named>> {
        #[cfg(test)]
        NAMED_READ.set(NAMED_READ.get() + 1);
        let readme = readme_at(&self.record(id).join("README.md"))?;
        Ok(readme.map(|readme| Named(parent(&readme))))
    }
}
