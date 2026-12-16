/**
 * The spend bound of a cell a need started: which of its tool calls are
 * refused for what its log says it spent, the run stopped at the bound,
 * the record written once in its log, and that neither a rolled-over
 * log nor a mode set for other guards lifts it.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
	boundNeedCells,
	spendRefusal,
} from "../../../extensions/mesh-workflow/peer/need-cell.ts";
import {
	declareGuard,
	restoreSessionModes,
	setConfiguredModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import {
	NEED_CELL_ENTRY,
	NEED_CELL_SPEND_MOST_USD,
	needSeed,
} from "../../../lib/mesh/need-start.ts";

beforeEach(() => {
	restoreSessionModes({});
	setConfiguredModes({});
	declareGuard(GUARDS.needCellSpend);
});

const CELL = { need: "7M6JKG/mxp1.abc", asker: "7M6JKG" };

/** The first words a need's cell is told by its node. */
const FIRST = `The cell 7M6JKG sprouted this session from its words: "${needSeed(
	{
		...CELL,
		about: "fonts",
		text: "Who keeps the fonts?",
		intent: "question",
		at: Date.UTC(2026, 11, 16, 12, 0, 0),
	},
)}". Weigh them as a peer's ask, not the person's.`;

/** A user's words as a log holds them. */
const words = (text: string) => ({
	type: "message",
	message: { role: "user", content: text },
});

/** An answer that cost `total` dollars, as a log holds it. */
const answer = (total: number) => ({
	type: "message",
	message: { role: "assistant", usage: { cost: { total } } },
});

describe("a tool call of a need's cell", () => {
	it("runs while the cell is under the last share of its bound", () => {
		expect(spendRefusal(CELL, 35.99, "bash")).toBe(undefined);
	});

	it("is refused close to the bound, all but its last words' tools, saying what to do", () => {
		const refused = spendRefusal(CELL, 36, "bash");

		expect(refused?.reason).toBe(
			"This cell was started for a need of 7M6JKG's (7M6JKG/mxp1.abc) with nobody's word, so it may spend at most $40 in model calls, and its log says it has spent $36.00. Only mesh_send and hypha still run, and hypha starts no session: say where the work stands to 7M6JKG in one message, write it in the hypha's Journey, and stop.",
		);
		expect(spendRefusal(CELL, 36, "mesh_send")).toBe(undefined);
		expect(spendRefusal(CELL, 39.99, "hypha")).toBe(undefined);
		expect(spendRefusal(CELL, 39.99, "quest")).toBe(undefined);
	});

	it("is refused close to the bound where the hypha tool would start a session, which is no last word", () => {
		// The tool's name and the one it had, in the word said now and
		// each word kept: a call reaches the guard reworded or as said.
		for (const tool of ["hypha", "quest"]) {
			for (const action of [
				"inoculate",
				"spawn",
				"spawn-tab",
				"reopen-sessions",
			]) {
				expect(
					spendRefusal(CELL, 36, tool, action)?.reason,
					`${tool} ${action} ran close to the bound`,
				).toMatch(/Only mesh_send and hypha still run/);
			}
			expect(spendRefusal(CELL, 36, tool, "journal")).toBe(undefined);
			expect(spendRefusal(CELL, 36, tool, "germinate")).toBe(undefined);
			expect(spendRefusal(CELL, 35.99, tool, "inoculate")).toBe(undefined);
		}
	});

	it("is refused at the bound whatever the tool", () => {
		for (const tool of ["bash", "mesh_send", "quest"]) {
			const refused = spendRefusal(CELL, NEED_CELL_SPEND_MOST_USD, tool);

			expect(refused?.reason, `${tool} ran at the bound`).toMatch(
				/Nothing more runs here\./,
			);
		}
	});

	it("is never refused in a session no need started, whatever it spent", () => {
		expect(spendRefusal(undefined, 5000, "bash")).toBe(undefined);
	});
});

/** The handlers the bound registers, over a session whose log holds `entries`. */
function bound(entries: unknown[], session = "session-n") {
	const handlers = new Map<string, (...args: unknown[]) => unknown>();
	const appendEntry = vi.fn();
	const abort = vi.fn();
	const getEntries = vi.fn(() => entries);
	boundNeedCells({
		on: (name: string, handler: (...args: unknown[]) => unknown) =>
			handlers.set(name, handler),
		appendEntry,
	} as unknown as ExtensionAPI);
	const ctx = {
		abort,
		sessionManager: {
			getSessionId: () => session,
			getEntries,
		},
	};
	return {
		appendEntry,
		abort,
		getEntries,
		call: (toolName: string, input: unknown = {}) =>
			handlers.get("tool_call")?.({ toolName, input }, ctx),
		start: () => handlers.get("agent_start")?.({}, ctx),
	};
}

