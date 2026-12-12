//! What a worker's message may say as its `omni`, the record its
//! harness carries beside the message's text, and the bounds a node
//! holds one to.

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
/// Anything but an object, and one past either bound, saying the
/// bound and nothing it held, which is a session's to write. Its own
/// node refuses the message so as it is said, rather than send it
/// short of what its text counts on, and the home end of its link
/// judges it again, since a worker's node may be older than the rule
/// or not what it says it is.
pub fn omni(said: Option<&Value>) -> Result<Option<&Value>, String> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(object @ Value::Object(_)) => {
            let deep = depth(object);
            if deep > OMNI_DEEPEST {
                return Err(format!(
                    "its omni nests {deep} deep, and a worker says one at most \
                     {OMNI_DEEPEST} deep"
                ));
            }
            let bytes = written_in(object);
            if bytes > OMNI_AT_MOST {
                return Err(format!(
                    "its omni is {bytes} bytes as the node writes it, and a worker says \
                     one of at most {OMNI_AT_MOST}"
                ));
            }
            Ok(Some(object))
        }
        Some(_) => Err("its omni isn't an object".to_owned()),
    }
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
