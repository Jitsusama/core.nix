/**
 * When a carry's session is told what the carry leaves here unsaid
 * (lib/internal/carry/stays-unsaid.ts's `toldWhatStays`): what it
 * says is read from when the carry says its trees are packing,
 * beside them, and written when the carry asks, before its log goes.
 * Through real git.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { toldWhatStays } from "../../../../lib/internal/carry/stays-unsaid.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A carry to skiff of one tree holding a credentials file git ignores. */
async function leavingEnv() {
	const tree = await cloneAt(
		await bareOrigin(made),
		join(folder(made, "home"), "app"),
	);
	await commit(tree, ".gitignore", ".env\n");
	writeFileSync(join(tree, ".env"), "TOKEN=1\n");
	return {
		exec,
		trees: [tree],
		to: "skiff",
		here: "odysseus",
		folder: tree,
		loose: async () => 0,
	};
}

/** `leavingEnv`'s carry, each git of its reading said to `heard` as it starts. */
async function leavingHeard(heard: () => void) {
	const leaving = await leavingEnv();
	return {
		...leaving,
		exec: ((command, args) => {
			heard();
			return exec(command, args);
		}) satisfies typeof exec,
	};
}

describe("a carry run beside the reading of what it leaves here", () => {
	it("tells when the carry asks, once, and answers what the carry answers", async () => {
		const did: string[] = [];

		const answered = await toldWhatStays(
			await leavingEnv(),
			() => void did.push("told"),
			async (_didntGo, { tellsFirst }) => {
				did.push("trees packed");
				await tellsFirst();
				await tellsFirst();
				did.push("log taken");
				return "a done file";
			},
		);

		expect(answered).toBe("a done file");
		expect(did).toEqual(["trees packed", "told", "log taken"]);
	});

	// The reading was all that stood between a move's order and its
	// packing: a carry that waited for it to begin would never be run.
	it("reads beside the packing, before the carry asks for what it says", async () => {
		let begun = () => {};
		const began = new Promise<void>((done) => {
			begun = done;
		});
		const did: string[] = [];

		await toldWhatStays(
			await leavingHeard(() => begun()),
			() => void did.push("told"),
			async (_didntGo, { tellsFirst, readsBeside }) => {
				readsBeside();
				await began;
				did.push("packing beside the reading");
				await tellsFirst();
			},
		);

		expect(did).toEqual(["packing beside the reading", "told"]);
	});

	// Each git of the reading is started from the session's one thread,
	// which the carry needs to start its trees' packing: begun ahead of
	// it, twenty trees left 0.4 to 0.7 s later (18 December).
	it("starts no git of its reading until the carry says its trees are packing", async () => {
		const did: string[] = [];

		await toldWhatStays(
			await leavingHeard(() => did.push("a git of the reading")),
			() => {},
			async (_didntGo, { tellsFirst, readsBeside }) => {
				// As long as a carry takes to gather its work and start packing.
				await new Promise((later) => setTimeout(later, 50));
				did.push("packing started");
				readsBeside();
				readsBeside();
				await tellsFirst();
			},
		);

		expect(did[0]).toBe("packing started");
		// Read once, however often it is asked: a branch and what is ignored.
		expect(did.slice(1)).toEqual([
			"a git of the reading",
			"a git of the reading",
		]);
	});

	it("tells a carry that answered without asking", async () => {
		const did: string[] = [];

		await toldWhatStays(
			await leavingEnv(),
			() => void did.push("told"),
			async () => void did.push("carried"),
		);

		expect(did).toEqual(["carried", "told"]);
	});
});
