//! The grammar of a sense, each bound at its edge and past it, and how a
//! presence's wants are read into senses.

use serde_json::json;

use super::*;

fn unit(said: &str) -> Unit {
    Unit::parse(said).expect("a unit")
}

fn sense(said: &str) -> Sense {
    Sense::parse(said).expect("a sense")
}

/// An event of `of`, changing `changed`, its fields as `fields`
/// lists them, each value its own.
fn event(of: &str, changed: &[&str], fields: &[(&str, &[&str])]) -> Event {
    Event {
        unit: Some(unit(of)),
        changed: changed.iter().map(|each| (*each).to_owned()).collect(),
        fields: fields
            .iter()
            .map(|(key, values)| {
                let values = values.iter().map(|each| (*each).to_owned()).collect();
                ((*key).to_owned(), values)
            })
            .collect(),
        ..Event::default()
    }
}

/// A want of `kind` going by `id` and saying `said`.
fn want(kind: &str, id: &str, said: &str) -> Value {
    json!({"id": id, "kind": kind, "since": "2026-12-05T00:00:00Z", "said": said})
}

const CHANGE: &str = "changes/git.example/jsama/tern/12";

#[test]
fn a_unit_is_its_source_and_its_parts_and_says_itself_back() {
    let change = unit(CHANGE);
    assert_eq!(change.source(), "changes");
    assert_eq!(change.parts(), ["git.example", "jsama", "tern", "12"]);
    assert_eq!(change.to_string(), CHANGE);
    let thread = "talk/chat.example/C0123ABCD/1796402575.380189";
    assert_eq!(
        unit(thread).to_string(),
        thread,
        "a thread's time is a part"
    );
}

#[test]
fn a_unit_asked_wrongly_is_refused() {
    assert!(Unit::parse(CHANGE).is_ok(), "a sound one is taken");
    let deep = format!("changes/{}", ["a"; 9].join("/"));
    let long = format!("changes/{}", "a".repeat(101));
    for said in [
        "",
        "changes",
        "changes/",
        "Changes/git.example",
        "chan ges/git.example",
        "changes/git.example//tern",
        "changes/git.example/../tern",
        "changes/git.example/jsama/tern/12?x",
        "changes/git.example/jsama tern",
        "averyveryverylongsource/git.example",
        deep.as_str(),
        long.as_str(),
    ] {
        assert!(Unit::parse(said).is_err(), "{said:?} was taken as a unit");
    }
}

#[test]
fn a_unit_holds_itself_and_what_is_beneath_it_and_nothing_beside() {
    let repository = unit("changes/git.example/jsama/tern");
    assert!(repository.holds(&repository), "itself");
    assert!(repository.holds(&unit(CHANGE)), "a change of it");
    assert!(!unit(CHANGE).holds(&repository), "never what is above it");
    assert!(
        !unit(CHANGE).holds(&unit("changes/git.example/jsama/tern/123")),
        "a part is held whole, never by how it opens"
    );
    assert!(
        !repository.holds(&unit("changes/git.example/jsama/skiff/12")),
        "nor a change of another repository"
    );
    assert!(
        !repository.holds(&unit("refs/git.example/jsama/tern")),
        "nor the same path of another source"
    );
}

#[test]
fn a_sense_of_a_unit_alone_is_told_everything_of_it_and_beneath_it() {
    let wanted = sense("changes/git.example/jsama/tern");
    assert_eq!(wanted.unit(), &unit("changes/git.example/jsama/tern"));
    assert!(wanted.takes(&event(CHANGE, &["head"], &[])));
    assert!(wanted.takes(&event(CHANGE, &[], &[])), "whatever changed");
    assert!(
        !wanted.takes(&event("changes/git.example/jsama/skiff/3", &["head"], &[])),
        "and nothing of a unit beside it"
    );
    assert!(
        !wanted.takes(&Event::default()),
        "nor an event of no unit at all"
    );
}

