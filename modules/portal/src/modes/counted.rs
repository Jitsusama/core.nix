//! How a buffer was asked for by its number, and what his editor
//! says of a number no buffer has.

/// How a buffer was asked for by its number: his editor says of a
/// number no buffer has what is the asking's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    /// By a count before Ctrl+^.
    Key,
    /// By a count before `:b`.
    Line,
    /// By a count before `:bd`, which takes it off the list.
    Unlists,
}

impl Counted {
    /// What his editor says where no buffer has `number`.
    pub fn none(self, number: u32) -> String {
        match self {
            Self::Key => format!("E92: Buffer {number} not found"),
            Self::Line | Self::Unlists => "E16: Invalid range".to_owned(),
        }
    }
}
