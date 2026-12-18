/**
 * The name a machine's mycelium node speaks as, `mycelium@<machine>`,
 * read from a message's `from`. It says who a line claims to be from
 * and nothing of who wrote it (node-word.ts has what a node vouches
 * for). Apart from both its readers, a message's envelope and the
 * node's own word, since each of those reads the other.
 */

/** The name a node speaks as, before the `@` and its machine. */
const NODES = "mycelium";

/**
 * The machine `from` names a node of, as written after its `@`, or
 * nothing where it names none: `mycelium` before the `@` with case,
 * digits and punctuation set aside, as mycelium's `speaks_as_node`
 * reads one, and anything at all after it.
 */
export function nodeOf(from: string): string | undefined {
	const at = from.indexOf("@");
	if (at < 0 || at === from.length - 1) return undefined;
	const letters = from
		.slice(0, at)
		.replace(/[^A-Za-z]/g, "")
		.toLowerCase();
	return letters === NODES ? from.slice(at + 1) : undefined;
}
