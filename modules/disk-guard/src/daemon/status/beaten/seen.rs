//! What a case reads of who is out, beside what a guard says of it.

use super::{Asking, Beaten, By};
use std::path::PathBuf;

impl Beaten {
    /// What the step is held as out on: each path, and what it asks
    /// of it. A case reads here what a beat that found the step out
    /// would name.
    pub(in crate::daemon) fn out_on(&self) -> Vec<(PathBuf, Asking)> {
        let steps = self.out.iter().filter(|out| out.by == By::Step);
        steps.map(|out| (out.path.clone(), out.asking)).collect()
    }
}
