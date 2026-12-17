//! Folders whose lookup fails with no disk held for them, and what
//! the guard says of each for as long as it does.

use super::super::outage::{Outage, Told, lasted};
use crate::WARNING_LEVEL;
use crate::clock::Tick;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The folders of the guard's whose lookup fails with no disk held
/// for them, each from its first such failure until it has been
/// looked up for a minute or a disk is held for it. Which disk such
/// a folder lies on the guard can't tell, so its line says that and
/// no more: the disk may be watched all the same, for another folder
/// on it. A disk is held
/// for a folder found on it before, while it answers where it was
/// mounted, and that disk's own outage says the lookup
/// (`Watched::looked_up`). With none to hold, the failure was
/// thrown away: a guard started while a source's folder couldn't be
/// looked up, or one whose hold another disk's answer had ended,
/// watched no disk for the folder and said nothing, at every step.
#[derive(Default)]
pub(in crate::daemon) struct Unheld(BTreeMap<PathBuf, Outage>);

impl Unheld {
    /// Takes how each folder whose lookup failed at `tick` stands:
    /// why it failed, where no disk is held for it, and nothing
    /// where one is. Answers what is to be said, each line whole:
    /// that a folder's lookup fails and no disk is watched for it,
    /// as that begins and a day on, and that it fails no longer
    /// once the folder has been looked up for a minute, found or
    /// gone. A folder a disk is held for from now is said by that
    /// disk's outage, so its own ends here: left to read on, it was
    /// said to fail no longer a minute into a lookup that failed
    /// still. It ends with a line of its own, since the disk's
    /// outage says nothing where another folder had begun it, and
    /// the journal's last word of the folder was then that no disk
    /// was watched for it.
    pub(super) fn looked_up(
        &mut self,
        tick: &Tick,
        failed: &BTreeMap<&Path, Option<String>>,
    ) -> Vec<String> {
        let mut said = Vec::new();
        for (path, why) in failed {
            let Some(why) = why else {
                if self.0.remove(*path).is_some() {
                    said.push(format!(
                        "disk-guard: looking up {} fails again, with the disk it was \
                         found on held for it now",
                        path.display()
                    ));
                }
                continue;
            };
            let outage = self.0.entry(path.to_path_buf()).or_default();
            let Some(told) = outage.failed(tick, why) else {
                continue;
            };
            let unwatched = format!(
                "{WARNING_LEVEL}disk-guard: looking up {}: {why}; the guard knows no \
                 disk it lies on, so watches none for it until it is found",
                path.display()
            );
            said.push(match told {
                Told::Begins => unwatched,
                Told::Lasts {
                    since,
                    failed: tries,
                    ..
                } => {
                    let since = crate::clock::stamp(since);
                    format!("{unwatched}, {tries} steps since {since}")
                }
            });
        }
        self.0.retain(|path, outage| {
            if failed.contains_key(path.as_path()) {
                return true;
            }
            let Some(over) = outage.read(tick) else {
                return true;
            };
            said.push(format!(
                "disk-guard: looking up {} fails no longer: {}",
                path.display(),
                lasted(&over, "step")
            ));
            false
        });
        said
    }
}

#[cfg(test)]
mod tests {
    use super::Unheld;
    use crate::WARNING_LEVEL;
    use crate::clock::Tick;
    use crate::pool::pool;
    use std::collections::BTreeMap;
    use std::io;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    const DAY: f64 = 86_400.0;

    /// What `unheld` says at `seconds` of the folder `/gone/scratch`,
    /// whose lookup then failed with no disk held (`Some(false)`),
    /// failed with one held (`Some(true)`) or didn't fail: each line
    /// without its date.
    fn says(unheld: &mut Unheld, seconds: f64, failed: Option<bool>) -> Vec<String> {
        let why = failed.map(|held| (!held).then(|| "too many links".to_owned()));
        let failed: BTreeMap<&Path, _> = why
            .into_iter()
            .map(|why| (Path::new("/gone/scratch"), why))
            .collect();
        let undated = |line: String| match line.split_once(" steps since ") {
            Some((line, _)) => format!("{line} steps since"),
            None => {
                (line.rsplit_once(" at ")).map_or_else(|| line.clone(), |(told, _)| told.to_owned())
            }
        };
        let tick = Tick {
            wall: seconds,
            monotonic: seconds,
            suspended: 0.0,
            boot: String::new(),
        };
        let said = unheld.looked_up(&tick, &failed);
        said.into_iter().map(undated).collect()
    }

