//! pi-packages: each of pi's packages installed into a version folder of
//! its own, checked whole, and swapped in by one rename, so no file a
//! running pi has loaded ever changes under it.
//!
//! pi's own update of a git package resets the checkout, cleans it with
//! `git clean -fdx` and installs its dependencies again, all in the folder
//! every running session loaded from. On 26 October that took a native
//! module's binding away from live sessions, and rewriting it in place
//! crashed them. pi never installs or changes a package named by a local
//! path, so pi is given each package as a link instead:
//!
//!   <root>/<host>/<path>/current -> versions/<commit>[+<seconds>]
//!
//! A version is named for its commit, and a rebuild of the same commit,
//! made when a version's links lead outside the root (version.rs), adds
//! the seconds it was made at, so every reader of the name takes the
//! commit from before any `+`.
//!
//! An update fetches the package's mirror (`mirror.git`), and when its
//! branch has moved, builds the new commit into a hidden folder beside
//! the versions: a clone sharing the mirror's objects, and its production
//! dependencies, installed with this machine's pnpm and node in an
//! environment of their own (environment.rs), so no shell's pnpm or
//! settings leak in. The build is checked whole (check.rs) and only then
//! renamed into `versions/<commit>`, and `current` is pointed at it by
//! renaming a new link over the old one, which a reader sees as the old
//! version or the new, never half of either (version.rs).
//!
//! A package may be one folder of a repository that holds more. Its
//! version is then named by the last commit on its branch's own line to
//! move that folder, so the rest of the repository moving swaps nothing,
//! and is laid from that folder's files alone, with no repository among
//! them: one there would be the larger repository's, whose top is not
//! the package's. What reads a version's history asks the mirror beside
//! the versions. Its settings may name the place it is kept under, so a
//! package whose repository moved into such a folder keeps its mirror,
//! its versions and the `current` every pi follows (config.rs).
//!
//! A package may follow a ref of its repository in place of its
//! branch's head: a repository whose gate says which landings it judged
//! moves such a ref, and the package takes the commit it names, held to
//! the branch's own line and never a step back on a branch that holds
//! what is installed: what the branch no longer holds gives way to it,
//! and the update says so and keeps it on file (follows.rs,
//! crossing.rs).
//!
//! A dependency that names another package installed here is pointed at
//! that package's `current` once pnpm has installed, so a package that
//! pins the harness loads the harness every session already has, not a
//! second, older copy beside it (version.rs).
//!
//! Before the swap, each pi a live process said it is runs once on the
//! new version, so jiti's cache, keyed by each source's path, already
//! holds what it transpiles when the pis follow (warm.rs, jiti.rs). A
//! warm that fails is said, and the swap goes ahead; a hold put while it
//! ran stands. A version's cache entries go when the version does.
//!
//! A swap happens at most once an hour across every package (run.rs),
//! since each one costs every running pi a rewrite of its prompt cache
//! when it follows. An update inside the hour builds nothing and says how
//! long is left; the first one past it swaps in whatever merged meanwhile,
//! every package together. `--now` swaps at once, and a package with no
//! version yet is never held. `hold` stops every swap until `release`,
//! or for a time it is given, whichever way an update runs (hold.rs).
//!
//! A version `current` has left stays as it was, for the sessions still
//! running it, until no process on the machine runs it, holds a file in it
//! or stands in it (inuse/); what a pi runs is what it says it loaded
//! (loaded.rs), or what it maps when it says nothing. The version
//! `current` left last stays too, for a reload just made or a step back,
//! and so does every version retired since the longest-running pi that
//! says what it loaded started, since node goes on resolving through
//! where `current` led when it first looked.
//! `sweep` removes them alone, whenever a pi starts or ends. A build that
//! fails its check is removed and `current` is left alone; the next run
//! tries again. One update or sweep runs at a time for each package, under
//! a lock beside its versions.
//!
//! A package may name a guard: commands a swap of it waits on, one that
//! says whether the swap restarts something its person meets, and one
//! that reads how the swap went and turns it back (guard.rs). They are
//! asked once the version is built, so a swap that waits keeps it, and
//! stand however an update runs, as a hold does. A guarded swap is kept
//! beside the versions first as one that goes, with whether anything
//! turns it back, and then as what became of it (moves.rs), one whose
//! run ended before its reading as unread (owed.rs), and a commit turned
//! back is taken by no update again, nor any commit that holds it, until
//! one names it (turned.rs). What a swap breaks later than its reading is
//! turned back the same way by `back`, told the version to go back to
//! by whatever saw it break (back.rs).
//!
//! Versions were first kept in `releases/`, a word that names giving a
//! tree back here. That folder is still read, so each version in it goes
//! like any other once nothing uses it, and the folder with the last.

pub mod ask;
pub mod back;
pub mod check;
pub mod config;
pub mod crossing;
pub mod environment;
pub mod follows;
pub mod guard;
pub mod hold;
pub mod inuse;
pub mod jiti;
pub mod loaded;
pub mod moves;
mod owed;
pub mod run;
mod swap;
mod turned;
pub mod version;
pub mod warm;
