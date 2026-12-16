//! OPACK, the form Companion Link's messages take: Apple's own packing of
//! what JSON holds, with bytes kept apart from text. Each value opens with
//! a byte saying its kind, and often its size too: a small number, a short
//! text or a few bytes is one byte and what it holds. Little-endian
//! throughout. pyatv's protocol notes lay it out
//! (pyatv.dev/documentation/protocols, OPACK).
//!
//! A reader also meets what net never writes: a list, map or data that
//! runs until an end byte rather than saying its count, and a pointer
//! back to a value already read, by its place among the values read so
//! far that took more than one byte.

/// A value as OPACK holds it. A map keeps its entries in the order they
/// came, since the Apple TV's own answers keep theirs.
#[derive(Debug, Clone, PartialEq)]
pub enum Opack {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Data(Vec<u8>),
    List(Vec<Opack>),
    Map(Vec<(Opack, Opack)>),
}

/// The byte that ends a list, map or data that didn't say its count.
const END: u8 = 0x03;

/// How deep lists and maps may nest in what's read: far past any message
/// the Apple TV sends, and short of a stack a hostile answer could run
/// out.
const DEEPEST: usize = 32;

/// The most items a list or map says in its opening byte.
const COUNTED: usize = 15;

impl Opack {
    /// A map of text keys, in the order given.
    #[cfg(test)]
    pub fn map<const N: usize>(entries: [(&str, Opack); N]) -> Opack {
        Opack::Map(
            entries
                .into_iter()
                .map(|(key, value)| (Opack::Text(key.to_owned()), value))
                .collect(),
        )
    }

    /// The value under the text `key`, where this is a map holding one.
    pub fn get(&self, key: &str) -> Option<&Opack> {
        let Opack::Map(entries) = self else {
            return None;
        };
        entries
            .iter()
            .find(|(said, _)| matches!(said, Opack::Text(text) if text == key))
            .map(|(_, value)| value)
    }

    /// The bytes this holds, where it's data.
    pub fn data(&self) -> Option<&[u8]> {
        match self {
            Opack::Data(bytes) => Some(bytes),
            _ => None,
        }
    }

    /// The text this holds, where it's text.
    #[cfg(test)]
    pub fn text(&self) -> Option<&str> {
        match self {
            Opack::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The number this holds, where it's a whole one.
    #[cfg(test)]
    pub fn int(&self) -> Option<i64> {
        match self {
            Opack::Int(number) => Some(*number),
            _ => None,
        }
    }

    /// This value as OPACK's bytes.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Opack::Null => out.push(0x04),
            Opack::Bool(true) => out.push(0x01),
            Opack::Bool(false) => out.push(0x02),
            Opack::Int(number) => write_int(*number, out),
            Opack::Float(number) => {
                out.push(0x36);
                out.extend(number.to_le_bytes());
            }
            Opack::Text(text) => write_sized(text.as_bytes(), 0x40, 0x61, out),
            Opack::Data(bytes) => write_sized(bytes, 0x70, 0x91, out),
            Opack::List(items) => {
                write_count(items.len(), 0xd0, out);
                for item in items {
                    item.write(out);
                }
                end_uncounted(items.len(), out);
            }
            Opack::Map(entries) => {
                write_count(entries.len(), 0xe0, out);
                for (key, value) in entries {
                    key.write(out);
                    value.write(out);
                }
                end_uncounted(entries.len(), out);
            }
        }
    }

    /// The one value `bytes` hold whole; none where they hold anything
    /// else after it, or aren't OPACK as net reads it.
    pub fn read(bytes: &[u8]) -> Option<Opack> {
        let mut reader = Reader {
            bytes,
            at: 0,
            seen: Vec::new(),
        };
        let value = reader.value(0)?;
        (reader.at == bytes.len()).then_some(value)
    }
}

/// A whole number in the fewest bytes OPACK has for it: -1 and 0 to 39 in
/// the kind byte alone, else one, two, four or eight bytes after it.
fn write_int(number: i64, out: &mut Vec<u8>) {
    let small = u8::try_from(number).ok().filter(|small| *small < 40);
    if number == -1 {
        out.push(0x07);
    } else if let Some(small) = small {
        out.push(0x08 + small);
    } else if let Ok(byte) = u8::try_from(number) {
        out.extend([0x30, byte]);
    } else if let Ok(short) = u16::try_from(number) {
        out.push(0x31);
        out.extend(short.to_le_bytes());
    } else if let Ok(word) = u32::try_from(number) {
        out.push(0x32);
        out.extend(word.to_le_bytes());
    } else {
        out.push(0x33);
        out.extend(number.to_le_bytes());
    }
}

/// Text or data: up to 32 bytes counted in the kind byte from `short`,
/// longer ones with a length of one to four bytes after `long`.
fn write_sized(bytes: &[u8], short: u8, long: u8, out: &mut Vec<u8>) {
    let length = bytes.len();
    if let Ok(small) = u8::try_from(length) {
        if small <= 0x20 {
            out.push(short + small);
        } else {
            out.extend([long, small]);
        }
    } else if let Ok(two) = u16::try_from(length) {
        out.push(long + 1);
        out.extend(two.to_le_bytes());
    } else {
        out.push(long + 3);
        out.extend(u32::try_from(length).unwrap_or(u32::MAX).to_le_bytes());
    }
    out.extend_from_slice(bytes);
}

