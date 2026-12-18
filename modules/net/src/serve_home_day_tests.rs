//! The test that a done act keeps the thermostat's day the round worked
//! out, apart from the rest of Home as served so each file stays one
//! reason long.

use super::*;

use crate::model::Day;

/// The served thermostat's day.
fn day_now(served: &Served) -> Option<Day> {
    served.house().and_then(|house| {
        let mut devices = house.devices.into_iter();
        devices.find_map(|device| device.thermostat?.day)
    })
}

#[test]
fn a_change_keeps_the_day_the_round_worked_out() {
    let day = Day {
        over_s: 3_600,
        temperature_c: None,
        humidity: None,
        heating_s: 600,
        cooling_s: 0,
        settings: Vec::new(),
    };
    let with_day = golden_with(|said| {
        Some(Thermostat {
            day: Some(day.clone()),
            ..said
        })
    });
    let served = serving(Some(Words::launchers()));
    served.network(&with_day);
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
    );
    assert_eq!(
        day_now(&served),
        Some(day.clone()),
        "the act's reading lost the day"
    );
    served.network(&with_day);
    assert_eq!(
        (thermostat_now(&served), day_now(&served)),
        (Some((true, Some(21.5))), Some(day)),
        "a round read before the act lost its day under the act's reading"
    );
}
