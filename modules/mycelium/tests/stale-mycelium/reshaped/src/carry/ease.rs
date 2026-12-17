// A stand-in for mycelium's source, which core's mycelium checks read
// (carry-guards.nix): after #381, its line in a form the pattern accepts.
pub struct Cell {
    pub(crate) driven: Option<bool>,
}
