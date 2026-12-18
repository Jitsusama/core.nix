use super::*;

#[test]
fn a_kept_file_names_its_lock_by_bluetooth_address() {
    assert_eq!(
        address_of("020000000001"),
        Some("02:00:00:00:00:01".to_owned()),
        "twelve hex digits, written as BlueZ writes them"
    );
    assert_eq!(
        address_of("0200000000ab"),
        Some("02:00:00:00:00:AB".to_owned()),
        "in capitals"
    );
    for stem in ["02000000000", "0200000000zz", "020000000001.cred"] {
        assert_eq!(address_of(stem), None, "{stem} names no lock");
    }
}

#[test]
fn a_code_is_sealed_under_its_locks_own_name() {
    assert_eq!(
        sealed_as("02:00:00:00:00:AB"),
        "net-lock-0200000000ab",
        "so no other lock's file opens in its place"
    );
    assert_eq!(
        plain("02-00-00-00-00-ab"),
        "0200000000ab",
        "any way it's written"
    );
}

#[test]
fn the_locks_are_kept_beside_the_tvs() {
    let televisions = sealed::folder().expect("HOME or XDG_STATE_HOME is set for tests");
    let locks = folder().expect("the same");
    assert_eq!(locks.parent(), televisions.parent(), "in net's own state");
    assert_eq!(
        locks.file_name(),
        Some("locks".as_ref()),
        "a folder of their own"
    );
}
