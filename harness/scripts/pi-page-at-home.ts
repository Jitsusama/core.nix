/**
 * Read one page with the person's own browser's sign-ins, for a
 * session on another machine, as the act a home machine declares runs
 * it: the page, one JSON object, on stdout.
 *
 * A machine made for the work holds no browser profile of the
 * person's, so its read of a page behind a sign-in asks its node for
 * the act `signed-in-page` on the machine that made it
 * (lib/core/web/at-home.ts). That machine's configuration declares
 * the act as the words of one command, to which its node adds the one
 * URL asked:
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-page-at-home.ts \
 *         --most BYTES --host NAME [--host NAME]...
 *         [--under ADDRESS]... URL
 *
 * The cookie never crosses: this reads the cookies of the URL's own
 * host from Chrome's cookie file, sets them into a headless Chrome of
 * its own and writes back the page alone, its DOM without the page's
 * scripts and its forms' tokens, its text, article and screenshot
 * tiles, cut to `--most` bytes where it is more (`fitted` says in
 * what order). A host the row names an `--under` address of is read
 * only under one (`lib/internal/web/page-at-home.ts`).
 *
 * It is written for the fence such an act runs in: no environment but
 * `CHROME_PATH` and the proxy's address in `HTTPS_PROXY`, the
 * person's home hidden but for Chrome's profile folder and the cached
 * cookie key, both read-only, and a temporary folder of its own,
 * where it copies the cookie file and keeps its Chrome's profile.
 * The network there is that proxy alone, which answers only for the
 * hosts the row lists, so a page's parts from any other host don't
 * load.
 *
 * It ends 0 with the page; 3 where the URL's host is none its row
 * lists, its address is under none its host is held to, or its words
 * are in no shape; 4 where the page asks a sign-in here too, by
 * ending on a sign-in address or being sent on to a host or an
 * address off the list; and 1 where the page could not be read. Each but 0
 * says why in one line on stderr, which names no cookie.
 */

import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	ENDS_SIGN_IN,
	ENDS_UNLISTED,
	fitted,
} from "../lib/core/web/at-home.ts";
import { PROXY_VARIABLE } from "../lib/core/web/browser/launch.ts";
import { closeBrowser, withTab } from "../lib/core/web/browser.ts";
import { injectCookies } from "../lib/core/web/cookies/index.ts";
import { capturePage, READ_WALL_MS } from "../lib/core/web/reader.ts";
import { asked, sentOff } from "../lib/internal/web/page-at-home.ts";

/** How it ends where the page could not be read. */
const ENDS_UNREAD = 1;

/** Say why on stderr, in one line, and end with `code`. */
function ends(code: number, why: string): never {
	process.stderr.write(`pi-page-at-home: ${why.replace(/\s+/g, " ")}\n`);
	process.exit(code);
}

const ask = asked(process.argv.slice(2));
if (!ask.ok) ends(ENDS_UNLISTED, ask.why);

const proxy = process.env.HTTPS_PROXY ?? process.env.https_proxy;
if (proxy) process.env[PROXY_VARIABLE] = proxy;

/** The hosts the read's own navigation was sent to, in order. */
const sent: string[] = [];

try {
	const copies = mkdtempSync(join(tmpdir(), "pi-page-at-home-"));
	const captured = await withTab(
		{ wallMs: READ_WALL_MS, what: `reading ${ask.url}` },
		async (page) => {
			page.on("request", (request) => {
				if (
					request.isNavigationRequest() &&
					request.frame() === page.mainFrame()
				) {
					sent.push(request.url());
				}
			});
			await injectCookies(page, ask.url, copies);
			return capturePage(page, ask.url);
		},
	);
	await closeBrowser();
	const off = sentOff(ask.url, captured.url, ask.hosts, ask.unders);
	if (off !== undefined) ends(ENDS_SIGN_IN, off);
	process.stdout.write(fitted(captured, ask.most), () => process.exit(0));
} catch (error) {
	await closeBrowser().catch(() => undefined);
	const last = sent.at(-1);
	const off =
		last === undefined
			? undefined
			: sentOff(ask.url, last, ask.hosts, ask.unders);
	if (off !== undefined) ends(ENDS_SIGN_IN, off);
	ends(ENDS_UNREAD, error instanceof Error ? error.message : String(error));
}
