/**
 * Who wrote a change, as its host names them, kept with how the
 * change stands (own-landed.ts).
 *
 * A change a carry brought into a machine's record is named by a done
 * file, and a fenced command can write one, so the title its host
 * gives was not taken on trust: its landing was said by its name alone
 * (untold.ts), and an honest carried change then read «repo#123
 * merged» on the person's list, which told them nothing. A change the
 * account signed in to the host wrote, in a repository that account
 * owns, is one of the person's own sessions' making, as a change this
 * machine's own tool put up is: its title stands on their list on the
 * same trust. That trust is not that the words are the person's: a
 * session's command can retitle such a change through the machine's
 * way to its host, carried or not. What a done file can no longer do
 * is put there the title of a change anybody else wrote, or one in a
 * repository whose keepers can rewrite it.
 */

/** The most characters of an account's name that are kept. */
const MOST_NAME = 100;

/** Who wrote a change, where its host said. */
export interface WrittenBy {
	/**
	 * The account that wrote it, in the one case hosts compare names
	 * in. Read by nothing: kept so a row said by its name alone can be
	 * explained by whoever reads the file.
	 */
	readonly author?: string;
	/**
	 * That the account signed in to its host, at the read that found
	 * how it stands, wrote it in a repository that account owns. Kept
	 * as first read, like the rest of a settled change, so a read made
	 * while another account was signed in leaves it unset for good.
	 */
	readonly own?: true;
}

/** An account's name as kept: one word in lower case, or none. */
export function accountName(value: unknown): string | undefined {
	if (typeof value !== "string") return undefined;
	const name = value.trim().toLowerCase();
	return name === "" || name.length > MOST_NAME || /\s/.test(name)
		? undefined
		: name;
}

/**
 * What is kept of the `author` a host named and of whether the change
 * is the signed-in account's `own`: nothing where the host named no
 * author, whatever else it said.
 */
export function writtenBy(author: string | undefined, own: boolean): WrittenBy {
	if (author === undefined) return {};
	return { author, ...(own ? { own: true } : {}) };
}

/** Who wrote a change among what its file keeps: what was written there, no more. */
export function writtenByIn(parsed: Record<string, unknown>): WrittenBy {
	return writtenBy(accountName(parsed.author), parsed.own === true);
}

/**
 * `stands` as one machine says it to another: all of it but that the
 * change is the signed-in account's own, which is the reading
 * machine's to find. Left out by the writer and by the reader alike,
 * so a file reads back as it was written.
 */
export function saidAfar<Said extends WrittenBy>(stands: Said): Said {
	const { own: _here, ...said } = stands;
	return said as Said;
}
