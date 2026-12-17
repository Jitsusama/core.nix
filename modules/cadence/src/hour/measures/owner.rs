//! The address a measure's line goes to, from the owner field a record
//! keeps by hand: the orchestrator's asks and Joel's misses name the one
//! owning it first, then those helping, in whatever shape was typed. And
//! the address a whole measure goes to where the machine's owner lines
//! name one for it ([`laid`]), whatever the program that wrote its figure
//! or a constant here says.

use std::io::{self, ErrorKind};
use std::path::Path;

use super::Measure;
use super::cells::short_id;
use crate::card::one_line;
use crate::hour::owing::{address, asked_whole};

/// What an owner line's prefix opens with where it names an hour's
/// measure, as the ledger files that measure's key.
const HOUR: &str = "hour:";

/// The prefix of the owner line that names who reads a `None` on this
/// machine: no finding's key opens with it, so the tick and the day take
/// it as any owner's, and the day says when that session is gone.
const NONES: &str = "nones";

/// The machine's owner lines as its settings write them for whoever
/// routes by them, one `prefix=ADDRESS` a line, under the config folder.
pub const KEPT: &str = "cadence/owners.txt";

/// An owner line as an `--owner` flag or a line of [`KEPT`] says it: its
/// prefix and its address, split at the first `=` as the tick splits it,
/// so an address may hold one. One with no `=` is no owner line. The
/// address is taken without the spaces around it, so a line naming none
/// reads the same to the hour, the tick and the day however it is
/// spaced: the hour took one holding a space as an owner to lay to.
#[must_use]
pub fn line(said: &str) -> Option<(String, String)> {
    said.split_once('=')
        .map(|(prefix, address)| (prefix.to_owned(), address.trim().to_owned()))
}

/// The address the owner `lines` name as the reader of a `None` on this
/// machine, where one line's prefix is [`NONES`] and its address reads
/// as a cell's, as an owner's must to be asked. A finding needing no
/// change closes by a `None` the hour counts from this machine's own
/// messages, and a note to one address comes here only where its
/// recipient lives here, so the hour's ask names this address. A line
/// naming no address names no reader, on purpose.
///
/// # Errors
///
/// Where the line names what reads as no cell's address, in words to
/// say: passed over unsaid, each ask went on naming no reader with
/// nothing to find the line by.
pub fn nones(lines: &[(String, String)]) -> Result<Option<&str>, String> {
    let named = lines.iter().find(|(prefix, _)| prefix == NONES);
    match named.map(|(_, named)| named.trim()) {
        None | Some("") => Ok(None),
        Some(named) if address(named) => Ok(Some(named)),
        Some(named) => Err(one_line(&format!(
            "the owner line `{NONES}` names `{named}`, which reads as no session's \
             address, so a finding's ask names no reader of its `None`"
        ))),
    }
}

/// The owner lines `file`, the machine's [`KEPT`], holds: what a run
/// given no `--owner` lays by, so a look by hand names whom the timer's
/// hour asks.
///
/// # Errors
///
/// Where the file is there and can't be read, since read as none it
/// would pass for a machine naming no owner.
pub fn kept(file: &Path) -> io::Result<Vec<(String, String)>> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(text.lines().filter_map(line).collect()),
        // A machine naming no owner writes no file, which holds no line.
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(err),
    }
}

/// The owner line that names `key` for the hour, its prefix and its
/// address: the longest whose prefix, after [`HOUR`], opens the key, read
/// as the day's `owner_of` reads the same lines, by its letters and at no
/// boundary. A line for the day's findings, with no [`HOUR`], names no
/// measure, nor does a bare [`HOUR`], which would name them all.
fn lined<'a>(key: &str, lines: &'a [(String, String)]) -> Option<(&'a str, &'a str)> {
    lines
        .iter()
        .filter_map(|(prefix, address)| Some((prefix, prefix.strip_prefix(HOUR)?, address)))
        .filter(|(_, rest, _)| !rest.is_empty() && key.starts_with(rest))
        .max_by_key(|(_, rest, _)| rest.len())
        .map(|(prefix, _, address)| (prefix.as_str(), address.as_str()))
}

