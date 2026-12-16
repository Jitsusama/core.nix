/**
 * A token a read sends to be let in: asking a command for one, and
 * sending it to the page's own origin and nowhere else. A browser
 * that is sent somewhere is lent one the same way, for its stay
 * there (`session/lending.ts`).
 *
 * The token is the machine's to lend and a secret while it lasts, so
 * it is held to four things. It is never written or said: a command
 * that fails is answered by sending nothing, with none of what it
 * printed passed on. It goes to one origin, the page's own as the
 * read was asked for it: a redirect elsewhere, and whatever the page
 * itself loads from elsewhere, is sent without it. It goes only with
 * what that origin's own page asks ({@link asksOwn}): a frame inside
 * the page, a worker, and a way back to the origin by another's
 * redirect ask without it, and once the tab is sent anywhere but
 * the origin, or to it by way of another, the token is spent for
 * the rest of the read. And it is asked for anew at each read,
 * so none is kept here past the one it was for.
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

/**
 * How long past its wall a command's end is waited for: the two
 * seconds its group is given to end when told, and one more.
 */
const MINT_END_MS = 3_000;

/** A token as a header carries one: printable, with no blank. */
const TOKEN = /^[\x21-\x7e]{1,8192}$/;

/**
 * The token `command` prints, with the blanks around it off: none
 * where the command can't be run, ends other than well, runs past
 * `wallMs`, or prints what no header could carry. It runs with no
 * terminal to ask on, in the person's home folder, and is stopped
 * with everything it started (`lib/core/exec/spawn.ts`). The token
 * is the command's at its own exit: what it started in a group of
 * its own is not stopped, and may hold the command's output open
 * long after, which keeps no read waiting. A read waits on a
 * command no longer than the wall and three seconds more, and then
 * has no token.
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
		endsAtExit: true,
		cwd: homedir(),
	});
	let clock: NodeJS.Timeout | undefined;
	const late = new Promise<undefined>((resolve) => {
		clock = setTimeout(resolve, wallMs + MINT_END_MS, undefined);
	});
	try {
		const ended = await Promise.race([run(program, words), late]);
		const token = ended?.code === 0 ? ended.stdout.trim() : "";
		return TOKEN.test(token) ? token : undefined;
	} catch {
		// Words no command can be started with: no token.
		return undefined;
	} finally {
		clearTimeout(clock);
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

/**
 * Whether `request` is the origin's own page asking the origin: the
 * tab's own frame asks, of that origin, and every hop that sent it
 * there is the origin's. So a frame inside the page spends no token
 * by asking the origin for something; nor does another origin's
 * redirect back, for the page or for what the page loads.
 */
function asksOwn(page: Page, request: HTTPRequest, origin: string): boolean {
	return (
		isOf(request.url(), origin) &&
		request.frame() === page.mainFrame() &&
		request.redirectChain().every((hop) => isOf(hop.url(), origin))
	);
}

/**
 * Whether `request` sends the tab off the origin: the tab's own
 * frame is sent on to a page, by a link, a script or a redirect's
 * hop, and that page is not the origin's.
 */
function sendsOff(page: Page, request: HTTPRequest, origin: string): boolean {
	return (
		request.frame() === page.mainFrame() &&
		request.isNavigationRequest() &&
		!isOf(request.url(), origin)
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
 *
 * The token is spent, for the rest of the read, once the tab is
 * sent to a page that is not the origin's, or to one of the origin's
 * by way of another origin: a page the read was sent to can bring
 * the tab back, to the origin or to an empty page it can still write
 * in, and what is asked from there is no longer the read's own
 * asking.
 *
 * Answers with what ends the sending, for a tab that outlasts what
 * it was lent for: the token is spent, and the page's requests are
 * held no longer.
 */
export async function sendToken(
	page: Page,
	url: string,
	sent: Sent,
): Promise<() => Promise<void>> {
	const origin = new URL(url).origin;
	let spent = false;
	const held = (request: HTTPRequest): void => {
		if (request.isInterceptResolutionHandled()) return;
		if (sendsOff(page, request, origin)) spent = true;
		const headers = request.headers();
		const going =
			!spent && asksOwn(page, request, origin)
				? { headers: { ...headers, ...carrying(sent, headers) } }
				: {};
		// A request the page gave up on can't be let go, which is no
		// fault of the read.
		request.continue(going).catch(() => undefined);
	};
	await page.setRequestInterception(true);
	page.on("request", held);
	return async () => {
		spent = true;
		page.off("request", held);
		await page.setRequestInterception(false);
	};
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
