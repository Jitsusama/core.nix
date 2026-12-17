/**
 * The cell that asked for a hypha made now, as the session's node
 * says, where a cell asked the session's start.
 *
 * A hypha names who asked for it as it is made
 * (../verbs/seal-asked.ts): the person where a line of theirs stands
 * in the session, else the hypha the session has loaded. A session a
 * cell starts has none loaded as it makes its own first one, so that
 * hypha named nobody, and one that names nobody is read as the
 * person's. On 16 December five cells on worker machines each held a
 * conclude for the person's word that way, on hyphae they never asked
 * for.
 *
 * So a hypha such a session makes with none loaded names the cell
 * that asked its start, by what the session's node says through the
 * worker socket (lib/mesh/started-own.ts) and never by the words the
 * session was started with, which whoever started pi chose. It names
 * the cell also where that cell said the person was behind it: that
 * says whose voice a post may carry, not who asked for the work, and
 * the cell that asked holds the work's delivery on a hypha of its
 * own. Where the node may say the person asked the start, the hypha
 * names nobody as before, and is theirs, whatever the node says of a
 * start nobody attends.
 *
 * What it is worth: the node's count of a start, by a claim that
 * proves nothing. It takes a hypha out of what waits on the person's
 * word, so an ask the node says in a shape this can't read is taken
 * as theirs.
 *
 * A machine the person sits at names no worker socket, so a session
 * there has no node to ask, and three of that day's five cells were
 * started on one. There the hypha names the cell its sprout's seed
 * says the session came from ({@link cellSeededAtBirth}), as the
 * record of the cell it split from already takes it
 * (./sprout-start.ts). The seed is the word of whoever started pi,
 * which no node vouches for there.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { hosted } from "../../../lib/core/session/host.ts";
import { NoSessionInHost } from "../../../lib/core/session/index.ts";
import { sproutSeedFrom } from "../../../lib/internal/quest/sessions/sprout-seed.ts";
import { isAddress } from "../../../lib/mesh/address.ts";
import {
	cellAskedStart,
	personMayHaveAskedStart,
} from "../../../lib/mesh/started-own.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { pendingWords } from "../lifecycle.ts";

/**
 * The address of the cell that asked this pi's start, where its node
 * names one and may not say the person asked: the cell's hypha's
 * address where it has one, else its session's own, in the capital
 * letters the mesh writes an address in. Nothing on a machine that
 * names no worker socket, in a conversation a host runs, whose node
 * speaks of the host's start alone, where the node gives no answer,
 * and where the cell goes by what no session answers to, or by the
 * person's or the machine's own name.
 */
export async function cellAskedAtBirth(
	env: NodeJS.ProcessEnv = process.env,
): Promise<string | undefined> {
	if (hosted()) return undefined;
	const socket = workerSocket(env);
	if (socket === undefined) return undefined;
	const cell = await cellAskedStart(socket);
	return cell !== undefined && isAddress(cell) ? cell.toUpperCase() : undefined;
}

/**
 * Whether this pi's node may say the person asked its start or stood
 * behind it, asked as a hypha whose record names nobody closes. False
 * on a machine that names no worker socket and in a conversation a
 * host runs, where no node speaks of this session's start, and where
 * the node gives no answer: nothing there shows they asked.
 */
export async function personAskedAtSeal(
	env: NodeJS.ProcessEnv = process.env,
): Promise<boolean> {
	const socket = workerSocket(env);
	if (hosted() || socket === undefined) return false;
	return personMayHaveAskedStart(socket);
}

/**
 * The sprout's seed `session`'s start was handed, unread, or nothing
 * where it was handed none: a session a host can't name was started
 * by no sprout.
 */
function seedOf(session: ExtensionContext): string | undefined {
	try {
		return pendingWords(session).hints?.sprout;
	} catch (error) {
		if (error instanceof NoSessionInHost) return undefined;
		throw error;
	}
}

/**
 * The address of the cell the sprout's seed says `session` came
 * from, on a machine that names no worker socket: in capital
 * letters, as {@link cellAskedAtBirth} writes one. Nothing on a worker
 * machine, where its node alone says who asked, so no seed there
 * makes a start the person asked a cell's. Nothing where the session
 * was handed no seed, the seed can't be read, or it names no cell a
 * session answers to: a sprout the person started names none.
 */
export function cellSeededAtBirth(
	session: ExtensionContext,
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	if (workerSocket(env) !== undefined) return undefined;
	const from = sproutSeedFrom(seedOf(session))?.from;
	return from !== undefined && isAddress(from) ? from.toUpperCase() : undefined;
}