/// Lays each of `measures` to whom the owner `lines` name for it, each a
/// prefix and an address, and says each it moved, for the journal, on one
/// line, since a key holds its writer's words. So a
/// figure whose owner another program writes, or a constant here names,
/// goes to whom the machine's settings say holds it, and a seat that
/// moves costs one line there: the launcher's opening time went on
/// asking the address its seat had left, which only the program timing
/// it named.
///
/// Only a measure the hour asks its one owner of is laid
/// (`owing::asked_whole`): where each line behind a measure goes to an
/// owner of its own, the measure's owner is the hour's orchestrator, who
/// steers those lines, and a switch hold's is its holder, by whom its ask
/// is kept, so a line laying either would ask no one new and tell the
/// cells the wrong address rules. A measure no line names keeps its own
/// owner. So does one whose longest line names no address, whatever a
/// shorter line says: that is how a measure is kept out of a wider line.
pub fn laid(measures: &mut [Measure], lines: &[(String, String)]) -> Vec<String> {
    let mut moved = Vec::new();
    for m in measures.iter_mut().filter(|m| asked_whole(m)) {
        let Some((prefix, address)) = lined(&m.key, lines) else {
            continue;
        };
        if address.is_empty() || address == m.owner {
            continue;
        }
        moved.push(one_line(&format!(
            "the owner line `{prefix}` lays {} to {address}, not to {}",
            m.key, m.owner
        )));
        address.clone_into(&mut m.owner);
    }
    moved
}

/// Each of the hour's owner `lines` that lays none of `measures`, said
/// for the journal: a prefix typed wrong, or a figure its writer renamed,
/// otherwise leaves the ask going where it went, with nothing to read.
/// A line naming no address is left out, since it lays none on purpose.
#[must_use]
pub fn laying_none(measures: &[Measure], lines: &[(String, String)]) -> Vec<String> {
    lines
        .iter()
        .filter(|(_, address)| !address.is_empty())
        .filter_map(|(prefix, _)| Some((prefix, prefix.strip_prefix(HOUR)?)))
        .filter(|(_, rest)| {
            rest.is_empty()
                || !measures
                    .iter()
                    .any(|m| asked_whole(m) && m.key.starts_with(rest))
        })
        .map(|(prefix, _)| {
            one_line(&format!(
                "the owner line `{prefix}` lays no measure this hour: it names none \
                 the hour asks one owner of"
            ))
        })
        .collect()
}

