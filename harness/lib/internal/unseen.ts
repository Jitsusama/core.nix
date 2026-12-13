/**
 * Which characters draw as nothing: what a line shows nobody but a model
 * may still read. One copy, for the mesh's subjects and the words a
 * sprout relays from mycelium, so the two can't drift apart.
 */

/**
 * What draws as nothing, as a character class's inside: every format
 * character (bidi marks, zero widths, tags, the BOM) and every point
 * Unicode calls default-ignorable, given a character or not: the
 * grapheme joiner, the Hangul and Khmer fillers, the variation
 * selectors, Mongolian or not, and the points set aside among the
 * invisible operators, before the specials and from U+E0000 to
 * U+E0FFF. The node's own list holds no point these two leave out, so
 * Unicode's names stand here where a list kept by hand fell short.
 */
export const UNSEEN = "\\p{Cf}\\p{Default_Ignorable_Code_Point}";
const DRAWS_AS_NOTHING = new RegExp(`^[${UNSEEN}]$`, "u");

/**
 * Whether one character (a code point, as `Array.from` splits a string)
 * draws as nothing, by `UNSEEN`.
 */
export function drawsAsNothing(each: string): boolean {
	return DRAWS_AS_NOTHING.test(each);
}
