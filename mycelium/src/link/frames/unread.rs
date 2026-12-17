//! The frames this end can't read but the link carries on past:
//! what such a line is, the kinds an enum reads, and what a link
//! says of those it skips, each kind once.

use crate::link::cut;
use crate::link::frames::kinds::Frame;
use crate::share::exchange::Say;
use serde::Deserialize;
use serde::de::IgnoredAny;
use std::cell::Cell;
use std::collections::HashSet;
use std::fmt;
use std::marker::PhantomData;

/// The kinds this end knows whose body, where it can't be read, is
/// let go: word of the other end's node away or back, a bidding or
/// an arrangement it keeps, and how holds ended on its machine. No
/// ask waits on any, and a link ended for one is made again and
/// ended again by the same word, where one that stands carries all
/// else.
const LET_GO_UNREAD: [&str; 5] = ["Away", "Back", "Bidding", "Arrangement", "EndedHere"];

/// How many kinds of skipped frame a link says, each once: past them a
/// link says only that there are more, so an end sending ever new kinds
/// grows neither this end's memory nor its log.
pub(in crate::link) const SKIPS_SAID: usize = 8;

/// The kinds of frame a link has skipped, each cut to [`WORD_SHOWN`], and
/// whether it has said that there are more than it keeps.
///
/// [`WORD_SHOWN`]: crate::link::WORD_SHOWN
#[derive(Default)]
pub(in crate::link) struct Skipped {
    pub(in crate::link) kinds: HashSet<String>,
    more: bool,
}

/// What to log of `machine` sending `unread`, which this end skips: a line
/// the first time a link meets its kind, and one more past
/// [`SKIPS_SAID`] kinds, that there are others. The kind and the machine
/// are the other end's words, so they are cut short and quoted, their
/// marks escaped, and can't write a line of their own into the log.
pub(in crate::link) fn say_skipped(
    machine: &str,
    unread: &Unread,
    skipped: &mut Skipped,
) -> Option<String> {
    let kind = cut(&unread.to_string());
    if skipped.more || skipped.kinds.contains(&kind) {
        return None;
    }
    let machine = cut(machine);
    if skipped.kinds.len() == SKIPS_SAID {
        skipped.more = true;
        return Some(format!(
            "{machine:?} sent more kinds of frame this node can't read, skipped unsaid"
        ));
    }
    let said = match unread {
        Unread::Body(known) => format!(
            "{machine:?} sent a frame {known:?} whose body this node can't read; nothing \
             waits on one, so each such is let go and the link stands, and what it says \
             of its node is not acted on"
        ),
        Unread::Frame(_) | Unread::Share(_) => format!(
            "{machine:?} sent a frame of a kind this node doesn't know, {kind:?}, so it \
             skips each it sends; update this node to read them"
        ),
    };
    skipped.kinds.insert(kind);
    Some(said)
}

/// A frame this end can't read but the link can carry on past, by its
/// kind.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::link) enum Unread {
    /// A frame of a kind this end doesn't know.
    Frame(String),
    /// A share of a kind this end doesn't know.
    Share(String),
    /// A frame of a kind this end knows and lets go where it can't
    /// read its body ([`LET_GO_UNREAD`]).
    Body(String),
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(kind) => f.write_str(kind),
            Self::Share(kind) => write!(f, "Share {kind}"),
            Self::Body(kind) => write!(f, "{kind} unread"),
        }
    }
}

/// What `line` is, where it is a frame this end can't read but the link
/// can carry on past: a frame, from an end newer than this one, of a kind
/// this end doesn't know, or a share of a kind it doesn't (PROTOCOL.md, A
/// Link), or word of the other end's node whose body it can't read
/// ([`LET_GO_UNREAD`]). None for a line that isn't a frame at all, and
/// for a frame of any other kind this end knows whose body it can't
/// read, which may be one an ask waits on: either ends the link.
pub(in crate::link) fn unread(line: &str) -> Option<Unread> {
    let frame = serde_json::from_str::<Variant<IgnoredAny>>(line).ok()?;
    if !kinds::<Frame>().contains(&frame.kind.as_str()) {
        return Some(Unread::Frame(frame.kind));
    }
    if LET_GO_UNREAD.contains(&frame.kind.as_str()) {
        return Some(Unread::Body(frame.kind));
    }
    if frame.kind != "Share" {
        return None;
    }
    let share = serde_json::from_str::<Variant<Variant<IgnoredAny>>>(line)
        .ok()?
        .body?;
    (!kinds::<Say>().contains(&share.kind.as_str())).then_some(Unread::Share(share.kind))
}

/// A value as serde writes an enum's variant, read without the enum: its
/// kind, from a bare string or an object of exactly one key, and the body
/// an object holds. A key said twice is refused, where a map would keep
/// only the last, so a share of a known kind can't hide behind another.
struct Variant<B> {
    kind: String,
    body: Option<B>,
}

impl<'de, B: Deserialize<'de>> Deserialize<'de> for Variant<B> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(VariantVisitor(PhantomData))
    }
}

struct VariantVisitor<B>(PhantomData<B>);

impl<'de, B: Deserialize<'de>> serde::de::Visitor<'de> for VariantVisitor<B> {
    type Value = Variant<B>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an enum's variant")
    }

    fn visit_str<E: serde::de::Error>(self, kind: &str) -> Result<Self::Value, E> {
        Ok(Variant {
            kind: kind.to_owned(),
            body: None,
        })
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let Some((kind, body)) = map.next_entry::<String, B>()? else {
            return Err(serde::de::Error::custom("a variant names its kind"));
        };
        if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(serde::de::Error::custom("a variant names one kind"));
        }
        Ok(Variant {
            kind,
            body: Some(body),
        })
    }
}

/// The variants of enum `T` by the names it reads them by, as its own
/// derive hands them to a deserializer, so the list can't drift from the
/// enum.
pub(in crate::link) fn kinds<T: for<'de> Deserialize<'de>>() -> &'static [&'static str] {
    let named = Cell::new(&[][..]);
    let _ = T::deserialize(Kinds(&named));
    named.get()
}

/// A deserializer that reads nothing, keeping the variants an enum asks
/// it for ([`kinds`]).
struct Kinds<'a>(&'a Cell<&'static [&'static str]>);

impl<'de> serde::Deserializer<'de> for Kinds<'_> {
    type Error = serde::de::value::Error;

    fn deserialize_any<V: serde::de::Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
        Err(serde::de::Error::custom("only an enum's variants are read"))
    }

    fn deserialize_enum<V: serde::de::Visitor<'de>>(
        self,
        _: &'static str,
        variants: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error> {
        self.0.set(variants);
        Err(serde::de::Error::custom("only its variants are read"))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier
        ignored_any
    }
}
