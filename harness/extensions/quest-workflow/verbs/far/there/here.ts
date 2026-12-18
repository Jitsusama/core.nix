/**
 * This machine, as the program that closes a hypha for an asker on
 * another one reads it (scripts/pi-hypha-close-at-home.ts): where its
 * hyphae are, the rows its sessions keep over a close, the sessions
 * here that extend a hypha, what waits on the person, where the mesh
 * shows the asker, and the size of a scratch.
 *
 * It lies apart from the program because it reads the sessions' logs
 * as a session does, through code that loads pi's packages, and the
 * harness's install carries none: the program binds them to the
 * machine's own pi and only then loads this.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { questWorkspace } from "../../../../../lib/core/internal/quest/workspace.ts";
import type { ActEnded } from "../../../../../lib/core/review/posting/home/acted.ts";
import { keptElsewhere } from "../../../../../lib/guardian/kept-rows.ts";
import { thisMachine } from "../../../../../lib/internal/machine/machine.ts";
import { stateDir } from "../../../../../lib/internal/paths.ts";
import {
	duMeasure,
	formatSize,
} from "../../../../../lib/internal/quest/workspace/footprint.ts";
import { questWorkspacesRoot } from "../../../../../lib/internal/quest/workspace/workspace-root.ts";
import { census } from "../../../../../lib/mesh/liveness.ts";
import { sealActKey } from "../../../../../lib/mesh/looks/awaited.ts";
import { createPresences } from "../../../../../lib/mesh/presence.ts";
import {
	waitingFolder,
	waitingKnown,
} from "../../../../../lib/mesh/waiting.ts";
import { questsRootNow } from "../../../config.ts";
import { closeThere, type There } from "./closed.ts";
import { ASK_MOST_BYTES, ENDS } from "./wire.ts";

/** How long the scratch's size may take to read. */
const MEASURE_MS = 20_000;

/** What was fed on `input`, or nothing where it is past its bound. */
async function fed(input: AsyncIterable<unknown>): Promise<string | undefined> {
	const pieces: Buffer[] = [];
	let bytes = 0;
	for await (const piece of input) {
		const held = Buffer.isBuffer(piece) ? piece : Buffer.from(String(piece));
		bytes += held.length;
		if (bytes > ASK_MOST_BYTES) return undefined;
		pieces.push(held);
	}
	return Buffer.concat(pieces).toString("utf8");
}

/** This machine, as the program reads it. */
async function here(): Promise<There> {
	const machine = thisMachine();
	const presences = () =>
		createPresences(join(stateDir("mesh-workflow"), "presence")).listed();
	return {
		machine,
		questsRoot: await questsRootNow(),
		row: (id) => {
			const keys = [sealActKey("conclude", id), sealActKey("retire", id)];
			const row = keptElsewhere(keys, undefined);
			return row === undefined ? undefined : row.left ? "left" : "waits";
		},
		extending: async (id) => {
			// Only this machine's own: a session elsewhere is its machine's
			// to judge, and ends with the hypha once the close reaches it.
			const own = (await presences()).filter(
				(one) => one.machine === undefined && one.quest === id,
			);
			const { present } = await census(own);
			return present.map((one) => one.addresses[0] ?? one.session).sort();
		},
		waiting: (id) => waitingKnown(waitingFolder(), id)?.length,
		askerOn: async (address) => {
			const asks = address.toUpperCase();
			const one = (await presences()).find((peer) =>
				peer.addresses.some((signed) => signed.toUpperCase() === asks),
			);
			return one === undefined
				? undefined
				: (one.relayedFrom ?? one.machine ?? machine);
		},
		scratch: async (id) => {
			const { dir } = questWorkspace(questWorkspacesRoot(), id);
			if (!existsSync(dir)) return undefined;
			const size = await duMeasure({ deadlineMs: MEASURE_MS })(dir);
			return size === undefined ? "of a size not read" : formatSize(size);
		},
	};
}

/**
 * Close a hypha this machine keeps for the session its node proved at
 * `address`, by what was fed on `input`: how the program ends, with
 * its answer or with why not. `address` is the program's one word, as
 * its node added it; a close that fails says so and ends 1.
 */
export async function closeHere(
	address: string | undefined,
	input: AsyncIterable<unknown>,
): Promise<ActEnded> {
	const line = await fed(input);
	if (line === undefined) {
		return {
			code: ENDS.shape,
			why: `${thisMachine()}'s hypha-close was fed more than ${ASK_MOST_BYTES} bytes: feed it one JSON line with "id", "act" and, for a regress, "reason".`,
		};
	}
	try {
		return await closeThere(await here(), address, line);
	} catch (error) {
		const said = error instanceof Error ? error.message : String(error);
		return {
			code: ENDS.failed,
			why: `${thisMachine()} could not close it: ${said}`,
		};
	}
}
