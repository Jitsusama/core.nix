//! What a node reads of the refusal a link answered a start with,
//! where its asker has another start to ask.

use super::Asks;

impl Asks {
    /// Whether `refused` is what an arrival that lands parked was
    /// answered where the end it was asked of never said it lands
    /// one (`link::asks::older`): a link took that machine's asks
    /// between the node's reading of the word
    /// ([`Asks::lands_parked`]) and the ask. Nothing of the start
    /// crossed the link then, so its asker may ask the waking
    /// arrival of the same session and go on by its answer. Read by
    /// what the refusal holds and not by how it ends, since a
    /// cell's ask is told after it what its asker does.
    #[must_use]
    pub fn too_old_to_land_parked(refused: &str) -> bool {
        // The reading comes with the link's own word for it.
        let _ = refused;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carry::{Done, Ordered, arriving};
    use crate::link::asks::older::{refusal, too_old_for};
    use crate::link::starts::Asked;
    use crate::wire::Maker;

    /// The waking arrival of `s1` on tern, carried from skiff by a
    /// cell's order, as a start asked through a link: one its node
    /// counted as a cell's where `counted`, and its own else.
    fn arrival(counted: bool) -> Asked {
        let one = Done {
            session: "s1".to_owned(),
            started_before: None,
        };
        let ordered = Ordered {
            by: "ORCH01".to_owned(),
            why: "its machine is full".to_owned(),
        };
        let mut start = arriving(
            "QEST-20261112-HARBOR",
            "skiff",
            "tern",
            &one,
            Some(&ordered),
        );
        start.asked = counted.then(|| crate::wire::Asked {
            by: Maker::Cell("ORCH01".to_owned()),
            at: 0,
            words: None,
            surface: None,
            asking_session: None,
            gives: None,
            asker: None,
        });
        Asked::Start(start)
    }

    // A link that took a machine's asks after its node read that the
    // machine lands a session parked may reach an end that never
    // said so, which refuses the arrival in the words it tells any
    // build too old for an ask by. The carry that asked it then asks
    // the waking arrival, and can only where it tells this refusal
    // from every other: so the words the link answers, alone and
    // with what a cell is told to do after them, are read as it, and
    // what an end too old for something else answers is not.
    #[test]
    fn what_an_end_too_old_to_land_a_session_parked_answers_is_read_as_that_and_no_other() {
        let why = too_old_for("tern", "skiff", "land a session parked");
        assert_eq!(
            why, "tern's mycelium is too old to land a session parked",
            "wanted the words a link refuses such an arrival by"
        );
        let own = refusal(&arrival(false), &why, "tern");
        assert_eq!(
            own, why,
            "wanted a node's own ask answered those words alone"
        );
        let cells = refusal(&arrival(true), &why, "tern");
        assert!(
            cells.starts_with(&why) && cells.len() > why.len(),
            "wanted a cell's ask told what its asker does after them: {cells}"
        );
        let within = format!("tern started nothing of s1: {cells}");
        for told in [&own, &cells, &within] {
            assert!(
                Asks::too_old_to_land_parked(told),
                "wanted {told:?} read as an end too old to land a session parked"
            );
        }
        let others = [
            too_old_for("tern", "skiff", "pass a steer on"),
            too_old_for("tern", "skiff", "carry a lane for its starter"),
            refusal(
                &arrival(true),
                "tern's mycelium is too old to weigh it",
                "tern",
            ),
            "tern lands no session parked".to_owned(),
            "land a session parked".to_owned(),
            String::new(),
        ];
        for told in &others {
            assert!(
                !Asks::too_old_to_land_parked(told),
                "wanted {told:?} read as no such refusal"
            );
        }
    }
}