/// A list's or map's opening byte: its count where it's under 15, else
/// the count that says an end byte follows the last.
fn write_count(count: usize, kind: u8, out: &mut Vec<u8>) {
    let counted = u8::try_from(count).ok().filter(|_| count < COUNTED);
    out.push(kind + counted.unwrap_or(0x0f));
}

fn end_uncounted(count: usize, out: &mut Vec<u8>) {
    if count >= COUNTED {
        out.push(END);
    }
}

/// Reads values from `bytes`, keeping each that took more than its kind
/// byte, in order, for the pointers after it.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    seen: Vec<Opack>,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Option<&[u8]> {
        let taken = self.bytes.get(self.at..self.at.checked_add(count)?)?;
        self.at += count;
        Some(taken)
    }

    /// `count` bytes read as an unsigned little-endian number.
    fn unsigned(&mut self, count: usize) -> Option<u64> {
        let taken = self.take(count)?;
        let mut wide = [0; 8];
        wide.get_mut(..count)?.copy_from_slice(taken);
        Some(u64::from_le_bytes(wide))
    }

    fn length(&mut self, count: usize) -> Option<usize> {
        usize::try_from(self.unsigned(count)?).ok()
    }

    fn kept(&mut self, value: Opack) -> Opack {
        self.seen.push(value.clone());
        value
    }

    fn value(&mut self, depth: usize) -> Option<Opack> {
        let kind = *self.take(1)?.first()?;
        let value = match kind {
            0x01 => Opack::Bool(true),
            0x02 => Opack::Bool(false),
            0x04 => Opack::Null,
            0x07 => Opack::Int(-1),
            0x08..=0x2f => Opack::Int(i64::from(kind - 0x08)),
            0xd0..=0xef => return self.collection(kind, depth),
            0xa0..=0xc0 => return self.seen.get(usize::from(kind - 0xa0)).cloned(),
            0xc1..=0xc4 => {
                let index = self.length(usize::from(kind - 0xc0))?;
                return self.seen.get(index).cloned();
            }
            _ => return self.sized(kind),
        };
        Some(value)
    }

    /// A value of more than its kind byte: a number, a float, text or
    /// data, kept for the pointers after it.
    fn sized(&mut self, kind: u8) -> Option<Opack> {
        let value = match kind {
            0x05 => Opack::Data(self.take(16)?.to_vec()),
            // A mach time, and a number of eight bytes, as Apple counts.
            0x06 | 0x33 => Opack::Int(i64::from_le_bytes(self.take(8)?.try_into().ok()?)),
            0x30..=0x32 => {
                let count = 1 << (kind - 0x30);
                Opack::Int(i64::try_from(self.unsigned(count)?).ok()?)
            }
            0x35 => Opack::Float(f64::from(f32::from_le_bytes(
                self.take(4)?.try_into().ok()?,
            ))),
            0x36 => Opack::Float(f64::from_le_bytes(self.take(8)?.try_into().ok()?)),
            0x40..=0x60 => self.text(usize::from(kind - 0x40))?,
            0x61..=0x64 => {
                let length = self.length(usize::from(kind - 0x60))?;
                self.text(length)?
            }
            0x6f => {
                let rest = self.bytes.get(self.at..)?;
                let length = rest.iter().position(|byte| *byte == 0)?;
                let text = self.text(length)?;
                self.take(1)?;
                text
            }
            0x70..=0x90 => Opack::Data(self.take(usize::from(kind - 0x70))?.to_vec()),
            0x91..=0x94 => {
                let length = self.length(usize::from(kind - 0x90))?;
                Opack::Data(self.take(length)?.to_vec())
            }
            0x9f => self.uncounted_data()?,
            _ => return None,
        };
        Some(self.kept(value))
    }

    fn text(&mut self, length: usize) -> Option<Opack> {
        let bytes = self.take(length)?.to_vec();
        String::from_utf8(bytes).ok().map(Opack::Text)
    }

    /// Data in pieces, each itself data, until the end byte.
    fn uncounted_data(&mut self) -> Option<Opack> {
        let mut whole = Vec::new();
        while *self.bytes.get(self.at)? != END {
            let piece = self.value(DEEPEST)?;
            whole.extend_from_slice(piece.data()?);
        }
        self.take(1)?;
        Some(Opack::Data(whole))
    }

    /// A list or map, `kind`'s low nibble its count, or 15 for one that
    /// runs to the end byte.
    fn collection(&mut self, kind: u8, depth: usize) -> Option<Opack> {
        if depth >= DEEPEST {
            return None;
        }
        let counted = usize::from(kind & 0x0f);
        let ends = counted == 0x0f;
        let map = kind >= 0xe0;
        let mut items = Vec::new();
        let mut entries = Vec::new();
        let mut read = 0;
        loop {
            if ends && *self.bytes.get(self.at)? == END {
                self.take(1)?;
                break;
            }
            if !ends && read == counted {
                break;
            }
            let first = self.value(depth + 1)?;
            if map {
                entries.push((first, self.value(depth + 1)?));
            } else {
                items.push(first);
            }
            read += 1;
        }
        Some(if map {
            Opack::Map(entries)
        } else {
            Opack::List(items)
        })
    }
}

#[cfg(test)]
#[path = "opack_tests.rs"]
mod tests;
