//! The program a provider's way runs, which a links file may come to
//! name by another path while the way stands, and the ways a node's
//! links files have had dialled, so a line that only moves that path
//! is known as the way it names.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, PoisonError, RwLock};

use super::{Dial as _, Program, Way};

/// The program a way through a provider runs, by its path or as found
/// on `PATH`. Every copy of the way shares the one word, so where a
/// links file comes to name the program by another path, as an update
/// moves it, the way's next dial runs it there and no link ends for
/// it. Two are equal where they name the same program now.
#[derive(Debug, Clone)]
pub struct Runs(Arc<RwLock<String>>);

impl Runs {
    /// The program as it is named now.
    #[must_use]
    pub fn now(&self) -> String {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The program's file name alone, which an update that moves the
    /// rest of its path leaves as it was: the whole word where it has
    /// none.
    #[must_use]
    pub fn file_name(&self) -> String {
        let program = self.now();
        let name = Path::new(&program).file_name();
        name.and_then(std::ffi::OsStr::to_str)
            .map_or_else(|| program.clone(), str::to_owned)
    }

    /// Names the program by `path` from now on, for every copy.
    fn moves_to(&self, path: String) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = path;
    }
}

impl From<String> for Runs {
    fn from(program: String) -> Self {
        Self(Arc::new(RwLock::new(program)))
    }
}

impl From<&str> for Runs {
    fn from(program: &str) -> Self {
        program.to_owned().into()
    }
}

impl PartialEq for Runs {
    fn eq(&self, other: &Self) -> bool {
        self.now() == other.now()
    }
}

impl Eq for Runs {}

impl std::fmt::Display for Runs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.now())
    }
}

impl Program {
    /// How a links file knows the way ([`Way::known`]): by its
    /// program's file name and its place.
    pub(in crate::link) fn known(&self) -> String {
        format!("{}:{}", self.program.file_name(), self.place)
    }
}

/// The ways a node's lists and links files have had dialled, so a line
/// that names one of them again is dialled no second time. A way named
/// up front, and one over SSH, is held as it is described. A
/// provider's way a file's line had dialled is held as that file
/// knows it ([`Way::known`]): by its program's file name and its
/// place, which an update that moves the program's path leaves as
/// they were.
#[derive(Debug, Clone, Default)]
pub(in crate::link) struct Dialled {
    /// Each way named up front, and each over SSH a file's line had
    /// dialled, as it is described.
    described: HashSet<String>,
    /// Each provider's way a file's line had dialled, by how the file
    /// knows it.
    programs: HashMap<String, Kept>,
}

/// A provider's way a file's line had dialled.
#[derive(Debug, Clone)]
struct Kept {
    /// The way, sharing the word of which program it runs.
    way: Program,
    /// Each line said on the log as passed over for it since it last
    /// moved, as described.
    passed_over: HashSet<String>,
}

impl Dialled {
    /// Keeps `dial`, a way named up front, as dialled. It runs the
    /// program the node was started with whatever a file says after.
    pub(in crate::link) fn lists(&mut self, dial: &Way) {
        self.described.insert(dial.describe());
    }

    /// Takes `dial`, which a line of `file` names, as a way to dial
    /// now, or answers false where it is dialled already: as
    /// described, or as a provider's way a line of a file had
    /// dialled. A line that names such a way by another path than
    /// the one it runs is said on the log the once, so a second
    /// program of the same file name for the place isn't passed over
    /// in silence: whether the two are one program the file's words
    /// don't tell.
    pub(in crate::link) fn takes(&mut self, dial: &Way, file: &Path) -> bool {
        let described = dial.describe();
        if self.described.contains(&described) {
            return false;
        }
        let Way::Program(way) = dial else {
            return self.described.insert(described);
        };
        match self.programs.entry(dial.known()) {
            Entry::Vacant(free) => {
                let (way, passed_over) = (way.clone(), HashSet::new());
                free.insert(Kept { way, passed_over });
                true
            }
            Entry::Occupied(mut kept) => {
                let (kept, file) = (kept.get_mut(), file.display());
                let runs = kept.way.describe();
                if runs != described && kept.passed_over.insert(described.clone()) {
                    said!(
                        "the links file {file} names {described}, which stands dialled as \
                         {runs}, a program of the same file name for the same place by \
                         another path: nothing is dialled for it while a line names {runs}"
                    );
                }
                false
            }
        }
    }

    /// Forgets the way a file knows as `known`, whose link ends, so a
    /// line that names it after is dialled afresh.
    pub(in crate::link) fn forgets(&mut self, known: &str) {
        if self.programs.remove(known).is_none() {
            self.described.remove(known);
        }
    }

    /// Has each provider's way a line of `file` had dialled run its
    /// program by the path the file names now, where no line that
    /// names the way names the path it runs and one names another:
    /// the first of them, as the file is written. `named` is the
    /// ways the lines this read took name, and `unended` the file's
    /// last line where that has no newline yet. Such a line is
    /// among those taken only once a second read finds it the same,
    /// since it may be a longer line caught part-way: until then no
    /// way moves to the path it names, but it holds a way to that
    /// path all the same, since the write it is caught in may end
    /// there. The way stands as it was dialled, so no link ends and
    /// nothing is dialled for it, and the log says the move the
    /// once. What was said passed over for the way was said of the
    /// path it ran, so a line passed over from here is said anew.
    /// One file of programs is followed, so each such way is that
    /// file's.
    pub(in crate::link) fn moves(&mut self, named: &[Way], unended: Option<&str>, file: &Path) {
        // Each line taken by how the file knows it, in the file's
        // order, so a read costs by its lines and not by their square.
        let mut whole: HashMap<String, Vec<&Program>> = HashMap::new();
        for named in named {
            if let Way::Program(line) = named {
                whole.entry(line.known()).or_default().push(line);
            }
        }
        let unended = unended.and_then(|line| Program::parse(line).ok());
        let unended = unended.map(|line| (line.known(), line));
        for (known, Kept { way, passed_over }) in &mut self.programs {
            let lines = whole.get(known).map_or(&[][..], Vec::as_slice);
            let last = unended.as_ref().filter(|(of, _)| of == known);
            let last = last.map(|(_, line)| line);
            let runs = |line: &Program| line.program == way.program;
            if lines.iter().copied().chain(last).any(runs) {
                continue;
            }
            let Some(to) = lines.first() else {
                continue;
            };
            let was = way.describe();
            way.program.moves_to(to.program.now());
            passed_over.clear();
            said!(
                "the links file {} names {} where it named {was}, a program of the same \
                 file name for the same place by another path: its way stands as dialled, \
                 and its next dial runs the program by the path named now",
                file.display(),
                way.describe()
            );
        }
    }
}
