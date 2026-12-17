/**
 * Whether two lines a session asked on are one ask.
 *
 * A session that asks again rewords its ask's end and keeps its
 * start, so its lines are held as one ask by their openings and the
 * words they share, never letter for letter. Whatever must tell an
 * ask said again from another ask reads it here: the question a
 * session took back and asks again (the away workflow's kept wants),
 * and a question said over the one standing, which is a new asking
 * only where it is another ask.
 */

/**
 * How much of two asks' openings must be the same for them to be one
 * ask: a session asking again rewords its ask's end and keeps its
 * start. On 12 December the two shared their first thirteen words,
 * sixty characters, and differed after.
 */
const SAME_OPENING_CHARS = 40;

/**
 * The least two asks must share where the shorter is the whole of the
 * other's opening and is under {@link SAME_OPENING_CHARS}: two that
 * only begin with the same word or two are two asks, and reach their
 * person as two.
 */
const LEAST_OPENING_CHARS = 16;

/**
 * An ask's words: its letters and digits, case and marks aside. Of
 * the whole line, not of the line as it is shown, cut: two long asks
 * cut alike would share more of what is left than of what they ask.
 */
function wordsOf(line: string): string[] {
	return line
		.toLowerCase()
		.split(/[^\p{L}\p{N}]+/u)
		.filter((word) => word !== "");
}

/** How many of `short`'s words are in `long`, a word used twice counted as two. */
function wordsShared(
	short: readonly string[],
	long: readonly string[],
): number {
	const left = new Map<string, number>();
	for (const word of long) left.set(word, (left.get(word) ?? 0) + 1);
	let shared = 0;
	for (const word of short) {
		const count = left.get(word) ?? 0;
		if (count === 0) continue;
		left.set(word, count - 1);
		shared += 1;
	}
	return shared;
}

/**
 * Whether two asks are one: the same words; or the same opening of
 * whole words, through {@link SAME_OPENING_CHARS} characters or the
 * whole of the shorter where that is {@link LEAST_OPENING_CHARS} at
 * least, with half the longer's words at least in the shorter. The
 * opening alone would join two asks that begin with one formula and
 * go on to ask different things, and a second ask silenced costs its
 * person more than one ask heard of twice.
 */
export function sameAsk(one: string, other: string): boolean {
	const [a, b] = [wordsOf(one), wordsOf(other)];
	const [short, long] = a.length <= b.length ? [a, b] : [b, a];
	if (short.length === 0) return false;
	let same = 0;
	while (same < short.length && short[same] === long[same]) same += 1;
	if (same === long.length) return true;
	const opening = short.slice(0, same).join(" ").length;
	const opensAlike =
		opening >= SAME_OPENING_CHARS ||
		(same === short.length && opening >= LEAST_OPENING_CHARS);
	return opensAlike && wordsShared(short, long) * 2 >= long.length;
}
