//! What work to be placed is asked as, by the flags that say it.

use mycelium::placement::{Need, Work};

use super::need;

/// Work to be placed, as its flags say it.
#[derive(clap::Args)]
pub(super) struct Asked {
    /// What a machine must be, as `kind=value`: `machine`, `system`,
    /// `arch`, `reach`, `accelerator`, `tool` (one the realm's kit
    /// holds), `cores` (that many free of the heavy runs the machine
    /// says it has in hand), `memory` (that many GiB free of what those
    /// runs said and the machine uses; each a run's need alone, which a
    /// start is refused for naming) or `other` (any machine but the one
    /// named), such as `system=linux`, `tool=gcloud`, `cores=12` or
    /// `memory=64`, or `cloud` alone for a machine that costs money;
    /// given again for each.
    #[arg(long = "need", value_parser = need)]
    pub(super) needs: Vec<Need>,
    /// What a machine had rather be, in the same words, most wanted first.
    #[arg(long = "prefer", value_parser = need)]
    pub(super) prefers: Vec<Need>,
    /// A taint the work doesn't mind, by its key, such as `on-battery`.
    #[arg(long = "tolerate")]
    pub(super) tolerates: Vec<String>,
    /// Says a machine out of reach for now would do. Where only such a
    /// machine would take the work, a placing answers `pending` rather
    /// than refused; a run or a start is refused all the same, and told
    /// that such a machine would do.
    #[arg(long)]
    pub(super) may_wait: bool,
    /// How long the work runs, such as `90m` or `2h`, so it goes nowhere
    /// that leaves before then.
    #[arg(long)]
    pub(super) lasts: Option<jiff::SignedDuration>,
}

impl From<Asked> for Work {
    fn from(asked: Asked) -> Self {
        Work {
            needs: asked.needs,
            prefers: asked.prefers,
            tolerates: asked.tolerates,
            may_wait: asked.may_wait,
            lasts: asked.lasts,
            fence: None,
        }
    }
}
