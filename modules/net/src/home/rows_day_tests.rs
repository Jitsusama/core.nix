//! The test of a thermostat's past day in its drawer, apart from the rest
//! of Home's rows so each file stays one reason long.

use super::*;

#[test]
fn a_thermostats_drawer_holds_its_day_after_its_figures_now_but_no_setting_held_under_a_minute() {
    let mut network = network();
    let span = |low, high| crate::model::Span {
        low,
        low_at: 1,
        high,
        high_at: 2,
    };
    let setting = |mode: &str, target_c, heat_below_c, cool_above_c, held_s| Held {
        mode: Some(mode.to_owned()),
        target_c,
        heat_below_c,
        cool_above_c,
        held_s,
    };
    for device in &mut network.devices {
        if let Some(thermostat) = &mut device.thermostat {
            thermostat.day = Some(Day {
                over_s: 86_400,
                temperature_c: Some(span(19.6, 22.4)),
                humidity: Some(span(41.0, 52.0)),
                heating_s: 8_040,
                cooling_s: 720,
                settings: vec![
                    setting("heat", Some(22.0), None, None, 64_800),
                    setting("auto", None, Some(20.0), Some(25.0), 18_000),
                    setting("off", None, None, None, 59),
                ],
            });
        }
    }
    let thermostat = row(&rows_of(&network), THERMOSTAT);
    assert_eq!(
        thermostat["drawer"]["facts"],
        json!([
            {"name": "Temperature", "said": "21.9 °C"},
            {"name": "Humidity", "said": "47% humidity"},
            {"name": "Past Day's Temperature", "said": "19.6 °C to 22.4 °C"},
            {"name": "Past Day's Humidity", "said": "41% to 52%"},
            {"name": "Past Day's Heating", "said": "2 h 14 min"},
            {"name": "Past Day's Cooling", "said": "12 min"},
            {"name": "Past Day's Settings", "said": "heat to 22.0 °C for 18 h"},
            {"name": "Past Day's Settings", "said": "auto, 20.0 °C to 25.0 °C for 5 h"},
            {"name": "Bedroom", "said": "20.5 °C, nobody there"},
            {"name": "Address", "said": "10.0.0.30"},
        ]),
        "the thermostat's drawer didn't hold its day in the launcher's words"
    );
}