#[test]
fn a_sense_is_told_only_the_changes_it_names() {
    let wanted = sense(&format!("{CHANGE} on=checks,state"));
    assert!(wanted.takes(&event(CHANGE, &["checks"], &[])));
    assert!(wanted.takes(&event(CHANGE, &["head", "state"], &[])));
    assert!(
        !wanted.takes(&event(CHANGE, &["comments"], &[])),
        "a change it didn't name was told"
    );
    assert!(
        !wanted.takes(&event(CHANGE, &[], &[("on", &["checks"])])),
        "on is what changed, never a field"
    );
}

#[test]
fn every_term_must_hold_and_one_holds_by_any_of_its_values() {
    let settled = sense(&format!("{CHANGE} on=checks checks=passing,failing"));
    let checks = |now: &'static str| event(CHANGE, &["checks"], &[("checks", &[now])]);
    assert!(settled.takes(&checks("failing")));
    assert!(settled.takes(&checks("passing")));
    assert!(!settled.takes(&checks("pending")), "a value it didn't name");
    assert!(
        !settled.takes(&event(CHANGE, &["checks"], &[])),
        "a field the event doesn't hold"
    );
    let mine = sense("changes/git.example/jsama/tern area=docs state=open");
    let within = |areas: &'static [&'static str], state: &'static str| {
        event(CHANGE, &["head"], &[("area", areas), ("state", &[state])])
    };
    assert!(
        mine.takes(&within(&["site", "docs"], "open")),
        "one of a list's values is enough"
    );
    assert!(!mine.takes(&within(&["site"], "open")), "one term failed");
    assert!(!mine.takes(&within(&["docs"], "merged")), "the other did");
}

#[test]
fn a_sense_asked_wrongly_is_refused_saying_why() {
    assert!(
        Sense::parse(&format!("{CHANGE} on=checks checks=build(linux),lint:fmt")).is_ok(),
        "a sound one is taken, a check's name among its values"
    );
    let many: Vec<String> = (0..9).map(|n| format!("f{}=v", "a".repeat(n))).collect();
    let many = many.join(" ");
    let again = ["v"; 9].join(",");
    let long = format!("{CHANGE} on={}", "a".repeat(LONGEST));
    for (said, why) in [
        ("on=checks", "source"),
        (&*format!("{CHANGE}  on=checks"), "a term is"),
        (&*format!("{CHANGE} checks"), "a term is"),
        (&*format!("{CHANGE} Checks=passing"), "a term is"),
        (&*format!("{CHANGE} checks="), "values"),
        (&*format!("{CHANGE} checks=passing,"), "values"),
        (&*format!("{CHANGE} checks=pass*"), "values"),
        (&*format!("{CHANGE} on=a,b,c,d,e,f,g,h,i"), "values"),
        (&*format!("{CHANGE} checks=a checks=b"), "twice"),
        (&*format!("{CHANGE} n={again}"), "values"),
        (&*format!("{CHANGE} {many}"), "at most"),
        (&*long, "bytes"),
    ] {
        let refused = Sense::parse(said).expect_err("refused");
        assert!(refused.contains(why), "{said:?} was refused as {refused:?}");
    }
}

#[test]
fn a_presence_says_its_senses_among_its_other_wants() {
    let presence = json!({"wanting": [
        want("secret-ask", "secret-ask@1", "a token for the build"),
        want(KIND, "sense@2026-12-05T00:00:00Z", CHANGE),
        want(KIND, "sense@2026-12-05T00:00:01Z", "refs/git.example/jsama/tern/main"),
    ]});
    let said = asked(&presence);
    assert_eq!(said.refused, []);
    assert_eq!(
        said.taken,
        [
            Wanted {
                id: "sense@2026-12-05T00:00:00Z".to_owned(),
                sense: sense(CHANGE),
            },
            Wanted {
                id: "sense@2026-12-05T00:00:01Z".to_owned(),
                sense: sense("refs/git.example/jsama/tern/main"),
            },
        ],
        "its senses in the order said, and no other kind of want"
    );
    assert_eq!(
        asked(&json!({})),
        Asked::default(),
        "a presence saying none"
    );
    assert_eq!(
        asked(&json!({"wanting": "all of it"})),
        Asked::default(),
        "nor one whose list is no list"
    );
}

