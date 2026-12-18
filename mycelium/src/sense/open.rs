//! The open table: which units of outside sources a machine's cells may
//! sense at all.
//!
//! A sense grants no reading, and a cell's presence is its own writing,
//! so which units a cell may be told of is never a cell's to say. It is
//! the person's, kept as the stimuli table is in a file only root or
//! the Nix store holds: `{"open": ["changes/git.example/jsama"]}`. A
//! unit it names is open, with everything beneath it, to every cell of
//! the machine alike, so it names only what each of them could read for
//! itself. A unit it doesn't name is shut, and so is every unit when the
//! file isn't sealed so or holds anything this build doesn't read: the
//! table only ever opens, and has no way to say what is shut.
//!
//! Cells of one machine differ in what they can read: a fenced one
//! reaches less than an unfenced one, and a strictly fenced one least.
//! So the table may open more to the less fenced, under `fenced` for a
//! cell not strictly fenced and under `unfenced` for one in no fence,
//! each a list as `open` is. A cell is judged by the strictest of the
//! fence its process shows and any it was seen in before, which its
//! node keeps and it can't lower. A cell never seen fenced is not
//! thereby one seen unfenced: whoever asks hands the strict fence for a
//! cell whose process it hasn't looked at or can't tell.
//!
//! The same file says, under `sources`, each source beside the node's
//! own and what a reader may say of it ([`Sources`]). It opens
//! nothing: a source said is still shut until a list names a unit of
//! it. The table is read as the node starts and again each time its
//! file is rewritten, and taken whole or not at all, so one whose
//! `sources` are past their bounds shuts every unit as any other
//! fault of it does, and no earlier table is kept in its place.

use std::path::Path;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::sources::{self, Named};
use super::{Sources, Unit};
use crate::declared::Kind;

/// The person's table of the units a machine's cells may sense.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Open {
    /// Each unit opened, with the strictest fence a cell may run in and
    /// still be told of it.
    units: Vec<(Kind, Unit)>,
    /// Each source the table says beside the node's own.
    sources: Sources,
}

/// The table as its file holds it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    /// Open to every cell, whatever its fence.
    #[serde(default)]
    open: Vec<Value>,
    /// Open to a cell not strictly fenced.
    #[serde(default)]
    fenced: Vec<Value>,
    /// Open to a cell in no fence.
    #[serde(default)]
    unfenced: Vec<Value>,
    /// Each source beside the node's own, and what may be said of it.
    #[serde(default)]
    sources: Option<Named<sources::Written>>,
}

impl Open {
    /// A table in which every unit is shut.
    #[must_use]
    pub fn shut() -> Self {
        Self::default()
    }

    /// The table `file` holds, taken only where no account but
    /// `declarers` can change it, as what a machine declares is
    /// (`declared`). Unnamed, unsealed, unreadable, malformed or naming
    /// one thing that is no unit in any of its lists, or saying a
    /// source past the bounds one is held to ([`Sources`]), every unit
    /// is shut, and why is said, for the node to say. The node reads it
    /// as it starts and again as its file is rewritten, and as a plain
    /// file alone, so a pipe in its place is never waited on
    /// (`crate::plain_file::read`).
    #[must_use]
    pub fn read(file: Option<&Path>, declarers: &[u32]) -> (Self, Option<String>) {
        let Some(file) = file else {
            return (Self::shut(), None);
        };
        let taken = crate::declared::sealed(file, declarers)
            .and_then(|()| crate::plain_file::read(file).map_err(|error| error.to_string()))
            // Its lists are told apart by name alone: a list of lists
            // would be read by place, saying nowhere which fence each is
            // for. Then read whole from its text, where a name said twice
            // is refused, which an object once read no longer shows.
            .and_then(|text| {
                serde_json::from_slice::<Map<String, Value>>(&text)
                    .and_then(|_| serde_json::from_slice::<Written>(&text))
                    .map_err(|error| error.to_string())
            })
            .and_then(|written| {
                let sources = written.sources.map(Sources::written).transpose()?;
                let units = [
                    ("open", Kind::Strict, written.open),
                    ("fenced", Kind::Fence, written.fenced),
                    ("unfenced", Kind::None, written.unfenced),
                ]
                .iter()
                .flat_map(|(list, fence, units)| {
                    units.iter().enumerate().map(move |(at, said)| {
                        said.as_str()
                            .ok_or_else(|| "it isn't written as words".to_owned())
                            .and_then(Unit::parse)
                            .map(|unit| (*fence, unit))
                            .map_err(|why| format!("unit {} of `{list}` is none: {why}", at + 1))
                    })
                })
                .collect::<Result<Vec<(Kind, Unit)>, String>>()?;
                Ok((units, sources.unwrap_or_default()))
            });
        match taken {
            Ok((units, sources)) => (Self { units, sources }, None),
            Err(why) => (
                Self::shut(),
                Some(format!(
                    "no unit is open to sense, since {} isn't taken: {why}",
                    file.display()
                )),
            ),
        }
    }

