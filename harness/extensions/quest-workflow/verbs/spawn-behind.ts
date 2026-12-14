/**
 * How a spawn's start says the person is behind the session that asks
 * it.
 *
 * A session the person spoke to may spawn another for the work they
 * asked of it, and nobody types in the second. A start that says who
 * is behind its asker lets the session it starts act in their name as
 * its starter may, as a sprout's start does
 * (extensions/mesh-workflow/tools/sprout.ts). The word is the asking
 * session's own, said only where it holds a line of theirs or they
 * asked its start themselves, so it goes one start and no further
 * (lib/internal/session/person-behind.ts).
 *
 * Read as the start is asked and not as the spawn begins: a spawn
 * refused before it reaches a node asks nobody who is behind it.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	handsOn,
	personBehind,
} from "../../../lib/internal/session/person-behind.ts";
import { nodeSocket, startAt } from "../../../lib/mesh/node.ts";
import { logOf } from "../lifecycle.ts";
import { type StartOnNode, spawnHeld } from "./spawn-held.ts";

const askTheNode: StartOnNode = (start) => startAt(nodeSocket(), start);

/**
 * Asks a node for a start as `session` would say it: with the word
 * that the person is behind it, where that is the session's to say.
 */
export const startSaying =
	(session: ExtensionContext, ask: StartOnNode = askTheNode): StartOnNode =>
	async (start) => {
		const behind = handsOn(
			await personBehind(session, { branch: logOf(session) }),
		);
		return ask(behind ? { ...start, behind: true } : start);
	};

/**
 * Starts `asked` held as {@link spawnHeld} does, its start saying
 * who is behind `session` where that is the session's own to say.
 */
export const spawnSaying = (
	session: ExtensionContext,
	asked: Parameters<typeof spawnHeld>[0],
): ReturnType<typeof spawnHeld> => spawnHeld(asked, startSaying(session));
