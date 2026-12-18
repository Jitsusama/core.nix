//! What the machine that made an agents' machine shut, put to rest as
//! it moves and taken up again as the node starts.
//!
//! A node that started again knew nothing its maker had shut, so its
//! first gathering took every sense of such a unit until the maker
//! said shut once more, and a cell whose harness keeps a refused sense
//! said read that as its unit open. So each unit named as refused to
//! a cell ([`Named`]) is kept in a file ([`shut`]), written as a
//! gathering ends where it moved, and a node that starts over it
//! holds each as shut and as named from its start, due to be asked of
//! now: the cell that comes to it, at its first gathering or a later
//! one, is refused as the node before it refused it
//! ([`super::let_go::let_go`]), and its maker is asked at once.
//!
//! A unit rests under the machine that shut it, and only that
//! machine's answer opens it ([`Sensing::opened_by_maker`]). So what
//! rested under a machine that is this one's maker no more is
//! forgotten as what asks the maker starts
//! ([`Sensing::shut_by_maker_alone`]), or it would stand for good.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::super::sensed::shut;
use super::let_go::{self, Named};
use super::{Kind, SHUT_BY_MAKER_MOST, Sensing, Shut};

/// Where what the maker shut rests, and what last rested there.
#[derive(Default)]
pub(super) struct Rests {
    /// The file, none where the node keeps nothing through a start.
    file: Option<PathBuf>,
    /// What the file was last written or read as, and whether the last
    /// writing of it failed, so that is said once.
    last: Mutex<(Vec<u8>, bool)>,
}

impl Sensing {
    /// Takes up what the node before this one kept as shut beside
    /// `receptors`, the receptors' folder: each unit held as shut by
    /// the machine that said so, due to be asked of now, and named as
    /// refused from this moment, so the time a name is carried runs
    /// from the start. A file that isn't what a node keeps there is
    /// said and nothing taken from it.
    pub(super) fn shut_taken_up(&mut self, receptors: Option<&Path>) {
        let Some(file) = receptors.map(shut::file) else {
            return;
        };
        let rested = shut::rested(&file, SHUT_BY_MAKER_MOST).unwrap_or_else(|why| {
            said!("mycelium: {why}");
            BTreeMap::new()
        });
        let due = tokio::time::Instant::now();
        let kept = rested.iter().map(|(unit, held)| {
            let (fence, maker) = (held.fence, held.maker.clone());
            (unit.clone(), Shut { fence, maker, due })
        });
        *(self.shut_by_maker)
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner) = kept.collect();
        let refused = rested.iter().map(|(unit, held)| {
            let (fence, last) = (held.refused, due);
            (unit.clone(), Named { fence, last })
        });
        *(self.refused_last)
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner) = refused.collect();
        let last = Mutex::new((shut::resting(&rested), false));
        self.shut_rests = Rests {
            file: Some(file),
            last,
        };
    }

    /// Names `refused` as what cells were refused at the last
    /// gathering as the machine that made this one shut it, beside
    /// each unit named before whose cell may only be away
    /// ([`let_go::named_on`]), and puts to rest what is kept of each
    /// where that moved ([`Self::rest_shut`]).
    pub(super) fn refused_last_are(&self, refused: BTreeMap<String, Kind>) {
        let kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut named = (self.refused_last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let_go::named_on(&mut named, refused, &kept);
        drop((named, kept));
        self.rest_shut();
    }

    /// Puts to rest each unit named as refused to a cell here
    /// with the machine that shut it and at which fences, where that
    /// isn't what last rested: a gathering that moved none writes
    /// nothing. A writing that fails is said once, and tried at the
    /// next gathering.
    fn rest_shut(&self) {
        let Some(file) = &self.shut_rests.file else {
            return;
        };
        let refused = self.refused_last();
        let kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let resting = refused.into_iter().filter_map(|(unit, refused)| {
            let held = kept.get(&unit)?;
            let (maker, fence) = (held.maker.clone(), held.fence);
            let held = shut::Shut {
                maker,
                fence,
                refused,
            };
            Some((unit, held))
        });
        let resting = shut::resting(&resting.collect());
        drop(kept);
        let mut last = (self.shut_rests.last)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if last.0 == resting {
            return;
        }
        match shut::rest(file, &resting) {
            Ok(()) => *last = (resting, false),
            Err(error) if !std::mem::replace(&mut last.1, true) => said!(
                "mycelium: what this machine's maker shut couldn't be put to rest, so a node \
                 that starts again would take each sense of it until its maker says so once \
                 more: {error}"
            ),
            Err(_) => {}
        }
    }

    /// Forgets each unit kept as shut by a machine other than `maker`,
    /// the one that made this machine, none where none is read as it:
    /// how many were forgotten, so each cell refused one senses it
    /// from the next gathering. Only what rested through a start is
    /// another machine's, and no answer of this one's maker opens it.
    /// Each stays named as refused at the last gathering until the
    /// next, which finds it shut no more, lets it go
    /// ([`super::let_go::let_go`]) and writes it out of what rests.
    pub(in crate::node) fn shut_by_maker_alone(&self, maker: Option<&str>) -> usize {
        let mut kept = (self.shut_by_maker)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was = kept.len();
        kept.retain(|_, held| Some(held.maker.as_str()) == maker);
        was - kept.len()
    }
}
