/**
 * A session on a worker machine answers, over its bus, for the sayer
 * that says a line typed on the connection holding its presence; a
 * session off one has none, and says a line typed at its node's own
 * socket instead.
 */

import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { findTypedSayer } from "../../../lib/mesh/typed-mark.ts";
import {
	agreed,
	type Connection,
	dir,
	node,
	useStandInNode,
} from "../../support/worker-node.ts";
import { noNode, session, startSession } from "./support/mesh.ts";

useStandInNode();

const SHA = "c".repeat(64);
const AT = Date.parse("2026-12-16T18:00:00.000Z");

/** Whether `on` took a presence. */
const present = (on: Connection) =>
	on.said.some((asked) => "Presence" in (asked as object));

describe("the sayer a session on the mesh opens for a typed line", () => {
	it("says it on the worker link's presence connection, where the machine names a worker socket", async () => {
		const held = await node((asked, on) =>
			"Typed" in asked
				? ['{"Ok":"Typed"}']
				: "Leases" in asked
					? ['{"Ok":"Leased"}']
					: agreed()(asked, on),
		);
		const { emit } = await startSession(
			{ ...noNode(), MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock") },
			{ isIdle: () => true },
		);
		const said = { session, sha: SHA, at: AT };

		// Taken only once the node holds the presence, which a start awaits nothing for.
		await vi.waitFor(async () =>
			expect(await findTypedSayer({ emit })?.(said)).toEqual({ kind: "taken" }),
		);

		const holding = held.connections.filter(present);
		expect(
			holding.flatMap((on) => on.said),
			"on the connection that holds the presence",
		).toContainEqual({ Typed: said });
		expect(
			held.connections
				.filter((on) => !present(on))
				.flatMap((on) => on.said)
				.filter((asked) => "Typed" in (asked as object)),
			"and on no other",
		).toEqual([]);
	});

	it("opens none where the machine names no worker socket", async () => {
		const { emit } = await startSession(noNode(), { isIdle: () => true });

		expect(findTypedSayer({ emit })).toBeUndefined();
	});
});
