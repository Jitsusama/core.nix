//! A share of its cores a machine lends, said in a shape this build
//! doesn't read: the log is told by the shape alone, once.

use crate::declared::Declared;

/// What the log is told the share is, before the shape it came in.
const WHAT: &str = "the share of its cores a machine lends while it holds sessions was said as";

/// What another machine's node declares, saying `lends` as the share
/// of its cores it lends.
fn heard(lends: &str) -> Declared {
    let said = format!(
        "{{\"reach\":[],\"outlives\":[],\"costs_money\":false,\"taints\":[],\
         \"lends_with_sessions\":{lends}}}"
    );
    serde_json::from_str(&said).unwrap_or_else(|why| panic!("{lends} costs the word: {why}"))
}

/// The shapes the log was told on this thread a share came in.
fn shapes() -> Vec<String> {
    let told = crate::lines::said_holding(WHAT).into_iter();
    told.map(|line| {
        let (_, after) = line.split_once(WHAT).unwrap_or_default();
        let (shape, _) = after.split_once(',').unwrap_or_default();
        shape.trim().to_owned()
    })
    .collect()
}

// Text, a number past all of them and one past any counted each read
// as none said, and each shape is told once however often it is
// said; a share that says nothing tells nothing.
#[test]
fn a_share_another_node_said_in_no_shape_that_is_read_is_told_once_by_its_shape() {
    drop(crate::heard::misread::taken());
    for nothing in ["null", "0.5"] {
        drop(heard(nothing));
    }
    assert_eq!(
        (shapes(), crate::heard::misread::taken()),
        (Vec::new(), Vec::new()),
        "a share that says nothing, and one that is read, tell the log nothing and note no key"
    );
    for _ in 0..3 {
        for misshapen in ["\"gannet-half\"", "1.5", "1e999"] {
            let declared = heard(misshapen);
            assert!(
                declared.lends_with_sessions.is_none(),
                "{misshapen} is read as a share: {:?}",
                declared.lends_with_sessions
            );
        }
    }
    assert_eq!(
        crate::lines::said_holding("gannet-half"),
        Vec::<String>::new(),
        "the log holds no word the node said"
    );
    assert_eq!(
        shapes(),
        ["text", "a number", "null or past reading"],
        "one line a shape, for the three said three times"
    );
    assert_eq!(
        crate::heard::misread::taken(),
        ["declared"],
        "and the key is noted for the line that names the machine"
    );
}

// A machine's own file is read at each measure of it, so its share
// is told by its shape as another's is, and no key of a record is
// noted, since none was read.
#[test]
fn a_share_a_machines_own_file_says_in_no_shape_that_is_read_is_told_once_too() {
    drop(crate::heard::misread::taken());
    for _ in 0..3 {
        let said = super::said_with("1.5");
        assert_eq!(
            said.get("lends_with_sessions"),
            None,
            "more than all of its cores is no share, and none is said again"
        );
    }
    let told = crate::lines::said_holding(WHAT);
    assert_eq!(
        told,
        [format!(
            "{WHAT} a number, which this build doesn't know and reads as none said: a share is \
             a number from 0 to 1, and a machine that says none lends all"
        )],
        "one line, said whole, for the file read three times"
    );
    assert_eq!(
        crate::heard::misread::taken(),
        Vec::<&str>::new(),
        "a machine's own file is no record, so no key of one is noted"
    );
}
