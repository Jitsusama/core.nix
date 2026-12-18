/**
 * What the program a home machine's act runs is asked, and where the
 * page it read ended (`scripts/pi-page-at-home.ts` runs it;
 * `lib/core/web/at-home.ts` says the whole road).
 *
 * Its words are the row's own, written by the machine's configuration,
 * then the one URL the node hands on from the session that asked:
 *
 *     [--most BYTES] --host NAME [--host NAME]...
 *         [--under ADDRESS]... URL
 *
 * The node holds the URL to the row's list before anything runs. The
 * program holds it to the `--host` words again, since anything of the
 * account can start it without the node. A host is taken by its whole
 * name alone, over https on its own port, with no user named: a name
 * that only ends or begins as a listed one is another host.
 *
 * A host is a bound too wide where one account of the person's serves
 * more than the work the row is for, so a row may hold a host to
 * addresses: each `--under` is an https address of a listed host that
 * ends at a folder, and a host named by one or more reads only a page
 * whose path opens with one of them, by its own letters once the URL
 * is read (`..` taken out, an escaped letter left as written, which
 * is then another path). A host no `--under` names is held by its
 * name alone. Only the program holds this: the node and the way out
 * hold a host.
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
			/** The addresses a host of them is held to, as the row wrote them. */
			readonly unders: readonly string[];
			/** The most bytes it writes as its answer. */
			readonly most: number;
	  }
	| { readonly ok: false; readonly why: string };

/** How the words are written, said where they are in no shape. */
const SHAPE =
	"its words are [--most BYTES] --host NAME [--host NAME]... [--under ADDRESS]... URL, the URL an https one and each address an https folder of a listed host";

/** `address` read as an https one on its own port with no user, or nothing. */
function plain(address: string | undefined): URL | undefined {
	let read: URL;
	try {
		read = new URL(address ?? "");
	} catch {
		return undefined;
	}
	const named =
		read.port !== "" || read.username !== "" || read.password !== "";
	return read.protocol === "https:" && !named ? read : undefined;
}

/** Whether `under` is a folder of one of `hosts`, and nothing more. */
function folderOf(under: string, hosts: readonly string[]): boolean {
	const read = plain(under);
	if (read === undefined || !hosts.includes(read.hostname)) return false;
	return read.pathname.endsWith("/") && read.search === "" && read.hash === "";
}

/**
 * Whether `read` is a page its host may be read at: under one of the
 * addresses that name its host, or on a host none names.
 */
function heldUnder(read: URL, unders: readonly string[]): boolean {
	const own = unders
		.map((under) => new URL(under))
		.filter((under) => under.hostname === read.hostname);
	return (
		own.length === 0 ||
		own.some((under) => read.pathname.startsWith(under.pathname))
	);
}

/** The words read: the row's, then the URL last. */
export function asked(words: readonly string[]): Asked {
	const hosts: string[] = [];
	const unders: string[] = [];
	let most = DEFAULT_MOST;
	const rows = words.slice(0, -1);
	for (let at = 0; at < rows.length; at += 2) {
		const value = rows[at + 1];
		if (rows[at] === "--host" && value) hosts.push(value.toLowerCase());
		else if (rows[at] === "--under" && value) unders.push(value);
		else if (rows[at] === "--most" && /^[1-9]\d*$/.test(value ?? "")) {
			most = Number(value);
		} else return { ok: false, why: SHAPE };
	}
	const url = words.at(-1);
	const read = plain(url);
	if (url === undefined || read === undefined || hosts.length === 0) {
		return { ok: false, why: SHAPE };
	}
	if (!unders.every((under) => folderOf(under, hosts))) {
		return { ok: false, why: SHAPE };
	}
	if (!hosts.includes(read.hostname)) {
		return {
			ok: false,
			why: `${read.hostname} is not on this machine's list of hosts read for another machine`,
		};
	}
	if (!heldUnder(read, unders)) {
		return {
			ok: false,
			why: `${url} is under no address of ${read.hostname} on this machine's list`,
		};
	}
	return { ok: true, url, hosts, unders, most };
}

/**
 * Why a read of `url` that ended at `ended` is no read of the page:
 * it was sent on to a host off the list, to a sign-in address it was
 * not asked for, or to an address its host is not read at (`unders`).
 * Nothing where it is the page. Each names the host alone, since the
 * address it ended on may be one this machine must not say.
 */
export function sentOff(
	url: string,
	ended: string,
	hosts: readonly string[],
	unders: readonly string[] = [],
): string | undefined {
	const end = new URL(ended);
	const host = end.hostname;
	if (!hosts.includes(host)) {
		return `${url} was sent on to ${host}, which is not on this machine's list`;
	}
	if (isAuthRedirect(ended) && !isAuthRedirect(url)) {
		return `${url} ended on a sign-in address of ${host}`;
	}
	if (!heldUnder(end, unders)) {
		return `${url} was sent on to an address of ${host} that is under none on this machine's list`;
	}
	return undefined;
}
