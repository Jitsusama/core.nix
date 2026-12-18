/**
 * When a carry's session is told what the carry leaves here unsaid
 * (lib/internal/carry/stays-unsaid.ts's `toldWhatStays`): what it
 * says is read from the start, beside the carry's own work, and
 * written when the carry asks, before its log goes. Through real git.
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

describe("a carry run beside the reading of what it leaves here", () => {
	it("tells when the carry asks, once, and answers what the carry answers", async () => {
		const did: string[] = [];

		const answered = await toldWhatStays(
			await leavingEnv(),
			() => void did.push("told"),
			async (_didntGo, tells) => {
				did.push("trees packed");
				await tells();
				await tells();
				did.push("log taken");
				return "a done file";
			},
		);

		expect(answered).toBe("a done file");
		expect(did).toEqual(["trees packed", "told", "log taken"]);
	});

	// The reading was all that stood between a move's order and its
	// packing: a carry that waited for it to begin would never be run.
	it("begins its reading before the carry asks for what it says", async () => {
		const leaving = await leavingEnv();
		let begun = () => {};
		const began = new Promise<void>((done) => {
			begun = done;
		});
		const did: string[] = [];

		await toldWhatStays(
			{
				...leaving,
				exec: (command, args) => {
					begun();
					return exec(command, args);
				},
			},
			() => void did.push("told"),
			async (_didntGo, tells) => {
				await began;
				did.push("packing beside the reading");
				await tells();
			},
		);

		expect(did).toEqual(["packing beside the reading", "told"]);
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
