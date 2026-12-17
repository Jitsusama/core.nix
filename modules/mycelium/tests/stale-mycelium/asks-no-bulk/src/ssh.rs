//! What a link key may ask as a source from before the bulk road
//! might say it: the arm that lets a bulk stream through stands only
//! in a comment, beside one that takes a longer ask, so a key that
//! asks a bulk stream of its build is refused.

// [program, "bulk", "--realm", asked] if is_mycelium(program) => {

pub fn asked(words: &[&str]) -> Option<&'static str> {
    match words {
        [program, "bulk", "--realm", asked, "--soon"] if is_mycelium(program) => {
            let realm = asked.trim();
            (!realm.is_empty()).then_some("soon")
        }
        _ => None,
    }
}

fn is_mycelium(program: &str) -> bool {
    program.ends_with("mycelium")
}