#[test]
fn a_sense_that_isnt_sound_is_refused_by_its_id_and_the_rest_taken() {
    let presence = json!({"wanting": [
        want(KIND, "sense@1", "changes"),
        want(KIND, "sense@2", CHANGE),
        {"id": "sense@3", "kind": KIND, "said": 12},
    ]});
    let said = asked(&presence);
    assert_eq!(
        said.taken.iter().map(|each| &*each.id).collect::<Vec<_>>(),
        ["sense@2"]
    );
    assert_eq!(
        said.refused
            .iter()
            .map(|each| &*each.id)
            .collect::<Vec<_>>(),
        ["sense@1", "sense@3"],
        "each refused by the id its cell knows it by"
    );
    assert!(said.refused[0].why.contains("parts"), "{:?}", said.refused);
    assert!(said.refused[1].why.contains("said"), "{:?}", said.refused);
}

#[test]
fn a_want_no_refusal_could_name_or_named_before_is_dropped() {
    let long = format!("sense@{}", "a".repeat(64));
    let presence = json!({"wanting": [
        want(KIND, "sense@1", CHANGE),
        want(KIND, "sense@1", "refs/git.example/jsama/tern/main"),
        want(KIND, "secret-ask@2", CHANGE),
        want(KIND, "sense@", CHANGE),
        want(KIND, "sense@a b", CHANGE),
        want(KIND, "sense@\u{0456}", CHANGE),
        want(KIND, &long, CHANGE),
        {"kind": KIND, "said": CHANGE},
    ]});
    let said = asked(&presence);
    assert_eq!(said.refused, [], "none is refused by a name it didn't give");
    assert_eq!(
        said.taken,
        [Wanted {
            id: "sense@1".to_owned(),
            sense: sense(CHANGE),
        }],
        "the first of an id is the one taken"
    );
}

#[test]
fn a_cell_is_taken_to_sense_so_many_units_and_a_longer_list_is_left_unread() {
    let wants: Vec<Value> = (0..10_000)
        .map(|n| want(KIND, &format!("sense@{n}"), &format!("{CHANGE}{n}")))
        .collect();
    let said = asked(&json!({"wanting": wants}));
    assert_eq!(said.taken.len(), MOST);
    assert_eq!(said.taken[MOST - 1].id, format!("sense@{}", MOST - 1));
    assert_eq!(
        said.refused.len(),
        MOST,
        "as many again are refused, and the rest never read"
    );
    assert!(
        said.refused.iter().all(|each| each.why.contains("at most")),
        "{:?}",
        said.refused[0]
    );
}

#[test]
fn each_bound_of_a_unit_and_a_sense_holds_at_its_edge() {
    let run = |bytes: usize| "a".repeat(bytes);
    let deep = |parts: usize| format!("changes/{}", vec!["a"; parts].join("/"));
    for (said, taken) in [
        (format!("{}/x", run(16)), true),
        (format!("{}/x", run(17)), false),
        (deep(8), true),
        (deep(9), false),
        (format!("changes/{}", run(100)), true),
        (format!("changes/{}", run(101)), false),
        (format!("changes/{}", vec![run(40); 7].join("/")), false),
        ("changes/git.example/js\u{0430}ma".to_owned(), false),
    ] {
        assert_eq!(Unit::parse(&said).is_ok(), taken, "the unit {said:?}");
    }
    // A sound sense of exactly `bytes` bytes: two terms of the
    // longest value, and a third filling what is left.
    let sized = |bytes: usize| {
        let mut said = format!("{CHANGE} a={} b={} c=", run(100), run(100));
        said.push_str(&run(bytes - said.len()));
        said
    };
    let terms = |many: usize| {
        let each: Vec<String> = (1..=many).map(|n| format!("{}=v", run(n))).collect();
        format!("{CHANGE} {}", each.join(" "))
    };
    let values = |many: usize| format!("{CHANGE} checks={}", vec!["v"; many].join(","));
    for (said, taken) in [
        (sized(256), true),
        (sized(257), false),
        (terms(8), true),
        (terms(9), false),
        (values(8), true),
        (values(9), false),
        (format!("{CHANGE} {}=v", run(16)), true),
        (format!("{CHANGE} {}=v", run(17)), false),
        (format!("{CHANGE} checks={}", run(100)), true),
        (format!("{CHANGE} checks={}", run(101)), false),
        (format!("{CHANGE} checks=p\u{0430}ssing"), false),
    ] {
        assert_eq!(Sense::parse(&said).is_ok(), taken, "the sense {said:?}");
    }
}

