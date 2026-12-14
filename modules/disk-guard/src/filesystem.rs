//! A filesystem a pass works on: how much space it has, and settling it
//! so what a pass took there comes back to be measured.

use crate::band::Space;
use crate::host::STOPPED;
use crate::pace::{Pacer, Settling, Stopped};
use crate::pass::Disk;
use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

/// What measures the space of the filesystem a path is on: the
/// machine's own call, or what a case hands a guard in its place. A
/// guard's heartbeat measures on a thread of its own.
pub type Measure = Arc<dyn Fn(&Path) -> io::Result<Space> + Send + Sync>;

/// One filesystem, measured and settled through a path on it. It settles
/// hurried, asking for a commit, unless it's patient.
pub struct Filesystem {
    path: PathBuf,
    measure: Measure,
    started: Instant,
    settling: Settling,
    pacer: Option<Rc<RefCell<Pacer>>>,
    images: Vec<PathBuf>,
}

impl Filesystem {
    pub fn new(path: &Path) -> Self {
        Filesystem {
            path: path.to_owned(),
            measure: Arc::new(crate::sys::space),
            started: Instant::now(),
            settling: Settling::Hurried,
            pacer: None,
            images: Vec::new(),
        }
    }

    /// Settles the filesystems at `images` first, each an image on this one
    /// that discards what it frees, as its journal commits: until then what
    /// a pass took there hasn't come back here to be measured.
    #[must_use]
    pub fn after(mut self, images: Vec<PathBuf>) -> Self {
        self.images = images;
        self
    }

    /// Settles through `pacer`, which beats while a settle waits, since a
    /// patient one waits out the filesystem's next commit.
    #[must_use]
    pub fn paced(mut self, pacer: Rc<RefCell<Pacer>>) -> Self {
        self.pacer = Some(pacer);
        self
    }

    /// Has `measure` read its space in place of the disk.
    #[must_use]
    pub fn measured_by(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    /// Settles by waiting for the filesystem's own commit, for a pass that
    /// can wait.
    #[must_use]
    pub fn patient(mut self) -> Self {
        self.settling = Settling::Patient;
        self
    }
}

impl Disk for Filesystem {
    fn space(&mut self) -> io::Result<Space> {
        (self.measure)(&self.path).map_err(|error| doing("measuring its space", &error))
    }

    fn settle(&mut self) -> io::Result<()> {
        let (path, settling) = (self.path.clone(), self.settling);
        let images = self.images.clone();
        let settle = move || {
            for image in &images {
                crate::sys::settle(image, Settling::Hurried)?;
            }
            crate::sys::settle(&path, settling)
        };
        let settled = match &self.pacer {
            Some(pacer) => pacer
                .borrow_mut()
                .waiting(settle)
                .unwrap_or_else(|Stopped| Err(io::Error::other(STOPPED))),
            None => settle(),
        };
        settled.map_err(|error| doing("settling what went", &error))
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }
}

/// An error that says what the pass was doing when it came, so the
/// journal's "failed" tells measuring from settling.
fn doing(what: &str, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{what}: {error}"))
}
