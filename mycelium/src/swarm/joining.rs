//! Where a joiner or non-joiner in a short is kept: only where it changes
//! how the letters either side of it are drawn, as Unicode's rules for
//! identifiers (UTS #31, its contexts A1, A2 and B) allow one. Anywhere
//! else it draws nothing, so a person typing the name as it's drawn types
//! it without the joiner, and reaches nothing. A carry's reason keeps one
//! of a peer's refusal by the same rule, so what draws nothing there is
//! written as its code.

use unicode_normalization::char::canonical_combining_class;

use super::names::mark;

/// The canonical combining class of a virama, which joins the consonant
/// before it to the one after.
const VIRAMA: u8 = 9;

/// The zero-width non-joiner, which parts letters that would join.
const NON_JOINER: char = '\u{200C}';

/// The zero-width joiner, which joins letters that wouldn't.
const JOINER: char = '\u{200D}';

/// Bengali's ra, which a virama after it draws as a reph above the next
/// consonant unless a joiner comes between.
const BENGALI_RA: char = '\u{9B0}';

/// Whether the joiner at `at` in `each` is kept, as UTS #31 keeps one:
/// after a virama, with only other marks drawn on it between, as Hindi
/// spells a half form and Persian parts a word; or a non-joiner between
/// Arabic letters that join it, past any marks either side, as Persian's
/// `\u{645}\u{6CC}\u{200C}\u{62E}\u{648}\u{627}\u{647}\u{645}` is spelt.
///
/// Past UTS #31, a joiner between Bengali's ra and a virama is kept too,
/// as `\u{9B0}\u{200D}\u{9CD}\u{9AF}\u{9BE}\u{9AC}` is spelt: the Unicode
/// Standard's Bengali section (12.2) spells ra, joiner, virama and ya as
/// ra with a ya-phala, drawn apart from the reph that ra, virama and ya
/// draw. UTS #31 keeps a joiner only after a virama, so it would
/// refuse a word Bengali can't be written without; no other letter is
/// let through, so a joiner before another script's virama, drawing
/// nothing, is still refused.
pub(crate) fn kept(each: &[char], at: usize) -> bool {
    let after_a_virama = each[..at]
        .iter()
        .rev()
        .find(|before| matches!(canonical_combining_class(**before), 0 | VIRAMA))
        .is_some_and(|before| canonical_combining_class(*before) == VIRAMA);
    let between_joining = each[at] == NON_JOINER
        && each[..at]
            .iter()
            .rev()
            .find(|before| !mark(**before))
            .is_some_and(|before| joins_onward(*before))
        && each[at + 1..]
            .iter()
            .find(|after| !mark(**after))
            .is_some_and(|after| joins_back(*after));
    let ra_phala = each[at] == JOINER
        && at
            .checked_sub(1)
            .is_some_and(|before| each[before] == BENGALI_RA)
        && each
            .get(at + 1)
            .is_some_and(|after| canonical_combining_class(*after) == VIRAMA);
    after_a_virama || between_joining || ra_phala
}

/// Whether `each` is an Arabic letter that joins the one after it, its
/// joining type left or dual (L or D), as ArabicShaping-18.0.0.txt lists
/// them, Arabic's blocks alone. No crate this one pins says a letter's
/// joining type, so it's written out; check it against the same
/// version's ArabicShaping.txt when unicode-security's pin moves.
const fn joins_onward(each: char) -> bool {
    matches!(
        each,
        '\u{620}'
            | '\u{626}'
            | '\u{628}'
            | '\u{62A}'..='\u{62E}'
            | '\u{633}'..='\u{63F}'
            | '\u{641}'..='\u{647}'
            | '\u{649}'..='\u{64A}'
            | '\u{66E}'..='\u{66F}'
            | '\u{678}'..='\u{687}'
            | '\u{69A}'..='\u{6BF}'
            | '\u{6C1}'..='\u{6C2}'
            | '\u{6CC}'
            | '\u{6CE}'
            | '\u{6D0}'..='\u{6D1}'
            | '\u{6FA}'..='\u{6FC}'
            | '\u{6FF}'
            | '\u{750}'..='\u{758}'
            | '\u{75C}'..='\u{76A}'
            | '\u{76D}'..='\u{770}'
            | '\u{772}'
            | '\u{775}'..='\u{777}'
            | '\u{77A}'..='\u{77F}'
            | '\u{886}'
            | '\u{889}'..='\u{88D}'
            | '\u{88F}'
            | '\u{8A0}'..='\u{8A9}'
            | '\u{8AF}'..='\u{8B0}'
            | '\u{8B3}'..='\u{8B8}'
            | '\u{8BA}'..='\u{8C8}'
            | '\u{10EC3}'..='\u{10EC4}'
            | '\u{10EC6}'..='\u{10EC7}'
            | '\u{10ED9}'..='\u{10EEE}'
    )
}

/// Whether `each` is an Arabic letter that joins the one before it, its
/// joining type right or dual (R or D), as ArabicShaping-18.0.0.txt lists
/// them, Arabic's blocks alone, written out as [`joins_onward`] is.
const fn joins_back(each: char) -> bool {
    matches!(
        each,
        '\u{620}'
            | '\u{622}'..='\u{63F}'
            | '\u{641}'..='\u{64A}'
            | '\u{66E}'..='\u{66F}'
            | '\u{671}'..='\u{673}'
            | '\u{675}'..='\u{6D3}'
            | '\u{6D5}'
            | '\u{6EE}'..='\u{6EF}'
            | '\u{6FA}'..='\u{6FC}'
            | '\u{6FF}'
            | '\u{750}'..='\u{77F}'
            | '\u{870}'..='\u{882}'
            | '\u{886}'
            | '\u{889}'..='\u{88F}'
            | '\u{8A0}'..='\u{8AC}'
            | '\u{8AE}'..='\u{8C8}'
            | '\u{10EC2}'..='\u{10EC4}'
            | '\u{10EC6}'..='\u{10EC7}'
    )
}
