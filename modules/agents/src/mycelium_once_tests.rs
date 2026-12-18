//! The case of the top's parts made once a realm (`mycelium.rs`'s
//! `parts`): read of one reading of the realm and kept while it stands,
//! they say what each said when it read the realm for itself, and so do
//! the rows, Home's row and the drawers made of them.

use super::{PARTS, Part, drawer, made, parts, summary};
use crate::realm::Realm;
use crate::{contract, surveyed};

#[test]
fn the_parts_made_once_a_realm_say_what_each_read_alone_says() {
    let now = contract::now_ms();
    let hows = ["as written", "node away", "screen shared", "no spend watch"];
    for how in hows {
        let mut inputs = contract::inputs();
        match how {
            "node away" => inputs.measured.away = Some(now - 90_000),
            "screen shared" => inputs.sharing = true,
            "no spend watch" => inputs.spend = None,
            _ => (),
        }
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, now);
            let alone: Vec<Part> = PARTS
                .iter()
                .map(|listed| surveyed::surveying(&realm, |survey| (listed.of)(&realm, survey)))
                .collect();
            let once = parts(&realm);
            assert_eq!(once, alone.as_slice(), "{how}");
            assert!(
                std::ptr::eq(once, parts(&realm)),
                "{how}: asked for again, they are not made again"
            );
            // Home's row made after the rows, and a drawer after both,
            // say what each says made of a realm of its own.
            let rows = made(&realm, &[]).map(|made| made.rows);
            let fresh = || Realm::of(&inputs, known, now);
            assert_eq!(summary(&realm, ""), summary(&fresh(), ""), "{how}");
            assert_eq!(rows, made(&fresh(), &[]).map(|made| made.rows), "{how}");
            for part in &PARTS {
                let alone = drawer(&fresh(), part.id);
                assert_eq!(drawer(&realm, part.id), alone, "{how}: {}", part.id);
            }
        });
    }
}
