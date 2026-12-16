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
 */

import { hosted } from "../../../lib/core/session/host.ts";
import { isAddress } from "../../../lib/mesh/address.ts";
import { cellAskedStart } from "../../../lib/mesh/started-own.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";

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
