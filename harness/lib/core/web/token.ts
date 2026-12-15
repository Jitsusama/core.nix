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

import { execFile } from "node:child_process";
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

/** How long a command has to print its token. */
const MINT_WALL_MS = 10_000;

/** The most a command may print before it is no token. */
const MINT_MOST_BYTES = 64 * 1024;

/** A token as a header carries one: printable, with no blank. */
const TOKEN = /^[\x21-\x7e]{1,8192}$/;

/**
 * The token `command` prints, with the blanks around it off: none
 * where the command can't be run, ends other than well, runs past its
 * time, or prints what no header could carry.
 */
export function minted(
	command: readonly string[],
	signal?: AbortSignal,
): Promise<string | undefined> {
	const [program, ...words] = command;
	if (program === undefined) return Promise.resolve(undefined);
	return new Promise((resolve) => {
		execFile(
			program,
			words,
			{
				encoding: "utf8",
				timeout: MINT_WALL_MS,
				maxBuffer: MINT_MOST_BYTES,
				signal,
			},
			(error, stdout) => {
				const token = error ? "" : stdout.trim();
				resolve(TOKEN.test(token) ? token : undefined);
			},
		);
	});
}

/** Whether `url` is of `origin`: the same scheme, host and port. */
function isOf(url: string, origin: string): boolean {
	try {
		return new URL(url).origin === origin;
	} catch {
		return false;
	}
}

/**
 * Have `page` send `sent` with what it asks of the origin of `url`,
 * before it goes there.
 *
 * Neither a bearer header nor this cookie is a thing the browser is
 * given to keep: each request the page makes is held and let go
 * again, with the token where it goes to that origin and as it was
 * where it doesn't. The hop a redirect makes is a request of its
 * own, judged the same. A cookie set in the browser would outlast
 * the read, in the jar the next read starts from, and go to every
 * port of the host.
 */
export async function sendToken(
	page: Page,
	url: string,
	sent: Sent,
): Promise<void> {
	const origin = new URL(url).origin;
	await page.setRequestInterception(true);
	page.on("request", (request) => {
		if (request.isInterceptResolutionHandled()) return;
		const headers = request.headers();
		const going = isOf(request.url(), origin)
			? { headers: { ...headers, ...carrying(sent, headers.cookie) } }
			: {};
		// A request the page gave up on can't be let go, which is no
		// fault of the read.
		request.continue(going).catch(() => undefined);
	});
}

/** The header `sent` goes as, beside the cookies a request has already. */
function carrying(sent: Sent, cookies?: string): Record<string, string> {
	if (sent.cookie === undefined) {
		return { authorization: `Bearer ${sent.token}` };
	}
	const own = `${sent.cookie}=${sent.token}`;
	return { cookie: cookies ? `${cookies}; ${own}` : own };
}