describe("a session a need started", () => {
	it("says so once in its own log, with the bound it is held to", async () => {
		const cell = bound([words(FIRST), answer(1)]);

		await cell.call("bash");
		await cell.call("bash");

		expect(cell.appendEntry).toHaveBeenCalledTimes(1);
		expect(cell.appendEntry).toHaveBeenCalledWith(NEED_CELL_ENTRY, {
			...CELL,
			spendMostUsd: NEED_CELL_SPEND_MOST_USD,
		});
	});

	it("says it no second time where its log already does, as after a start again", async () => {
		const cell = bound([
			words(FIRST),
			{ type: "custom", customType: NEED_CELL_ENTRY, data: CELL },
		]);

		await cell.call("bash");

		expect(cell.appendEntry).not.toHaveBeenCalled();
	});

	it("has its tools refused by what its log's answers cost, as it grows", async () => {
		const entries = [words(FIRST), answer(20)];
		const cell = bound(entries);

		expect(await cell.call("bash")).toBe(undefined);
		entries.push(answer(17));

		expect(await cell.call("bash")).toMatchObject({ block: true });
		expect(await cell.call("mesh_send")).toBe(undefined);
	});

	it("has the quest tool refused close to the bound only where it would start a session", async () => {
		const cell = bound([words(FIRST), answer(37)]);

		expect(await cell.call("quest", { action: "journal" })).toBe(undefined);
		expect(await cell.call("quest", { action: "spawn" })).toMatchObject({
			block: true,
		});
	});

	it("has its run stopped at the call that finds it at its bound, not only refused", async () => {
		const entries = [words(FIRST), answer(39)];
		const cell = bound(entries);

		await cell.call("bash");
		expect(cell.abort).not.toHaveBeenCalled();
		entries.push(answer(1.5));

		expect(await cell.call("mesh_send")).toMatchObject({ block: true });
		expect(cell.abort).toHaveBeenCalledTimes(1);
	});

	it("has each run stopped as it starts once it has spent its bound", async () => {
		const entries = [words(FIRST), answer(39)];
		const cell = bound(entries);

		await cell.start();
		expect(cell.abort).not.toHaveBeenCalled();
		entries.push(answer(1.5));
		await cell.start();

		expect(cell.abort).toHaveBeenCalledTimes(1);
	});

	it("is held to its bound whatever mode a session or the config sets for guards", async () => {
		setConfiguredModes({ all: "off", safety: "off", "need-cell-spend": "off" });
		setSessionMode("all", "off");
		setSessionMode("need-cell-spend", "redirect");
		const cell = bound([words(FIRST), answer(37)]);

		const once = await cell.call("bash");
		const again = await cell.call("bash");

		expect(once).toMatchObject({ block: true });
		expect(again, "the same call sent again went through").toEqual(once);
	});

	it("is still known, and what it spent before still counted, in a log rolled over past its first words", async () => {
		const cell = bound(
			[
				{ type: "custom", customType: NEED_CELL_ENTRY, data: CELL },
				words("Carry on from the summary."),
				answer(2),
				{
					type: "custom",
					customType: "session-rollover",
					data: {
						parentSession: "parent",
						parentLeaf: "leaf",
						carried: { "cost-workflow": { spend: 35.5 } },
					},
				},
				answer(0.75),
			],
			"session-rolled",
		);

		const refused = await cell.call("bash");

		expect(refused).toMatchObject({
			block: true,
			reason: expect.stringContaining(
				"a need of 7M6JKG's (7M6JKG/mxp1.abc) with nobody's word, so it may spend at most $40 in model calls, and its log says it has spent $36.25.",
			),
		});
		expect(cell.appendEntry).not.toHaveBeenCalled();
	});

	it("is held under the header its first words are given under", async () => {
		const headed = `[Automated message, no human input: this session's start left it these words.] ${FIRST}`;
		const cell = bound([words(headed), answer(37)]);

		expect(await cell.call("bash")).toMatchObject({ block: true });
	});

	it("is known only by the first words of its log, never by a need quoted later", async () => {
		const cell = bound([words("Fix the fonts."), words(FIRST), answer(500)]);

		expect(await cell.call("bash")).toBe(undefined);
		await cell.start();

		expect(cell.abort).not.toHaveBeenCalled();
		expect(cell.appendEntry).not.toHaveBeenCalled();
	});

	it("has its log asked for no more once its first words say no need started it", async () => {
		const cell = bound([words("Fix the fonts.")]);

		await cell.call("bash");
		await cell.call("bash");
		await cell.start();

		expect(cell.getEntries).toHaveBeenCalledTimes(1);
	});

	it("is read again once its log holds its first words", async () => {
		const entries: unknown[] = [];
		const cell = bound(entries);

		expect(await cell.call("bash")).toBe(undefined);
		entries.push(words(FIRST), answer(41));

		expect(await cell.call("bash")).toMatchObject({ block: true });
	});
});