#[test]
fn the_fields_a_sense_wants_changed_are_named_as_keys_are() {
    assert!(
        Sense::parse(&format!("{CHANGE} on=checks,review")).is_ok(),
        "fields named as keys are"
    );
    for on in ["a:b", "Build(linux)", "checks,12", "checks,git.example"] {
        let refused = Sense::parse(&format!("{CHANGE} on={on}")).expect_err("refused");
        assert!(
            refused.contains("names fields"),
            "on={on} was refused as {refused:?}"
        );
    }
}

#[test]
fn no_part_or_value_opens_as_a_flag_does() {
    assert!(
        Sense::parse("changes/git.example/a-b/c--d checks=a-b,c--d").is_ok(),
        "a '-' within one is taken"
    );
    for said in [
        "changes/-oProxyCommand/x",
        "changes/git.example/--upload-pack",
        "changes/git.example/jsama/tern/12 checks=-rf",
        "changes/git.example/jsama/tern/12 checks=passing,--all",
    ] {
        assert!(Sense::parse(said).is_err(), "{said:?} was taken");
    }
}

#[test]
fn a_cell_holds_64_senses_and_the_65th_is_refused() {
    let wants = |many: usize| -> Vec<Value> {
        (0..many)
            .map(|n| want(KIND, &format!("sense@{n}"), CHANGE))
            .collect()
    };
    let all = asked(&json!({"wanting": wants(64)}));
    assert_eq!((all.taken.len(), all.refused.len()), (64, 0));
    let past = asked(&json!({"wanting": wants(65)}));
    assert_eq!(past.taken.len(), 64);
    assert_eq!(
        past.refused
            .iter()
            .map(|each| &*each.id)
            .collect::<Vec<_>>(),
        ["sense@64"],
        "the one past the 64 is refused by its id"
    );
}

#[test]
fn only_the_first_128_wants_of_the_kind_are_read_whatever_becomes_of_each() {
    let after = |before: Vec<Value>| {
        let mut wants = before;
        wants.push(want(KIND, "sense@last", CHANGE));
        asked(&json!({"wanting": wants}))
    };
    let ids =
        |said: &Asked| -> Vec<String> { said.taken.iter().map(|each| each.id.clone()).collect() };
    let same = after(vec![want(KIND, "sense@1", CHANGE); 128]);
    assert_eq!(
        (ids(&same), same.refused.len()),
        (vec!["sense@1".to_owned()], 0),
        "128 of one id are 128 read, so one after them isn't"
    );
    let unnamed = after(vec![want(KIND, "no sense's id", CHANGE); 128]);
    assert_eq!(
        unnamed,
        Asked::default(),
        "nor after 128 of no id of the kind"
    );
    let unsound = after(
        (0..128)
            .map(|n| want(KIND, &format!("sense@{n}"), "changes"))
            .collect(),
    );
    assert_eq!(
        (unsound.taken.len(), unsound.refused.len()),
        (0, 128),
        "128 that aren't sound are each refused, and one after them unread"
    );
    let within = after(vec![want(KIND, "sense@1", CHANGE); 127]);
    assert_eq!(ids(&within), ["sense@1", "sense@last"], "the 128th is read");
    let others = after(vec![want("secret-ask", "sense@1", CHANGE); 140]);
    assert_eq!(
        (ids(&others), others.refused.len()),
        (vec!["sense@last".to_owned()], 0),
        "a want of another kind is passed over, whatever its id, and isn't counted"
    );
}

