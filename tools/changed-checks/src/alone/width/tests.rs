use super::*;

#[test]
fn a_busy_lent_builder_traces_twenty_at_once() {
    assert_eq!(at_once(64, 64, 500 << 30), 20);
    assert_eq!(at_once(64, usize::MAX, 500 << 30), 20);
}

#[test]
fn a_builder_traces_no_more_than_half_its_memory_has_room_for() {
    assert_eq!(at_once(64, 64, 72 << 30), 18);
    assert_eq!(at_once(96, 0, 72 << 30), 18);
}

#[test]
fn a_busy_builder_traces_on_a_third_of_its_cores() {
    assert_eq!(at_once(54, 54, 500 << 30), 18);
}

#[test]
fn a_busy_builder_traces_between_sixteen_and_twenty_at_once() {
    assert_eq!(at_once(8, 8, 16 << 30), AT_ONCE);
    assert_eq!(at_once(0, 0, 0), AT_ONCE);
    assert_eq!(at_once(256, 256, 2 << 40), AT_ONCE_MOST);
}

#[test]
fn an_idle_builder_traces_one_for_each_two_of_its_cores() {
    assert_eq!(at_once(96, 0, 350 << 30), 48);
    assert_eq!(at_once(64, 0, 350 << 30), 32);
}

#[test]
fn a_builder_traces_on_half_the_cores_left_idle() {
    assert_eq!(at_once(96, 40, 350 << 30), 28);
    assert_eq!(at_once(96, 70, 350 << 30), 20);
}

#[test]
fn an_idle_builder_traces_no_more_than_forty_eight_at_once() {
    assert_eq!(at_once(256, 0, 2 << 40), AT_ONCE_IDLE);
}

#[test]
fn a_run_given_thirty_two_cores_traces_sixteen_at_once() {
    assert_eq!(at_once(32, 0, 350 << 30), AT_ONCE);
}
