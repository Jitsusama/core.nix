//! What a press writes its stop over where the record there holds
//! nothing as a stop in shadow, or is a link that leads to none.

use super::*;

#[test]
fn a_stop_made_to_stand_over_one_in_shadow_says_what_that_said_resumed_or_not() {
    let dir = state("over-shadow");
    let stops = dir.join("stops");
    let mine = json!({"id": "s1", "shadow": false, "heard_at": 20, "resumed": null});
    for resumed in [Value::Null, json!({"at": 7, "by": "joel"})] {
        let there = json!({"id": "s1", "shadow": true, "said_by": "U0OTHER001",
            "words": "pineapple", "heard_at": 5, "reaches": ["quest:QEST-A"],
            "resumed": resumed});
        fs::write(stops.join("s1.json"), there.to_string()).expect("one in shadow");
        let said_of = json!({"said_by": "U0OTHER001", "stopped_by": null, "heard_at": 5,
            "shadow": true, "reaches": ["quest:QEST-A"], "widened": null,
            "pressed": null, "resumed": resumed});
        let (stands, said) = stood(&stops, "s1", &mine);
        assert_eq!(
            said,
            vec![format!(
                "<5>writing Joel's stop of s1 over what held nothing there: {said_of}"
            )],
            "a stop in shadow is kept nowhere else once written over, so what it \
             said is said in the journal whether it was resumed or not: {resumed}"
        );
        assert!(
            stands.is_ok() && record_of(&dir, "s1") == mine,
            "and his stop stands in its place: {stands:?}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_stop_made_to_stand_where_a_link_leads_to_none_takes_the_links_place() {
    let dir = state("over-link");
    let stops = dir.join("stops");
    let (place, target) = (stops.join("s1.json"), dir.join("nowhere"));
    std::os::unix::fs::symlink(&target, &place).expect("a link to nothing");
    let mine = json!({"id": "s1", "shadow": false, "heard_at": 20, "resumed": null});
    let (stands, said) = stood(&stops, "s1", &mine);
    let a_link = fs::symlink_metadata(&place).is_ok_and(|there| there.is_symlink());
    assert!(
        stands.is_ok()
            && said.is_empty()
            && record_of(&dir, "s1") == mine
            && !a_link
            && !target.exists(),
        "a link to nothing reads as nothing there, so nothing is said of it, and \
         the stop is written in the link's own place: nothing is written where it \
         led, and no link is left: {stands:?} {said:?} {a_link}"
    );
    let _ = fs::remove_dir_all(&dir);
}