#[test]
fn an_id_is_64_bytes_whole_of_what_a_time_is_written_in() {
    let of = |bytes: usize| format!("sense@{}", "a".repeat(bytes - 6));
    let presence = json!({"wanting": [
        want(KIND, &of(64), CHANGE),
        want(KIND, &of(65), CHANGE),
        want(KIND, "sense@2026-12-05T00:00:00.000+00:00", CHANGE),
        want(KIND, "sense@\"quoted\"", CHANGE),
        want(KIND, "sense@<b>", CHANGE),
        want(KIND, "sense@`id`", CHANGE),
        want(KIND, "sense@$(id)", CHANGE),
    ]});
    let said = asked(&presence);
    assert_eq!(said.refused, [], "none is said back that couldn't be shown");
    assert_eq!(
        said.taken
            .iter()
            .map(|each| each.id.clone())
            .collect::<Vec<_>>(),
        [of(64), "sense@2026-12-05T00:00:00.000+00:00".to_owned()],
    );
}

/// Whether a sense of [`CHANGE`] saying `term` takes a reading in
/// which `field` moved and now holds `held`.
fn holds(term: &str, field: &str, held: &str) -> bool {
    sense(&format!("{CHANGE} {term}")).takes(&event(CHANGE, &[field], &[(field, &[held])]))
}

#[test]
fn a_range_holds_a_count_from_its_least_to_its_most_ends_included() {
    for (term, within, outside) in [
        (
            "failing=5..",
            &["5", "6", "40", "999999999"][..],
            &["0", "4"][..],
        ),
        ("failing=..5", &["0", "4", "5"], &["6", "40"]),
        ("failing=5..70", &["5", "9", "70"], &["4", "71", "500"]),
        ("failing=7..7", &["7"], &["6", "8", "70"]),
        ("failing=0,5..", &["0", "5", "12"], &["1", "4"]),
        ("failing=..2,9..", &["0", "2", "9", "10"], &["3", "8"]),
    ] {
        for held in within {
            assert!(holds(term, "failing", held), "{term} holds {held}");
        }
        for held in outside {
            assert!(!holds(term, "failing", held), "{term} doesn't hold {held}");
        }
    }
    let narrowed = sense(&format!("{CHANGE} on=checks failing=2.."));
    let reading = |changed: &'static str, failing: &'static str| {
        event(CHANGE, &[changed], &[("failing", &[failing])])
    };
    assert!(
        narrowed.takes(&reading("checks", "3")),
        "a reading within the range that moves a field it names"
    );
    assert!(
        !narrowed.takes(&reading("checks", "1")),
        "one outside the range is no word to it"
    );
    assert!(
        !narrowed.takes(&reading("review", "3")),
        "nor one within it that moves no field it names"
    );
    assert!(
        !narrowed.takes(&event(CHANGE, &["checks"], &[])),
        "nor one of a unit that holds no such field"
    );
}

#[test]
fn a_range_holds_a_time_from_its_least_to_its_most_ends_included() {
    let noon = "2026-12-04T12:00:00Z";
    for (term, within, outside) in [
        (
            format!("updated={noon}.."),
            &[noon, "2026-12-04T12:00:01Z", "2031-01-01T00:00:00Z"][..],
            &["2026-12-04T11:59:59Z", "1999-12-31T23:59:59Z"][..],
        ),
        (
            format!("updated=..{noon}"),
            &[noon, "2026-12-04T11:59:59Z", "1969-07-20T20:17:40Z"],
            &["2026-12-04T12:00:01Z"],
        ),
        (
            format!("updated={noon}..2026-12-05T12:00:00Z"),
            &[noon, "2026-12-05T00:00:00Z", "2026-12-05T12:00:00Z"],
            &["2026-12-04T11:59:59Z", "2026-12-05T12:00:01Z"],
        ),
    ] {
        for held in within {
            assert!(holds(&term, "updated", held), "{term} holds {held}");
        }
        for held in outside {
            assert!(!holds(&term, "updated", held), "{term} doesn't hold {held}");
        }
    }
    assert!(
        !holds("updated=5..", "updated", noon),
        "a range of counts holds no time"
    );
    assert!(
        !holds(&format!("failing={noon}.."), "failing", "5"),
        "nor a range of times a count"
    );
}