    /// Whether a cell of this machine whose strictest fence is `fence`
    /// may be told of `unit`: whether the table names it, or a unit it
    /// is beneath, in a list open to a cell so fenced. A unit above one
    /// the table names is shut, since it holds what was never opened.
    /// A unit of a source the node reads of itself
    /// ([`kept`](super::kept)) is open to every cell, table or none: it
    /// holds what the node already shows any process that asks, and
    /// nothing read outside.
    ///
    /// `fence` is the strictest of what the cell's process shows now and
    /// any it was seen in, and `Kind::Strict` where neither can be told.
    /// A node's record of the fences it saw says unfenced for a session
    /// it never looked at, so that record alone is not it.
    #[must_use]
    pub fn opens(&self, unit: &Unit, fence: Kind) -> bool {
        super::kept::reads(unit.source())
            || self
                .units
                .iter()
                .any(|(strictest, open)| fence <= *strictest && open.holds(unit))
    }

    /// Whether the table names `unit`, or a unit it is beneath, in any
    /// of its lists: whether it is open to some cell, whatever fence
    /// that cell runs in. Where it is and [`Self::opens`] says no of a
    /// cell, that cell's fence is what shuts it.
    #[must_use]
    pub fn names(&self, unit: &Unit) -> bool {
        self.units.iter().any(|(_, open)| open.holds(unit))
    }

    /// The row nearest `unit` among those of its source open to a cell
    /// whose strictest fence is `fence`, and none where no row of that
    /// source is open to it. It is for saying beside a unit no row
    /// holds, which is most often one spelt another way than its row.
    /// So the nearest is the row agreeing with it in the most places,
    /// each part against the one in its place; among those, the one
    /// whose first part to differ opens with the most bytes of the
    /// unit's, whatever their case; and among those, the first in the
    /// table's order, its `open` list, then `fenced`, then `unfenced`.
    /// A row that agrees with it in no place and opens unlike it is no
    /// mend and is never it. Nor is a row shut to `fence`, so naming
    /// it says nothing of what is open to another cell.
    ///
    /// A cell that says units of its own choosing can so learn each
    /// row of a source open to its fence, a part's opening at a time.
    /// Those are rows it may sense, which the table opens to it.
    #[must_use]
    pub fn nearest(&self, unit: &Unit, fence: Kind) -> Option<&Unit> {
        let mut nearest: Option<(&Unit, (usize, usize))> = None;
        let rows = self
            .units
            .iter()
            .filter(|(strictest, row)| fence <= *strictest && row.source() == unit.source());
        for (_, row) in rows {
            let alike = alike(row, unit);
            if alike > (0, 0) && nearest.is_none_or(|(_, most)| alike > most) {
                nearest = Some((row, alike));
            }
        }
        nearest.map(|(row, _)| row)
    }

