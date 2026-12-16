//! Cases of which machine could have taken a start in the chosen
//! one's place.

use super::super::{Regret, judge};
use super::{placed, reading};

// A record that doesn't judge the machine it chose says nothing of
// what that machine met, so a machine it judges as qualifying could
// have taken the start, and its carrying less by far is a regret.
#[test]
fn a_start_whose_record_judges_no_machine_chosen_regrets_against_one_it_judges() {
    let records = [placed("2026-11-16T04:00:00Z", "kestrel", &[("skiff", 9.0)])];
    let readings = [reading(
        "2026-11-16T04:01:10Z",
        &[("kestrel", 0.8), ("skiff", 0.2)],
    )];
    let hindsight = judge(&records, &readings);
    assert_eq!(
        hindsight.regrets,
        [Regret {
            at: "2026-11-16T04:00:00Z".to_owned(),
            machine: "kestrel".to_owned(),
            load: 0.8,
            better: "skiff".to_owned(),
            better_load: 0.2,
        }],
        "skiff qualified and carried less, and nothing says kestrel met more"
    );
}
