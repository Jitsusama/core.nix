//! What refuses an act that hands a file ([`super::handed`]), before
//! it runs or as it ends: each where its machine's node knows the
//! file could reach no asker, or that its program left none to
//! send. The machine that refuses is said first, and each ends on
//! what works: another ask where one does, in under 240 characters
//! at the longest names a machine and an act go by here, else what
//! would mend it, whose that is to bring about and who is told
//! ([`TELLS`]).

use super::TELLS;

/// What refuses the act `name` on `machine` asked on that machine
/// itself, before it runs: its file is sent to another machine or
/// to none.
#[must_use]
pub fn asked_here(machine: &str, name: &str) -> String {
    format!(
        "{machine} hands {name}'s file to the machine that asked, and this ask was made on \
         {machine} itself. Ask it from a session on another machine"
    )
}

/// What refuses the act `name` on `machine` where the ask came on
/// through `through`, which handed it on for another machine: the
/// file goes to the machine whose own link brought the ask, and to
/// none past it.
#[must_use]
pub fn handed_on(machine: &str, name: &str, through: &str) -> String {
    format!(
        "{machine} hands {name}'s file only to the machine whose link asked, and {through} \
         asked for another machine. Ask it from a session on {through}"
    )
}

/// What refuses the act `name` on `machine` asked from `from` by a
/// session the node holds no hypha of: the file goes into its
/// asker's hypha's scratch.
#[must_use]
pub fn no_hypha(machine: &str, name: &str, from: &str) -> String {
    format!(
        "{machine} hands {name}'s file into the scratch of its asker's hypha on {from}, \
         and the session that asked extends none. Ask it from a session that extends a \
         hypha"
    )
}

/// What refuses the act `name` on `machine` asked from `to`, to
/// which the node keeps no way that carries a bulk stream.
#[must_use]
pub fn no_stream(machine: &str, name: &str, to: &str) -> String {
    format!(
        "{machine}'s act {name} hands a file, and {machine}'s node keeps no way to {to} \
         that carries a bulk stream, so it wasn't run. What mends it is a link between \
         the two over SSH or a provider's program, which is for whoever keeps {machine} \
         to bring about. No ask hands a file to {to} until then: {TELLS}"
    )
}

/// What refuses the act `name` on `machine` asked from `to`, which
/// doesn't declare that it lands a bulk stream.
#[must_use]
pub fn lands_none(machine: &str, name: &str, to: &str) -> String {
    format!(
        "{machine}'s act {name} hands a file, and {to} doesn't declare that it lands a \
         bulk stream (\"takes_bulk\"), so it wasn't run. What mends it is a build of \
         mycelium on {to} that lands one, which is for whoever keeps {to} to bring about. \
         No ask hands a file to {to} until then: {TELLS}"
    )
}

/// What refuses the act `name` on `machine` where the folder its
/// run leaves its file in couldn't be made, for `why`.
#[must_use]
pub fn no_folder(machine: &str, name: &str, why: &str) -> String {
    format!(
        "{machine}'s act {name} hands a file, and it wasn't run, since its node couldn't \
         make the folder its run leaves that file in: {why}. What mends it is the folder \
         of the node's state letting the node's account make a folder in it, which is \
         for whoever keeps {machine} to bring about: {TELLS}"
    )
}

/// What the act `name` on `machine` ends in where its run ended
/// well and its last line named no file.
#[must_use]
pub fn unnamed(machine: &str, name: &str) -> String {
    format!(
        "{machine}'s act {name} ran and named no file it hands, so nothing was sent: an \
         act that hands one ends its standard output on a line that is one JSON object \
         of \"file\", a plain name of 64 bytes at the most, \"bytes\" and \"sha256\". What \
         mends it is the program {machine} declares for {name} writing that line, which \
         is for whoever keeps {machine} to bring about: {TELLS}"
    )
}

/// What the act `name` on `machine` ends in where its run named
/// `file` and the file doesn't lie in its folder as named, for
/// `why` ([`super::handed::Named::lies`]).
#[must_use]
pub fn unlike(machine: &str, name: &str, file: &str, why: &str) -> String {
    format!(
        "{machine}'s act {name} ran and named {file} as the file it hands, and {why}, so \
         nothing was sent. What mends it is the program {machine} declares for {name} \
         leaving the file its line names, which is for whoever keeps {machine} to bring \
         about: {TELLS}"
    )
}
