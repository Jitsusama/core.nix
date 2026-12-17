//! GitHub's changes under review, read for the cells that sense them.
//!
//! sense-reader runs this as `changes-github read` for the units of
//! `github.com` its machine's cells want, a JSON line each on its input,
//! and takes a line a change from its output (sense-reader's line.rs). A
//! change's unit, `changes/github.com/OWNER/NAME/NUMBER`, is answered
//! with that change; a repository's, with each change open in it, the 50
//! updated last, and with each that an earlier reading saw open and this
//! one isn't shown, an ended one in a few readings and one still open
//! until it ends, so a cell hears a change merge or close (open.rs). An
//! owner's unit, or the whole of GitHub's, is refused as holding too
//! many.
//!
//! GitHub is asked through the machine's GitHub App, by the token its
//! broker mints, and through repos, which sends a query only where it
//! reads and writes nothing (repos' github.rs), in one GraphQL query
//! for every ten units (query.rs). A repository the
//! App isn't installed on answers as one that isn't there, and its unit
//! is refused as such, unless its owner is one the machine reads with
//! gh's own sign-in instead (main.rs), as repos reads those. The asking
//! keeps to a time of its own inside the minute the reader gives the
//! program (asking.rs), so a GitHub that is slow costs the units still
//! unasked and never those it answered.
//!
//! A machine GitHub's owner lets in by no sign-in, as a cloud machine
//! an organization's allow list leaves out, reads that owner's changes
//! through a tool gateway instead (gateway.rs): a change's own unit
//! alone, by four reads the gateway's tools make, put in the shape the
//! query's answer has so one reading says a change's fields either way.
//!
//! A line says only what mycelium keeps of a change (change.rs): where
//! it stands, never its title, its words or who wrote them. What is said
//! of a refusal or a failed asking is this program's own words and the
//! kind of GitHub's error, never GitHub's message, nor the broker's
//! reason for giving no token, which is GitHub's message where GitHub
//! refused the broker. A reading cut short says why as it ends.

pub mod asked;
pub mod asking;
pub mod change;
pub mod ending;
pub mod gateway;
pub mod open;
pub mod query;
pub mod read;