    // A folder whose lookup fails with no disk to hold for it is
    // said, as that begins and a day on, and once it has been looked
    // up for a minute: thrown away, a guard started while a source's
    // folder couldn't be looked up watched no disk for it and said
    // nothing. A lookup that fails inside the minute is part of the
    // same telling.
    #[test]
    fn a_lookup_that_fails_with_no_disk_held_is_said_as_it_begins_a_day_on_and_once_over() {
        let mut unheld = Unheld::default();
        let unwatched = format!(
            "{WARNING_LEVEL}disk-guard: looking up /gone/scratch: too many links; the \
             guard knows no disk it lies on, so watches none for it until it is found"
        );
        let steps = [
            (0.0, Some(false)),
            (5.0, Some(false)),
            (DAY, Some(false)),
            (DAY + 5.0, None),
            (DAY + 10.0, Some(false)),
            (DAY + 15.0, None),
            (DAY + 70.0, None),
            (DAY + 75.0, None),
            (DAY + 80.0, None),
        ];
        let said = steps.map(|(seconds, failed)| says(&mut unheld, seconds, failed));
        let over = "disk-guard: looking up /gone/scratch fails no longer: 4 steps went \
                    unread, the first";
        assert_eq!(
            said,
            [
                vec![unwatched.clone()],
                vec![],
                vec![format!("{unwatched}, 3 steps since")],
                vec![],
                vec![],
                vec![],
                vec![],
                vec![over.to_owned()],
                vec![],
            ],
            "a folder's lookup that failed with no disk held wasn't said as a warning \
             as it began and a day on, with its steps; or its end wasn't said once, \
             plainly, a minute after the last lookup that failed, with every step \
             counted; or something was said between"
        );
    }

    // A folder a disk is held for is said by that disk's outage:
    // its own ends as the hold begins, with one line that says so.
    // Left to read on, it was said to fail no longer a minute into a
    // lookup that failed still; ended with no line, the journal's
    // last word of it was that no disk was watched for it.
    #[test]
    fn a_lookup_a_disk_comes_to_be_held_for_ends_with_one_line_of_the_hold() {
        let mut unheld = Unheld::default();
        let steps = [
            (0.0, Some(false)),
            (5.0, None),
            (10.0, Some(true)),
            (15.0, Some(true)),
            (80.0, None),
        ];
        let said = steps.map(|(seconds, failed)| says(&mut unheld, seconds, failed));
        let handed = "disk-guard: looking up /gone/scratch fails again, with the disk \
                      it was found on held for it now";
        assert_eq!(
            (said.each_ref().map(Vec::len), &said[2][..], unheld.0.len()),
            ([1, 0, 1, 0, 0], &[handed.to_owned()][..], 0),
            "a folder whose lookup failed with no disk held, found and then failing \
             with one held, was said to fail no longer; or the hold wasn't said \
             once, plainly, as it began; or its outage stayed open"
        );
    }

    // A folder two sources name is looked up once for each. With
    // descriptors short a look fails at one try and not at the next:
    // failed for one source and found for the other, the folder was
    // said to have no disk watched for it at a step that watched its
    // disk with the folder under it.
    #[test]
    fn a_folder_found_at_one_of_a_steps_looks_is_said_to_have_no_disk_at_neither() {
        let home = tempfile::tempdir().unwrap();
        let scratch = home.path().join("scratch");
        let mut guard = crate::daemon::tests::watching(home.path());
        let again = guard.config.sources["scratch"].clone();
        guard
            .config
            .sources
            .insert("scratch-again".to_owned(), again);
        let failed = AtomicBool::new(false);
        guard.lookup_with(Arc::new(move |path: &Path| {
            if path == scratch.as_path() && !failed.swap(true, Ordering::Relaxed) {
                return Err(io::Error::other("out of descriptors"));
            }
            pool(path)
        }));
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        let said = guard.watch(&tick);
        assert_eq!(
            (said, guard.watched.len()),
            (vec![], 1),
            "a folder whose lookup failed for one source and found its disk for \
             another was said to have no disk watched for it, or its disk isn't watched"
        );
    }
}
