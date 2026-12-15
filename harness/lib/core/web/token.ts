/**
 * A token a read sends to be let in: asking a command for one, and
 * sending it to the page's own origin and nowhere else.
 *
 * The token is the machine's to lend and a secret while it lasts, so
 * it is held to four things. It is never written or said: a command
 * that fails is answered by sending nothing, with none of what it
 * printed passed on. It goes to one origin, the page's own as the
 * read was asked for it: a redirect elsewhere, and whatever the page
 * itself loads from elsewhere, is sent without it. It goes only with
 * what that origin's own page asks ({@link asksOwn}): a frame inside
 * the page, a worker, and a way back to the origin by another's
 * redirect ask without it. And it is asked for anew at each read, so
 * none is kept here past the one it was for.
 *
 * What the origin hands back for the token is another matter: a
 * cookie it sets is the browser's to keep, in the jar every read
 * shares, as any cookie a page sets is.
 */

import { homedir } from "node:os";
import type { HTTPRequest, Page } from "puppeteer-core";
import { spawnExec } from "../exec/spawn.ts";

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
const MINT_MOST_CHARS = 64 * 1024;

/** A token as a header carries one: printable, with no blank. */
const TOKEN = /^[\x21-\x7e]{1,8192}$/;

/**
 * The token `command` prints, with the blanks around it off: none
 * where the command can't be run, ends other than well, runs past
 * `wallMs`, or prints what no header could carry. It runs with no
 * terminal to ask on, in the person's home folder, and is stopped
 * with everything it started (`lib/core/exec/spawn.ts`).
 */
export async function minted(
	command: readonly string[],
	signal?: AbortSignal,
	wallMs = MINT_WALL_MS,
): Promise<string | undefined> {
	const [program, ...words] = command;
	if (program === undefined) return undefined;
	const run = spawnExec({
		...(signal === undefined ? {} : { signal }),
		timeoutMs: wallMs,
		maxOutputChars: MINT_MOST_CHARS,
		cwd: homedir(),
	});
	try {
		const { code, stdout } = await run(program, words);
		const token = code === 0 ? stdout.trim() : "";
		return TOKEN.test(token) ? token : undefined;
	} catch {
		// Words no command can be started with: no token.
		return undefined;
	}
}

/** Whether `url` is of `origin`: the same scheme, host and port. */
function isOf(url: string, origin: string): boolean {
	try {
		return new URL(url).origin === origin;
	} catch {
		return false;
	}
}

/** Where a tab is before its first page: nowhere. */
const NOWHERE = "about:blank";

/**
 * Whether `request` is the origin's own page asking the origin. The
 * tab's own frame asks, of that origin, and either its page is one
 * of that origin, or it is on the read's way to its first page with
 * every hop so far the origin's. So a page of another origin that
 * the read ended on, or one framed inside the page, spends no token
 * by asking the origin for something; nor does another origin's
 * redirect back.
 */
function asksOwn(page: Page, request: HTTPRequest, origin: string): boolean {
	if (!isOf(request.url(), origin)) return false;
	const main = page.mainFrame();
	if (request.frame() !== main) return false;
	if (isOf(main.url(), origin)) return true;
	return (
		main.url() === NOWHERE &&
		request.redirectChain().every((hop) => isOf(hop.url(), origin))
	);
}

/**
 * Have `page` send `sent` with what it asks of the origin of `url`,
 * before it goes there.
 *
 * Neither a bearer header nor this cookie is a thing the browser is
 * given to keep: each request the page makes is held and let go
 * again, with the token where the origin's own page asks the origin
 * and as it was anywhere else. The hop a redirect makes is a request
 * of its own, held as the browser would send it, with nothing the
 * hop before was given, and judged the same. A cookie set in the
 * browser would outlast the read, in the jar the next read starts
 * from, and go to every port of the host.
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
		const going = asksOwn(page, request, origin)
			? { headers: { ...headers, ...carrying(sent, headers) } }
			: {};
		// A request the page gave up on can't be let go, which is no
		// fault of the read.
		request.continue(going).catch(() => undefined);
	});
}

/**
 * The header `sent` goes as. A bearer header the page set itself
 * stays: the page's own word of who asks is not the machine's to
 * replace. A cookie goes beside the others the request has, in the
 * place of one of its own name: the jar may hold the token an
 * earlier read was handed back, since run out.
 */
function carrying(
	sent: Sent,
	headers: Record<string, string>,
): Record<string, string> {
	if (sent.cookie === undefined) {
		return headers.authorization === undefined
			? { authorization: `Bearer ${sent.token}` }
			: {};
	}
	const others = (headers.cookie ?? "")
		.split("; ")
		.filter((one) => one !== "" && !one.startsWith(`${sent.cookie}=`));
	return { cookie: [...others, `${sent.cookie}=${sent.token}`].join("; ") };
}