    /// Each unit the table names that is open to a cell whose
    /// strictest fence is `fence`, or every unit it names where no
    /// fence is given, as for the person; in the table's order, its
    /// `open` list, then `fenced`, then `unfenced`, each once. These
    /// are the rows such a cell may sense at or beneath, which a
    /// refusal already names to it one at a time ([`Self::nearest`]).
    #[must_use]
    pub fn rows(&self, fence: Option<Kind>) -> Vec<&Unit> {
        let mut rows: Vec<&Unit> = Vec::new();
        let open = (self.units.iter())
            .filter(|(strictest, _)| fence.is_none_or(|fence| fence <= *strictest));
        for (_, row) in open {
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        rows
    }

    /// Whether the table opens no unit, whatever sources it says: a
    /// source said opens nothing, so every sense under it is shut.
    #[must_use]
    pub fn opens_nothing(&self) -> bool {
        self.units.is_empty()
    }

    /// The sources the table says beside the node's own, none where
    /// it wasn't taken.
    #[must_use]
    pub fn sources(&self) -> &Sources {
        &self.sources
    }
}

/// How alike `row` and `unit` are, the greater the more: in how many
/// places they hold the same part, then how many bytes the first two
/// parts to differ open with alike, whatever their case, none where no
/// place differs. So a part that is its row's but for its case opens
/// as all of it does.
fn alike(row: &Unit, unit: &Unit) -> (usize, usize) {
    let places = row.parts().iter().zip(unit.parts());
    let agreeing = places.clone().filter(|(one, other)| one == other).count();
    let opening = places
        .clone()
        .find(|(one, other)| one != other)
        .map_or(0, |(one, other)| {
            let bytes = one.bytes().zip(other.bytes());
            bytes
                .take_while(|(one, other)| one.eq_ignore_ascii_case(other))
                .count()
        });
    (agreeing, opening)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;
    use crate::declared::Kind;

    fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    fn unit(said: &str) -> Unit {
        Unit::parse(said).expect("a unit")
    }

    /// The table a file holding `text` is read as, and why it wasn't
    /// taken, if it wasn't.
    fn table(text: &str) -> (Open, Option<String>) {
        let folder = tempfile::tempdir().expect("a folder");
        let file = sealed_in(folder.path(), text);
        Open::read(Some(&file), &declarers())
    }

    /// A file holding `text` in `folder`, both made this account's alone
    /// to write whatever mask the tests run under.
    fn sealed_in(folder: &Path, text: &str) -> std::path::PathBuf {
        let file = folder.join("senses.json");
        fs::write(&file, text).expect("written");
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
        file
    }

    const TERN: &str = r#"{"open": ["changes/git.example/jsama/tern"]}"#;

    #[test]
    fn a_unit_the_table_names_is_open_with_what_is_beneath_it_and_no_other() {
        let (open, why) = table(TERN);
        assert_eq!(why, None, "a sealed table is taken");
        for (said, opened, what) in [
            ("changes/git.example/jsama/tern", true, "the unit named"),
            ("changes/git.example/jsama/tern/12", true, "one beneath it"),
            ("changes/git.example/jsama", false, "one above it"),
            ("changes/git.example/jsama/tern-2/4", false, "one beside it"),
            ("changes/git.example/jsama/Tern/12", false, "one by case"),
            (
                "refs/git.example/jsama/tern/main",
                false,
                "another source's",
            ),
        ] {
            assert_eq!(
                open.opens(&unit(said), Kind::Strict),
                opened,
                "{what}: {said}"
            );
        }
    }

    #[test]
    fn a_unit_opened_to_the_less_fenced_is_shut_to_a_stricter_cell() {
        let (open, why) = table(
            r#"{"open": ["changes/git.example/jsama/tern"],
                "fenced": ["changes/git.example/jsama/skiff"],
                "unfenced": ["changes/git.example/jsama/kestrel"]}"#,
        );
        assert_eq!(why, None, "a table by fence is taken");
        let told = |said: &str| {
            [Kind::None, Kind::Fence, Kind::Strict].map(|fence| open.opens(&unit(said), fence))
        };
        assert_eq!(
            told("changes/git.example/jsama/tern/12"),
            [true, true, true],
            "what is open is open to every cell, whatever its fence"
        );
        assert_eq!(
            told("changes/git.example/jsama/skiff/3"),
            [true, true, false],
            "what is open to the fenced is shut to the strictly fenced"
        );
        assert_eq!(
            told("changes/git.example/jsama/kestrel/1"),
            [true, false, false],
            "what is open to the unfenced is shut to every fenced cell"
        );
        assert_eq!(
            told("changes/git.example/osprey/1"),
            [false, false, false],
            "and what no list names is shut to all"
        );
    }

