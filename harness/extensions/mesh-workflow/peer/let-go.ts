/**
 * An address this session answered to and lets go, said once in its
 * log with how many lines lie there, and never their words.
 *
 * A session's peer lets an address go where its last presence held it
 * and the hypha's record lists the session nowhere
 * (lib/mesh/older-kept.ts): it took it from a README whose words named
 * its id, and was handed what was put to another cell. What lies for
 * that address was never this session's, so it is left unread and
 * unclaimed where it is, and starts no turn: the messages put to it
 * stay in the mesh's folder with no read marker moved, and the steers
 * stay in its inbox, each kept or let go as the mesh keeps what was
 * put to a cell that ended. The log says only that the address went
 * and how many lines stood there then, so whoever reads the log later
 * knows what this session did not take.
 */

import { isHomeTo } from "../../../lib/mesh/message.ts";
import { isUnread } from "../../../lib/mesh/message-file.ts";
import { inboxOf, waitingSteers } from "../../../lib/mesh/steer.ts";
import type { MeshState } from "./mesh.ts";

/** The log entry saying which addresses a session let go, and how many lines lay there. */
export const LET_GO = "mesh-let-go";

/**
 * How far back the messages put to an address are counted where no
 * peer was ever handed one under it: as far as a start catches up.
 */
const COUNTED_BACK_MS = 60 * 60 * 1000;

/** How many lines lie for `addresses`: messages put to them unread, and steers waiting. */
async function linesKeptFor(
	m: Pick<MeshState, "transport" | "paths">,
	addresses: readonly string[],
): Promise<number> {
	const since =
		m.transport.lastRead(addresses) ?? `${Date.now() - COUNTED_BACK_MS}`;
	const { ids } = await m.transport.listFromDayOf(since);
	const read = await Promise.all(
		ids.filter((id) => id > since).map((id) => m.transport.readOffNow(id)),
	);
	const put = read.filter(
		(one) => one !== undefined && !isUnread(one) && isHomeTo(one, addresses),
	).length;
	const root = m.paths.steer;
	if (root === undefined) return put;
	const steers = await Promise.all(
		addresses.map((address) => waitingSteers(inboxOf(root, address))),
	);
	return put + steers.flat().length;
}

/**
 * Say in the session's log that it let `addresses` go, with how many
 * lines lie there, counted off the thread; where they can't be
 * counted, the addresses alone.
 */
export function logLetGo(
	m: Pick<MeshState, "transport" | "paths" | "pi">,
	addresses: readonly string[],
): void {
	const went = [...addresses];
	const say = (data: { addresses: string[]; lines?: number }) => {
		try {
			m.pi.appendEntry(LET_GO, data);
		} catch {
			// A runtime gone stale takes no entry: the address went all the same.
		}
	};
	linesKeptFor(m, went).then(
		(lines) => say({ addresses: went, lines }),
		// Uncounted, as where the mesh's folder won't list.
		() => say({ addresses: went }),
	);
}
