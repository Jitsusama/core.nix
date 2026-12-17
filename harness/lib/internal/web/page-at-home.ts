/**
 * What the program a home machine's act runs is asked, and where the
 * page it read ended (`scripts/pi-page-at-home.ts` runs it;
 * `lib/core/web/at-home.ts` says the whole road).
 *
 * Its words are the row's own, written by the machine's configuration,
 * then the one URL the node hands on from the session that asked:
 *
 *     [--most BYTES] --host NAME [--host NAME]... URL
 *
 * The node holds the URL to the row's list before anything runs. The
 * program holds it to the `--host` words again, since anything of the
 * account can start it without the node. A host is taken by its whole
 * name alone, over https on its own port, with no user named: a name
 * that only ends or begins as a listed one is another host.
 */

import { isAuthRedirect } from "../../core/web/reader.ts";

/** The most the program writes where its row names no bound. */
export const DEFAULT_MOST = 256 * 1024;

/** What the program is asked, or why it reads nothing. */
export type Asked =
	| {
			readonly ok: true;
			readonly url: string;
			readonly hosts: readonly string[];
			/** The most bytes it writes as its answer. */
			readonly most: number;
	  }
	| { readonly ok: false; readonly why: string };

/** How the words are written, said where they are in no shape. */
const SHAPE =
	"its words are [--most BYTES] --host NAME [--host NAME]... URL, the URL an https one";

/** The words read: the row's, then the URL last. */
export function asked(words: readonly string[]): Asked {
	const hosts: string[] = [];
	let most = DEFAULT_MOST;
	const rows = words.slice(0, -1);
	for (let at = 0; at < rows.length; at += 2) {
		const value = rows[at + 1];
		if (rows[at] === "--host" && value) hosts.push(value.toLowerCase());
		else if (rows[at] === "--most" && /^[1-9]\d*$/.test(value ?? "")) {
			most = Number(value);
		} else return { ok: false, why: SHAPE };
	}
	const url = words.at(-1);
	let read: URL;
	try {
		read = new URL(url ?? "");
	} catch {
		return { ok: false, why: SHAPE };
	}
	if (url === undefined || hosts.length === 0 || read.protocol !== "https:") {
		return { ok: false, why: SHAPE };
	}
	if (read.port !== "" || read.username !== "" || read.password !== "") {
		return { ok: false, why: SHAPE };
	}
	if (!hosts.includes(read.hostname)) {
		return {
			ok: false,
			why: `${read.hostname} is not on this machine's list of hosts read for another machine`,
		};
	}
	return { ok: true, url, hosts, most };
}

/**
 * Why a read of `url` that ended at `ended` is no read of the page:
 * it was sent on to a host off the list, or to a sign-in address it
 * was not asked for. Nothing where it is the page. Either way the page
 * asks a sign-in this machine's browser does not hold.
 */
export function sentOff(
	url: string,
	ended: string,
	hosts: readonly string[],
): string | undefined {
	const host = new URL(ended).hostname;
	if (!hosts.includes(host)) {
		return `${url} was sent on to ${host}, which is not on this machine's list`;
	}
	if (isAuthRedirect(ended) && !isAuthRedirect(url)) {
		return `${url} ended on a sign-in address of ${host}`;
	}
	return undefined;
}
