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
 * that resolves to one. The rule is the host and not the cookie's
 * name, because a name is only what one server calls its proof today:
 * a list of names lets through the next cookie that server adds, and
 * every other server here that trusts one. It names no host either:
 * such a server listens on loopback alone, so whatever names a machine
 * gives it are loopback names.
 *
 * What a session loses: a page of the person's own machine opens in
 * the browser it drives signed out, as for a clean user. What the
 * session signs in to there itself stays signed in, since a cookie a
 * page sets in that browser is the browser's own.
 *
 * Not closed here: a browser that was sent to such a page with the
 * person's cookies before this rule keeps them until it closes, and a
 * signed-in state saved from it keeps them in its file.
 */

import { lookup } from "node:dns/promises";
import { BlockList, isIP } from "node:net";
import { bounded } from "../bound.ts";

/** The addresses a name resolves to, or a rejection where it has none. */
export type Resolves = (name: string) => Promise<readonly string[]>;

/**
 * How long a name's addresses are waited for. A name on this machine
 * is answered from its own files at once; past this the resolver is
 * out of reach, and the page's read should not wait on it.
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
 * Whether a URL's host is this machine itself: `localhost` or a name
 * under it, a loopback or unspecified address, or a name any of whose
 * addresses is one. The host is taken as a URL says it, so an address
 * written as one number or in hex is already its dotted form.
 *
 * A name nothing resolves within the wait is taken as not this
 * machine. A read that runs where the only network is a proxy
 * resolves no name at all, and would otherwise carry no sign-in to
 * any site; the names a browser takes as this machine with no
 * resolver, those under `localhost`, are told above without one.
 */
export async function reachesThisMachine(
	hostname: string,
	resolves: Resolves = resolved,
): Promise<boolean> {
	const host = hostname
		.toLowerCase()
		.replace(/^\[(.*)\]$/, "$1")
		.replace(/\.$/, "");
	if (host === "") return false;
	if (host === "localhost" || host.endsWith(".localhost")) return true;
	if (isIP(host) !== 0) return itself(host);
	try {
		const addresses = await bounded(resolves(host), {
			wallMs: RESOLVE_WAIT_MS,
			what: `resolving ${host}`,
		});
		return addresses.some(itself);
	} catch {
		// No address, or none in time: no page of this machine is
		// reached by this name from here.
		return false;
	}
}
