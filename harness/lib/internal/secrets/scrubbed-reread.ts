/**
 * A reader that keeps what a file read as (reread.ts), for a parse
 * that scrubs. Such a parse goes by the credentials the process knows
 * as much as by the text: a value kept from before a credential was
 * learnt still shows it. So what is kept is answered only while the
 * credentials known are those it was scrubbed by, and is otherwise
 * parsed, and so scrubbed, again.
 *
 * On 16 December no presence file on a laptop held a credential its
 * reader knew (0 of 394, by a resting session's environment), so this
 * guards what has not been seen. It costs one listing of the
 * environment's names for each text weighed: over 402 records, all
 * touched a round, 25 ms of processor a round against 14 ms without,
 * where parsing them all cost 70 ms.
 *
 * That listing for each text was, on a copy of a laptop's load on 17
 * December, 16 MB of the 97 MB a resting pi allocated over three of
 * its minute's looks. So a folder of such files says the same thing
 * once for all it keeps (`scrubbedFiles`, mirrored-files.ts): asked
 * before any kept parse is answered, it lets go every one, read again
 * or not, once the credentials known are not those it was scrubbed by.
 * A credential learnt while one listing is under way is caught by the
 * next ask, not inside that listing.
 *
 * A file laid anew is parsed, and its parse listed the names again:
 * 7.6 KB of the 29 KB a presence's parse made on 18 December, and a
 * fifth of its time, sixty times a minute on a busy cloud room. So a
 * read handed what its ask's `by` said goes by the listing that `by`
 * took, while that is the last one taken, and lists nothing. A read
 * handed none, or an ask's before the last, lists for itself.
 *
 * A text read off the thread is parsed as it lands. Read through a
 * file handle it waited, whole, while its handle closed on the thread
 * pool; with sixty in flight and a collection of the young every few
 * milliseconds, each was moved to where only a collection of the
 * whole heap finds it: 0.36 MB of the 2.7 MB a look left there.
 */

import { hash } from "node:crypto";
import { readFile, readFileSync } from "node:fs";
import type { MirroredFiles } from "../files/mirrored-files.ts";
import { rereads } from "../files/reread.ts";
import {
	type KnownSecret,
	knownSecrets,
	withSecretsListedOnce,
} from "./secrets.ts";

/** The credentials an environment held when it was listed. */
interface Listing {
	readonly known: readonly KnownSecret[];
	/** What says, in a few bytes, which they were: other whenever one is learnt, dropped or changed. */
	readonly as: string;
}

/** The credentials `env` holds by value now: the process's own, where none is named. */
function listingOf(env: NodeJS.ProcessEnv = process.env): Listing {
	const known = knownSecrets(env);
	const each = known.map(({ name, value }) => `${name}=${value}`);
	return { known, as: hash("sha256", each.join("\0"), "base64") };
}

/** A weigher of texts by a parse that scrubs, and what its parses go by. */
interface Weigher<T> {
	/** The environment listed now: what a parse goes by, kept for the reads handed it. */
	by(): string;
	/** A text weighed as `rereads` weighs one, by `by`'s listing where it is the last taken. */
	weigh(text: string, was?: T, by?: string): T | undefined;
}

/**
 * A weigher of texts by `parse`, which scrubs by the credentials `env`
 * holds. Each text is parsed under one listing of them, which every
 * scrub in the parse that names none of its own goes by: the last
 * ask's, where the text is handed what that ask said, and else one
 * taken as the text is weighed. With no `env` named it is the
 * process's, whichever that is as each listing is taken.
 */
function weigher<T extends object>(
	parse: (text: string) => T | undefined,
	env: NodeJS.ProcessEnv | undefined,
): Weigher<T> {
	// The listing the last ask took, and the one the text in hand goes by.
	let asked: Listing | undefined;
	let under: Listing | undefined;
	const listed = (): Listing => {
		under ??= listingOf(env);
		return under;
	};
	const reread = rereads(
		(text: string) => {
			let value: T | undefined;
			withSecretsListedOnce(
				() => {
					value = parse(text);
				},
				env,
				listed().known,
			);
			return value;
		},
		() => listed().as,
	);
	return {
		by() {
			asked = listingOf(env);
			return asked.as;
		},
		weigh(text, was, by) {
			under = by !== undefined && asked?.as === by ? asked : undefined;
			try {
				return reread(text, was);
			} finally {
				under = undefined;
			}
		},
	};
}

/**
 * A reader of texts by `parse`, which scrubs by the credentials `env`
 * holds: as `rereads` makes one, but what a file read as before is
 * answered only while those credentials are what they were when it
 * was weighed.
 */
export function rereadsScrubbed<T extends object>(
	parse: (text: string) => T | undefined,
	env?: NodeJS.ProcessEnv,
): (text: string, was?: T) => T | undefined {
	const { weigh } = weigher(parse, env);
	return (text, was) => weigh(text, was);
}

/**
 * How a folder's mirror reads files whose `parse` scrubs by the
 * credentials `env` holds: each file's text weighed as
 * `rereadsScrubbed` weighs it, none where the file can't be read or
 * parsed; and what the parses go by, for a folder read as asked to
 * let go what it kept by, and to hand back to each read of that ask.
 */
export function scrubbedFiles<T extends object>(
	parse: (text: string) => T | undefined,
	env?: NodeJS.ProcessEnv,
): Required<Pick<MirroredFiles<T>, "read" | "readOff" | "by">> {
	const { by, weigh } = weigher(parse, env);
	return {
		read(path, was, asked) {
			try {
				return weigh(readFileSync(path, "utf8"), was, asked);
			} catch {
				// Gone or torn since it was listed: nothing to read.
				return undefined;
			}
		},
		readOff(path, was, asked) {
			return new Promise((resolve) => {
				// By a callback, which is handed the text as it is made: one
				// awaited of a file handle waits, whole, on the handle's close.
				const landed = (error: unknown, text: string) => {
					if (error !== null) {
						// Gone since it was listed: nothing to read.
						resolve(undefined);
						return;
					}
					try {
						resolve(weigh(text, was, asked));
					} catch {
						// Torn: nothing to read.
						resolve(undefined);
					}
				};
				try {
					readFile(path, "utf8", landed);
				} catch {
					// A path no read takes: nothing to read.
					resolve(undefined);
				}
			});
		},
		by,
	};
}
