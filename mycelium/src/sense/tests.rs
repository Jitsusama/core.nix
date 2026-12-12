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