/// The first address in an owner field such as `PN2VZC (H6EDLC)`, which
/// names the one owning it before those helping. Owners listed with a
/// comma, slash, semicolon or bracket give the first, and a quest named by
/// its id gives its short id, which is the address its cell answers to.
pub fn first_owner(owner: &str) -> String {
    let first = owner
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '/' | ';' | '('))
        .find(|name| !name.is_empty())
        .unwrap_or_default();
    if first.starts_with("QEST-") || first.starts_with("HYPH-") {
        short_id(first).to_owned()
    } else {
        first.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Class, HELD_BY_A_HOLD, heavy};
    use super::{Measure, first_owner, kept, laid, laying_none, line, nones};

    /// A measure kept as `key`, its own owner `owner`, one line behind it
    /// naming an owner of its own.
    fn measure(key: &str, owner: &str) -> Measure {
        Measure {
            key: key.to_owned(),
            class: Class::Apps,
            says: key.to_owned(),
            now: 57.0,
            target: Some(50.0),
            owner: owner.to_owned(),
            behind: vec!["a line · ITSOWN".to_owned()],
        }
    }

    /// The owner lines `said`, each `prefix=ADDRESS`.
    fn lines(said: &[&str]) -> Vec<(String, String)> {
        said.iter().filter_map(|one| line(one)).collect()
    }

    /// Each of `measures`' owners, in their order.
    fn owners(measures: &[Measure]) -> Vec<&str> {
        measures.iter().map(|m| m.owner.as_str()).collect()
    }

    #[test]
    fn a_measure_goes_to_whom_the_longest_owner_line_for_the_hour_names() {
        // The longer line is listed first, so the last line naming a
        // measure isn't taken for the longest. The day's lines lay none.
        let lines = lines(&[
            "hour:apps:launcher=SPEED",
            "hour:apps:=APPS",
            "apps:call=DAYS",
            "launcher.=DAYS",
        ]);
        let mut measures = [
            measure("apps:launcher open ms p99", "MOVED"),
            measure("apps:call fps p10", "WROTE"),
            measure("launcher.open", "OWN"),
        ];
        let before = measures.clone();
        let moved = laid(&mut measures, &lines);
        assert_eq!(
            owners(&measures),
            ["SPEED", "APPS", "OWN"],
            "a measure wasn't laid to the longest line naming it, or a line for the day's \
             findings moved one"
        );
        assert_eq!(
            moved,
            [
                "the owner line `hour:apps:launcher` lays apps:launcher open ms p99 to SPEED, \
                 not to MOVED",
                "the owner line `hour:apps:` lays apps:call fps p10 to APPS, not to WROTE",
            ],
            "the journal isn't told which line moved which measure, and from whom"
        );
        assert!(
            measures
                .iter()
                .zip(&before)
                .all(|(now, was)| now.behind == was.behind && now.key == was.key),
            "laying a measure changed more than its own owner"
        );
        assert_eq!(
            (laid(&mut measures, &lines), laid(&mut measures, &[])),
            (Vec::new(), Vec::new()),
            "a measure already with its line's owner, or no line at all, was said to move"
        );
        assert_eq!(measures[0].owner, "SPEED", "no line at all moved an owner");
    }

    #[test]
    fn a_line_naming_no_address_keeps_a_measure_out_of_a_wider_line() {
        let lines = lines(&["hour:queue=WIDE", "hour:queue:sends= ", "hour:=EVERY"]);
        let mut measures = [
            measure("queue:sends", "KEEPER"),
            measure("queue:merge", "GATE"),
            measure("lines-uncited", "OWN"),
        ];
        let moved = laid(&mut measures, &lines);
        assert_eq!(
            owners(&measures),
            ["KEEPER", "WIDE", "OWN"],
            "a longer line with no address didn't keep its measure's own owner from a \
             shorter line, or a bare `hour:` laid every measure"
        );
        assert_eq!(
            moved.len(),
            1,
            "a measure left with its owner was said to move"
        );
    }

    #[test]
    fn a_measure_asked_line_by_line_or_of_its_holder_is_laid_by_no_line() {
        // Each line behind a cell measure or a clean one goes to its own
        // owner, and the measure's owner is the orchestrator who steers
        // them; a hold's owner is its holder, and one unread has none.
        let of = |key: &str, class: Class, owner: &str| Measure {
            class,
            ..measure(key, owner)
        };
        let mut measures = [
            of(heavy::KEY, Class::Cells, "STEERS"),
            of("clean:core:long files", Class::Clean, "STEERS"),
            of(HELD_BY_A_HOLD, Class::Ship, "HOLDER"),
            of(HELD_BY_A_HOLD, Class::Ship, ""),
            of("a miss", Class::Miss, "JOEL"),
        ];
        let lines = lines(&[
            "hour:heavy-here=X",
            "hour:clean:=X",
            "hour:held=X",
            "hour:a=X",
        ]);
        let moved = laid(&mut measures, &lines);
        assert_eq!(
            (owners(&measures), moved),
            (vec!["STEERS", "STEERS", "HOLDER", "", "JOEL"], Vec::new()),
            "a line moved who steers a measure's lines, a hold's holder, or his misses"
        );
        assert_eq!(
            laying_none(&measures, &lines).len(),
            4,
            "a line that can lay none of the hour's measures isn't said"
        );
    }

    #[test]
    fn a_line_that_lays_no_measure_is_said_for_the_journal() {
        let measures = [measure("apps:launcher open ms p99\nforged", "MOVED")];
        let lines = lines(&[
            "hour:apps:launcher=SPEED",
            "hour:app:launcher=TYPED",
            "hour:=EVERY",
            "hour:apps:call=",
            "apps:call=DAYS",
        ]);
        assert_eq!(
            laying_none(&measures, &lines),
            [
                "the owner line `hour:app:launcher` lays no measure this hour: it names none \
                 the hour asks one owner of",
                "the owner line `hour:` lays no measure this hour: it names none the hour \
                 asks one owner of",
            ],
            "a line typed wrong or bare isn't said, or one that lays a measure, names no \
             address or is the day's is"
        );
        let mut measures = measures;
        assert_eq!(
            laid(&mut measures, &lines),
            [
                "the owner line `hour:apps:launcher` lays apps:launcher open ms p99 forged to \
              SPEED, not to MOVED"
            ],
            "a key's own newline started a journal line of its writer's words"
        );
    }

    #[test]
    fn an_owner_line_splits_at_its_first_equals_as_the_tick_splits_it() {
        assert_eq!(
            line("hour:apps:launcher=A=B"),
            Some(("hour:apps:launcher".to_owned(), "A=B".to_owned())),
            "an address holding an `=` wasn't kept whole"
        );
        assert_eq!(
            [line("crashes= "), line("crashes= KEEPER ")],
            [("crashes", ""), ("crashes", "KEEPER")]
                .map(|(prefix, address)| Some((prefix.to_owned(), address.to_owned()))),
            "the spaces around an address were kept as part of it"
        );
        assert_eq!(
            line("hour:apps:"),
            None,
            "a line with no `=` named an owner"
        );
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("owners.txt");
        assert!(
            kept(&file).is_ok_and(|none| none.is_empty()),
            "a machine with no owner lines gave some, or an error"
        );
        assert!(
            kept(folder.path()).is_err(),
            "owner lines that can't be read read as a machine naming no owner"
        );
        std::fs::write(
            &file,
            "hour:apps:launcher=SPEED\nno owner here\ncrashes=KEEPER\n",
        )
        .expect("the lines");
        assert_eq!(
            kept(&file).ok(),
            Some(lines(&["hour:apps:launcher=SPEED", "crashes=KEEPER"])),
            "the kept lines weren't read as the flags are"
        );
    }

    #[test]
    fn the_reader_of_a_none_is_the_address_its_own_line_names() {
        assert_eq!(
            nones(&lines(&[
                "hour:nones=HOURS1",
                "nones=READER",
                "crashes=KEEPER"
            ])),
            Ok(Some("READER")),
            "the line naming who reads a None wasn't taken, or another's was"
        );
        for none in ["crashes=KEEPER", "nones=", "nones= "] {
            assert_eq!(
                nones(&lines(&[none])),
                Ok(None),
                "`{none}` named a reader, or was said as a line gone wrong"
            );
        }
        for wrong in ["nones=A B", "nones=#group", "nones=reader", "nones=READ"] {
            let said = nones(&lines(&[wrong])).expect_err("no address to send a None to");
            assert!(
                said.starts_with("the owner line `nones` names `")
                    && said.ends_with("so a finding's ask names no reader of its `None`"),
                "`{wrong}` was passed over with nothing to find it by: {said}"
            );
        }
        assert_eq!(
            nones(&lines(&["nones=A\u{1b}[2J\nB"])).map_err(|said| said.contains('\n')),
            Err(false),
            "a line's own newline started a journal line of its writer's words"
        );
    }

    /// The build refuses a `nones` line by a rule of its own, in Nix
    /// (owners.nix, `reader`), which no test here can run: both are tried
    /// on one list of words, so a form of address that moved in one and
    /// not the other fails the suite of whichever stayed.
    #[test]
    fn the_words_the_build_tries_a_reader_by_read_the_same_to_the_hour() {
        let words: std::collections::BTreeMap<String, Vec<String>> =
            serde_json::from_str(include_str!("../../../tests/readers.json")).expect("the words");
        let read = |word: &str| {
            let line = [("nones".to_owned(), word.to_owned())];
            nones(&line).map(|named| named.map(str::to_owned))
        };
        assert_eq!(
            words.keys().collect::<Vec<_>>(),
            ["none", "reader", "refused"],
            "the list holds a kind of word nothing here tries"
        );
        for (kind, word) in words
            .iter()
            .flat_map(|(k, all)| all.iter().map(move |w| (k, w)))
        {
            let wanted = match kind.as_str() {
                "none" => Some(None),
                "reader" => Some(Some(word.trim().to_owned())),
                _ => None,
            };
            assert_eq!(
                read(word).ok(),
                wanted,
                "`{word}`, which the build holds as {kind}, read otherwise to the hour"
            );
        }
        assert!(
            words.values().all(|all| !all.is_empty()),
            "a kind of word is tried on nothing"
        );
    }

    #[test]
    fn the_owner_is_the_first_name_before_those_helping() {
        assert_eq!(first_owner("PN2VZC (H6EDLC)"), "PN2VZC");
        assert_eq!(first_owner("16V6F4"), "16V6F4");
        assert_eq!(first_owner(""), "");
    }

    #[test]
    fn a_list_of_owners_gives_the_first_without_its_mark() {
        // 19 November's asks name owners as "Y2YBTS, 0IM95G",
        // "XUBK2E/H2VYOB" and "5FWIUS; WCJQSG", which the mesh can't route.
        assert_eq!(first_owner("Y2YBTS, 0IM95G"), "Y2YBTS");
        assert_eq!(first_owner("XUBK2E/H2VYOB"), "XUBK2E");
        assert_eq!(first_owner("5FWIUS; WCJQSG"), "5FWIUS");
        assert_eq!(first_owner("0FX11G,OSPHT4"), "0FX11G");
        assert_eq!(first_owner("PN2VZC(H6EDLC)"), "PN2VZC");
        assert_eq!(
            first_owner(" , Y2YBTS"),
            "Y2YBTS",
            "a leading mark names no one"
        );
    }

    #[test]
    fn a_quest_named_by_its_id_gives_its_cells_address() {
        // 31 of 155 asks named their owner as a quest's id, and the hour
        // sent its slips to "QEST-20261115-VRZKID", which no cell answers.
        assert_eq!(first_owner("QEST-20261115-VRZKID"), "VRZKID");
        assert_eq!(first_owner("QEST-20261116-6LU6ZM (PN2VZC)"), "6LU6ZM");
        assert_eq!(
            first_owner("cadence-day"),
            "cadence-day",
            "only a hypha's id is cut"
        );
    }
}
