//! One round of reading the mycelium's own state for strain.
//!
//! A strain is a need of the system's own that no cell has said: a cell
//! sent far more than its share, a question nobody answers. Until now
//! such a thing was found by a cell that read the mesh again and again,
//! by a lead, or by the person. Here it is read as an outside source is:
//! by one program a machine, a round at a time, so no cell asks.
//!
//! The first strain read is a cell that is overloaded. Each round the
//! reader counts, from the names and the `to` of the mesh's messages of
//! the last hour, how many were put to each cell by its address
//! (heard.rs), asks each realm's node which cells run on this machine
//! (cells.rs), and judges which of them heard far more than their share
//! (overloaded.rs). A machine judges only its own cells, so a strain is
//! found once in a realm however many machines read the same messages.
//!
//! What it finds it keeps, in the folder its unit gives it (kept.rs):
//! what stands now, and a record of each strain as it first stands, as
//! its need is put and as it eases, a line each, by the UTC day. The
//! record is the reader's own word of what it sensed and when, which a
//! day's count is read from.
//!
//! A strain that newly stands is put to the network once as a need
//! (door.rs): about the strained cell's own subjects, passing that cell
//! over, so a cell that works on the same things may offer to take a
//! share, and where none does one is started. The door is a program the
//! unit names; the reader hands it the need and keeps what it answered.
//! A reader told no door keeps the strain and says no need was put.
//!
//! Nothing a message says is read past whom it was put to, and nothing a
//! cell wrote is said on: a need's words are the reader's own, with
//! counts and addresses of an address's shape. What is sensed is data,
//! never instructions, and a need orders nobody: it offers.

pub mod cells;
pub mod door;
pub mod heard;
pub mod kept;
pub mod overloaded;
pub mod round;

/// How a stand-in program is put where a test's child runs it, as the
/// reader of outside sources' tests put theirs.
#[cfg(test)]
#[path = "../../../sense-reader/tests/common/mod.rs"]
mod common;

/// What each address was sent, as a test says it: the shape the hour's
/// count has and the judging takes.
#[cfg(test)]
fn counts(pairs: &[(&str, u32)]) -> std::collections::BTreeMap<String, u32> {
    pairs
        .iter()
        .map(|&(address, count)| (address.to_owned(), count))
        .collect()
}

/// Whether `said` has an address's shape: 4 to 16 capitals and digits,
/// as a quest's last six letters or a session's last eight are. What a
/// message or a presence gives as an address is a cell's own writing, so
/// only one of this shape is ever counted, kept or said on.
#[must_use]
pub fn is_address(said: &str) -> bool {
    (4..=16).contains(&said.len())
        && said
            .bytes()
            .all(|each| each.is_ascii_uppercase() || each.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::is_address;

    #[test]
    fn an_address_is_a_few_capitals_and_digits_and_nothing_else() {
        for (said, is) in [
            ("XL4N3E", true),
            ("F7D58CD5", true),
            ("ABC", false),
            ("xl4n3e", false),
            ("XL4N3E!", false),
            ("XL4N3E XL4N3E", false),
            ("AAAAAAAAAAAAAAAAA", false),
            ("", false),
        ] {
            assert_eq!(is_address(said), is, "{said:?} read wrongly");
        }
    }
}
