/**
 * What a file read again keeps of what it read as before: all of it,
 * where its text is the same.
 *
 * A reader keeps a file's parse while the file's stamp holds
 * (stamped-read.ts), and a stamp moves when the file's time does. But
 * a file's time moves without its words: a node vouches for a far
 * session by touching its presence. On a laptop on 16 December 303 of
 * 333 presence files were replaced inside 65 s, 130 of them in place
 * with the very same bytes.
 *
 * Read anew each time, every one of those is parsed again in every
 * pi, and the parse it had kept for a minute is let go: by then it
 * lies where only a collection of the whole heap finds it. A pi at
 * rest ran one such collection about every minute, 192 of the 275
 * ticks of one burst on V8's marking threads, costing by the size of
 * its heap (0.5 to 0.8 GB), where one whose files stood still ran
 * none in three minutes.
 *
 * So a text read where only its file's time moved is weighed against
 * the one read before, and where it says the same it is not parsed
 * and reads as the very value it was. The text is known by a digest,
 * never kept: a kept text is as much to let go a minute later as a
 * parse was. The digest is taken only then, so a file whose words
 * moved, which is renamed in, pays nothing for it; the first touch
 * after parses once more and takes it.
 *
 * Over 367 records and 40 rounds, three in seven touched and the rest
 * laid anew each round: 51 ms of processor a round against 72 ms, and
 * 1.2 MB let go a round against 1.9 MB; all touched, 14 ms against
 * 70 ms and 0.15 MB against 1.9 MB; all laid anew, as it was.
 *
 * A text that did change is parsed whole and replaces what it read as.
 * Handing its unchanged parts on from the value before was tried and
 * left out: with every record laid anew a round it cost 90 ms a round
 * against 69 ms and let go 2.3 MB against 1.9 MB, since V8 by then
 * makes a parse where the old ones lie, kept or not.
 *
 * A parse that goes by more than its text, as one that scrubs goes by
 * the credentials known, says so by `by`: a value is answered only
 * while what `by` says is what it said when the value was weighed.
 */

import { hash } from "node:crypto";

/** A text's digest: what says, in a few bytes, that a text is the one read before. */
function digestOf(text: string): string {
	return hash("sha256", text, "base64");
}

/**
 * A reader of texts by `parse`. Handed, with a text, what its file
 * read as before, it answers that very value where the text is the
 * one the value came from, and otherwise the text parsed, knowing it
 * from then on; handed a text alone, it parses it and takes no
 * digest. What a value came from is kept only as long as the value.
 * `by` says in a few bytes what else the parse goes by, read before
 * each parse it is kept with; nothing, where the text is all of it.
 */
export function rereads<T extends object>(
	parse: (text: string) => T | undefined,
	by: () => string = () => "",
): (text: string, was?: T) => T | undefined {
	const from = new WeakMap<T, string>();
	return (text, was) => {
		if (was === undefined) return parse(text);
		const came = `${by()} ${digestOf(text)}`;
		if (from.get(was) === came) return was;
		const value = parse(text);
		if (value !== undefined) from.set(value, came);
		return value;
	};
}