#[test]
fn a_value_shaped_as_no_range_is_the_value_it_spells() {
    // Ends that are neither both counts nor both times, written
    // otherwise than a field holds them, or out of order, say no
    // range: the term then names a value no count is.
    for term in [
        "failing=..",
        "failing=70..50",
        "failing=05..",
        "failing=5...",
        "failing=5..9..12",
        "failing=5..x",
        "failing=1000000000..",
        "failing=2..2026-12-04T12:00:00Z",
        "failing=2026-12-04T12:00:00.5Z..",
        "failing=2026-12-04T12:00:00..",
    ] {
        assert!(Sense::parse(&format!("{CHANGE} {term}")).is_ok(), "{term}");
        for held in ["0", "5", "7", "60", "70"] {
            assert!(!holds(term, "failing", held), "{term} holds {held}");
        }
    }
    assert!(
        holds("failing=5..x,6..", "failing", "7"),
        "beside one that is a range, which still holds"
    );
}

#[test]
fn a_range_is_one_its_source_can_answer_only_of_a_count_or_a_time() {
    let answers = |said: &str| kept::node_answers(&sense(said)).expect("a source of the node's");
    for sound in [
        format!("{CHANGE} on=checks failing=1.."),
        format!("{CHANGE} threads=..3 comments=10..99 pending=0,5.."),
        format!("{CHANGE} updated=2026-12-04T12:00:00Z.."),
        format!("{CHANGE} updated=..2026-12-04T12:00:00Z"),
        "machines/tern sessions=3..".to_owned(),
        "machines/tern/skiff on=sessions sessions=..0".to_owned(),
    ] {
        assert_eq!(answers(&sound), Ok(()), "{sound}");
    }
    for (unsound, why) in [
        (
            format!("{CHANGE} state=1..5"),
            "the field state holds one of open, merged, closed, and only a count or a time is \
             held to a range",
        ),
        (
            format!("{CHANGE} head=2026-12-04T12:00:00Z.."),
            "the field head holds 7 to 64 letters of lowercase hex, and only a count or a time \
             is held to a range",
        ),
        (
            "machines/tern reach=..3".to_owned(),
            "the field reach holds one of ready, unreachable, stopped, and only a count or a \
             time is held to a range",
        ),
        (
            "cells/tern state=1..2,busy..".to_owned(),
            "the field state holds one of busy, idle, ended, unreachable, and only a count or \
             a time is held to a range",
        ),
        // A field that is held to ranges, though not to this one.
        (
            format!("{CHANGE} failing=2026-12-04T12:00:00Z.."),
            "the field failing holds a count, and its term names none it could",
        ),
        (
            format!("{CHANGE} updated=5.."),
            "the field updated holds a time as 2026-12-04T19:00:00Z, and its term names none \
             it could",
        ),
        (
            format!("{CHANGE} failing=70..50"),
            "the field failing holds a count, and its term names none it could",
        ),
        (
            "machines/tern sessions=05..".to_owned(),
            "the field sessions holds a count, and its term names none it could",
        ),
    ] {
        assert_eq!(answers(&unsound), Err(why.to_owned()), "{unsound}");
    }
}

#[test]
fn each_count_and_time_a_machine_says_is_held_to_a_range() {
    let answers = |said: &str| kept::node_answers(&sense(said)).expect("a source of the node's");
    for sound in [
        "machines/tern into=disk disk=70..",
        "machines/tern/skiff workdisk=..65",
        "machines/tern started=2026-12-04T12:00:00Z..",
        "machines/tern updated=..2026-12-04T12:00:00Z",
        "machines/tern revision=2026-12-04T12:00:00Z..2026-12-05T12:00:00Z",
    ] {
        assert_eq!(answers(sound), Ok(()), "{sound}");
    }
    for (unsound, why) in [
        (
            "machines/tern system=1..5",
            "the field system holds 7 to 64 letters of lowercase hex, and only a count or a time \
             is held to a range",
        ),
        (
            "machines/tern started=5..",
            "the field started holds a time as 2026-12-04T19:00:00Z, and its term names none it \
             could",
        ),
        (
            "machines/tern disk=2026-12-04T12:00:00Z..",
            "the field disk holds a count, and its term names none it could",
        ),
    ] {
        assert_eq!(answers(unsound), Err(why.to_owned()), "{unsound}");
    }
}

