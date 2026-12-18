/**
 * Which hosts are this machine itself, so that none of the person's
 * cookies are copied for a page it serves.
 *
 * A server on the person's own machine can tell the person's browser
 * from every other program there by a cookie alone, and some let a
 * page in that browser act as the person: the sites' server keeps a
 * word in one, and a page in a browser that says the word may pause,
 * stop and close sessions and answer what a session asked the person.
 * The person's cookies are copied into a browser a session drives,
 * for the page it is sent to. Copied for such a page, the cookie made
 * the session's own browser the proven one, and a session could
 * answer its own ask.
 *
 * So none is copied for a host that is this machine: `localhost` and
 * every name under it, a loopback or unspecified address, and a name
 * that resolves to one, or that this machine's resolver gives no
 * address for in time. The rule is the host and not the cookie's
 * name, because a name is only what one server calls its proof today:
 * a list of names lets through the next cookie that server adds, and
 * any other server reached by a loopback name that trusts one. It
 * names no host either: the sites' server listens on loopback alone,
 * so whatever names a machine gives it are loopback names.
 *
 * What a session loses: a page of the person's own machine opens in
 * the browser it drives signed out, as for a clean user. What the
 * session signs in to there itself stays signed in, since a cookie a
 * page sets in that browser is the browser's own.
 *
 * Not closed here:
 *
 * - A browser sent to such a page with the person's cookies before
 *   this rule keeps them until it closes, and a signed-in state saved
 *   from it keeps them in its file. The cookies page reads share are
 *   started anew once (`../browser/shared.ts`).
 * - A cookie kept for a domain above a loopback name, as `.dev.test`
 *   is above `app.dev.test`, is copied for a page of a name beside it
 *   that is elsewhere, and the browser then sends it to the loopback
 *   name too. The sites' server keeps its cookie for its one name.
 * - A server of this machine that listens on another of its addresses
 *   than loopback is a host elsewhere by this rule.
 * - A name this machine's resolver and the browser's are told
 *   different addresses for.
 */

import { lookup } from "node:dns/promises";
import { BlockList, isIP } from "node:net";
import { bounded } from "../bound.ts";
import { PROXY_VARIABLE } from "../browser/launch.ts";

/** The addresses a name resolves to, or a rejection where it has none. */
export type Resolves = (name: string) => Promise<readonly string[]>;

/**
 * How long a name's addresses are waited for. A name on this machine
 * is answered from its own files at once, unless other lookups hold
 * the resolver; past this the name is taken as this machine, and the
 * page's read waits on it no longer.
 */
const RESOLVE_WAIT_MS = 2000;

/** The addresses a machine reaches only itself by. */
const ITSELF = new BlockList();
ITSELF.addSubnet("127.0.0.0", 8, "ipv4");
ITSELF.addSubnet("0.0.0.0", 8, "ipv4");
ITSELF.addAddress("::1", "ipv6");
ITSELF.addAddress("::", "ipv6");

/** Whether an address is one this machine reaches only itself by. */
function itself(address: string): boolean {
	const family = isIP(address);
	if (family === 0) return false;
	// An IPv4 address written as an IPv6 one is held to the IPv4 rules.
	return ITSELF.check(address, family === 4 ? "ipv4" : "ipv6");
}

/** The addresses this machine's own resolver gives a name. */
async function resolved(name: string): Promise<readonly string[]> {
	const found = await lookup(name, { all: true });
	return found.map((one) => one.address);
}

/**
 * Whether this process's browser is started behind a proxy
 * (`../browser/launch.ts`). Such a browser asks the proxy for every
 * name but `localhost`, those under it and the loopback addresses,
 * which it reaches itself, so what this machine's resolver says of a
 * name is no word on where the page comes from, and a process whose
 * only network is that proxy resolves no name at all.
 */
function behindProxy(): boolean {
	return (process.env[PROXY_VARIABLE]?.trim() ?? "") !== "";
}

/**
 * Whether a URL's host is this machine itself: `localhost` or a name
 * under it, a loopback or unspecified address, or a name any of whose
 * addresses is one. The host is taken as a URL says it, so an address
 * written as one number or in hex is already its dotted form.
 *
 * A name the resolver gives no address for, or none within the wait,
 * is taken as this machine. A session chooses the names it reads, and
 * lookups it keeps waiting hold back the one behind them, so a name
 * that went unanswered would otherwise be one it could make read as
 * elsewhere; and a page whose name has no address here doesn't load,
 * so nothing is lost by it. Behind a proxy no name is asked of a resolver,
 * and only the forms above are this machine. `resolves` stands in for
 * this machine's resolver, proxy or none.
 */
export async function reachesThisMachine(
	hostname: string,
	resolves?: Resolves,
): Promise<boolean> {
	const host = hostname
		.toLowerCase()
		.replace(/^\[(.*)\]$/, "$1")
		.replace(/\.$/, "");
	if (host === "") return false;
	if (host === "localhost" || host.endsWith(".localhost")) return true;
	if (isIP(host) !== 0) return itself(host);
	if (resolves === undefined && behindProxy()) return false;
	try {
		const addresses = await bounded((resolves ?? resolved)(host), {
			wallMs: RESOLVE_WAIT_MS,
			what: `resolving ${host}`,
		});
		return addresses.length === 0 || addresses.some(itself);
	} catch {
		// No address, or none in time: held as this machine, for the
		// reason above.
		return true;
	}
}
