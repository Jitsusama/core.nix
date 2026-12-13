//! Why an ask's file couldn't be read, and whose doing that is taken
//! as, which sets the level the journal is told of it at.

use std::path::Path;

/// Why a file couldn't be read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shut {
    /// In the system's words.
    pub why: String,
    /// Whether it is a fault its asker lays on its own file at no
    /// cost: a mode that shuts it, or a lease taken on it.
    askers: bool,
}

impl Shut {
    /// Why opening or reading the file at `path` failed with `why`.
    ///
    /// A lease is on the file itself. A right refused is taken as
    /// the file's own mode where the path can still be looked at,
    /// or where the file is gone by then and its folder can be
    /// (`own`), which needs every folder on the way searched. Where
    /// neither can, it is a folder's, and no doing of this ask's.
    /// Told by the error's number alone, the asks' folder shut to
    /// the daemon refused every yes at a level the machine's day
    /// doesn't read (a council, 2026-12-13).
    #[must_use]
    pub fn of(why: &std::io::Error, path: &Path) -> Shut {
        let askers = match why.raw_os_error() {
            Some(libc::EAGAIN) => true,
            Some(libc::EACCES) => Self::own(path),
            _ => false,
        };
        Shut {
            why: why.to_string(),
            askers,
        }
    }

    /// Whether a right refused at `path` is of the file's own mode,
    /// by a look made once the opening had failed. The two aren't
    /// one moment: a file its asker shut and then took away is gone
    /// by the look, and is its asker's where the folder it stood in
    /// can be looked at. A look that fails for any other cause
    /// shows nothing of whose the fault is, so it is the machine's:
    /// read as a folder's whatever it failed for, a file gone by
    /// then was warned of against the machine's day (a council,
    /// 2026-12-13). A rule that refuses the opening and still lets
    /// the path be looked at, as one confining the daemon might,
    /// reads as the asker's: nothing here tells the two apart.
    fn own(path: &Path) -> bool {
        match std::fs::symlink_metadata(path) {
            Ok(_) => true,
            Err(gone) if gone.kind() == std::io::ErrorKind::NotFound => path
                .parent()
                .is_some_and(|folder| std::fs::symlink_metadata(folder).is_ok()),
            Err(_) => false,
        }
    }

    /// The level the journal is told of it at: a warning for a fault
    /// of the machine's, as no descriptor left, and a notice for one
    /// its asker lays on its own file. A warning counts against the
    /// machine's day, and said at one, each yes to a file its asker
    /// had shut was a fault of the machine's (a council, 2026-12-13).
    /// This bounds what an asker does to its own file, and no more:
    /// a program of the daemon's own account can still lay a fault
    /// that reads as the machine's, by what it puts where the asks'
    /// folder stands.
    #[must_use]
    pub const fn level(&self) -> u8 {
        if self.askers { 5 } else { 4 }
    }
}

#[cfg(test)]
mod tests {
    use super::Shut;
    use std::io::Error;
    use std::path::Path;

    /// The level a fault numbered `number` is told at, of a file at
    /// `path`.
    fn level(number: i32, path: &str) -> u8 {
        Shut::of(&Error::from_raw_os_error(number), Path::new(path)).level()
    }

    #[test]
    fn a_lease_on_the_file_is_its_askers_and_no_descriptor_left_is_the_machines() {
        // No case lays a lease, so that its number reads as the
        // asker's was held by nothing: struck from the list, every
        // case passed (a council, 2026-12-13).
        assert_eq!(
            (level(libc::EAGAIN, "/"), level(libc::EMFILE, "/")),
            (5, 4),
            "the levels of a file under a lease and of one no descriptor was left for"
        );
    }

    #[test]
    fn a_right_refused_where_neither_the_path_nor_its_folder_can_be_looked_at_is_the_machines() {
        assert_eq!(
            (
                level(libc::EACCES, "/"),
                level(libc::EACCES, "/no-such-folder/no-such-file")
            ),
            (5, 4),
            "the levels of a right refused at a path that can be looked at and at one that can't"
        );
    }

    #[test]
    fn a_right_refused_of_a_file_gone_by_the_look_is_its_askers_where_its_folder_stands() {
        // The look comes after the opening that failed, so a file
        // its asker shut and then took away is gone by it. Any look
        // that failed read as a folder's, and the asker's own doing
        // was warned of against the machine's day (a council,
        // 2026-12-13). A look that fails for another cause says
        // nothing of whose the fault is, and is warned of.
        assert_eq!(
            (
                level(libc::EACCES, "/no-such-file-stands-here"),
                level(libc::EACCES, "/dev/null/no-file")
            ),
            (5, 4),
            "the levels of a right refused of a file gone by the look, its folder standing, and \
             of one whose folder is no folder"
        );
    }
}
