/**
 * Who wrote a change, as its host names them, kept with how the
 * change stands (own-landed.ts).
 *
 * A change a carry brought into a machine's record is named by a done
 * file, and a fenced command can write one, so the title its host
 * gives is not taken on trust: its landing was said by its name alone
 * (untold.ts), and an honest carried change then read «repo#123
 * merged» on the person's list, which told them nothing. A fenced
 * command holds none of the person's credentials, so the change it
 * names is one another account wrote. Where the account signed in to
 * the host wrote the change, its title is that account's own words,
 * and stands on their list.
 */

/** Who wrote a change, where its host said. */
export interface WrittenBy {
	/** The account that wrote it, in the one case hosts compare names in. */
	readonly author?: string;
	/**
	 * That the account signed in to its host, at the read that found
	 * how it stands, is the one that wrote it. Kept as first read, like
	 * the rest of a settled change.
	 */
	readonly authorSignedIn?: true;
}

/**
 * What is kept of the `author` a host named, an account's name in
 * lower case, read by the account `signedIn` there: nothing where the
 * host named no author, and the author alone where it named nobody
 * signed in or another.
 */
export function writtenBy(
	author: string | undefined,
	signedIn: string | undefined,
): WrittenBy {
	if (author === undefined) return {};
	return { author, ...(author === signedIn ? { authorSignedIn: true } : {}) };
}

/** Who wrote a change among what its file keeps: what was written there, no more. */
export function writtenByIn(parsed: Record<string, unknown>): WrittenBy {
	const { author, authorSignedIn } = parsed;
	if (typeof author !== "string" || author === "") return {};
	return {
		author,
		...(authorSignedIn === true ? { authorSignedIn: true } : {}),
	};
}
