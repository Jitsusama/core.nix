//! How an armed node cordons a machine its watch would empty, before
//! it empties it, and when the cordon comes off.

use std::path::Path;

use super::super::Shared;
use super::Line;
use super::armed::May;
use super::empties::{Asked, Hands, With};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// What one look of an armed node does of cordons, by its `line`,
    /// on the machines it `may` stop, answering the emptying to
    /// begin, if any, and laying the machines it cordons now for its
    /// machine's record to say. What it does is kept as a line in
    /// `folder`.
    pub(super) async fn cordons_by(
        &self,
        line: &Line,
        may: &May,
        (lands, with): (&[String], Option<With>),
        hands: &Hands,
        folder: &Path,
    ) -> Option<Asked> {
        todo!()
    }
}
