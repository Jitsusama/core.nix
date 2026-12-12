//! What a worker's message may say as its `omni`, the record its
//! harness carries beside the message's text, and the bounds a node
//! holds one to.

use std::fmt;

use serde_json::Value;

/// How many bytes a worker's message's `omni` may take, as a node
/// writes it: four times the largest record its harness says today, a
/// question to the person whole at one to two kilobytes, so what a
/// harness adds to a message is a few kilobytes on every link and in
/// every watch that carries it.
const OMNI_AT_MOST: usize = 8 * 1024;

/// How many objects and lists deep a worker's message's `omni` may
/// nest, itself counted: twice what a question's record nests today. A
/// line is read only so deep, 128 as a node reads one, and a message
/// is said in lines that wrap it deeper than the one a worker sends it
/// in, as a list of messages does. So without this a session could say
/// one its node kept and no such line could then be read with.
const OMNI_DEEPEST: usize = 8;

/// What a worker's message says as its `omni`, where it says one a
/// worker may: an object a node writes in [`OMNI_AT_MOST`] bytes or
/// fewer, that nests no deeper than [`OMNI_DEEPEST`]; none where it
/// says none, or says it as null. It is the harness's own, as a
/// question to the person carries its record and each later state of
/// it, and a node reads nothing in it: a name there that the mesh
/// reads at a message's top, as `intent`, `re` or `endsHold`, steers,
/// answers and ends nothing, and who said it is the message's sender,
/// whatever it names. So its reader is the harness alone, which takes
/// it as its sender's word.
///
/// # Errors
///
/// Anything but an object, and one past either bound ([`OmniRefused`]),
/// which says the bound and nothing it held, which is a session's to
/// write. One past both is refused for how deep it nests. Its own
/// node refuses the message so as it is said, rather than send it
/// short of what its text counts on, and the home end of its link
/// judges it again, since a worker's node may be older than the rule
/// or not what it says it is.
pub fn omni(said: Option<&Value>) -> Result<Option<&Value>, OmniRefused> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(object @ Value::Object(_)) => {
            let deep = depth(object);
            if deep > OMNI_DEEPEST {
                return Err(OmniRefused::Deep(deep));
            }
            let bytes = written_in(object);
            if bytes > OMNI_AT_MOST {
                return Err(OmniRefused::Long(bytes));
            }
            Ok(Some(object))
        }
        Some(_) => Err(OmniRefused::NoObject),
    }
}

/// Why a worker's message's `omni` is refused ([`omni`]), said as the
/// home end of a link writes it in its log. Which of these it is
/// says how the refusal ends where a session is told it
/// ([`omni_said`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OmniRefused {
    /// It is something other than an object.
    NoObject,
    /// It nests this many objects and lists deep, deeper than a
    /// worker may say one.
    Deep(usize),
    /// A node writes it in this many bytes, more than a worker may
    /// say one in.
    Long(usize),
}

impl fmt::Display for OmniRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::NoObject => f.write_str("its omni isn't an object"),
            Self::Deep(deep) => write!(
                f,
                "its omni nests {deep} deep, and a worker says one at most {OMNI_DEEPEST} \
                 deep"
            ),
            Self::Long(bytes) => write!(
                f,
                "its omni is {bytes} bytes as the node writes it, and a worker says one of \
                 at most {OMNI_AT_MOST}"
            ),
        }
    }
}

/// How the refusal of a worker's message for an `omni` that is no
/// object ends as its session is told it: a message that says none
/// isn't refused for one, and where its harness writes it, mending it
/// is neither the session's nor the person's, so it is a finding for
/// whoever orchestrates the session. It names no command: which send
/// of a harness's leaves an `omni` out is that harness's to say.
const NO_OBJECT_FOR_A_SESSION: &str = "A message that says no omni isn't refused so; where its harness \
     writes the omni and not the session, mending that is neither the session's nor the \
     person's: tell your orchestrator, as a finding";

/// How the refusal of one past its most bytes ends as its session is
/// told it. A harness builds an `omni` from what its session said, as
/// a question's record holds its title and choices, so one past that
/// bound may be the session's own doing: it is told that one within
/// the bound isn't refused for it, that saying less is its to do
/// where its own words made it so, and whom to tell where its harness
/// did. It says nothing of a message with no `omni`, which beside a
/// bound reads as leave to send the text without the record it counts
/// on.
const LONG_FOR_A_SESSION: &str = "One within the bound isn't refused so. Where what the \
     session itself said made it so, saying that in less is the session's to do; where its \
     harness made it so, mending that is neither the session's nor the person's: tell your \
     orchestrator, as a finding";

