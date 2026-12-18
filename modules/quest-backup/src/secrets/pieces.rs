//! Where a record is cut into the pieces a scan is given, so that
//! gitleaks cuts none of them itself.
//!
//! gitleaks gives its rules a file a read at a time, and a rule finds
//! nothing that lies across the end of one. 8.30.1 reads 100,000 bytes,
//! then on to the first blank line within 25,000 more
//! (`defaultBufferSize` and `maxPeekSize`, sources/file.go), so a file
//! with no blank line near is cut wherever the count falls. On 18
//! December 2026, in a file of plain lines with no blank one, a line
//! setting `token` to a GitHub token was found by no rule where it began
//! 10 to 20 bytes before byte 125,000, and only by the rule for any key
//! from 25 to 45; a token alone on its line was found by none from 5 to
//! 35; and of 7,192 lines holding a token each, the one at byte 125,000
//! and the one each 28,672 bytes after it, where every later read ended,
//! were found by none. The memory dump, a statement a line, is such a
//! file, and so is any long attachment.
//!
//! A file of 100,000 bytes or fewer is one read. So a record longer than
//! a piece is laid out as several files, each a piece of it, and the
//! pieces lie over each other, since the run's own cut would hide what
//! lies across it as gitleaks' did: each begins `REACH` bytes or more
//! before the one ahead of it ends, so anything up to `REACH` bytes long
//! lies whole in one of them. A piece begins and ends at a line's end
//! where one lies within `REACH` bytes, so a rule reads whole lines, as
//! the rules that judge a finding by its line need; a line longer than
//! that is cut where the count falls, and lies whole in no piece where it
//! is longer than a piece.
//!
//! What is longer than `REACH` and lies across a piece's end is still
//! missed: a private key of more than 16 KiB, which none in use is.

use std::ops::Range;

/// The most bytes of a record laid in one file. With the lines of the
/// run's own around it (secrets.rs), the file stays under the 100,000
/// bytes gitleaks takes in one read.
pub const PIECE: usize = 96 * 1024;

/// How long a thing a rule finds may be and still lie whole in a piece,
/// wherever in the record it lies. A sixth of a piece, so a long record
/// costs a scan about a fifth more bytes than it holds, and at most
/// twice as many where its lines are long.
pub const REACH: usize = 16 * 1024;

/// The pieces of a record, in its order, each as the bytes of it the
/// piece holds: one, the whole of it, where the record is no longer than
/// a piece.
pub fn pieces(record: &[u8]) -> Vec<Range<usize>> {
    let mut pieces = Vec::new();
    let mut begins = 0;
    while record.len() - begins > PIECE {
        let ends = cut(record, begins + PIECE);
        pieces.push(begins..ends);
        begins = cut(record, ends - REACH);
    }
    pieces.push(begins..record.len());
    pieces
}

/// Where to cut a record at or before this byte: after the last line
/// break in the `REACH` bytes before it, or at the byte itself where
/// those hold none.
fn cut(record: &[u8], at: usize) -> usize {
    let from = at - REACH;
    record[from..at]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(at, |last| from + last + 1)
}

#[cfg(test)]
mod tests {
    use super::{PIECE, REACH, pieces};

    /// A record of this many bytes, a line break ending every line of
    /// this many.
    fn lines_of(length: usize, bytes: usize) -> Vec<u8> {
        (1..=bytes)
            .map(|byte| if byte % length == 0 { b'\n' } else { b'x' })
            .collect()
    }

    #[test]
    fn test_a_record_no_longer_than_a_piece_is_one_piece() {
        // How many pieces a record is cut into, and the first of them.
        let cut = |record: &[u8]| {
            let cut = pieces(record);
            (cut.len(), cut[0].clone())
        };

        assert_eq!(cut(b""), (1, 0..0));
        assert_eq!(cut(b"a line\n"), (1, 0..7));
        assert_eq!(cut(&lines_of(usize::MAX, PIECE)), (1, 0..PIECE));
        assert_eq!(pieces(&lines_of(usize::MAX, PIECE + 1)).len(), 2);
    }

    #[test]
    fn test_a_record_with_no_line_break_is_cut_where_the_count_falls() {
        let record = lines_of(usize::MAX, 2 * PIECE);

        let cut = pieces(&record);

        let second = PIECE - REACH;
        let third = second + PIECE - REACH;
        assert_eq!(cut, [0..PIECE, second..second + PIECE, third..record.len()]);
    }

    #[test]
    fn test_a_piece_begins_and_ends_at_a_lines_end_where_one_is_near() {
        let record = lines_of(100, 2 * PIECE);

        let cut = pieces(&record);

        // 98,300 is the last line's end in the first 98,304 bytes, and
        // 81,900 the last one 16,384 bytes or more before it.
        assert_eq!(cut[0], 0..98_300);
        assert_eq!(cut[1].start, 81_900);
        assert_eq!(cut[cut.len() - 1].end, record.len());
        for piece in &cut {
            assert_eq!(piece.start % 100, 0, "{piece:?} begins in a line");
        }
        for piece in &cut[..cut.len() - 1] {
            assert_eq!(piece.end % 100, 0, "{piece:?} ends in a line");
        }
    }

    #[test]
    fn test_anything_as_long_as_the_reach_lies_whole_in_one_piece() {
        // Lines of every kind: short, as long as the reach and a byte
        // more or less, longer than a piece, and none at all.
        for length in [
            1,
            7,
            4_096,
            REACH - 1,
            REACH,
            REACH + 1,
            PIECE + 5,
            usize::MAX,
        ] {
            let record = lines_of(length, 5 * PIECE + 3);

            let cut = pieces(&record);

            assert_eq!(cut[0].start, 0, "lines of {length}");
            assert_eq!(cut[cut.len() - 1].end, record.len(), "lines of {length}");
            for piece in &cut {
                assert!(piece.len() <= PIECE, "lines of {length}: {piece:?}");
            }
            for pair in cut.windows(2) {
                let (ahead, next) = (&pair[0], &pair[1]);
                assert!(
                    next.start + REACH <= ahead.end,
                    "lines of {length}: {next:?} begins less than the reach before {ahead:?} ends"
                );
                assert!(
                    ahead.end < next.end,
                    "lines of {length}: {next:?} holds nothing {ahead:?} lacks"
                );
            }
            // No more than twice the record's bytes are laid out.
            let laid: usize = cut.iter().map(ExactSizeIterator::len).sum();
            assert!(laid <= 2 * record.len(), "lines of {length}: {laid} bytes");
        }
    }
}
