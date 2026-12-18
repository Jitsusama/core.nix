/**
 * Whether a text is already one line of plain words, which every
 * folding of a text onto one line leaves as it came.
 *
 * A peer's presence says some twenty short texts (a title, a step, a
 * mission's purpose and end), and each reader folds each onto one
 * line whenever the presence is laid anew, which a busy session's is
 * every minute. Nearly every one is plain words already, and folding
 * it wrote the same line out again: 2.4 KB and 5 microseconds a text
 * by a replace, 4 KB a text walked character by character. Asked
 * first, a plain line costs a third of a microsecond and makes
 * nothing.
 */

/**
 * Words of the printable ASCII characters, one space between each and
 * none at either end. Of those characters only the space is blank and
 * none is a control or draws as nothing, so such a line holds no run
 * to fold, nothing to drop and nothing to trim.
 */
const PLAIN = /^[\x21-\x7E]+(?: [\x21-\x7E]+)*$/;

/**
 * Whether `text` is one line of plain words: not empty, every
 * character printable ASCII, no blank but single spaces between
 * words. A text that is not may still be one line; it is folded to
 * find out. What is no text is not one, whatever it would read as:
 * a fold handed a number by a caller's mistake still fails on it.
 */
export function isPlainLine(text: string): boolean {
	return typeof text === "string" && PLAIN.test(text);
}