/// How the refusal of one that nests past its bound ends as its
/// session is told it. A node reads nothing in an `omni`, so it
/// can't tell whose making the nesting is: the session is told what
/// isn't refused so, that giving it flatter is its to do where what
/// it gave nests it so, and whom to tell where its harness does. It
/// isn't told to say less, since one of fewer bytes that nests as
/// deep is refused the same.
const DEEP_FOR_A_SESSION: &str = "One that nests no deeper than the bound isn't refused so. \
     Where what the session itself gave nests it so, giving that flatter is the session's to \
     do; where its harness nests it so, mending that is neither the session's nor the \
     person's: tell your orchestrator, as a finding";

/// As [`omni`], refusing in the words a worker's own session is told:
/// why, then how a refusal for that ends, so each says what isn't
/// refused so and whom to tell, and the two a session's own words may
/// have caused say what the session does. The ending is chosen by
/// what refused it, never by what was said, so a refusal [`omni`]
/// gains has no ending until one is written for it. The home end of a
/// link says [`omni`]'s own words in its log, where no session reads
/// them.
///
/// # Errors
///
/// What [`omni`] refuses, ended so.
pub fn omni_said(said: Option<&Value>) -> Result<Option<&Value>, String> {
    omni(said).map_err(|why| {
        let ends = match why {
            OmniRefused::NoObject => NO_OBJECT_FOR_A_SESSION,
            OmniRefused::Long(_) => LONG_FOR_A_SESSION,
            OmniRefused::Deep(_) => DEEP_FOR_A_SESSION,
        };
        format!("{why}. {ends}")
    })
}

/// How many bytes a node writes `value` in, counted without writing it
/// anywhere: the home end of a worker's link counts what another
/// machine sent, of any size a line may be, and one too large is the
/// one not to copy. It is counted to its end all the same, since the
/// refusal says the count.
fn written_in(value: &Value) -> usize {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // A value read from a line is written whole, and one that
    // weren't is past any bound.
    match serde_json::to_writer(&mut count, value) {
        Ok(()) => count.0,
        Err(_) => usize::MAX,
    }
}

/// How many objects and lists deep `value` nests, itself counted where
/// it is one. It was read from a line, so it nests no deeper than a
/// line is read.
fn depth(value: &Value) -> usize {
    match value {
        Value::Object(within) => 1 + within.values().map(depth).max().unwrap_or(0),
        Value::Array(within) => 1 + within.iter().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    //! What [`omni`] says of one it refuses, as it is written: the why
    //! and no more, which the home end of a worker's link says in its
    //! log, and which bound refuses one past its bytes that nests deep.

    use serde_json::{Value, json};

    use super::{OMNI_AT_MOST, OMNI_DEEPEST, OmniRefused, omni};

    /// An object that nests `deep` objects, itself counted.
    fn nesting(deep: usize) -> Value {
        (1..deep).fold(json!({}), |within, _| json!({"in": within}))
    }

    /// An object one deep that a node writes in exactly `bytes`.
    fn taking(bytes: usize) -> Value {
        let bare = json!({"pad": ""}).to_string().len();
        json!({"pad": "x".repeat(bytes - bare)})
    }

    /// What [`omni`] refuses `said` for.
    fn refused(said: &Value) -> OmniRefused {
        omni(Some(said)).expect_err("an omni a worker may not say")
    }

    // How a refusal ends is a session's to read, and the home end of a
    // link writes these in a log no session reads, where an ending would
    // say «tell your orchestrator» to nobody (round 000318 on #2846,
    // F11).
    #[test]
    fn one_that_is_no_object_is_written_as_that_and_no_more() {
        assert_eq!(
            refused(&json!(["a list"])).to_string(),
            "its omni isn't an object"
        );
    }

    #[test]
    fn one_past_its_depth_is_written_as_its_depth_and_the_bound_and_no_more() {
        assert_eq!(
            refused(&nesting(OMNI_DEEPEST + 1)).to_string(),
            "its omni nests 9 deep, and a worker says one at most 8 deep"
        );
    }

    #[test]
    fn one_past_its_bytes_is_written_as_its_bytes_and_the_bound_and_no_more() {
        assert_eq!(
            refused(&taking(OMNI_AT_MOST + 1)).to_string(),
            "its omni is 8193 bytes as the node writes it, and a worker says one of at most \
             8192"
        );
    }

    // Which bound refuses it decides what its session is told to do, so
    // the order is held where nothing ahead of it can fail first (round
    // 000318 on #2846, F13).
    #[test]
    fn one_past_both_bounds_is_refused_for_how_deep_it_nests() {
        let mut both = taking(OMNI_AT_MOST + 1);
        both["deep"] = nesting(OMNI_DEEPEST);
        assert_eq!(refused(&both), OmniRefused::Deep(OMNI_DEEPEST + 1));
    }

    #[test]
    fn one_past_its_bytes_that_nests_as_deep_as_one_may_is_refused_for_its_bytes() {
        let mut long = nesting(OMNI_DEEPEST);
        long["pad"] = json!("x".repeat(OMNI_AT_MOST));
        let bytes = long.to_string().len();
        assert_eq!(refused(&long), OmniRefused::Long(bytes));
    }
}
