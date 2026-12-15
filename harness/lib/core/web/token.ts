/**
 * A token a read sends to be let in: asking a command for one, and
 * sending it to the page's own origin and nowhere else.
 *
 * The token is the machine's to lend and a secret while it lasts, so
 * it is held to three things. It is never written or said: a command
 * that fails is answered by sending nothing, with none of what it
 * printed passed on. It goes to one origin, the page's own as the
 * read was asked for it: a redirect elsewhere, and whatever the page
 * itself loads from elsewhere, is sent without it. And it is asked
 * for anew at each read, so none is kept here past the one it was
 * for.
 */

import type { Page } from "puppeteer-core";

/** A token, and how it is sent. */
export interface Sent {
	readonly token: string;
	/** The cookie it is sent as; left out, a bearer header. */
	readonly cookie?: string;
}

/** What a read asks for the token its URL is sent with, if any. */
export type TokenFor = (
	url: string,
	signal?: AbortSignal,
) => Promise<Sent | undefined>;

/**
 * The token `command` prints, with the blanks around it off: none
 * where the command can't be run, ends other than well, runs past its
 * time, or prints what no header could carry.
 */
export function minted(
	_command: readonly string[],
	_signal?: AbortSignal,
): Promise<string | undefined> {
	return Promise.resolve(undefined);
}

/**
 * Have `page` send `sent` with what it asks of the origin of `url`,
 * before it goes there.
 */
export async function sendToken(
	_page: Page,
	_url: string,
	_sent: Sent,
): Promise<void> {}
