//! The tests of a door lock as the daemon serves it once an act on its
//! bolt is done: as the act left it at once, by the id the house knows it
//! by, until a round reads its file anew, and never put back once the
//! house no longer holds it.

use super::*;

use crate::model::Lock;

/// The made-up house's one lock, read a minute before the golden
/// record's thermostat, its bolt `bolt`.
fn front_door(bolt: &str) -> Lock {
    Lock {
        id: "mac:02:00:00:00:00:0a".to_owned(),
        name: "Front Door".to_owned(),
        answering: true,
        read_at: Some(READ_AT - 60),
        bolt: Some(bolt.to_owned()),
        battery: Some("high".to_owned()),
        mode: Some("normal".to_owned()),
        muted: Some(false),
        auto_lock_s: None,
        reason: None,
    }
}

/// The golden record with its front door locked.
fn locked() -> Network {
    Network {
        locks: vec![front_door("locked")],
        ..golden()
    }
}

/// The bolt served now of the lock `id`, as its record tells it.
fn bolt_now(served: &Served, id: &str) -> Option<Value> {
    let key = format!("lock:{id}");
    let records = served_now(served);
    let record = records.iter().find(|record| record["key"] == key.as_str());
    record.map(|record| record["bolt"].clone())
}

#[test]
fn a_lock_as_its_act_left_it_is_served_at_once_by_the_id_the_house_knows() {
    let served = serving(Some(Words::launchers()));
    served.network(&locked());
    let id = "mac:02:00:00:00:00:0a";
    let kept = Lock {
        id: "mac:02:00:00:00:00:0A".to_owned(),
        read_at: Some(READ_AT),
        ..front_door("unlocked")
    };
    served.mended(id, Mend::Lock(Box::new(kept)));
    assert_eq!(
        bolt_now(&served, id),
        Some(json!("unlocked")),
        "the lock wasn't served as its act left it, by the id the house knows it by"
    );
    served.network(&locked());
    assert_eq!(
        bolt_now(&served, id),
        Some(json!("locked")),
        "a lock's act was held over a round, which reads its file anew"
    );
}

#[test]
fn a_lock_the_house_no_longer_holds_isnt_put_back() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let id = "mac:02:00:00:00:00:0a";
    served.mended(id, Mend::Lock(Box::new(front_door("unlocked"))));
    assert_eq!(
        bolt_now(&served, id),
        None,
        "a lock the house doesn't hold was served"
    );
}