    #[test]
    fn a_table_that_names_no_list_it_fills_opens_nothing() {
        // Lists told apart by their place alone would hide which fence
        // each unit is opened to from whoever reads the file.
        for text in [
            r#"[["changes/git.example/jsama/tern"], [], []]"#,
            r#"[["changes/git.example/jsama/tern"]]"#,
            r#"[[], [], ["changes/git.example/jsama/tern"]]"#,
            "[]",
        ] {
            let (open, why) = table(text);
            assert_eq!(open, Open::shut(), "{text} opens nothing");
            assert!(
                why.as_deref()
                    .is_some_and(|why| why.contains("expected a map")),
                "{text} says why: {why:?}"
            );
        }
    }

    #[test]
    fn a_table_that_cant_be_read_whole_opens_nothing_and_says_why() {
        let folder = tempfile::tempdir().expect("a folder");
        let shut = |file: &Path, what: &str| {
            let (open, why) = Open::read(Some(file), &declarers());
            assert_eq!(open, Open::shut(), "{what} opens nothing");
            why.unwrap_or_else(|| panic!("{what} says why"))
        };
        let absent = shut(
            &folder.path().join("absent.json"),
            "a file that isn't there",
        );
        assert!(absent.contains("absent.json isn't taken"), "{absent}");
        let twice = sealed_in(
            folder.path(),
            r#"{"open": ["changes/git.example/jsama/tern"], "open": []}"#,
        );
        let twice = shut(&twice, "a list named twice");
        assert!(twice.contains("duplicate field `open`"), "{twice}");
        let file = sealed_in(folder.path(), TERN);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).expect("opened");
        shut(&file, "a file any account may write");
        // Root reads whatever the mode says, so only another account
        // shows a file that can't be read.
        if !rustix::process::getuid().is_root() {
            fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("shut");
            shut(&file, "a file that can't be read");
        }
    }

    #[test]
    fn only_a_sealed_table_is_taken_and_an_unnamed_one_opens_nothing() {
        let tern = unit("changes/git.example/jsama/tern/12");
        let folder = tempfile::tempdir().expect("a folder");
        let file = sealed_in(folder.path(), TERN);
        assert!(
            Open::read(Some(&file), &declarers())
                .0
                .opens(&tern, Kind::None),
            "a sealed table is taken"
        );
        assert_eq!(
            Open::read(None, &declarers()),
            (Open::shut(), None),
            "no table named opens nothing, quietly"
        );
        let (refused, why) = Open::read(Some(&file), &[0, 65534]);
        assert_eq!(refused, Open::shut(), "one another account owns isn't");
        assert!(
            why.is_some_and(|why| why.contains("isn't trusted")),
            "and why is said"
        );
        fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).expect("opened");
        assert_eq!(
            Open::read(Some(&file), &declarers()).0,
            Open::shut(),
            "one any account may write isn't taken"
        );
    }

    // The table is read as its node starts. It was sealed and then
    // opened by its path, and that open waited on whatever stood
    // there. A pipe its declarer owns is sealed as a
    // file is, so one laid there held the node's start for a writer
    // that need never come.
    #[test]
    fn a_pipe_where_the_table_stands_opens_nothing_and_is_never_waited_on() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("open.json");
        crate::stand_in::piped::lay(&file);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it is its own");
        let came =
            crate::stand_in::piped::read_apart(&file, |file| Open::read(Some(file), &declarers()));
        let why = format!(
            "no unit is open to sense, since {} isn't taken: it isn't a plain file",
            file.display()
        );
        assert_eq!(
            came,
            Some((Open::shut(), Some(why))),
            "a pipe is never waited on, and the line says what stands there"
        );
    }

    #[test]
    fn a_table_holding_what_isnt_read_opens_nothing_and_says_why() {
        let tern = unit("changes/git.example/jsama/tern/12");
        assert!(
            table(TERN).0.opens(&tern, Kind::None),
            "a table of units is taken"
        );
        for (text, says) in [
            (
                r#"{"open": ["changes/git.example/jsama/tern"], "shut": []}"#,
                "shut",
            ),
            (
                r#"{"open": ["changes/git.example/jsama/tern", "changes"]}"#,
                "unit 2 of `open` is none",
            ),
            (
                r#"{"open": ["changes/git.example/jsama/tern", "changes/*"]}"#,
                "unit 2 of `open` is none",
            ),
            (
                r#"{"open": ["changes/git.example/jsama/tern"], "fenced": ["-x/y"]}"#,
                "unit 1 of `fenced` is none",
            ),
            (
                r#"{"open": ["changes/git.example/jsama/tern"], "unfenced": [7]}"#,
                "unfenced",
            ),
            (
                r#"{"open": ["changes/git.example/jsama/tern"], "strict": []}"#,
                "strict",
            ),
            (r#"{"open": "changes/git.example/jsama/tern"}"#, "sequence"),
            ("not json", "expected"),
        ] {
            let (open, why) = table(text);
            assert_eq!(open, Open::shut(), "{text} opens nothing");
            assert!(
                why.as_deref().is_some_and(|why| why.contains(says)),
                "{text} says why, naming {says}: {why:?}"
            );
        }
        let (empty, why) = table("{}");
        assert_eq!(
            (empty, why),
            (Open::shut(), None),
            "one naming none is taken"
        );
    }

    /// A table opening tern and the harbour's threads that says of
    /// the source `threads` what `said` holds.
    fn saying(said: &str) -> String {
        format!(
            r#"{{"open": ["changes/git.example/jsama/tern"], "fenced": ["threads/harbour"],
                "sources": {{"threads": {said}}}}}"#
        )
    }

    const THREADS: &str = r#"{"units": [[["harbour"], ["channels"], "id"]],
        "fields": {"latest": "stamp", "replies": "count"}}"#;

    #[test]
    fn a_table_says_a_source_beside_the_nodes_own_and_opens_nothing_by_it() {
        let (open, why) = table(&saying(THREADS));
        assert_eq!(
            why, None,
            "a table saying a source within its bounds is taken"
        );
        assert!(open.sources().says("threads"), "and says it");
        let channel = unit("threads/harbour/channels/C0123ABCD");
        assert_eq!(
            [Kind::None, Kind::Fence, Kind::Strict].map(|fence| open.opens(&channel, fence)),
            [true, true, false],
            "its units are open only as a list opens them"
        );
        let (unopened, why) = table(&format!(r#"{{"sources": {{"threads": {THREADS}}}}}"#));
        assert_eq!(
            why, None,
            "a table that says a source and opens none is taken"
        );
        assert!(unopened.sources().says("threads"), "the source is said");
        assert!(
            !unopened.opens(&channel, Kind::None),
            "and saying it opens no unit of it, to any cell"
        );
        let (plain, _) = table(TERN);
        assert_eq!(
            plain.sources(),
            &Sources::default(),
            "a table that says none says none"
        );
    }

    #[test]
    fn a_table_whose_sources_are_past_their_bounds_shuts_every_unit_and_says_why() {
        let tern = unit("changes/git.example/jsama/tern/12");
        assert!(
            table(&saying(THREADS)).0.opens(&tern, Kind::Strict),
            "beside a source within its bounds a change is open"
        );
        let fields: Vec<String> = (0..17)
            .map(|at| format!(r#""f{}": "count""#, "x".repeat(at)))
            .collect();
        for (said, says) in [
            (
                format!(
                    r#"{{"units": [[["harbour"], "id"]], "fields": {{{}}}}}"#,
                    fields.join(", ")
                ),
                "threads has 1 to 16 fields, not 17",
            ),
            (
                r#"{"units": [[["harbour"], "id"]], "fields": {"latest": "text"}}"#.to_owned(),
                "the field latest of threads is of no kind",
            ),
            (
                r#"{"units": [[["harbour"], ".*"]], "fields": {"latest": "stamp"}}"#.to_owned(),
                "unit 1 of threads holds a level that is neither",
            ),
            (
                r#"{"units": [[["harbour"], "id"]], "fields": {"latest": "stamp"},
                    "pattern": ".*"}"#
                    .to_owned(),
                "unknown field `pattern`",
            ),
            (
                r#"{"units": [[["harbour"], "id"]],
                    "fields": {"latest": "stamp", "latest": "count"}}"#
                    .to_owned(),
                "threads says the field latest twice",
            ),
        ] {
            let (open, why) = table(&saying(&said));
            assert_eq!(
                open,
                Open::shut(),
                "{said} opens nothing, a change among it"
            );
            assert!(!open.opens(&tern, Kind::None), "{said} shuts a change too");
            let why = why.unwrap_or_else(|| panic!("{said} says why"));
            assert!(
                why.contains("no unit is open to sense") && why.contains(says),
                "{said} says why, naming {says}: {why}"
            );
        }
        let twice = r#"{"open": ["changes/git.example/jsama/tern"],
            "sources": {"threads": {"units": [[["harbour"], "id"]], "fields": {"a": "id"}}},
            "sources": {}}"#;
        let (open, why) = table(twice);
        assert_eq!(open, Open::shut(), "sources said twice open nothing");
        assert!(
            why.is_some_and(|why| why.contains("duplicate field `sources`")),
            "and why is said"
        );
    }

    #[test]
    fn the_nearest_row_is_one_open_to_the_cell_and_most_like_the_unit() {
        let (open, why) = table(
            r#"{"open": ["changes/git.example/jsama/tern",
                         "changes/git.example/jsama/kestrel"],
                "fenced": ["refs/git.example/jsama/tern"],
                "unfenced": ["changes/depot/jsama/skiff"]}"#,
        );
        assert_eq!(why, None, "the table is taken");
        for (said, named, what) in [
            ("changes/depot/jsama/skiff/7", true, "one beneath a row"),
            ("changes/depot/jsama/skiff", true, "the row itself"),
            ("changes/depot/jsama", false, "one above a row"),
            (
                "changes/depot.example/jsama/skiff/7",
                false,
                "one beside it",
            ),
            ("tides/depot/jsama/skiff", false, "another source's"),
        ] {
            assert_eq!(
                open.names(&unit(said)),
                named,
                "{what} is held by a row or by none, whoever the row is open to: {said}"
            );
        }
        let nearest = |said: &str, fence: Kind| {
            open.nearest(&unit(said), fence)
                .map(ToString::to_string)
                .unwrap_or_default()
        };
        for (said, fence, row, what) in [
            (
                "changes/depot.example/jsama/skiff/7",
                Kind::None,
                "changes/depot/jsama/skiff",
                "the row agreeing in the most places",
            ),
            (
                "changes/depot.example/jsama/kestrel/1",
                Kind::None,
                "changes/git.example/jsama/kestrel",
                "places agreeing before how the first part to differ opens",
            ),
            (
                "changes/depot.example/jsama/skiff/7",
                Kind::Strict,
                "changes/git.example/jsama/tern",
                "never a row shut to the fence, and the table's first among rows as alike",
            ),
            (
                "changes/git.example/jsama/Kestrel/3",
                Kind::Strict,
                "changes/git.example/jsama/kestrel",
                "a part in another case opens as its row's does",
            ),
            (
                "changes/git.example/jsama/kestral/3",
                Kind::Fence,
                "changes/git.example/jsama/kestrel",
                "the row whose first part to differ opens most alike",
            ),
            (
                "changes/harbour/crew/dinghy/1",
                Kind::None,
                "",
                "none where no row agrees in a place or opens alike",
            ),
            (
                "refs/git.example/jsama/tern/main",
                Kind::Strict,
                "",
                "none where every row of the source is shut to the fence",
            ),
            (
                "tides/harbour/3",
                Kind::None,
                "",
                "none of a source the table names nowhere",
            ),
        ] {
            assert_eq!(nearest(said, fence), row, "{what}: {said}");
        }
    }

    // Who may ask the node for its sessions and machines is told them,
    // so a cell is told of them under any table, one that opens
    // nothing too.
    #[test]
    fn a_shut_table_opens_what_the_node_reads_of_itself_and_nothing_else() {
        let shut = Open::shut();
        for said in [
            "cells/tern",
            "cells/tern/skiff/AAAAAA",
            "machines/tern/skiff",
        ] {
            assert!(shut.opens(&unit(said), Kind::Strict), "{said} is open");
        }
        assert!(
            !shut.opens(&unit("changes/git.example/jsama"), Kind::None),
            "and an outside source is shut"
        );
    }
}
