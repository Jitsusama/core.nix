/**
 * What this session's peer says of a panel: a session whose pi draws
 * nothing has no screen to show one on, so the presence its node reads
 * is where the panel goes, whole. And what a presence read says of a
 * hosted session that draws nothing: the one word its host wrote.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { wantId } from "../../../../lib/mesh/want.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-presence-panel-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("this session's peer", () => {
	it("says the panel a want carries whole, where a node reads it", () => {
		const peer = localPeer(surroundingsAt(root));
		const since = "2026-12-16T06:30:00.000Z";
		const panel = {
			title: "Which cache?",
			body: ["The stale rows sit in two.", "", "  3 files read them"],
			cut: 2,
		};

		peer.want({
			id: wantId("question", since),
			kind: "question",
			since,
			said: "Which cache?",
			ask: { choices: [{ value: "rows", label: "The rows" }], raised: 3 },
			panel,
		});

		const kept = surroundingsAt(root).presences.of(session);
		expect(kept?.wants?.panel, "as a fresh reading of the file has it").toEqual(
			panel,
		);
		expect(kept?.wanting).toMatchObject([{ panel }]);
	});
});

describe("a presence read", () => {
	// Dropping the whole part for a word this version can't read would
	// leave only the shared host's process for an ending to signal.
	it("keeps that a hosted session draws nothing only as the one word, and its host beside any other", () => {
		const { presences } = surroundingsAt(root);
		mkdirSync(join(root, "presence"), { recursive: true });
		const said = [
			["s-1", true],
			["s-2", "none"],
			["s-3", 1],
			["s-4", false],
			["s-5", { drawsNothing: true }],
		] as const;
		for (const [one, drawsNothing] of said) {
			writeFileSync(
				join(root, "presence", `${one}.json`),
				JSON.stringify({
					...presence({ session: one }),
					hosted: { host: "work-attended", conversation: one, drawsNothing },
				}),
				"utf8",
			);
		}

		for (const [one, drawsNothing] of said) {
			const hosted = { host: "work-attended", conversation: one };
			expect(presences.of(one)?.hosted, JSON.stringify(drawsNothing)).toEqual(
				drawsNothing === true ? { ...hosted, drawsNothing: true } : hosted,
			);
		}
	});
});
