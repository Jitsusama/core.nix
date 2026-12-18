/**
 * A settle asking after the folder its carried session began in, once
 * every tree of the carry is settled: the folder a spawn made for the
 * session goes then, and never at a settle that failed.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type {
	LaneLeft,
	SettleLine,
} from "../../../../lib/internal/carry/settle.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	carriedAway,
	SESSION,
	settledSaid,
	worktreeIn,
} from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const HYPHA = "QEST-20261116-A";

/** A carry of one tree, which its session began in, and what a settle is asked of its lane. */
async function carried() {
	const home = folder(made, "home");
	const from = join(folder(made, "scratch"), HYPHA, "handover", "kestrel");
	const tree = await worktreeIn(made, home);
	await carriedAway({ home, from }, HYPHA, [tree]);
	const asked: LaneLeft[] = [];
	const lane = async (left: LaneLeft): Promise<SettleLine> => {
		asked.push(left);
		return { kind: "lane", path: left.folder, did: "stays", why: "it is kept" };
	};
	return { at: { home, from }, tree, asked, lane };
}

describe("a settle and the folder its session began in", () => {
	it("asks after it once its trees are settled, and says the line it is given", async () => {
		const { at, tree, asked, lane } = await carried();

		const { whole, lines } = await settledSaid(at, { lane });

		expect(whole, "what becomes of the folder fails no settle").toBe(true);
		expect(asked).toEqual([{ folder: tree, session: SESSION, quest: HYPHA }]);
		expect(lines.slice(-2)).toEqual([
			{ kind: "lane", path: tree, did: "stays", why: "it is kept" },
			{ kind: "settled", session: SESSION, let: 1 },
		]);
	});

	it("says nothing of it where no line is given", async () => {
		const { at } = await carried();

		const { whole, lines } = await settledSaid(at, {
			lane: async () => undefined,
		});

		expect(whole, "it settles all the same").toBe(true);
		expect(lines.filter((line) => line.kind === "lane")).toEqual([]);
	});

	it("never asks after it at a settle asked of one tree", async () => {
		const { at, tree, asked, lane } = await carried();

		const { whole, lines } = await settledSaid(at, { tree, lane });

		expect(whole, "the tree named is let go").toBe(true);
		expect(asked, "the folder is the whole carry's to settle").toEqual([]);
		expect(lines.filter((line) => line.kind === "lane")).toEqual([]);
	});

	it("never asks after it at a settle that failed", async () => {
		const { at, asked, lane } = await carried();

		const { whole } = await settledSaid(at, { runsHere: true, lane });

		expect(whole, "a session that runs here again settles nothing").toBe(false);
		expect(asked).toEqual([]);
	});
});