#[test]
fn into_names_fields_that_each_have_a_term_of_their_own() {
    let crossing = sense(&format!("{CHANGE} into=failing failing=1.."));
    assert_eq!(
        crossing.fields().collect::<Vec<_>>(),
        ["failing"],
        "into is the sense's own term, and names no field beside those it holds"
    );
    assert_eq!(
        kept::node_answers(&crossing),
        Some(Ok(())),
        "so its source is asked of no field `into`"
    );
    let both = sense(&format!(
        "{CHANGE} on=review into=checks,failing checks=failing failing=1.."
    ));
    assert_eq!(
        both.fields().collect::<Vec<_>>(),
        ["review", "checks", "failing"]
    );
    for (said, why) in [
        (
            format!("{CHANGE} into=failing"),
            "the term into names fields that each have a term of their own",
        ),
        (
            format!("{CHANGE} into=checks,failing failing=1.."),
            "the term into names fields that each have a term of their own",
        ),
        (
            format!("{CHANGE} on=failing into=failing"),
            "the term into names fields that each have a term of their own",
        ),
        (
            format!("{CHANGE} into=Failing failing=1.."),
            "the term into names fields, each 1 to 16 lowercase letters",
        ),
        (
            format!("{CHANGE} into=1.. failing=1.."),
            "the term into names fields, each 1 to 16 lowercase letters",
        ),
        (
            format!("{CHANGE} into=failing into=checks failing=1.."),
            "the term into is named twice",
        ),
    ] {
        assert_eq!(Sense::parse(&said), Err(why.to_owned()), "{said}");
    }
}

#[test]
fn a_sense_with_into_takes_a_reading_of_a_field_that_held_nothing_before() {
    let crossing = sense(&format!("{CHANGE} into=failing failing=1.."));
    let reading = |changed: &[&str], failing: &'static str| {
        event(CHANGE, changed, &[("failing", &[failing])])
    };
    assert!(
        crossing.takes(&reading(&["failing"], "2")),
        "a field first read within its term came into it"
    );
    assert!(
        !crossing.takes(&reading(&["failing"], "0")),
        "one first read outside it didn't"
    );
    assert!(
        !crossing.takes(&reading(&["review"], "2")),
        "nor one that stands within it while another field moves"
    );
    let settled = sense(&format!(
        "{CHANGE} on=checks into=checks checks=passing,failing"
    ));
    let checks = |now: &'static str| event(CHANGE, &["checks"], &[("checks", &[now])]);
    assert!(
        settled.takes(&checks("passing")),
        "a word a term names is come into as a range is"
    );
    assert!(
        !settled.takes(&checks("pending")),
        "and one it doesn't isn't"
    );
}

// A check, a quest and a window's title go by whatever name their
// writer gave them, and a name may be spelt as a range is.
#[test]
fn a_name_spelt_as_a_range_is_the_name_it_spells() {
    const CELL: &str = "cells/tern/skiff/AAAAAA";
    let check = sense(&format!("{CHANGE} failed=1..5"));
    assert_eq!(kept::node_answers(&check), Some(Ok(())));
    let failed = |name: &'static str| event(CHANGE, &["failed"], &[("failed", &[name])]);
    assert!(check.takes(&failed("1..5")), "the check so named");
    assert!(!check.takes(&failed("3")), "and none named within it");

    let cell = sense(&format!("{CELL} title=2026-12-04T12:00:00Z.. quest=..7"));
    assert_eq!(kept::node_answers(&cell), Some(Ok(())));
    let named = |title: &'static str, quest: &'static str| {
        let fields: [(&str, &[&str]); 2] = [("title", &[title]), ("quest", &[quest])];
        event(CELL, &["title"], &fields)
    };
    assert!(
        cell.takes(&named("2026-12-04T12:00:00Z..", "..7")),
        "the title and the quest so named"
    );
    assert!(
        !cell.takes(&named("2026-12-05T00:00:00Z", "..7")),
        "and no title that is a later time"
    );
    assert!(
        !cell.takes(&named("2026-12-04T12:00:00Z..", "5")),
        "nor a quest that is a lesser count"
    );
}

mod unmet;
