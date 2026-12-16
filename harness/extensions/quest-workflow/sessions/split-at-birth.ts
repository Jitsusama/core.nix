/**
 * The cell a quest made now split from, as the session's node says.
 *
 * A session a cell starts on a person's machine is handed a seed, and
 * the quest made from it records the cell the seed names
 * (sprout-start.ts). A lane a cell sprouts from a cloud
 * machine is handed no seed: it is told who asked in its first words
 * and makes its quest by calling create. Nothing wrote the split
 * there, so on 16 December none of the four quests one cell started
 * that morning named the cell they came from, and how many cells are
 * started by cells could be read from no quest.
 *
 * So the first quest such a session makes says it: the one made while
 * no quest is loaded, which is the start's own work. The cell is the
 * one its node's book counted the start toward, asked of the node
 * through the worker socket and never read from the words the session
 * was started with, which whoever started pi chose. One made later,
 * with a quest loaded, is that quest's work and splits from no cell
 * by this.
 *
 * It grants nothing, as a seed's does not: the map draws it, a count
 * reads it, and who asked for the quest is said apart (../verbs/seal-asked.ts).
 */

import { hosted } from "../../../lib/core/session/host.ts";
import { SPLIT_FROM } from "../../../lib/internal/quest/fields/split-from.ts";
import { cellStartedOwn } from "../../../lib/mesh/started-own.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";

/**
 * What a quest made now, in a session whose loaded quest is `loaded`,
 * says of the cell it split from: the cell this pi's node counted its
 * start toward, where no quest is loaded. Nothing where one is, where
 * the machine names no worker socket, in a conversation a host runs,
 * whose node speaks of the host's start alone, and where the node
 * names no cell or gives no answer: the quest is made all the same.
 */
export async function splitAtBirth(
	loaded: string | null | undefined,
	env: NodeJS.ProcessEnv = process.env,
): Promise<Readonly<Record<string, string>>> {
	if (loaded || hosted()) return {};
	const socket = workerSocket(env);
	if (socket === undefined) return {};
	const cell = await cellStartedOwn(socket);
	return cell === undefined ? {} : { [SPLIT_FROM]: cell };
}
