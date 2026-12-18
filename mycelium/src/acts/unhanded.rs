//! What refuses an act that hands a file ([`super::handed`]), before
//! it runs or as it ends.

/// What refuses the act `name` on `machine` asked on that machine
/// itself.
#[must_use]
pub fn asked_here(machine: &str, name: &str) -> String {
    todo!("what refuses {name} asked on {machine} itself")
}

/// What refuses the act `name` on `machine` where the ask came on
/// through `through`, which handed it on for another machine.
#[must_use]
pub fn handed_on(machine: &str, name: &str, through: &str) -> String {
    todo!("what refuses {name} on {machine} handed on by {through}")
}

/// What refuses the act `name` on `machine` asked from `from` by a
/// session the node holds no hypha of.
#[must_use]
pub fn no_hypha(machine: &str, name: &str, from: &str) -> String {
    todo!("what refuses {name} on {machine} asked from {from} by one of no hypha")
}

/// What refuses the act `name` on `machine` asked from `to`, to
/// which the node keeps no way that carries a bulk stream.
#[must_use]
pub fn no_stream(machine: &str, name: &str, to: &str) -> String {
    todo!("what refuses {name} on {machine} with no stream to {to}")
}

/// What refuses the act `name` on `machine` asked from `to`, which
/// doesn't declare that it lands a bulk stream.
#[must_use]
pub fn lands_none(machine: &str, name: &str, to: &str) -> String {
    todo!("what refuses {name} on {machine} where {to} lands none")
}

/// What refuses the act `name` on `machine` where the folder its
/// run leaves its file in couldn't be made, for `why`.
#[must_use]
pub fn no_folder(machine: &str, name: &str, why: &str) -> String {
    todo!("what refuses {name} on {machine} with no folder: {why}")
}

/// What the act `name` on `machine` ends in where its run ended
/// well and its last line named no file.
#[must_use]
pub fn unnamed(machine: &str, name: &str) -> String {
    todo!("what {name} on {machine} ends in, naming no file")
}

/// What the act `name` on `machine` ends in where its run named
/// `file` and the file doesn't lie in its folder as named, for
/// `why`.
#[must_use]
pub fn unlike(machine: &str, name: &str, file: &str, why: &str) -> String {
    todo!("what {name} on {machine} ends in, {file} unlike: {why}")
}
