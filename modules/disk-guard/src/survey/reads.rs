//! What a survey read from disk, and of what, so the journal can name
//! the source that costs the disk most.

use std::collections::BTreeMap;

/// What a survey had read from disk, where a thread's reads can be told:
/// walking its roots for targets and installs, and for each source by
/// name whatever else it read, so the journal names the source that costs
/// the disk most. On 8 December a survey read 10 GB and nothing said of
/// what.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reads {
    /// What the walks of roots read, which the sources share.
    pub walks: u64,
    /// What each source read beside those walks, by name, but one that
    /// read nothing.
    pub sources: BTreeMap<String, u64>,
}

impl Reads {
    /// Counts to the source `name` what its thread read from `began` to
    /// `ended`, less what the walks read meanwhile, which stood at
    /// `walks` as it began.
    pub fn count(&mut self, name: &str, (began, ended): (Option<u64>, Option<u64>), walks: u64) {
        let walking = self.walks.saturating_sub(walks);
        let read = crate::disk_reads::read_between(began, ended)
            .map_or(0, |read| read.saturating_sub(walking));
        if read > 0 {
            *self.sources.entry(name.to_owned()).or_default() += read;
        }
    }

    /// Whether nothing was read, or nothing could be told.
    #[must_use]
    pub fn none(&self) -> bool {
        self.walks == 0 && self.sources.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Reads;

    #[test]
    fn a_source_is_counted_what_it_read_beside_the_walks() {
        let mut reads = Reads::default();
        assert!(reads.none(), "a survey that read nothing read something");
        // A source whose thread read 700 bytes while the walks it shares
        // read 500 of them read 200 itself.
        reads.walks = 500;
        reads.count("builds", (Some(1000), Some(1700)), 0);
        // One that read only what a walk did, one that read nothing, and
        // one whose reads can't be told are left out.
        reads.walks = 800;
        reads.count("installs", (Some(1700), Some(2000)), 500);
        reads.count("trash", (Some(2000), Some(2000)), 800);
        reads.count("logs", (None, Some(2400)), 800);
        reads.count("scratch", (Some(2000), Some(2400)), 800);
        reads.count("scratch", (Some(2400), Some(2500)), 800);
        let sources: Vec<(&str, u64)> = reads
            .sources
            .iter()
            .map(|(name, read)| (name.as_str(), *read))
            .collect();
        assert_eq!(sources, [("builds", 200), ("scratch", 500)]);
        assert!(
            !reads.none(),
            "reads with two sources counted said there were none"
        );
    }
}
