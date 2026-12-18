//! What a plan pretends of each disk it shows a pass on: its room, its
//! lines and its band, and the band its young generations are judged in.

use crate::band::{Band, Space, Thresholds};
use crate::daemon::Guard;
use crate::units::Size;
use std::path::Path;

impl Guard {
    /// The room, the lines and the band a plan pretends for the disk at
    /// `path`: as it measures, or in `band` or with `free` bytes free
    /// where one is given, and none where it won't measure.
    pub(super) fn pretended(
        &self,
        path: &Path,
        band: Option<Band>,
        free: Option<Size>,
    ) -> Option<(Space, Thresholds, Band)> {
        let space = self.space(path).ok()?;
        let thresholds = Thresholds::new(&self.config.bands, space.total);
        // A band asked for alone is pretended by free space just short
        // of it, so a plan for nearly full shows what that band would take.
        let short_of = match band {
            Some(Band::Filling) => Some(thresholds.filling),
            Some(Band::NearlyFull) => Some(thresholds.nearly_full),
            Some(Band::CriticallyFull) => Some(thresholds.critically_full),
            Some(Band::Healthy) | None => None,
        };
        let pretended = match (free, short_of) {
            (Some(free), _) => free.of(space.total),
            (None, Some(start)) => space.free.min(start.saturating_sub(1)),
            (None, None) => space.free,
        };
        let space = Space {
            free: pretended,
            ..space
        };
        let band = band.unwrap_or_else(|| thresholds.band(&space, Band::Healthy));
        Some((space, thresholds, band))
    }

    /// Judges each disk's young generations in the band a plan pretends
    /// for it. A plan's guard steps no disk: left as a guard is born, a
    /// plan for a filling disk showed none of them going.
    pub(super) fn judges_as_pretended(&mut self, band: Option<Band>, free: Option<Size>) {
        let paths: Vec<_> = (self.watched.iter())
            .map(|(&device, watched)| (device, watched.path.clone()))
            .collect();
        for (device, path) in paths {
            let pretended = self.pretended(&path, band, free);
            if let (Some((.., judged)), Some(watched)) = (pretended, self.watched.get_mut(&device))
            {
                watched.judged = judged;
            }
        }
    }
}
