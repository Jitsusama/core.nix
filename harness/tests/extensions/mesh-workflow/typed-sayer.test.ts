/**
 * A session on a worker machine answers, over its bus, for the sayer
 * that says a line typed on the connection holding its presence; a
 * session off one has none, and says a line typed at its node's own
 * socket instead. The first text its start handed it is asked of on
 * that same connection.
 */

import { createHash } from "node:crypto";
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

describe("the first text a start handed a session on a worker machine", () => {
	const FIRST = "The person sprouted this session from their words: mend it";
	const asked = {
		WasStarted: {
			session,
			sha: createHash("sha256").update(FIRST, "utf8").digest("hex"),
		},
	};

	it("is asked of on the connection that holds its presence, once the node holds it, and marks who drives it by the node's word", async () => {
		const held = await node((said, on) =>
			"WasStarted" in said
				? [
						JSON.stringify({
							Ok: { WasStarted: { surface: null, at: AT, typed: true } },
						}),
					]
				: "Leases" in said
					? ['{"Ok":"Leased"}']
					: agreed()(said, on),
		);
		const { entries } = await startSession(
			{
				...noNode(),
				MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock"),
				QUEST_WORKFLOW_FIRST_TEXT: FIRST,
			},
			{ isIdle: () => true },
		);

		// The link holds no presence as the session starts: asked again a
		// node's patience on, which is when the node hears it.
		await vi.waitFor(
			() =>
				expect(
					entries.filter((one) => one.type === "session-start-asked"),
				).toEqual([
					{
						type: "session-start-asked",
						data: {
							sha: asked.WasStarted.sha,
							answer: "marked",
							surface: null,
							at: AT,
							typed: true,
						},
					},
				]),
			{ timeout: 5_000 },
		);

		const holding = held.connections.filter(present);
		expect(
			holding.flatMap((on) => on.said),
			"on the connection that holds the presence",
		).toContainEqual(asked);
		expect(
			held.connections
				.filter((on) => !present(on))
				.flatMap((on) => on.said)
				.filter((said) => "WasStarted" in (said as object)),
			"and on no other",
		).toEqual([]);
		await vi.waitFor(() =>
			expect(
				holding
					.flatMap((on) => on.said)
					.flatMap((said) =>
						"Presence" in (said as object)
							? [
									(said as { Presence: { presence: unknown } }).Presence
										.presence,
								]
							: [],
					)
					.at(-1),
				"said in its presence from then",
			).toMatchObject({
				driven: true,
				spoken_at: new Date(AT).toISOString(),
			}),
		);
	});
});
