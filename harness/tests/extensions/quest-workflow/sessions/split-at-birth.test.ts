/**
 * A quest made by a session a cell started says which cell it split
 * from, on its node's word.
 *
 * A lane a cell sprouts from a cloud machine is told who asked for it
 * in its first words and makes its quest by calling create, so nothing
 * wrote the split: on 16 December none of the four quests one cell
 * started that morning named the cell they came from, and the count of
 * cells started by cells could be read from no quest.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { splitAtBirth } from "../../../../extensions/quest-workflow/sessions/split-at-birth.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { installHost } from "../../../../lib/core/session/index.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { fakeCtx } from "../_helpers.ts";
import { buildState, fixture } from "../support/verbs.ts";

/** What a node answers of a kept start its book counted toward `by`. */
const countedToward = (by: unknown) =>
	JSON.stringify({
		Ok: { StartedOwn: { held: "hold-7", by, at: 1_796_763_809_000 } },
	});

/** The cell a quest's README says it split from, or nothing. */
const splitFromIn = (path: string) =>
	/^split-from: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

/** Make a quest titled `title` in `state`, answering its README's path. */
const made = async (state: ReturnType<typeof buildState>, title: string) => {
	const result = await handle(state, fakePi(), fakeCtx(fixture.root), {
		action: "create",
		title,
	});
	if (!result.ok) throw new Error(result.guidance);
	return (result.details as { path: string }).path;
};

describe("a quest made by a session a cell started", () => {
	useStandInNode();
	afterEach(() => vi.unstubAllEnvs());
	/** Name the stand-in node as this session's own. */
	const onARoom = () =>
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));

	it("says the cell its node counted the start toward as the one it split from", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBe("CELL42");
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ StartedOwn: {} }],
		]);
	});

	// The first quest a started session makes is the start's work. One
	// it makes with that quest loaded is its own work's, and splits
	// from no cell by this.
	it("says none for a quest made with another loaded, and doesn't ask", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);
		const state = buildState();
		await made(state, "Calm Water");

		const second = await made(state, "Still Water");

		expect(splitFromIn(second)).toBeUndefined();
		expect(heard.connections.length, "asked for the first alone").toBe(1);
	});

	it.each([
		["counted the start toward nobody it may name", countedToward("unknown")],
		[
			"names a cell whose address could be none",
			countedToward({ cell: "A B" }),
		],
		["refuses the ask", '{"Err":"not an ask of the worker socket"}'],
	])(
		"says none where its node %s, and is made all the same",
		async (_why, answer) => {
			onARoom();
			await node(() => [answer]);

			const readme = await made(buildState(), "Calm Water");

			expect(splitFromIn(readme)).toBeUndefined();
			expect(readFileSync(readme, "utf8")).toContain("# Calm Water");
		},
	);

	it("says none where no node answers, and is made all the same", async () => {
		onARoom();

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBeUndefined();
		expect(readFileSync(readme, "utf8")).toContain("# Calm Water");
	});

	it("asks nothing on a machine that names no worker socket", async () => {
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);

		const readme = await made(buildState(), "Calm Water");

		expect(splitFromIn(readme)).toBeUndefined();
		expect(heard.connections).toEqual([]);
	});

	// A host's node speaks of the host's own start, and of no
	// conversation's it runs.
	it("asks nothing in a conversation a host runs", async () => {
		onARoom();
		const heard = await node(() => [countedToward({ cell: "CELL42" })]);
		const leave = installHost({} as Parameters<typeof installHost>[0]);

		try {
			expect(await splitAtBirth(undefined)).toEqual({});
			expect(heard.connections).toEqual([]);
		} finally {
			leave();
		}
	});
});
